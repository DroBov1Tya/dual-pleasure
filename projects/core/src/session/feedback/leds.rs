use dp_protocol::controller::Battery;
use dp_protocol::feedback::PlayerLeds;

/// The patterns a PS5 shows for players one to four.
const PLAYER_PATTERNS: [u8; 4] = [0b00100, 0b01010, 0b10101, 0b11011];

pub fn player_mask(mode: PlayerLeds, player: Option<u32>, battery: Option<Battery>) -> u8 {
    match mode {
        PlayerLeds::Off => 0,
        PlayerLeds::Custom(mask) => mask & 0x1F,
        PlayerLeds::Player => PLAYER_PATTERNS[player.unwrap_or(0).min(3) as usize],
        PlayerLeds::Battery => match battery {
            // One LED per fifth, at least one.
            Some(b) => {
                let lit = (b.percent as u32 * 5).div_ceil(100).clamp(1, 5);
                ((1u32 << lit) - 1) as u8
            }
            None => 0,
        },
    }
}

#[cfg(test)]
mod tests {
    use dp_protocol::controller::ChargeState;

    use super::*;

    #[test]
    fn patterns() {
        assert_eq!(player_mask(PlayerLeds::Player, Some(2), None), 0b10101);
        assert_eq!(player_mask(PlayerLeds::Player, None, None), 0b00100);
        let half = Some(Battery { percent: 50, charge: ChargeState::Discharging });
        assert_eq!(player_mask(PlayerLeds::Battery, None, half), 0b111);
        assert_eq!(player_mask(PlayerLeds::Custom(0xFF), None, None), 0x1F);
    }
}
