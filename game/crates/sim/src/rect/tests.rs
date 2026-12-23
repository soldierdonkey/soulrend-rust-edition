use glam::vec2;

use super::*;

#[test]
fn the_left_and_top_edges_are_inside_and_the_others_are_not() {
    let rect = Rect::new(10.0, 20.0, 30.0, 40.0);
    for (name, point, inside) in [
        ("middle", vec2(25.0, 40.0), true),
        ("left edge", vec2(10.0, 40.0), true),
        ("top edge", vec2(25.0, 20.0), true),
        ("right edge", vec2(40.0, 40.0), false),
        ("bottom edge", vec2(25.0, 60.0), false),
        ("top-left corner", vec2(10.0, 20.0), true),
        ("top-right corner", vec2(40.0, 20.0), false),
        ("bottom-left corner", vec2(10.0, 60.0), false),
        ("bottom-right corner", vec2(40.0, 60.0), false),
    ] {
        assert_eq!(rect.contains(point), inside, "{name}");
    }
}

#[test]
fn an_empty_rect_contains_nothing() {
    let corner = vec2(10.0, 20.0);
    assert!(!Rect::new(corner.x, corner.y, 0.0, 40.0).contains(corner));
    assert!(!Rect::new(corner.x, corner.y, 30.0, 0.0).contains(corner));
}

#[test]
fn rects_that_only_touch_overlap() {
    let left = Rect::new(0.0, 0.0, 10.0, 10.0);
    let right = Rect::new(10.0, 0.0, 10.0, 10.0);
    assert!(left.overlaps(&right));
    assert!(!left.contains(vec2(right.x, right.y)));
}
