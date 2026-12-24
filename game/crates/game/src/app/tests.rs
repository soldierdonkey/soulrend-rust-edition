use data::assets;
use sim::test_scenes;

use super::*;
use crate::state::GameState;

/// As the command lines that open a window start it.
#[test]
fn the_window_starts_in_the_menu_a_test_scene_or_a_script() {
    assets::init();
    let start = |args: &[&str]| {
        let args = Args::parse(args.iter().map(|arg| arg.to_string())).unwrap();
        first_state(&args, Params::for_tests())
    };
    let scene = |args: &[&str]| match start(args).unwrap().current_state {
        GameState::InGame(game) => Some(game.instance.scene().scene_id.clone()),
        _ => None,
    };
    let script = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/scripts/jump_the_gap.ron"
    );
    assert_eq!(scene(&[]), None);
    assert_eq!(scene(&["--test-scene", "wall"]).as_deref(), Some("wall"));
    assert_eq!(scene(&["--script", script]).as_deref(), Some("gap"));
    let message = start(&["--script", "none.ron"]).err().unwrap();
    assert!(message.contains("Could not read 'none.ron'"), "{message}");
}

/// The menu comes first, so the choice waits there for an instance.
#[test]
fn the_window_starts_with_the_overlay_only_if_it_is_asked_for() {
    assets::init();
    for test_scene in [None, test_scenes::get("wall")] {
        for overlay in [false, true] {
            let args = Args {
                overlay,
                test_scene,
                ..Args::default()
            };
            assert_eq!(
                first_state(&args, Params::for_tests()).unwrap().overlay,
                overlay
            );
        }
    }
}

/// A 60th of a second for the first frame, then the real time, however long.
#[test]
fn a_frame_takes_as_long_as_since_the_last_one() {
    let start = Instant::now();
    let after = |ms| start + Duration::from_millis(ms);
    assert!((frame_time(None, start) - 1.0 / 60.0).abs() < 1e-5);
    assert_eq!(frame_time(Some(start), after(8)), 0.008);
    assert_eq!(frame_time(Some(start), after(3000)), 3.0);
}

#[test]
fn the_window_closes_once_its_seconds_are_up() {
    let first = Instant::now();
    let after = |ms| first + Duration::from_millis(ms);
    assert!(!time_is_up(Some(30), Some(first), after(29_999)));
    assert!(time_is_up(Some(30), Some(first), after(30_000)));
    assert!(!time_is_up(None, Some(first), after(30_000)));
    assert!(!time_is_up(Some(30), None, first));
}
