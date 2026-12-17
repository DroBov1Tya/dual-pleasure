//! How a generic gamepad's fields become the common input shape.
//!
//! Which axis is which is guessed the way people would: from the first report, an axis that
//! rests near its middle is a stick, one that rests at an end is a trigger. X and Y are the
//! left stick; the next two centred axes are the right stick; resting axes (or the brake and
//! accelerator) are the triggers. Buttons follow the standard gamepad order.

use dp_protocol::input::{Buttons, InputState, Stick};

use super::descriptor::Field;

const GENERIC_DESKTOP: u16 = 0x01;
const SIMULATION: u16 = 0x02;
const BUTTON: u16 = 0x09;
const X: u16 = 0x30;
const Y: u16 = 0x31;
const HAT: u16 = 0x39;
const ACCELERATOR: u16 = 0xC4;
const BRAKE: u16 = 0xC5;

/// Buttons 1..=14 in the standard gamepad order.
const BUTTON_ORDER: [Buttons; 14] = [
    Buttons::SOUTH,
    Buttons::EAST,
    Buttons::WEST,
    Buttons::NORTH,
    Buttons::L1,
    Buttons::R1,
    Buttons::L2,
    Buttons::R2,
    Buttons::SELECT,
    Buttons::START,
    Buttons::L3,
    Buttons::R3,
    Buttons::HOME,
    Buttons::TOUCHPAD,
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Trigger {
    field: Field,
    /// Rests at the top of its range and falls when pulled.
    inverted: bool,
}

/// Where each control of the common shape comes from.
#[derive(Clone, Debug, Default)]
pub struct Layout {
    left: Option<(Field, Field)>,
    right: Option<(Field, Field)>,
    left_trigger: Option<Trigger>,
    right_trigger: Option<Trigger>,
    hat: Option<Field>,
    buttons: Vec<(Field, Buttons)>,
}

impl Layout {
    /// Works the layout out from the fields of one report id and a first report body.
    pub fn learn(fields: &[Field], body: &[u8]) -> Self {
        let axis = |page: u16, usage: u16| fields.iter().find(|f| f.usage_page == page && f.usage == usage).copied();
        let rest = |f: &Field| f.normalized(body).unwrap_or(0.5);
        let centred = |f: &Field| (0.25..=0.75).contains(&rest(f));

        let mut layout = Self::default();
        let x = axis(GENERIC_DESKTOP, X);
        let y = axis(GENERIC_DESKTOP, Y);
        if let (Some(x), Some(y)) = (x, y) {
            layout.left = Some((x, y));
        }

        // The other analog axes: Z, Rx, Ry, Rz, slider, dial, in usage order.
        let others: Vec<Field> = fields
            .iter()
            .filter(|f| f.usage_page == GENERIC_DESKTOP && (0x32..=0x37).contains(&f.usage) && f.bit_size > 1)
            .copied()
            .collect();
        let sticks: Vec<Field> = others.iter().filter(|f| centred(f)).copied().collect();
        if sticks.len() >= 2 {
            // Prefer the pair the pad most likely means: Z with Rz, or Rx with Ry.
            let pick = |a: u16, b: u16| {
                let fa = sticks.iter().find(|f| f.usage == a)?;
                let fb = sticks.iter().find(|f| f.usage == b)?;
                Some((*fa, *fb))
            };
            layout.right = pick(0x32, 0x35).or_else(|| pick(0x33, 0x34)).or(Some((sticks[0], sticks[1])));
        }
        let used = |f: &Field| layout.right.is_some_and(|(a, b)| a == *f || b == *f);
        let mut triggers: Vec<Trigger> = others
            .iter()
            .filter(|f| !used(f) && !centred(f))
            .map(|f| Trigger { field: *f, inverted: rest(f) > 0.75 })
            .collect();
        if let Some(brake) = axis(SIMULATION, BRAKE) {
            triggers.insert(0, Trigger { field: brake, inverted: false });
        }
        if let Some(accel) = axis(SIMULATION, ACCELERATOR) {
            triggers.push(Trigger { field: accel, inverted: false });
        }
        layout.left_trigger = triggers.first().copied();
        layout.right_trigger = triggers.get(1).copied();

        layout.hat = axis(GENERIC_DESKTOP, HAT);
        layout.buttons = fields
            .iter()
            .filter(|f| f.usage_page == BUTTON && f.usage >= 1)
            .filter_map(|f| BUTTON_ORDER.get(f.usage as usize - 1).map(|b| (*f, *b)))
            .collect();
        layout
    }

    /// A one-line account of what was found, for the details page.
    pub fn describe(&self) -> String {
        let mut parts = Vec::new();
        if self.left.is_some() {
            parts.push("left stick".to_string());
        }
        if self.right.is_some() {
            parts.push("right stick".to_string());
        }
        let triggers = self.left_trigger.iter().chain(self.right_trigger.iter()).count();
        if triggers > 0 {
            parts.push(format!("{triggers} analog trigger{}", if triggers == 1 { "" } else { "s" }));
        }
        if self.hat.is_some() {
            parts.push("d-pad".to_string());
        }
        parts.push(format!("{} buttons", self.buttons.len()));
        parts.join(", ")
    }

    pub fn read(&self, body: &[u8]) -> InputState {
        let byte = |f: &Field| (f.normalized(body).unwrap_or(0.5) * 255.0).round() as u8;
        let stick = |pair: Option<(Field, Field)>| pair.map(|(x, y)| Stick { x: byte(&x), y: byte(&y) }).unwrap_or_default();
        let trigger = |t: Option<Trigger>| {
            t.map(|t| {
                let v = byte(&t.field);
                if t.inverted { 255 - v } else { v }
            })
            .unwrap_or(0)
        };

        let mut buttons = Buttons::empty();
        for (field, button) in &self.buttons {
            if field.read(body).unwrap_or(0) != 0 {
                buttons |= *button;
            }
        }
        if let Some(hat) = &self.hat {
            // Values outside the range mean "centred".
            let v = hat.read(body).unwrap_or(-1);
            let step = if (hat.logical_min..=hat.logical_max).contains(&v) { (v - hat.logical_min) as u8 } else { 8 };
            buttons.set_hat(step);
        }

        let mut left_trigger = trigger(self.left_trigger);
        let mut right_trigger = trigger(self.right_trigger);
        // Pads with digital triggers only.
        if self.left_trigger.is_none() && buttons.contains(Buttons::L2) {
            left_trigger = 255;
        }
        if self.right_trigger.is_none() && buttons.contains(Buttons::R2) {
            right_trigger = 255;
        }
        buttons.set(Buttons::L2, buttons.contains(Buttons::L2) || left_trigger > 30);
        buttons.set(Buttons::R2, buttons.contains(Buttons::R2) || right_trigger > 30);

        InputState {
            left_stick: stick(self.left),
            right_stick: stick(self.right),
            left_trigger,
            right_trigger,
            buttons,
            ..InputState::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::descriptor::parse;
    use super::*;

    /// X, Y, Z, Rz sticks; Rx, Ry triggers (the DualSense's own HID layout); hat; 14 buttons.
    const PAD: &[u8] = &[
        0x05, 0x01, 0x09, 0x05, 0xA1, 0x01, //
        0x15, 0x00, 0x26, 0xFF, 0x00, 0x75, 0x08, 0x95, 0x06, //
        0x09, 0x30, 0x09, 0x31, 0x09, 0x32, 0x09, 0x35, 0x09, 0x33, 0x09, 0x34, 0x81, 0x02, //
        0x25, 0x07, 0x75, 0x04, 0x95, 0x01, 0x09, 0x39, 0x81, 0x42, //
        0x05, 0x09, 0x19, 0x01, 0x29, 0x0E, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x0E, 0x81, 0x02, //
        0x75, 0x02, 0x95, 0x01, 0x81, 0x03, 0xC0,
    ];

    #[test]
    fn triggers_are_told_from_sticks_by_where_they_rest() {
        let fields = parse(PAD);
        // At rest: sticks centred, triggers at 0, hat centred (8), no buttons.
        let rest = [128, 128, 128, 128, 0, 0, 0x08, 0x00, 0x00];
        let layout = Layout::learn(&fields, &rest);
        assert_eq!(layout.describe(), "left stick, right stick, 2 analog triggers, d-pad, 14 buttons");

        // Pull L2 (Rx) fully, push the right stick left (Z), press button 1 and hat up.
        let pressed = [128, 128, 0, 128, 255, 0, 0x10, 0x00, 0x00];
        let s = layout.read(&pressed);
        assert_eq!(s.left_trigger, 255, "Rx is a trigger, not the right stick");
        assert_eq!(s.right_stick, Stick { x: 0, y: 128 });
        assert!(s.buttons.contains(Buttons::L2 | Buttons::SOUTH | Buttons::DPAD_UP));
        assert_eq!(layout.read(&rest).buttons, Buttons::empty());
    }

    #[test]
    fn digital_triggers_from_buttons() {
        let d = [
            0x05, 0x01, 0x09, 0x05, 0xA1, 0x01, 0x15, 0x00, 0x26, 0xFF, 0x00, 0x75, 0x08, 0x95, 0x02, 0x09, 0x30, 0x09, 0x31, 0x81,
            0x02, 0x05, 0x09, 0x19, 0x01, 0x29, 0x08, 0x25, 0x01, 0x75, 0x01, 0x95, 0x08, 0x81, 0x02, 0xC0,
        ];
        let fields = parse(&d);
        let layout = Layout::learn(&fields, &[128, 128, 0]);
        let s = layout.read(&[128, 128, 0b0100_0000]);
        assert_eq!(s.left_trigger, 255, "button 7 is L2");
    }
}
