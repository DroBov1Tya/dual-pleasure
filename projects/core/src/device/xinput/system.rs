use dp_protocol::controller::{Battery, ChargeState};
use dp_protocol::feedback::Rumble;
use dp_protocol::input::InputState;
use windows_sys::Win32::UI::Input::XboxController::{
    BATTERY_DEVTYPE_GAMEPAD, BATTERY_LEVEL_EMPTY, BATTERY_LEVEL_FULL, BATTERY_LEVEL_LOW,
    BATTERY_LEVEL_MEDIUM, BATTERY_TYPE_ALKALINE, BATTERY_TYPE_NIMH, XINPUT_BATTERY_INFORMATION,
    XINPUT_STATE, XINPUT_VIBRATION, XInputGetBatteryInformation, XInputGetState, XInputSetState,
};

const ERROR_SUCCESS: u32 = 0;

pub fn read(slot: u32) -> Option<InputState> {
    let mut state: XINPUT_STATE = unsafe { std::mem::zeroed() };
    if unsafe { XInputGetState(slot, &mut state) } != ERROR_SUCCESS {
        return None;
    }
    let g = state.Gamepad;
    Some(super::from_gamepad(
        g.wButtons as u16,
        g.bLeftTrigger,
        g.bRightTrigger,
        g.sThumbLX,
        g.sThumbLY,
        g.sThumbRX,
        g.sThumbRY,
    ))
}

pub fn battery(slot: u32) -> Option<Battery> {
    let mut info: XINPUT_BATTERY_INFORMATION = unsafe { std::mem::zeroed() };
    if unsafe { XInputGetBatteryInformation(slot, BATTERY_DEVTYPE_GAMEPAD, &mut info) }
        != ERROR_SUCCESS
    {
        return None;
    }
    if info.BatteryType != BATTERY_TYPE_ALKALINE && info.BatteryType != BATTERY_TYPE_NIMH {
        return None;
    }
    let percent = match info.BatteryLevel {
        BATTERY_LEVEL_EMPTY => 5,
        BATTERY_LEVEL_LOW => 30,
        BATTERY_LEVEL_MEDIUM => 65,
        BATTERY_LEVEL_FULL => 100,
        _ => return None,
    };
    Some(Battery { percent, charge: ChargeState::Discharging })
}

pub fn set_rumble(slot: u32, rumble: Rumble) {
    let vibration = XINPUT_VIBRATION {
        wLeftMotorSpeed: rumble.large as u16 * 257,
        wRightMotorSpeed: rumble.small as u16 * 257,
    };
    unsafe { XInputSetState(slot, &vibration) };
}
