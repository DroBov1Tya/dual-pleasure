//! Real Xbox pads, watched through XInput. Slots held by our own Xbox 360 mirrors are left
//! out, so a mirrored PlayStation pad is not listed twice.

use std::sync::Arc;
use std::time::{Duration, Instant};

use dp_protocol::controller::{
    Battery, ControllerId, ControllerInfo, ControllerKind, EmulationState, HapticsState, Telemetry, Transport,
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
    visible_at: Instant,
    candidate: bool,
    evidence: Evidence,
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
        .spawn(move || {
            loop {
                poll(&shared);
                std::thread::sleep(POLL);
            }
        })
        .expect("spawning the XInput thread");
}

// LED assignment can arrive after Windows publishes the XInput slot. Some
// drivers never send it. In that case compare distinct, non-idle reports.
#[derive(Default)]
struct Evidence {
    first: Option<(ControllerId, InputState)>,
    matched: bool,
}

impl Evidence {
    fn observe(&mut self, input: InputState, pending: &[(ControllerId, InputState)]) {
        if self.first.as_ref().is_some_and(|(id, _)| !pending.iter().any(|(p, _)| p == id)) {
            *self = Self::default();
        }
        let idle = xinput::from_gamepad(0, 0, 0, 0, 0, 0, 0);
        if input == idle {
            return;
        }
        for (id, expected) in pending {
            if *expected != input {
                continue;
            }
            if let Some((source, previous)) = &self.first {
                if source == id && *previous != input {
                    self.matched = true;
                }
            } else {
                self.first = Some((id.clone(), input));
            }
        }
    }
}

fn poll(shared: &Shared) {
    let mut mirrors = [false; xinput::SLOTS as usize];
    let mut pending = Vec::new();
    for session in shared.sessions.lock().expect("sessions").iter() {
        let info = session.info.borrow();
        let wanted = session.settings.borrow();
        let attaching =
            wanted.emulation == EmulationTarget::Xbox360 && !matches!(info.emulation, EmulationState::Failed(_));
        if !attaching && !matches!(info.emulation, EmulationState::Active(EmulationTarget::Xbox360)) {
            continue;
        }
        if let Some(slot) = info
            .player
            .filter(|_| {
                matches!(
                    info.emulation,
                    EmulationState::Active(EmulationTarget::Xbox360)
                        | EmulationState::Starting(EmulationTarget::Xbox360)
                )
            })
            .and_then(|n| mirrors.get_mut(n as usize))
        {
            *slot = true;
        } else {
            let g = crate::emulation::xbox_gamepad(&session.telemetry.borrow().input, &wanted);
            pending.push((
                info.id.clone(),
                xinput::from_gamepad(
                    g.buttons,
                    g.left_trigger,
                    g.right_trigger,
                    g.thumb_lx,
                    g.thumb_ly,
                    g.thumb_rx,
                    g.thumb_ry,
                ),
            ));
        }
    }
    let mut slots = shared.xbox.lock().expect("xbox");
    for slot in 0..xinput::SLOTS {
        let entry = &mut slots.slots[slot as usize];
        let input = if mirrors[slot as usize] { None } else { xinput::read(slot) };
        let Some(input) = input else {
            *entry = None;
            continue;
        };
        let now = Instant::now();
        let pad = entry.get_or_insert_with(|| XboxPad {
            input,
            visible_at: if pending.is_empty() { now } else { now + Duration::from_millis(1500) },
            candidate: !pending.is_empty(),
            evidence: Evidence::default(),
            battery: xinput::battery(slot),
            battery_at: now,
            rumble: Rumble::OFF,
            rumble_until: None,
            reports: 0,
            rate: 0,
            window: now,
        });
        if pending.is_empty() {
            pad.visible_at = now;
            pad.candidate = false;
            pad.evidence = Evidence::default();
        } else if pad.candidate {
            pad.evidence.observe(input, &pending);
        }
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
            if Instant::now() < pad.visible_at || pad.evidence.matched {
                return None;
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_or_a_single_button_does_not_identify_a_mirror() {
        let mut evidence = Evidence::default();
        let id = ControllerId("usb-pad".into());
        for lt in [0, 0, 78, 78, 213] {
            let input = xinput::from_gamepad(0, lt, 0, 0, 0, 0, 0);
            evidence.observe(input, &[(id.clone(), input)]);
            assert_eq!(evidence.matched, lt == 213);
        }
        evidence.observe(InputState::default(), &[]);
        assert!(!evidence.matched);
    }
}
