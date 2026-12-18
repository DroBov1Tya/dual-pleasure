use dp_protocol::controller::Transport;
use dp_protocol::feedback::{MicLed, PlayerLedBrightness, Rumble};

use super::trigger;
use crate::device::{Command, link};

const USB_OUTPUT: u8 = 0x02;
const BT_OUTPUT: u8 = 0x31;
const USB_LEN: usize = 48;
const BT_LEN: usize = 78;

// valid_flag0
const COMPATIBLE_VIBRATION: u8 = 0x01;
const HAPTICS_SELECT: u8 = 0x02;
const RIGHT_TRIGGER: u8 = 0x04;
const LEFT_TRIGGER: u8 = 0x08;
// valid_flag1
const MIC_LED: u8 = 0x01;
const POWER_SAVE: u8 = 0x02;
const ATTENUATION: u8 = 0x40;
const LIGHTBAR: u8 = 0x04;
const PLAYER_LEDS: u8 = 0x10;
// valid_flag2
const LED_BRIGHTNESS: u8 = 0x01;
const LIGHTBAR_SETUP: u8 = 0x02;
const IMPROVED_VIBRATION: u8 = 0x04;
/// Fades out the blue light the pad shows until a host takes over the light bar.
const LIGHTBAR_SETUP_LIGHT_OUT: u8 = 0x02;

/// Stop our previous effects once when handing the pad to a USB game.
/// Select audio haptics without changing the speaker route, volume or microphone.
pub fn release_usb() -> [u8; USB_LEN] {
    let mut report = [0; USB_LEN];
    report[0] = USB_OUTPUT;
    report[1] = HAPTICS_SELECT | RIGHT_TRIGGER | LEFT_TRIGGER;
    let off = trigger::encode(&dp_protocol::feedback::TriggerEffect::Off);
    report[11..22].copy_from_slice(&off);
    report[22..33].copy_from_slice(&off);
    report
}

/// Keep the latest motor request even if the game sends only lighting or trigger
/// updates during a test. Never replay a whole report when the test ends.
#[derive(Default)]
pub struct WiredFeedback {
    motors: Option<[u8; 4]>,
    active: Option<Rumble>,
}

impl WiredFeedback {
    pub fn owns_output(&self) -> bool {
        self.motors.is_some()
    }

    /// The mirror is going away. Do not leave a test running or replay game rumble.
    pub fn detach(&mut self) -> Option<[u8; 47]> {
        self.motors = None;
        self.active.take()?;
        let mut stop = [0; 47];
        stop[0] = HAPTICS_SELECT;
        Some(stop)
    }

    pub fn game(&mut self, mut c: [u8; 47]) -> [u8; 47] {
        let motors = self.motors.get_or_insert([HAPTICS_SELECT, 0, 0, 0]);
        if c[0] & (HAPTICS_SELECT | COMPATIBLE_VIBRATION) != 0 || c[38] & IMPROVED_VIBRATION != 0 {
            *motors = [c[0] & (HAPTICS_SELECT | COMPATIBLE_VIBRATION), c[38] & IMPROVED_VIBRATION, c[2], c[3]];
        }
        if let Some(rumble) = self.active {
            c[0] |= HAPTICS_SELECT | COMPATIBLE_VIBRATION;
            c[38] &= !IMPROVED_VIBRATION;
            c[2] = rumble.small;
            c[3] = rumble.large;
        }
        c
    }

    pub fn update(&mut self, rumble: Rumble) -> Option<[u8; 47]> {
        let motors = self.motors?;
        let next = (!rumble.is_off()).then_some(rumble);
        if self.active == next {
            return None;
        }
        self.active = next;
        let mut c = [0; 47];
        [c[0], c[38], c[2], c[3]] = match next {
            Some(r) => [HAPTICS_SELECT | COMPATIBLE_VIBRATION, 0, r.small, r.large],
            None => motors,
        };
        Some(c)
    }
}

/// Builds output reports for one DualSense.
pub struct Output {
    transport: Transport,
    vibration_v2: bool,
    sequence: u8,
    released_lightbar: bool,
    /// The last report set the motors; the next must set them too, if only to stop them.
    rumble_claimed: bool,
}

impl Output {
    pub fn new(transport: Transport, vibration_v2: bool) -> Self {
        Self { transport, vibration_v2, sequence: 0, released_lightbar: false, rumble_claimed: false }
    }

    pub fn encode(&mut self, cmd: &Command) -> Vec<u8> {
        let mut common = [0u8; 47];
        self.fill_common(&mut common, cmd);
        self.wrap(&common)
    }

    /// A report carrying a common part a game wrote, for this pad's link. Over Bluetooth the
    /// haptics controls are set so sound reaches the actuators, as on a cable.
    pub fn wrap_game(&mut self, common: &[u8; 47]) -> Vec<u8> {
        let mut common = *common;
        if self.transport == Transport::Bluetooth {
            free_actuators(&mut common);
        }
        self.wrap(&common)
    }

    fn wrap(&mut self, common: &[u8; 47]) -> Vec<u8> {
        match self.transport {
            Transport::Bluetooth => {
                let mut report = vec![0u8; BT_LEN];
                report[0] = BT_OUTPUT;
                report[1] = self.sequence << 4;
                report[2] = 0x10;
                report[3..50].copy_from_slice(common);
                self.sequence = (self.sequence + 1) & 0x0F;
                link::seal_bluetooth_output(&mut report);
                report
            }
            _ => {
                let mut report = vec![0u8; USB_LEN];
                report[0] = USB_OUTPUT;
                report[1..48].copy_from_slice(common);
                report
            }
        }
    }

    fn fill_common(&mut self, c: &mut [u8; 47], cmd: &Command) {
        c[0] = RIGHT_TRIGGER | LEFT_TRIGGER;
        // With haptics from sound, the motors are claimed only while rumbling (and once more
        // to stop them); otherwise the rumble emulation would mute the audio actuators.
        let rumbling = !cmd.rumble.is_off();
        let claim = !cmd.audio_haptics || rumbling || self.rumble_claimed;
        self.rumble_claimed = cmd.audio_haptics && rumbling;
        if claim {
            c[0] |= HAPTICS_SELECT;
            if cmd.improved_rumble && self.vibration_v2 {
                c[38] |= IMPROVED_VIBRATION;
            } else {
                c[0] |= COMPATIBLE_VIBRATION;
            }
            c[2] = cmd.rumble.small;
            c[3] = cmd.rumble.large;
        } else if self.transport == Transport::Bluetooth {
            free_actuators(c);
        }

        c[1] = MIC_LED | LIGHTBAR | PLAYER_LEDS;
        c[8] = match cmd.mic_led {
            MicLed::Off | MicLed::Toggle => 0,
            MicLed::On => 1,
            MicLed::Pulse => 2,
        };

        c[10..21].copy_from_slice(&trigger::encode(&cmd.right_trigger));
        c[21..32].copy_from_slice(&trigger::encode(&cmd.left_trigger));

        c[38] |= LED_BRIGHTNESS;
        if !self.released_lightbar {
            c[38] |= LIGHTBAR_SETUP;
            c[41] = LIGHTBAR_SETUP_LIGHT_OUT;
            self.released_lightbar = true;
        }
        c[42] = match cmd.player_led_brightness {
            PlayerLedBrightness::High => 0,
            PlayerLedBrightness::Medium => 1,
            PlayerLedBrightness::Low => 2,
        };
        c[43] = cmd.player_leds & 0x1F;
        c[44] = cmd.light.r;
        c[45] = cmd.light.g;
        c[46] = cmd.light.b;
    }
}

/// Lets sound drive the actuators over Bluetooth: power saving off for haptics and no
/// attenuation, as DualSense tools that play haptics over Bluetooth do.
fn free_actuators(c: &mut [u8; 47]) {
    c[1] |= POWER_SAVE | ATTENUATION;
    c[9] = 0;
    c[36] = 0;
}

#[cfg(test)]
mod tests {
    use dp_protocol::feedback::{Color, TriggerEffect};

    use super::*;

    fn command() -> Command {
        Command {
            rumble: Rumble { large: 200, small: 50 },
            light: Color::new(1, 2, 3),
            player_leds: 0x04,
            right_trigger: TriggerEffect::Weapon { start: 2, end: 5, strength: 8 },
            ..Command::default()
        }
    }

    #[test]
    fn wired_test_survives_game_writes_and_restores_latest_motors() {
        let mut wired = WiredFeedback::default();
        let test = Rumble { large: 210, small: 30 };
        assert_eq!(wired.update(test), None);
        wired.game([0; 47]);
        assert_eq!(&wired.update(test).unwrap()[..4], &[3, 0, 30, 210]);
        assert_eq!(wired.update(test), None);
        let mut game = [0; 47];
        game[0] = HAPTICS_SELECT | LEFT_TRIGGER;
        game[38] = IMPROVED_VIBRATION | LED_BRIGHTNESS;
        game[2] = 77;
        game[21] = 5;
        let mixed = wired.game(game);
        assert_eq!(&mixed[..4], &[LEFT_TRIGGER | 3, 0, 30, 210]);
        assert_eq!((mixed[21], mixed[38]), (5, LED_BRIGHTNESS));
        wired.game([0; 47]);
        let mut expected = [0; 47];
        expected[0] = HAPTICS_SELECT;
        expected[2] = 77;
        expected[38] = IMPROVED_VIBRATION;
        assert_eq!(wired.update(Rumble::OFF), Some(expected));
        assert_eq!(wired.update(Rumble::OFF), None);
        assert_eq!(wired.game(game), game);
    }

    #[test]
    fn wired_test_returns_to_audio_even_if_game_stays_silent() {
        let mut wired = WiredFeedback::default();
        wired.game([0; 47]);
        wired.update(command().rumble).unwrap();
        let mut expected = [0; 47];
        expected[0] = HAPTICS_SELECT;
        assert_eq!(wired.update(Rumble::OFF), Some(expected));
    }

    #[test]
    fn detaching_during_test_stops_motors_without_replaying_the_game() {
        let mut wired = WiredFeedback::default();
        let mut game = [0; 47];
        game[0] = HAPTICS_SELECT | COMPATIBLE_VIBRATION;
        game[3] = 255;
        wired.game(game);
        wired.update(command().rumble).unwrap();
        assert_eq!(&wired.detach().unwrap()[..4], &[HAPTICS_SELECT, 0, 0, 0]);
        assert!(!wired.owns_output());
        assert_eq!(wired.detach(), None);
    }

    #[test]
    fn usb_release_leaves_speaker_and_mic_untouched() {
        let r = release_usb();
        assert_eq!(&r[..3], &[0x02, 0x0e, 0]);
        assert_eq!(&r[3..11], &[0; 8]);
        assert_eq!((r[11], r[22]), (5, 5));
    }

    #[test]
    fn usb_layout() {
        let r = Output::new(Transport::Usb, true).encode(&command());
        assert_eq!(r.len(), USB_LEN);
        assert_eq!(r[0], USB_OUTPUT);
        assert_eq!((r[3], r[4]), (50, 200), "right motor is the small one");
        assert_eq!(r[11], 0x25, "right trigger effect at offset 10 of the common part");
        assert_eq!(r[22], 0x05, "left trigger is off");
        assert_eq!(&r[45..48], &[1, 2, 3]);
        assert_eq!(r[44], 0x04);
    }

    #[test]
    fn audio_haptics_leave_the_motors_alone_while_idle() {
        let mut out = Output::new(Transport::Usb, true);
        let mut cmd = Command { audio_haptics: true, ..Command::default() };
        assert_eq!(out.encode(&cmd)[1] & (HAPTICS_SELECT | COMPATIBLE_VIBRATION), 0);
        cmd.rumble = Rumble { large: 100, small: 0 };
        let rumbling = out.encode(&cmd);
        assert_ne!(rumbling[1] & HAPTICS_SELECT, 0);
        assert_eq!(rumbling[4], 100);
        cmd.rumble = Rumble::OFF;
        let stopping = out.encode(&cmd);
        assert_ne!(stopping[1] & HAPTICS_SELECT, 0, "one more report stops the motors");
        assert_eq!(stopping[4], 0);
        assert_eq!(out.encode(&cmd)[1] & HAPTICS_SELECT, 0, "then sound has them again");
    }

    #[test]
    fn lightbar_is_released_once() {
        let mut out = Output::new(Transport::Usb, true);
        let first = out.encode(&command());
        let second = out.encode(&command());
        assert_eq!(first[42], LIGHTBAR_SETUP_LIGHT_OUT);
        assert_eq!(second[42], 0);
    }

    #[test]
    fn bluetooth_layout_and_sequence() {
        let mut out = Output::new(Transport::Bluetooth, true);
        let a = out.encode(&command());
        let b = out.encode(&command());
        assert_eq!(a.len(), BT_LEN);
        assert_eq!(a[0], BT_OUTPUT);
        assert_eq!((a[1], b[1]), (0x00, 0x10));
        assert_eq!(a[3 + 10], 0x25);
        let crc = u32::from_le_bytes(a[74..78].try_into().unwrap());
        assert_eq!(crc, link::bluetooth_crc(0xA2, &a[..74]));
    }
}
