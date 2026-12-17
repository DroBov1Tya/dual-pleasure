use dp_protocol::input::Stick;

/// Applies a radial dead zone of `percent` of the stick's travel and rescales the rest, so
/// the stick still reaches its full range.
pub fn deadzone(stick: Stick, percent: u8) -> Stick {
    if percent == 0 {
        return stick;
    }
    let dz = (percent.min(50) as f32) / 100.0;
    let x = (stick.x as f32 - 127.5) / 127.5;
    let y = (stick.y as f32 - 127.5) / 127.5;
    let mag = (x * x + y * y).sqrt();
    if mag <= dz {
        return Stick { x: 128, y: 128 };
    }
    let scaled = ((mag - dz) / (1.0 - dz)).min(1.0) / mag;
    let back = |v: f32| ((v * scaled) * 127.5 + 127.5).round().clamp(0.0, 255.0) as u8;
    Stick { x: back(x), y: back(y) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inside_is_centred_edge_stays_edge() {
        assert_eq!(deadzone(Stick { x: 135, y: 122 }, 10), Stick { x: 128, y: 128 });
        assert_eq!(deadzone(Stick { x: 255, y: 128 }, 10).x, 255);
        assert_eq!(deadzone(Stick { x: 0, y: 128 }, 10).x, 0);
    }
}
