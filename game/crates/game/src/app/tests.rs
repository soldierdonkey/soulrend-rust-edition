use super::*;

/// A 60th of a second for the first frame, then the real time, however long.
#[test]
fn a_frame_takes_as_long_as_since_the_last_one() {
    let start = Instant::now();
    let after = |ms| start + Duration::from_millis(ms);
    assert!((frame_time(None, start) - 1.0 / 60.0).abs() < 1e-5);
    assert_eq!(frame_time(Some(start), after(8)), 0.008);
    assert_eq!(frame_time(Some(start), after(3000)), 3.0);
}
