//! Real Xbox pads, read through the system XInput API. Games already see them natively; we
//! show them, their battery and their input, and can test their rumble.

#[cfg_attr(not(windows), allow(dead_code))]
mod mapping;
#[cfg(windows)]
mod system;

use dp_protocol::controller::Battery;
use dp_protocol::feedback::Rumble;
use dp_protocol::input::InputState;

#[cfg(windows)]
use mapping::from_gamepad;

/// XInput has four slots.
pub const SLOTS: u32 = 4;

/// The input of the pad in `slot`, or `None` when the slot is empty.
pub fn read(slot: u32) -> Option<InputState> {
    #[cfg(windows)]
    {
        system::read(slot)
    }
    #[cfg(not(windows))]
    {
        let _ = slot;
        None
    }
}

/// The battery of the pad in `slot`, `None` when wired or unknown.
pub fn battery(slot: u32) -> Option<Battery> {
    #[cfg(windows)]
    {
        system::battery(slot)
    }
    #[cfg(not(windows))]
    {
        let _ = slot;
        None
    }
}

pub fn set_rumble(slot: u32, rumble: Rumble) {
    #[cfg(windows)]
    system::set_rumble(slot, rumble);
    #[cfg(not(windows))]
    let _ = (slot, rumble);
}
