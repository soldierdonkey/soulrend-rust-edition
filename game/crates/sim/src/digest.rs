use std::fmt::{self, Write};

use crate::environment::Environment;
use crate::instance::Instance;
use crate::scene::{Scene, SceneMap};
use crate::tile::{Tile, TileData};
use crate::world::World;

#[cfg(test)]
mod tests;

impl Instance {
    /// A short stand-in for the whole state: two runs that end the same have
    /// the same digest. What it covers, and when two can be compared, is in
    /// docs/spec/headless-render.md#the-digest.
    pub fn digest(&self) -> u64 {
        let mut hash = Fnv1a::new();
        // Hashing never fails, so neither does writing to it.
        let _ = write_instance(&mut hash, self);
        hash.0
    }
}

/// Every field is named, so that a new one doesn't compile until it is either
/// written or left out on purpose.
fn write_instance(hash: &mut Fnv1a, instance: &Instance) -> fmt::Result {
    let Instance {
        player,
        dummies,
        environment: Environment { name: _, worlds },
        tick: _,
    } = instance;
    // A `Debug` text has every field, and tells any two numbers apart.
    write!(hash, "{player:?}")?;
    for dummy in dummies {
        write!(hash, "{dummy:?}")?;
    }
    for world in worlds {
        let World {
            name: _,
            description: _,
            scenes,
        } = world;
        write!(hash, "world {}", scenes.len())?;
        for scene in scenes {
            write_scene(hash, scene)?;
        }
    }
    Ok(())
}

fn write_scene(hash: &mut Fnv1a, scene: &Scene) -> fmt::Result {
    let Scene {
        scene_id,
        name: _,
        description: _,
        starts,
        tiles: SceneMap {
            width,
            height,
            tiles,
        },
    } = scene;
    write!(hash, "{scene_id:?}{starts:?}{width}x{height}")?;
    // Not by `Debug`: a scene has thousands of tiles, and that is slow.
    for tile in tiles.iter().flatten() {
        let Tile {
            tile_data:
                TileData {
                    // Follows from where the tile is.
                    bounds: _,
                    is_solid,
                },
            tile_type,
        } = tile;
        hash.write_str(tile_type)?;
        hash.write_str(if *is_solid { "#" } else { "." })?;
    }
    Ok(())
}

/// The 64-bit FNV-1a hash. The standard library's hasher may change between
/// versions of Rust.
struct Fnv1a(u64);

impl Fnv1a {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Write for Fnv1a {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
        }
        Ok(())
    }
}
