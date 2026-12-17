//! What the server serves: a USB device that answers control transfers and takes or gives
//! data on its endpoints.

use tokio::sync::oneshot;

use super::protocol::DeviceInfo;

/// A control request's eight setup bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    pub request_type: u8,
    pub request: u8,
    pub value: u16,
    pub index: u16,
    pub length: u16,
}

impl Setup {
    pub fn parse(b: &[u8; 8]) -> Self {
        Self {
            request_type: b[0],
            request: b[1],
            value: u16::from_le_bytes([b[2], b[3]]),
            index: u16::from_le_bytes([b[4], b[5]]),
            length: u16::from_le_bytes([b[6], b[7]]),
        }
    }

    /// Standard, class or vendor.
    pub fn kind(&self) -> u8 {
        (self.request_type >> 5) & 0x03
    }

    /// Device, interface, endpoint or other.
    pub fn recipient(&self) -> u8 {
        self.request_type & 0x1F
    }
}

/// How a control transfer ends.
pub enum Control {
    /// Done; IN data (empty for OUT transfers).
    Data(Vec<u8>),
    /// The answer comes later (e.g. a feature report read from the real pad).
    Later(oneshot::Receiver<Option<Vec<u8>>>),
    /// Not supported: the endpoint stalls.
    Stall,
}

pub trait Gadget: Send + 'static {
    fn info(&self) -> DeviceInfo;
    fn control(&mut self, setup: Setup, data: &[u8]) -> Control;
    /// Data the host sent on an interrupt or bulk OUT endpoint.
    fn data_out(&mut self, endpoint: u8, data: &[u8]);
    /// The packets of an isochronous OUT transfer.
    fn iso_out(&mut self, endpoint: u8, packets: &[&[u8]]);
    /// The interrupt IN endpoint input reports go out on.
    fn input_endpoint(&self) -> u8;
}
