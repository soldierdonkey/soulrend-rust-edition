use std::sync::Once;

use data::params::Params;

use super::*;
use crate::test_scenes;

/// The column and row of each tile that one pass looks at in `flat`, whose
/// ground starts at row 8, for a body of the player's size.
fn near(x: f32, y: f32, checking_x: bool) -> Vec<(f32, f32)> {
    static ASSETS: Once = Once::new();
    ASSETS.call_once(|| {
        data::assets::init();
    });
    let map = test_scenes::get("flat").unwrap().map();
    let bounds = Rect::new(x, y, 1.0, 2.0);
    let skin = Params::for_tests().movement.skin;
    let tiles = map.solid_tiles_near(bounds, checking_x, skin);
    tiles.map(|tile| (tile.x, tile.y)).collect()
}

#[test]
fn a_pass_looks_at_the_solid_tiles_around_the_body() {
    let ground = [(3.0, 8.0), (4.0, 8.0), (5.0, 8.0)];
    assert_eq!(near(4.0, 6.0, true), ground);
    assert_eq!(near(4.0, 6.0, false), ground);
    // Into the next column by less than `skin`, which only the x pass counts.
    let further = [&ground[..], &[(6.0, 8.0)]].concat();
    assert_eq!(near(4.01, 6.0, true), further);
    assert_eq!(near(4.01, 6.0, false), ground);
    // Two blocks above the ground.
    assert_eq!(near(4.0, 4.0, false), []);
}

/// In `flat`, whose ground starts at row 8. Beside it, on it and past the map's edges.
#[test]
fn a_box_is_clear_until_it_is_in_a_tile() {
    data::assets::init();
    let map = test_scenes::get("flat").unwrap().map();
    for (x, y, is_clear) in [
        (4.0, 6.0, true),
        (4.0, 6.01, false),
        (4.5, 3.0, true),
        (4.0, 20.0, true),
        (-0.5, 6.5, false),
        (-3.0, 7.0, true),
        (19.5, 6.5, false),
        (30.0, 7.0, true),
        (4.0, -5.0, true),
    ] {
        let found = map.is_clear(Rect::new(x, y, 1.0, 2.0));
        assert_eq!(found, is_clear, "{x}, {y}");
    }
}

#[test]
fn the_search_stops_at_the_maps_edge() {
    for checking_x in [true, false] {
        assert_eq!(near(-3.0, 6.0, checking_x), []);
        assert_eq!(near(40.0, 40.0, checking_x), []);
        assert_eq!(near(0.0, 6.0, checking_x), [(0.0, 8.0), (1.0, 8.0)]);
    }
}
