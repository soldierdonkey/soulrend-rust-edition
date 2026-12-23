use super::*;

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
