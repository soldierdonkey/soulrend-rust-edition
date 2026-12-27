use std::sync::Once;

use data::params::Params;

use super::*;
use crate::test_scenes;

/// The column and row of each tile that one pass looks at in `flat`, whose
/// ground starts at row 16, for a body of the player's size.
fn near(x: f32, y: f32, checking_x: bool) -> Vec<(f32, f32)> {
    static ASSETS: Once = Once::new();
    ASSETS.call_once(|| {
        data::assets::init();
    });
    let map = test_scenes::get("flat").unwrap().map();
    let bounds = Rect::new(x, y, 2.0, 4.0);
    let skin = Params::for_tests().movement.skin;
    let tiles = map.solid_tiles_near(bounds, checking_x, skin);
    tiles.map(|tile| (tile.x, tile.y)).collect()
}

#[test]
fn a_pass_looks_at_the_solid_tiles_around_the_body() {
    let ground = [7.0, 8.0, 9.0, 10.0].map(|x| (x, 16.0));
    assert_eq!(near(8.0, 12.0, true), ground);
    assert_eq!(near(8.0, 12.0, false), ground);
    // Into the next column by less than `skin`, which only the x pass counts.
    let further = [&ground[..], &[(11.0, 16.0)]].concat();
    assert_eq!(near(8.01, 12.0, true), further);
    assert_eq!(near(8.01, 12.0, false), ground);
    // Four blocks above the ground.
    assert_eq!(near(8.0, 8.0, false), []);
}

/// In `flat`, whose ground starts at row 16. Beside it, on it and past the map's edges.
#[test]
fn a_box_is_clear_until_it_is_in_a_tile() {
    data::assets::init();
    let map = test_scenes::get("flat").unwrap().map();
    for (x, y, is_clear) in [
        (8.0, 12.0, true),
        (8.0, 12.02, false),
        (9.0, 6.0, true),
        (8.0, 40.0, true),
        (-1.0, 13.0, false),
        (-6.0, 14.0, true),
        (63.0, 13.0, false),
        (84.0, 14.0, true),
        (8.0, -10.0, true),
    ] {
        let found = map.is_clear(Rect::new(x, y, 2.0, 4.0));
        assert_eq!(found, is_clear, "{x}, {y}");
    }
}

#[test]
fn the_search_stops_at_the_maps_edge() {
    for checking_x in [true, false] {
        assert_eq!(near(-6.0, 12.0, checking_x), []);
        assert_eq!(near(40.0, 40.0, checking_x), []);
        assert_eq!(
            near(0.0, 12.0, checking_x),
            [0.0, 1.0, 2.0].map(|x| (x, 16.0))
        );
    }
}
