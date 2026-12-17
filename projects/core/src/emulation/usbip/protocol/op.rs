//! Operations before a device is imported: the device list and the import itself.

pub const VERSION: u16 = 0x0111;
pub const OP_HEADER_LEN: usize = 8;

const OP_REQ_DEVLIST: u16 = 0x8005;
const OP_REP_DEVLIST: u16 = 0x0005;
const OP_REQ_IMPORT: u16 = 0x8003;
const OP_REP_IMPORT: u16 = 0x0003;
const BUSID_LEN: usize = 32;
const PATH_LEN: usize = 256;

/// What a client asks before importing.
#[derive(Debug, PartialEq, Eq)]
pub enum OpRequest {
    DeviceList,
    /// Import; the bus id follows the header (32 bytes), read with [`OpRequest::busid`].
    Import,
    Unknown(u16),
}

pub fn parse_op_request(header: &[u8; OP_HEADER_LEN]) -> OpRequest {
    match u16::from_be_bytes([header[2], header[3]]) {
        OP_REQ_DEVLIST => OpRequest::DeviceList,
        OP_REQ_IMPORT => OpRequest::Import,
        other => OpRequest::Unknown(other),
    }
}

impl OpRequest {
    pub const BUSID_LEN: usize = BUSID_LEN;

    /// The bus id in an import request's 32-byte body.
    pub fn busid(body: &[u8; BUSID_LEN]) -> String {
        let end = body.iter().position(|&b| b == 0).unwrap_or(BUSID_LEN);
        String::from_utf8_lossy(&body[..end]).into_owned()
    }
}

/// The device as the server exports it.
#[derive(Clone, Debug)]
pub struct DeviceInfo {
    pub path: String,
    pub busid: String,
    pub busnum: u32,
    pub devnum: u32,
    /// USB_SPEED_FULL is 2, USB_SPEED_HIGH 3.
    pub speed: u32,
    pub vendor: u16,
    pub product: u16,
    pub bcd_device: u16,
    pub class: u8,
    pub subclass: u8,
    pub protocol: u8,
    pub configuration_value: u8,
    pub num_configurations: u8,
    /// (class, subclass, protocol) of each interface.
    pub interfaces: Vec<(u8, u8, u8)>,
}

impl DeviceInfo {
    fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&fixed::<PATH_LEN>(&self.path));
        out.extend_from_slice(&fixed::<BUSID_LEN>(&self.busid));
        for v in [self.busnum, self.devnum, self.speed] {
            out.extend_from_slice(&v.to_be_bytes());
        }
        for v in [self.vendor, self.product, self.bcd_device] {
            out.extend_from_slice(&v.to_be_bytes());
        }
        out.extend_from_slice(&[
            self.class,
            self.subclass,
            self.protocol,
            self.configuration_value,
            self.num_configurations,
            self.interfaces.len() as u8,
        ]);
    }
}

fn fixed<const N: usize>(text: &str) -> [u8; N] {
    let mut out = [0u8; N];
    let bytes = text.as_bytes();
    let n = bytes.len().min(N - 1);
    out[..n].copy_from_slice(&bytes[..n]);
    out
}

fn header(code: u16, status: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(512);
    out.extend_from_slice(&VERSION.to_be_bytes());
    out.extend_from_slice(&code.to_be_bytes());
    out.extend_from_slice(&status.to_be_bytes());
    out
}

pub fn encode_devlist(devices: &[DeviceInfo]) -> Vec<u8> {
    let mut out = header(OP_REP_DEVLIST, 0);
    out.extend_from_slice(&(devices.len() as u32).to_be_bytes());
    for d in devices {
        d.encode(&mut out);
        for &(class, subclass, protocol) in &d.interfaces {
            out.extend_from_slice(&[class, subclass, protocol, 0]);
        }
    }
    out
}

/// The reply to an import: the device, or a failure status with nothing after it.
pub fn encode_import_reply(device: Option<&DeviceInfo>) -> Vec<u8> {
    match device {
        Some(d) => {
            let mut out = header(OP_REP_IMPORT, 0);
            d.encode(&mut out);
            out
        }
        None => header(OP_REP_IMPORT, 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device() -> DeviceInfo {
        DeviceInfo {
            path: "/sys/devices/dual-pleasure/1-1".into(),
            busid: "1-1".into(),
            busnum: 1,
            devnum: 2,
            speed: 2,
            vendor: 0x054C,
            product: 0x0CE6,
            bcd_device: 0x0100,
            class: 0,
            subclass: 0,
            protocol: 0,
            configuration_value: 1,
            num_configurations: 1,
            interfaces: vec![(1, 1, 0), (1, 2, 0), (3, 0, 0)],
        }
    }

    #[test]
    fn import_reply_layout() {
        let r = encode_import_reply(Some(&device()));
        assert_eq!(r.len(), 8 + 312);
        assert_eq!(&r[..4], &[0x01, 0x11, 0x00, 0x03]);
        assert_eq!(&r[8 + 256..8 + 259], b"1-1");
        let ids = 8 + 256 + 32 + 12;
        assert_eq!(&r[ids..ids + 4], &[0x05, 0x4C, 0x0C, 0xE6]);
        assert_eq!(r[r.len() - 1], 3);
    }

    #[test]
    fn devlist_carries_interfaces() {
        let r = encode_devlist(&[device()]);
        assert_eq!(r.len(), 8 + 4 + 312 + 3 * 4);
        assert_eq!(&r[8..12], &[0, 0, 0, 1]);
        assert_eq!(&r[r.len() - 4..], &[3, 0, 0, 0]);
    }

    #[test]
    fn requests() {
        assert_eq!(parse_op_request(&[1, 0x11, 0x80, 0x05, 0, 0, 0, 0]), OpRequest::DeviceList);
        assert_eq!(parse_op_request(&[1, 0x11, 0x80, 0x03, 0, 0, 0, 0]), OpRequest::Import);
        let mut body = [0u8; 32];
        body[..3].copy_from_slice(b"1-1");
        assert_eq!(OpRequest::busid(&body), "1-1");
    }
}
