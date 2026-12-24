use super::*;

/// The ticks in a second of frames, `rate` of them.
fn ticks_in_a_second(rate: u32) -> u32 {
    let mut clock = TickClock::default();
    (0..rate).map(|_| clock.ticks(1.0 / rate as f32)).sum()
}

#[test]
fn a_second_is_sixty_ticks_at_any_frame_rate() {
    for rate in [30, 60, 120, 240] {
        assert_eq!(ticks_in_a_second(rate), 60, "{rate}");
    }
    // Not a whole number of frames to a tick, so rounding decides the last one.
    for rate in [50, 75, 144, 165] {
        let ticks = ticks_in_a_second(rate);
        assert!((59..=60).contains(&ticks), "{ticks} at {rate}");
    }
}

#[test]
fn a_stall_is_cut_short_and_not_made_up_later() {
    let mut clock = TickClock::default();
    assert_eq!(clock.ticks(3.0), MAX_TICKS);
    // One for the frame, and one that rounding may have left over.
    assert!(clock.ticks(TICK_TIME) <= 2);
    assert!(clock.ticks(TICK_TIME) <= 2);
}

#[test]
fn the_part_grows_until_the_next_tick() {
    let mut clock = TickClock::default();
    assert_eq!(clock.part(), 0.0);
    for expected in [0.25, 0.5, 0.75] {
        assert_eq!(clock.ticks(TICK_TIME / 4.0), 0);
        assert!((clock.part() - expected).abs() < 1e-4, "{}", clock.part());
    }
    assert_eq!(clock.ticks(TICK_TIME / 4.0), 1);
    assert!(clock.part() < 1e-4);
}

#[test]
fn the_part_is_never_outside_0_to_1() {
    let mut clock = TickClock::default();
    for frame in 0..10_000 {
        clock.ticks(1.0 / (31 + frame % 300) as f32);
        assert!((0.0..=1.0).contains(&clock.part()), "{}", clock.part());
    }
}
