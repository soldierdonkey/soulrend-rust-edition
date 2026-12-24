use super::*;

const fn ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

const PARTS: Parts = Parts {
    ticks: ms(1),
    scene: ms(2),
    screen: ms(0),
};

/// Frames shown at these times, each started a millisecond before.
fn shown_at(log: &mut FrameLog, times: &[u64]) {
    for &time in times {
        log.add(
            ms(time - 1),
            ms(time),
            Parts::default(),
            Some(Duration::ZERO),
        );
    }
}

/// The times of one row, in whole milliseconds.
fn row(log: &FrameLog, name: &str) -> Vec<i32> {
    let row = ROWS.iter().position(|row| *row == name).unwrap();
    let times = log.frames.iter().map(|frame| frame.times[row]);
    times.map(|time| time.round() as i32).collect()
}

#[test]
fn the_percentile_is_the_nearest_rank() {
    let cases = [
        (1, 1.0),
        (2, 2.0),
        (99, 99.0),
        (100, 99.0),
        (101, 100.0),
        (200, 198.0),
    ];
    for (count, expected) in cases {
        let times = (1..=count).map(|time| (time as f32, 0.0));
        assert_eq!(stats(times).unwrap().p99, expected, "{count}");
        // In another order: 7 has no factor in common with any of the counts.
        let mixed = (1..=count).map(|time| ((time * 7 % count + 1) as f32, 0.0));
        assert_eq!(stats(mixed).unwrap().p99, expected, "{count}");
    }
}

#[test]
fn the_mean_and_the_slowest() {
    let times = [(4.0, 1.5), (10.0, 2.5), (1.0, 3.5)];
    let expected = Stats {
        mean: 5.0,
        p99: 10.0,
        slowest: 10.0,
        slowest_at: 2.5,
    };
    assert_eq!(stats(times.into_iter()), Some(expected));
    assert_eq!(stats(std::iter::empty()), None);
}

/// A frame counts if the one before it was shown after the first second.
#[test]
fn the_first_second_is_left_out() {
    let mut log = FrameLog::default();
    log.add(ms(0), ms(100), Parts::default(), None);
    shown_at(&mut log, &[500, 980, 1000, 1020, 1050]);
    assert_eq!(row(&log, "frame"), [20, 30]);
    assert_eq!(log.not_shown, 0);
}

/// The time that the window was hidden isn't a frame's.
#[test]
fn a_frame_after_a_hidden_one_isnt_counted() {
    let mut log = FrameLog::default();
    shown_at(&mut log, &[2000, 2010]);
    log.add(ms(2010), ms(2012), Parts::default(), None);
    log.add(ms(4000), ms(4002), Parts::default(), None);
    shown_at(&mut log, &[5000, 5030]);
    assert_eq!(row(&log, "frame"), [10, 30]);
    assert_eq!(log.not_shown, 2);
}

#[test]
fn waiting_isnt_work() {
    let mut log = FrameLog::default();
    shown_at(&mut log, &[2000]);
    log.add(ms(2002), ms(2018), PARTS, Some(ms(10)));
    assert_eq!(row(&log, "frame"), [18]);
    assert_eq!(row(&log, "work"), [6]);
    assert_eq!(row(&log, "ticks"), [1]);
    assert_eq!(row(&log, "scene"), [2]);
    assert_eq!(row(&log, "screen"), [0]);
    assert_eq!(row(&log, "rest"), [3]);
    assert_eq!(row(&log, "wait"), [10]);
}

/// The build that the tests are.
const BUILD: &str = if cfg!(debug_assertions) {
    "debug"
} else {
    "release"
};

#[test]
fn a_run_with_no_frames_has_no_table() {
    let expected = |vsync, not_shown| {
        format!(
            "Frame times in ms: 0 frames, {not_shown} not shown, the first second left out\n\
             {BUILD} build, vsync {vsync}, window 800x600\n"
        )
    };
    let mut log = FrameLog::default();
    assert_eq!(log.summary(true, (800, 600)), expected("on", 0));
    shown_at(&mut log, &[200, 500]);
    assert_eq!(log.summary(true, (800, 600)), expected("on", 0));
    log.add(ms(1500), ms(1501), Parts::default(), None);
    assert_eq!(log.summary(false, (800, 600)), expected("off", 1));
}

#[test]
fn the_summary_has_every_row() {
    let mut log = FrameLog::default();
    shown_at(&mut log, &[2000]);
    log.add(ms(2002), ms(2018), PARTS, Some(ms(10)));
    log.add(ms(2018), ms(2028), PARTS, Some(ms(1)));
    let expected = format!(
        "\
Frame times in ms: 2 frames, 0 not shown, the first second left out
{BUILD} build, vsync on, window 1920x1080
              mean       99%   slowest
frame       14.000    18.000    18.000  (at 2.0 s)
work         7.500     9.000     9.000  (at 2.0 s)
ticks        1.000     1.000     1.000  (at 2.0 s)
scene        2.000     2.000     2.000  (at 2.0 s)
screen       0.000     0.000     0.000  (at 2.0 s)
rest         4.500     6.000     6.000  (at 2.0 s)
wait         5.500    10.000    10.000  (at 2.0 s)
"
    );
    assert_eq!(log.summary(true, (1920, 1080)), expected);
}
