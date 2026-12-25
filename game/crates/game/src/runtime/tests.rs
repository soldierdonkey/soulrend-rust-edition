use super::*;
use data::assets;

/// A press closes the screen or leaves the instance, and never both.
#[test]
fn escape_closes_a_screen_and_the_next_one_leaves() {
    assets::init();
    // The second is a click on Close in the frame of the Escape.
    for still_open in [true, false] {
        let mut game = Runtime::new(Params::for_tests());
        game.start(None);
        if let GameState::InGame(state) = &mut game.current_state {
            assert!(state.open_screen.is_none());
            state.open_screen = still_open.then(|| "soulrend:inventory".to_string());
        }
        game.escape(true);
        let GameState::InGame(state) = &game.current_state else {
            panic!("it left the instance");
        };
        assert!(state.open_screen.is_none());
        game.escape(false);
        assert!(matches!(game.current_state, GameState::InstanceManager));
    }
}

#[test]
fn a_window_of_the_canvas_size_maps_to_itself() {
    let window = vec2(1920.0, 1080.0);
    assert_eq!(
        window_to_canvas(vec2(400.0, 210.0), window),
        vec2(400.0, 210.0)
    );
}

#[test]
fn a_window_twice_the_size_halves_the_position() {
    let window = vec2(3840.0, 2160.0);
    assert_eq!(
        window_to_canvas(vec2(800.0, 420.0), window),
        vec2(400.0, 210.0)
    );
}

#[test]
fn bars_above_and_below_are_outside_the_canvas() {
    let window = vec2(1920.0, 1200.0);
    assert_eq!(window_to_canvas(vec2(0.0, 60.0), window), vec2(0.0, 0.0));
    assert_eq!(
        window_to_canvas(vec2(1920.0, 1140.0), window),
        vec2(1920.0, 1080.0)
    );
    assert_eq!(
        window_to_canvas(vec2(960.0, 0.0), window),
        vec2(960.0, -60.0)
    );
}

#[test]
fn bars_at_the_sides_are_outside_the_canvas() {
    let window = vec2(2560.0, 1080.0);
    assert_eq!(window_to_canvas(vec2(320.0, 0.0), window), vec2(0.0, 0.0));
    assert_eq!(
        window_to_canvas(vec2(0.0, 540.0), window),
        vec2(-320.0, 540.0)
    );
}

#[test]
fn a_smaller_window_shrinks_the_canvas_and_centres_it() {
    assert_eq!(letterbox(vec2(960.0, 600.0)), (0.5, vec2(0.0, 30.0)));
}
