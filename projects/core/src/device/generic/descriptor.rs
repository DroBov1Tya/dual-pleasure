//! Reading a HID report descriptor: which input fields a device reports, where in which
//! report they sit, and their ranges. Enough of the HID item grammar for gamepads.

/// One variable input field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    /// 0 when the device uses no report ids.
    pub report_id: u8,
    /// Bit position in the report, after the report id byte.
    pub bit_offset: u32,
    pub bit_size: u32,
    pub usage_page: u16,
    pub usage: u16,
    pub logical_min: i32,
    pub logical_max: i32,
}

impl Field {
    /// Reads the field's raw value from a report body (the report without its id byte).
    pub fn read(&self, body: &[u8]) -> Option<i32> {
        let end = self.bit_offset + self.bit_size;
        if self.bit_size == 0 || self.bit_size > 32 || end as usize > body.len() * 8 {
            return None;
        }
        let mut raw: u64 = 0;
        for i in 0..self.bit_size {
            let bit = self.bit_offset + i;
            if body[(bit / 8) as usize] >> (bit % 8) & 1 == 1 {
                raw |= 1 << i;
            }
        }
        // Signed when the range says so.
        Some(if self.logical_min < 0 && self.bit_size < 32 && raw >> (self.bit_size - 1) & 1 == 1 {
            (raw as i64 - (1i64 << self.bit_size)) as i32
        } else {
            raw as i32
        })
    }

    /// The value as 0.0..=1.0 across the field's logical range.
    pub fn normalized(&self, body: &[u8]) -> Option<f32> {
        let v = self.read(body)?;
        let span = (self.logical_max as i64 - self.logical_min as i64) as f32;
        if span <= 0.0 {
            return None;
        }
        Some(((v as i64 - self.logical_min as i64) as f32 / span).clamp(0.0, 1.0))
    }
}

#[derive(Clone, Default)]
struct Globals {
    usage_page: u16,
    logical_min: i32,
    logical_max: i32,
    report_size: u32,
    report_count: u32,
    report_id: u8,
}

/// The variable input fields of a report descriptor. Constant (padding) and array inputs
/// advance the bit position but give no fields.
pub fn parse(descriptor: &[u8]) -> Vec<Field> {
    let mut fields = Vec::new();
    let mut g = Globals::default();
    let mut stack: Vec<Globals> = Vec::new();
    let mut usages: Vec<(u16, u16)> = Vec::new();
    let mut usage_range: Option<(u32, u32)> = None;
    // Bit position per report id.
    let mut offsets: std::collections::HashMap<u8, u32> = std::collections::HashMap::new();
    let mut i = 0;
    while i < descriptor.len() {
        let prefix = descriptor[i];
        if prefix == 0xFE {
            // Long item: skip it.
            let size = *descriptor.get(i + 1).unwrap_or(&0) as usize;
            i += 3 + size;
            continue;
        }
        let size = match prefix & 0x03 {
            3 => 4,
            n => n as usize,
        };
        if i + 1 + size > descriptor.len() {
            break;
        }
        let data = &descriptor[i + 1..i + 1 + size];
        let unsigned = data.iter().rev().fold(0u32, |acc, b| acc << 8 | *b as u32);
        let signed = match size {
            1 => data[0] as i8 as i32,
            2 => i16::from_le_bytes([data[0], data[1]]) as i32,
            4 => unsigned as i32,
            _ => 0,
        };
        let kind = (prefix >> 2) & 0x03;
        let tag = prefix >> 4;
        match (kind, tag) {
            // Main items.
            (0, 0x8) => {
                // Input.
                let constant = unsigned & 0x01 != 0;
                let variable = unsigned & 0x02 != 0;
                let offset = offsets.entry(g.report_id).or_insert(0);
                for n in 0..g.report_count {
                    if !constant && variable {
                        let usage = match usage_range {
                            Some((min, max)) => {
                                let u = (min + n).min(max);
                                (if u > 0xFFFF { (u >> 16) as u16 } else { g.usage_page }, u as u16)
                            }
                            None => usages.get(n as usize).or(usages.last()).copied().unwrap_or((g.usage_page, 0)),
                        };
                        fields.push(Field {
                            report_id: g.report_id,
                            bit_offset: *offset,
                            bit_size: g.report_size,
                            usage_page: usage.0,
                            usage: usage.1,
                            logical_min: g.logical_min,
                            logical_max: g.logical_max,
                        });
                    }
                    *offset += g.report_size;
                }
                usages.clear();
                usage_range = None;
            }
            (0, _) => {
                // Output, feature, collections: local items end here.
                usages.clear();
                usage_range = None;
            }
            // Global items.
            (1, 0x0) => g.usage_page = unsigned as u16,
            (1, 0x1) => g.logical_min = signed,
            (1, 0x2) => {
                g.logical_max = signed;
                // A maximum that only fits unsigned (e.g. 0xFF in one byte with min 0).
                if g.logical_min >= 0 && signed < 0 {
                    g.logical_max = unsigned as i32;
                }
            }
            (1, 0x7) => g.report_size = unsigned,
            (1, 0x8) => g.report_id = unsigned as u8,
            (1, 0x9) => g.report_count = unsigned,
            (1, 0xA) => stack.push(g.clone()),
            (1, 0xB) => {
                if let Some(saved) = stack.pop() {
                    g = saved;
                }
            }
            // Local items.
            (2, 0x0) => {
                let page = if size == 4 { (unsigned >> 16) as u16 } else { g.usage_page };
                usages.push((page, unsigned as u16));
            }
            (2, 0x1) => usage_range = Some((unsigned, usage_range.map(|r| r.1).unwrap_or(unsigned))),
            (2, 0x2) => usage_range = Some((usage_range.map(|r| r.0).unwrap_or(0), unsigned)),
            _ => {}
        }
        i += 1 + size;
    }
    fields
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A typical cheap USB gamepad: 4 axes (X, Y, Z, Rz), a hat, 12 buttons.
    const GENERIC: &[u8] = &[
        0x05, 0x01, 0x09, 0x05, 0xA1, 0x01, //
        0x15, 0x00, 0x26, 0xFF, 0x00, 0x75, 0x08, 0x95, 0x04, //
        0x09, 0x30, 0x09, 0x31, 0x09, 0x32, 0x09, 0x35, 0x81, 0x02, //
        0x25, 0x07, 0x46, 0x3B, 0x01, 0x75, 0x04, 0x95, 0x01, 0x09, 0x39, 0x81, 0x42, //
        0x05, 0x09, 0x19, 0x01, 0x29, 0x0C, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x0C, 0x81, 0x02, //
        0xC0,
    ];

    #[test]
    fn axes_hat_and_buttons() {
        let f = parse(GENERIC);
        assert_eq!(f.len(), 4 + 1 + 12);
        assert_eq!((f[0].usage, f[0].bit_offset, f[0].logical_max), (0x30, 0, 255));
        assert_eq!((f[3].usage, f[3].bit_offset), (0x35, 24));
        assert_eq!((f[4].usage, f[4].bit_offset, f[4].bit_size), (0x39, 32, 4));
        assert_eq!((f[5].usage_page, f[5].usage, f[5].bit_offset), (0x09, 1, 36));
        assert_eq!((f[16].usage, f[16].bit_offset), (12, 47));

        let body = [10, 20, 128, 255, 0b1010_0011, 0b0000_0001];
        assert_eq!(f[0].read(&body), Some(10));
        assert_eq!(f[4].read(&body), Some(3), "hat in the low nibble");
        assert_eq!(f[5].read(&body), Some(0), "button 1 is bit 4");
        assert_eq!(f[6].read(&body), Some(1), "button 2 is bit 5");
        assert_eq!(f[9].read(&body), Some(1), "button 5 is bit 8");
    }

    #[test]
    fn signed_fields_and_report_ids() {
        let d = [
            0x05, 0x01, 0x09, 0x05, 0xA1, 0x01, 0x85, 0x03, //
            0x16, 0x00, 0x80, 0x26, 0xFF, 0x7F, 0x75, 0x10, 0x95, 0x01, 0x09, 0x30, 0x81, 0x02, //
            0xC0,
        ];
        let f = parse(&d);
        assert_eq!((f[0].report_id, f[0].logical_min, f[0].logical_max), (3, -32768, 32767));
        assert_eq!(f[0].read(&(-5i16).to_le_bytes()), Some(-5));
        assert!((f[0].normalized(&0i16.to_le_bytes()).unwrap() - 0.5).abs() < 0.001);
    }
}
