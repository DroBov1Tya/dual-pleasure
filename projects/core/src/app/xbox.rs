//! Real Xbox pads, watched through XInput. Slots held by our own Xbox 360 mirrors are left
//! out, so a mirrored PlayStation pad is not listed twice.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use dp_protocol::controller::{
    Battery, ControllerId, ControllerInfo, ControllerKind, EmulationState, HapticsState, Telemetry,
    Transport,
};
use dp_protocol::feedback::Rumble;
use dp_protocol::input::InputState;
use dp_protocol::settings::EmulationTarget;

use super::Shared;
use crate::device::xinput;

const POLL: Duration = Duration::from_millis(8);
const BATTERY_EVERY: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct XboxSlots {
    slots: [Option<XboxPad>; xinput::SLOTS as usize],
}

struct XboxPad {
    input: InputState,
    battery: Option<Battery>,
    battery_at: Instant,
    rumble: Rumble,
    rumble_until: Option<Instant>,
    reports: u32,
    rate: u32,
    window: Instant,
}

pub fn spawn(shared: Arc<Shared>) {
    if !cfg!(windows) {
        return;
    }
    std::thread::Builder::new()
        .name("xinput".into())
        .spawn(move || loop {
            poll(&shared);
            std::thread::sleep(POLL);
        })
        .expect("spawning the XInput thread");
}

/// XInput slots that belong to our own virtual Xbox 360 pads.
fn mirror_slots(shared: &Shared) -> HashSet<u32> {
    let sessions = shared.sessions.lock().expect("sessions");
    sessions
        .iter()
        .filter_map(|s| {
            let info = s.info.borrow();
            match info.emulation {
                EmulationState::Active(EmulationTarget::Xbox360) => info.player,
                _ => None,
            }
        })
        .collect()
}

fn poll(shared: &Shared) {
    let mirrors = mirror_slots(shared);
    let mut slots = shared.xbox.lock().expect("xbox");
    for slot in 0..xinput::SLOTS {
        let entry = &mut slots.slots[slot as usize];
        let input = if mirrors.contains(&slot) { None } else { xinput::read(slot) };
        let Some(input) = input else {
            *entry = None;
            continue;
        };
        let now = Instant::now();
        let pad = entry.get_or_insert_with(|| XboxPad {
            input,
            battery: xinput::battery(slot),
            battery_at: now,
            rumble: Rumble::OFF,
            rumble_until: None,
            reports: 0,
            rate: 0,
            window: now,
        });
        if pad.input != input {
            pad.reports += 1;
        }
        pad.input = input;
        if pad.battery_at.elapsed() >= BATTERY_EVERY {
            pad.battery = xinput::battery(slot);
            pad.battery_at = now;
        }
        if pad.window.elapsed() >= Duration::from_secs(1) {
            pad.rate = pad.reports;
            pad.reports = 0;
            pad.window = now;
        }
        if pad.rumble_until.is_some_and(|t| t <= now) {
            pad.rumble_until = None;
            pad.rumble = Rumble::OFF;
            xinput::set_rumble(slot, Rumble::OFF);
        }
    }
}

fn slot_of(id: &ControllerId) -> Option<u32> {
    id.as_str().strip_prefix("xinput-")?.parse().ok()
}

pub fn infos(shared: &Shared) -> Vec<ControllerInfo> {
    let slots = shared.xbox.lock().expect("xbox");
    (0..xinput::SLOTS)
        .filter_map(|slot| {
            let pad = slots.slots[slot as usize].as_ref()?;
            Some(ControllerInfo {
                id: ControllerId::xinput_slot(slot),
                kind: ControllerKind::Xbox,
                transport: Transport::XInput,
                battery: pad.battery,
                emulation: EmulationState::Native,
                player: Some(slot),
                hidden: false,
                hiding_problem: None,
                haptics: HapticsState::Off,
                details: Default::default(),
            })
        })
        .collect()
}

pub fn telemetry(shared: &Shared, id: &ControllerId) -> Option<Telemetry> {
    let slot = slot_of(id)?;
    let slots = shared.xbox.lock().expect("xbox");
    let pad = slots.slots.get(slot as usize)?.as_ref()?;
    let mut t = Telemetry { input: pad.input, report_rate: pad.rate, ..Telemetry::default() };
    t.feedback.rumble = pad.rumble;
    Some(t)
}

/// Rumbles a real Xbox pad; `false` when `id` is not one.
pub fn test_rumble(shared: &Shared, id: &ControllerId, rumble: Rumble, duration: Duration) -> bool {
    let Some(slot) = slot_of(id) else { return false };
    let mut slots = shared.xbox.lock().expect("xbox");
    if let Some(Some(pad)) = slots.slots.get_mut(slot as usize) {
        pad.rumble = rumble;
        pad.rumble_until = Some(Instant::now() + duration);
        xinput::set_rumble(slot, rumble);
    }
    true
}
