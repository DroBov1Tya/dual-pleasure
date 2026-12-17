//! The USB/IP server for one device: answers the client's device list and import, then
//! serves its URBs until the client goes away.

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};
use tokio::time::Instant;

use super::gadget::{Control, Gadget, Setup};
use super::protocol::{
    Command, Direction, IsoPacket, OP_HEADER_LEN, OpRequest, RetSubmit, Submit, URB_HEADER_LEN, encode_devlist,
    encode_import_reply, encode_ret_submit, encode_ret_unlink, parse_header, parse_op_request,
};

const EPIPE: i32 = -32;
const ECONNRESET: i32 = -104;
/// A full-speed frame: an isochronous packet plays for one millisecond.
const FRAME: Duration = Duration::from_millis(1);
/// One millisecond of 16-bit stereo at 48 kHz.
const MIC_SILENCE_PER_FRAME: u32 = 192;

/// Serves `gadget` to every client that connects to `listener`, one at a time.
pub async fn serve<G: Gadget>(listener: TcpListener, mut gadget: G, input: watch::Receiver<Vec<u8>>) {
    loop {
        let (stream, peer) = match listener.accept().await {
            Ok(c) => c,
            Err(err) => {
                tracing::warn!(%err, "USB/IP accept failed");
                return;
            }
        };
        tracing::info!(%peer, "USB/IP client connected");
        if let Err(err) = session(stream, peer, &mut gadget, input.clone()).await {
            tracing::info!(%peer, err = %format!("{err:#}"), "USB/IP client left");
        }
    }
}

async fn session<G: Gadget>(mut stream: TcpStream, peer: SocketAddr, gadget: &mut G, input: watch::Receiver<Vec<u8>>) -> Result<()> {
    stream.set_nodelay(true).ok();
    // Operations until the device is imported.
    loop {
        let mut header = [0u8; OP_HEADER_LEN];
        stream.read_exact(&mut header).await.context("reading an operation")?;
        match parse_op_request(&header) {
            OpRequest::DeviceList => {
                stream.write_all(&encode_devlist(&[gadget.info()])).await?;
            }
            OpRequest::Import => {
                let mut body = [0u8; OpRequest::BUSID_LEN];
                stream.read_exact(&mut body).await?;
                let busid = OpRequest::busid(&body);
                let info = gadget.info();
                let ok = busid == info.busid;
                stream.write_all(&encode_import_reply(ok.then_some(&info))).await?;
                if !ok {
                    bail!("{peer} asked for unknown bus id {busid}");
                }
                tracing::info!(%busid, "virtual device imported");
                break;
            }
            OpRequest::Unknown(code) => bail!("unknown operation {code:#06x}"),
        }
    }
    urbs(stream, gadget, input).await
}

/// Replies go out through one task, so a slow write never blocks the reader.
fn spawn_writer(mut write: OwnedWriteHalf) -> mpsc::UnboundedSender<Vec<u8>> {
    let (tx, mut rx) = mpsc::unbounded_channel::<Vec<u8>>();
    tokio::spawn(async move {
        while let Some(bytes) = rx.recv().await {
            if write.write_all(&bytes).await.is_err() {
                break;
            }
        }
    });
    tx
}

/// Reads whole URBs (header and body) in a task of its own, so waiting for input never
/// interrupts a read halfway.
fn spawn_reader(mut read: OwnedReadHalf) -> mpsc::Receiver<Result<(Command, Vec<u8>)>> {
    let (tx, rx) = mpsc::channel(64);
    tokio::spawn(async move {
        loop {
            let mut header = [0u8; URB_HEADER_LEN];
            let next = async {
                read.read_exact(&mut header).await.context("reading a URB")?;
                let command = parse_header(&header);
                let len = match &command {
                    Command::Submit(cmd) => cmd.body_len(),
                    _ => 0,
                };
                let mut body = vec![0u8; len];
                read.read_exact(&mut body).await.context("reading URB data")?;
                Ok((command, body))
            }
            .await;
            let failed = next.is_err();
            if tx.send(next).await.is_err() || failed {
                break;
            }
        }
    });
    rx
}

async fn urbs<G: Gadget>(stream: TcpStream, gadget: &mut G, mut input: watch::Receiver<Vec<u8>>) -> Result<()> {
    let (read, write) = stream.into_split();
    let replies = spawn_writer(write);
    let mut incoming = spawn_reader(read);
    let mut queues = Queues::default();
    input.mark_unchanged();

    loop {
        tokio::select! {
            next = incoming.recv() => {
                let Some(next) = next else { bail!("the client closed the connection") };
                let (command, body) = next?;
                match command {
                    Command::Submit(cmd) => {
                        submit(gadget, cmd, body, &replies, &mut queues, &input);
                    }
                    Command::Unlink { seqnum, devid, direction, endpoint, unlink_seqnum } => {
                        // A transfer still waiting is cancelled and never completes; one
                        // already completed is reported as done.
                        let status = if queues.cancel(unlink_seqnum) { ECONNRESET } else { 0 };
                        let _ = replies.send(encode_ret_unlink(seqnum, devid, direction, endpoint, status));
                    }
                    Command::Unknown(code) => bail!("unknown URB command {code}"),
                }
            }
            changed = input.changed() => {
                if changed.is_err() {
                    bail!("the real controller is gone");
                }
                let report = input.borrow_and_update().clone();
                if let Some(cmd) = queues.pending_in.pop_front() {
                    complete_in(&cmd, &report, &replies);
                }
            }
        }
    }
}

/// Transfers the server holds on to.
#[derive(Default)]
struct Queues {
    /// Interrupt IN transfers waiting for the next input report.
    pending_in: VecDeque<Submit>,
    /// Transfers on endpoints that never answer, kept until the host cancels them.
    idle_in: Vec<Submit>,
    /// When each isochronous endpoint's queued audio finishes playing.
    iso_clock: [Option<Instant>; 16],
}

impl Queues {
    /// Drops a waiting transfer; `true` when there was one.
    fn cancel(&mut self, seqnum: u32) -> bool {
        let before = self.pending_in.len() + self.idle_in.len();
        self.pending_in.retain(|p| p.seqnum != seqnum);
        self.idle_in.retain(|p| p.seqnum != seqnum);
        self.pending_in.len() + self.idle_in.len() < before
    }
}

fn submit<G: Gadget>(
    gadget: &mut G,
    cmd: Submit,
    body: Vec<u8>,
    replies: &mpsc::UnboundedSender<Vec<u8>>,
    queues: &mut Queues,
    input: &watch::Receiver<Vec<u8>>,
) {
    let Queues { pending_in, idle_in, iso_clock } = queues;
    let send = |ret: RetSubmit| {
        let _ = replies.send(encode_ret_submit(&cmd, &ret));
    };
    if cmd.endpoint == 0 {
        let setup = Setup::parse(&cmd.setup);
        let data = if cmd.direction == Direction::Out { &body[..cmd.buffer_length as usize] } else { &[][..] };
        match gadget.control(setup, data) {
            Control::Data(mut reply) => {
                reply.truncate(cmd.buffer_length as usize);
                send(RetSubmit { data: reply, out_actual: data.len() as u32, ..RetSubmit::default() });
            }
            Control::Stall => send(RetSubmit { status: EPIPE, ..RetSubmit::default() }),
            Control::Later(answer) => {
                let replies = replies.clone();
                let len = cmd.buffer_length as usize;
                tokio::spawn(async move {
                    let ret = match tokio::time::timeout(Duration::from_millis(500), answer).await {
                        Ok(Ok(Some(mut data))) => {
                            data.truncate(len);
                            RetSubmit { data, ..RetSubmit::default() }
                        }
                        _ => RetSubmit { status: EPIPE, ..RetSubmit::default() },
                    };
                    let _ = replies.send(encode_ret_submit(&cmd, &ret));
                });
            }
        }
        return;
    }

    match (cmd.direction, cmd.iso_packets) {
        (Direction::Out, None) => {
            gadget.data_out(cmd.endpoint, &body);
            send(RetSubmit { out_actual: body.len() as u32, ..RetSubmit::default() });
        }
        (Direction::Out, Some(n)) => {
            let data_len = cmd.buffer_length as usize;
            let packets = IsoPacket::parse_all(&body[data_len..]);
            let slices: Vec<&[u8]> = packets
                .iter()
                .map(|p| {
                    let start = (p.offset as usize).min(data_len);
                    let end = (start + p.length as usize).min(data_len);
                    &body[start..end]
                })
                .collect();
            gadget.iso_out(cmd.endpoint, &slices);
            let done: Vec<IsoPacket> = packets.iter().map(|p| IsoPacket { actual_length: p.length, status: 0, ..*p }).collect();
            // Complete when the audio would have finished playing, so the host's audio
            // engine keeps real time.
            let ep = (cmd.endpoint & 0x0F) as usize;
            let now = Instant::now();
            let start = iso_clock[ep].filter(|t| *t > now).unwrap_or(now);
            let finish = start + FRAME * n;
            iso_clock[ep] = Some(finish);
            let replies = replies.clone();
            let ret = RetSubmit { out_actual: data_len as u32, iso: Some(done), ..RetSubmit::default() };
            tokio::spawn(async move {
                tokio::time::sleep_until(finish).await;
                let _ = replies.send(encode_ret_submit(&cmd, &ret));
            });
        }
        (Direction::In, Some(n)) => {
            // A microphone the pad does not pass on: silence, in real time.
            let per_packet = (cmd.buffer_length / n.max(1)).min(MIC_SILENCE_PER_FRAME);
            let iso: Vec<IsoPacket> = (0..n)
                .map(|i| IsoPacket { offset: i * per_packet, length: per_packet, actual_length: per_packet, status: 0 })
                .collect();
            let data = vec![0u8; (per_packet * n) as usize];
            let ep = (cmd.endpoint & 0x0F) as usize;
            let now = Instant::now();
            let start = iso_clock[ep].filter(|t| *t > now).unwrap_or(now);
            let finish = start + FRAME * n;
            iso_clock[ep] = Some(finish);
            let replies = replies.clone();
            tokio::spawn(async move {
                tokio::time::sleep_until(finish).await;
                let ret = RetSubmit { data, iso: Some(iso), ..RetSubmit::default() };
                let _ = replies.send(encode_ret_submit(&cmd, &ret));
            });
        }
        // Other interrupt IN endpoints (an Xbox 360 pad's headset, for one) never have
        // anything to say: their transfers wait, as on a real pad with nothing plugged in.
        (Direction::In, None) if cmd.endpoint != gadget.input_endpoint() => idle_in.push(cmd),
        (Direction::In, None) => {
            // Answer at once with a fresh report, or wait for the next one.
            if input.has_changed().unwrap_or(false) {
                let report = input.borrow().clone();
                complete_in(&cmd, &report, replies);
            } else {
                pending_in.push_back(cmd);
            }
        }
    }
}

fn complete_in(cmd: &Submit, report: &[u8], replies: &mpsc::UnboundedSender<Vec<u8>>) {
    let mut data = report.to_vec();
    data.truncate(cmd.buffer_length as usize);
    let _ = replies.send(encode_ret_submit(cmd, &RetSubmit { data, ..RetSubmit::default() }));
}

/// Binds a port on the loopback address; 0 picks a free one.
#[cfg(test)]
pub async fn bind(port: u16) -> Result<TcpListener> {
    TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).await.context("binding the USB/IP port")
}
