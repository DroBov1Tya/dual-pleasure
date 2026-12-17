//! URB commands once a device is imported: submit and unlink, and the replies to them.

pub const URB_HEADER_LEN: usize = 48;
pub const ISO_PACKET_LEN: usize = 16;

const CMD_SUBMIT: u32 = 1;
const CMD_UNLINK: u32 = 2;
const RET_SUBMIT: u32 = 3;
const RET_UNLINK: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Host to device.
    Out,
    /// Device to host.
    In,
}

/// A transfer the host submitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Submit {
    pub seqnum: u32,
    pub devid: u32,
    pub direction: Direction,
    pub endpoint: u8,
    pub transfer_flags: u32,
    pub buffer_length: u32,
    pub start_frame: i32,
    /// `None` for a transfer that is not isochronous.
    pub iso_packets: Option<u32>,
    pub interval: i32,
    pub setup: [u8; 8],
}

impl Submit {
    /// The bytes that follow the header: OUT data, then iso packet descriptors.
    pub fn body_len(&self) -> usize {
        let data = if self.direction == Direction::Out { self.buffer_length as usize } else { 0 };
        data + self.iso_packets.unwrap_or(0) as usize * ISO_PACKET_LEN
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Submit(Submit),
    Unlink { seqnum: u32, devid: u32, direction: Direction, endpoint: u8, unlink_seqnum: u32 },
    Unknown(u32),
}

fn be32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

pub fn parse_header(h: &[u8; URB_HEADER_LEN]) -> Command {
    let direction = if be32(h, 12) == 1 { Direction::In } else { Direction::Out };
    let (seqnum, devid, endpoint) = (be32(h, 4), be32(h, 8), be32(h, 16) as u8);
    match be32(h, 0) {
        CMD_SUBMIT => {
            let packets = be32(h, 32);
            let mut setup = [0u8; 8];
            setup.copy_from_slice(&h[40..48]);
            Command::Submit(Submit {
                seqnum,
                devid,
                direction,
                endpoint,
                transfer_flags: be32(h, 20),
                buffer_length: be32(h, 24),
                start_frame: be32(h, 28) as i32,
                // Linux sends 0 and some clients 0xFFFFFFFF for "not isochronous".
                iso_packets: (packets != 0 && packets != u32::MAX).then_some(packets),
                interval: be32(h, 36) as i32,
                setup,
            })
        }
        CMD_UNLINK => Command::Unlink { seqnum, devid, direction, endpoint, unlink_seqnum: be32(h, 20) },
        other => Command::Unknown(other),
    }
}

/// One isochronous packet: where it sits in the buffer and how it went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IsoPacket {
    pub offset: u32,
    pub length: u32,
    pub actual_length: u32,
    pub status: i32,
}

impl IsoPacket {
    pub fn parse_all(bytes: &[u8]) -> Vec<IsoPacket> {
        bytes
            .as_chunks::<ISO_PACKET_LEN>()
            .0
            .iter()
            .map(|c| IsoPacket {
                offset: be32(c, 0),
                length: be32(c, 4),
                actual_length: be32(c, 8),
                status: be32(c, 12) as i32,
            })
            .collect()
    }

    fn encode(&self, out: &mut Vec<u8>) {
        for v in [self.offset, self.length, self.actual_length, self.status as u32] {
            out.extend_from_slice(&v.to_be_bytes());
        }
    }
}

/// The reply to a submit.
#[derive(Clone, Debug, Default)]
pub struct RetSubmit {
    pub status: i32,
    /// IN data; its length is the actual length.
    pub data: Vec<u8>,
    /// For OUT transfers, how much the device took.
    pub out_actual: u32,
    pub start_frame: i32,
    pub iso: Option<Vec<IsoPacket>>,
}

pub fn encode_ret_submit(cmd: &Submit, ret: &RetSubmit) -> Vec<u8> {
    let actual = if cmd.direction == Direction::In { ret.data.len() as u32 } else { ret.out_actual };
    // usbip-win2 insists on -1 for transfers that are not isochronous.
    let packets = ret.iso.as_ref().map(|p| p.len() as u32).unwrap_or(u32::MAX);
    let mut out = Vec::with_capacity(URB_HEADER_LEN + ret.data.len());
    for v in [RET_SUBMIT, cmd.seqnum, cmd.devid, dir(cmd.direction), cmd.endpoint as u32] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    for v in [ret.status as u32, actual, ret.start_frame as u32, packets, 0] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out.extend_from_slice(&[0u8; 8]);
    if cmd.direction == Direction::In {
        out.extend_from_slice(&ret.data);
    }
    if let Some(packets) = &ret.iso {
        for p in packets {
            p.encode(&mut out);
        }
    }
    out
}

pub fn encode_ret_unlink(seqnum: u32, devid: u32, direction: Direction, endpoint: u8, status: i32) -> Vec<u8> {
    let mut out = Vec::with_capacity(URB_HEADER_LEN);
    for v in [RET_UNLINK, seqnum, devid, dir(direction), endpoint as u32, status as u32] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out.extend_from_slice(&[0u8; 24]);
    out
}

fn dir(d: Direction) -> u32 {
    match d {
        Direction::Out => 0,
        Direction::In => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn submit_header(direction: u32, ep: u32, len: u32, packets: u32, setup: [u8; 8]) -> [u8; URB_HEADER_LEN] {
        let mut h = [0u8; URB_HEADER_LEN];
        let words = [CMD_SUBMIT, 7, 0x0001_0002, direction, ep, 0, len, 0, packets, 4];
        for (i, w) in words.iter().enumerate() {
            h[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
        }
        h[40..].copy_from_slice(&setup);
        h
    }

    #[test]
    fn control_in_submit() {
        let setup = [0x80, 0x06, 0x00, 0x01, 0, 0, 18, 0];
        let Command::Submit(s) = parse_header(&submit_header(1, 0, 18, 0, setup)) else { panic!() };
        assert_eq!((s.seqnum, s.direction, s.endpoint, s.buffer_length), (7, Direction::In, 0, 18));
        assert_eq!(s.iso_packets, None);
        assert_eq!(s.setup, setup);
        assert_eq!(s.body_len(), 0);

        let ret = encode_ret_submit(&s, &RetSubmit { data: vec![0xAB; 18], ..RetSubmit::default() });
        assert_eq!(ret.len(), URB_HEADER_LEN + 18);
        assert_eq!(&ret[..4], &RET_SUBMIT.to_be_bytes());
        assert_eq!(&ret[4..8], &7u32.to_be_bytes());
        assert_eq!(&ret[24..28], &18u32.to_be_bytes());
        assert_eq!(&ret[32..36], &u32::MAX.to_be_bytes(), "not isochronous: -1 packets");
    }

    #[test]
    fn iso_out_submit_has_data_then_descriptors() {
        let Command::Submit(s) = parse_header(&submit_header(0, 1, 384 * 8, 8, [0; 8])) else { panic!() };
        assert_eq!(s.iso_packets, Some(8));
        assert_eq!(s.body_len(), 384 * 8 + 8 * ISO_PACKET_LEN);
        let none = parse_header(&submit_header(0, 3, 64, u32::MAX, [0; 8]));
        assert!(matches!(none, Command::Submit(Submit { iso_packets: None, .. })));
    }

    #[test]
    fn unlink_round_trip() {
        let mut h = [0u8; URB_HEADER_LEN];
        for (i, w) in [CMD_UNLINK, 9, 2, 1, 4, 7].iter().enumerate() {
            h[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
        }
        assert_eq!(
            parse_header(&h),
            Command::Unlink { seqnum: 9, devid: 2, direction: Direction::In, endpoint: 4, unlink_seqnum: 7 }
        );
        let r = encode_ret_unlink(9, 2, Direction::In, 4, -104);
        assert_eq!(r.len(), URB_HEADER_LEN);
        assert_eq!(&r[20..24], &(-104i32).to_be_bytes());
    }
}
