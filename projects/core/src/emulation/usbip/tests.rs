//! The server end to end, against a client speaking raw USB/IP over TCP.

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::watch;

use super::gadget::{Control, Gadget, Setup};
use super::protocol::{DeviceInfo, URB_HEADER_LEN};
use super::server::{bind, serve};

struct Fake;

impl Gadget for Fake {
    fn info(&self) -> DeviceInfo {
        DeviceInfo {
            path: "/fake".into(),
            busid: "1-1".into(),
            busnum: 1,
            devnum: 1,
            speed: 2,
            vendor: 0x054C,
            product: 0x0CE6,
            bcd_device: 0x0100,
            class: 0,
            subclass: 0,
            protocol: 0,
            configuration_value: 1,
            num_configurations: 1,
            interfaces: vec![(3, 0, 0)],
        }
    }
    fn control(&mut self, setup: Setup, _data: &[u8]) -> Control {
        if setup.request == 0x06 { Control::Data(vec![0x12, 0x01, 0x00, 0x02]) } else { Control::Stall }
    }
    fn data_out(&mut self, _endpoint: u8, _data: &[u8]) {}
    fn iso_out(&mut self, _endpoint: u8, _packets: &[&[u8]]) {}
    fn input_endpoint(&self) -> u8 {
        4
    }
}

fn submit(seq: u32, direction: u32, ep: u32, len: u32, setup: [u8; 8]) -> Vec<u8> {
    let mut h = vec![0u8; URB_HEADER_LEN];
    for (i, w) in [1, seq, 0x10002, direction, ep, 0, len, 0, 0, 0].iter().enumerate() {
        h[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
    }
    h[40..].copy_from_slice(&setup);
    h
}

async fn reply(c: &mut TcpStream, data_len: usize) -> Vec<u8> {
    let mut r = vec![0u8; URB_HEADER_LEN + data_len];
    c.read_exact(&mut r).await.unwrap();
    r
}

fn word(b: &[u8], i: usize) -> u32 {
    u32::from_be_bytes(b[i * 4..i * 4 + 4].try_into().unwrap())
}

#[tokio::test]
async fn import_control_interrupt_and_unlink() {
    let listener = bind(0).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let (input_tx, input_rx) = watch::channel(vec![0u8; 64]);
    tokio::spawn(serve(listener, Fake, input_rx));

    let mut c = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let mut import = vec![0x01, 0x11, 0x80, 0x03, 0, 0, 0, 0];
    let mut busid = [0u8; 32];
    busid[..3].copy_from_slice(b"1-1");
    import.extend_from_slice(&busid);
    c.write_all(&import).await.unwrap();
    let mut rep = vec![0u8; 8 + 312];
    c.read_exact(&mut rep).await.unwrap();
    assert_eq!(&rep[2..8], &[0, 3, 0, 0, 0, 0], "import succeeds");

    // GET_DESCRIPTOR answers at once.
    c.write_all(&submit(1, 1, 0, 18, [0x80, 0x06, 0, 1, 0, 0, 18, 0])).await.unwrap();
    let r = reply(&mut c, 4).await;
    assert_eq!((word(&r, 0), word(&r, 1), word(&r, 5), word(&r, 6)), (3, 1, 0, 4));
    assert_eq!(&r[48..], &[0x12, 0x01, 0x00, 0x02]);

    // An unknown request stalls.
    c.write_all(&submit(2, 1, 0, 8, [0x80, 0x99, 0, 0, 0, 0, 8, 0])).await.unwrap();
    let r = reply(&mut c, 0).await;
    assert_eq!(word(&r, 5) as i32, -32);

    // An interrupt IN waits for the next input report.
    c.write_all(&submit(3, 1, 4, 64, [0; 8])).await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(30)).await;
    let mut report = vec![0u8; 64];
    report[0] = 0x01;
    report[1] = 0x42;
    input_tx.send_replace(report.clone());
    let r = reply(&mut c, 64).await;
    assert_eq!(word(&r, 1), 3);
    assert_eq!(&r[48..50], &[0x01, 0x42]);

    // A waiting transfer can be cancelled.
    c.write_all(&submit(4, 1, 4, 64, [0; 8])).await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(30)).await;
    let mut unlink = vec![0u8; URB_HEADER_LEN];
    for (i, w) in [2u32, 5, 0x10002, 1, 4, 4].iter().enumerate() {
        unlink[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
    }
    c.write_all(&unlink).await.unwrap();
    let r = reply(&mut c, 0).await;
    assert_eq!((word(&r, 0), word(&r, 1), word(&r, 5) as i32), (4, 5, -104));
}
