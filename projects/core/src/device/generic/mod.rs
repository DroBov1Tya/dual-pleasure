//! Any gamepad we have no model code for: read through its own HID report descriptor and
//! laid out like a standard pad, so it can be tested in the app and mirrored for games.

mod descriptor;
mod layout;

use hidapi::HidDevice;

use crate::device::Frame;
use descriptor::Field;
use layout::Layout;

pub struct Generic {
    fields: Vec<Field>,
    uses_report_ids: bool,
    /// Learnt from the first report of the id that carries the axes.
    layout: Option<(u8, Layout)>,
}

impl Generic {
    /// Reads the device's report descriptor; `None` when it gives none.
    pub fn open(device: &HidDevice) -> Option<Self> {
        let mut buf = vec![0u8; 4096];
        let n = device.get_report_descriptor(&mut buf).ok()?;
        let fields = descriptor::parse(&buf[..n]);
        if fields.is_empty() {
            return None;
        }
        let uses_report_ids = fields.iter().any(|f| f.report_id != 0);
        Some(Self { fields, uses_report_ids, layout: None })
    }

    /// What was found, once the first report has arrived.
    pub fn describe(&self) -> Option<String> {
        self.layout.as_ref().map(|(_, l)| l.describe())
    }

    pub fn parse(&mut self, report: &[u8]) -> Option<Frame> {
        let (id, body) = if self.uses_report_ids { (*report.first()?, &report[1..]) } else { (0, report) };
        let fields: Vec<Field> = self.fields.iter().filter(|f| f.report_id == id).copied().collect();
        if fields.is_empty() {
            return None;
        }
        match &self.layout {
            Some((learnt, _)) if *learnt != id => return None,
            Some(_) => {}
            None => self.layout = Some((id, Layout::learn(&fields, body))),
        }
        let (_, layout) = self.layout.as_ref()?;
        Some(Frame { input: layout.read(body), battery: None })
    }
}
