use data::assets;
use data::params::Params;

use super::*;

/// A number that is still written in the code, or read in place of another, would
/// give the same map.
#[test]
fn each_terrain_value_changes_the_map() {
    type Change = fn(&mut TerrainParams);
    let changes: [(&str, Change); 6] = [
        ("columns", |params| params.size.0 += 1),
        ("rows", |params| params.size.1 += 1),
        ("seed", |params| params.seed += 1),
        ("octaves", |params| params.octaves -= 1),
        ("frequency", |params| params.frequency *= 2.0),
        ("amplitude", |params| params.amplitude *= 2.0),
    ];
    assets::init();
    let terrain = Params::for_tests().terrain;
    let usual = generate_hills(&terrain);
    assert!(generate_hills(&terrain) == usual);
    assert_eq!((usual.width, usual.height), terrain.size);
    for (name, change) in changes {
        let mut terrain = terrain.clone();
        change(&mut terrain);
        assert!(generate_hills(&terrain) != usual, "{name}");
    }
}

/// `base_height` moves all of the ground down by as much.
#[test]
fn the_ground_is_at_its_mean_height() {
    assets::init();
    let mut terrain = Params::for_tests().terrain;
    terrain.amplitude = 0.0;
    for base_height in [10.0, 12.0] {
        terrain.base_height = base_height;
        let map = generate_hills(&terrain);
        for (y, row) in map.tiles.iter().enumerate() {
            let solid = y as f32 > base_height;
            assert!(row.iter().all(|tile| tile.tile_data.is_solid == solid));
        }
    }
}
