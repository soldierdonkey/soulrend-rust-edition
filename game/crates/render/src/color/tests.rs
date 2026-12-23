use super::*;
use crate::hex_to_color::hex_to_color;

#[test]
fn bytes_drop_the_fraction() {
    assert_eq!(RED.to_bytes(), [229, 40, 56, 255]);
    assert_eq!(Color::new(0.5, 0.5, 0.5, 0.5).to_bytes(), [127; 4]);
}

#[test]
fn bytes_come_back_from_from_rgba() {
    for v in 0..=255 {
        assert_eq!(Color::from_rgba(v, v, v, v).to_bytes(), [v; 4]);
    }
}

#[test]
fn out_of_range_channels_are_clamped() {
    assert_eq!(
        Color::new(-1.0, 2.0, -1.0, 2.0).to_bytes(),
        [0, 255, 0, 255]
    );
}

#[test]
fn a_hex_number_is_red_green_blue() {
    let color = hex_to_color(0x3CA7D5);
    assert_eq!(color, Color::from_rgba(0x3C, 0xA7, 0xD5, 255));
    assert_eq!(color.to_bytes(), [0x3C, 0xA7, 0xD5, 255]);
}

/// Goes away with macroquad.
#[test]
fn the_constants_match_macroquads() {
    use macroquad::color as macroquads;

    for (ours, theirs) in [
        (WHITE, macroquads::WHITE),
        (BLACK, macroquads::BLACK),
        (BLANK, macroquads::BLANK),
        (RED, macroquads::RED),
        (MAGENTA, macroquads::MAGENTA),
    ] {
        assert_eq!(macroquads::Color::from(ours), theirs);
        let their_bytes: [u8; 4] = theirs.into();
        assert_eq!(ours.to_bytes(), their_bytes);
    }
}
