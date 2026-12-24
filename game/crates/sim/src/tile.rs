use data::assets;
use data::tiles::TileType;

use crate::rect::Rect;

#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub tile_data: TileData,
    pub tile_type: String,
}
impl Tile {
    pub fn new(tile_type: String, grid_x: usize, grid_y: usize, tile_size: f32) -> Self {
        // Automatically determine if the tile is solid based on its type
        let is_solid = match assets::tiles::get(&tile_type) {
            Some(tile_type_data) => match tile_type_data.tile_type {
                TileType::Empty => false,
                TileType::Solid(_) => true,
                _ => false,
            },
            None => {
                data::global_panic!(data tiles &tile_type);
            }
        };

        // Convert the grid indices (0, 1, 2) into actual world pixel coordinates (0.0, 32.0, 64.0)
        let world_x = grid_x as f32 * tile_size;
        let world_y = grid_y as f32 * tile_size;

        Self {
            tile_data: TileData::new(world_x, world_y, tile_size, is_solid),
            tile_type,
        }
    }
    pub fn update(&mut self, tile_type: String) {
        self.tile_type = tile_type;
        self.tile_data.is_solid = match assets::tiles::get(&self.tile_type) {
            Some(tile_type_data) => match tile_type_data.tile_type {
                TileType::Empty => false,
                TileType::Solid(_) => true,
                _ => false,
            },
            None => {
                data::global_panic!(data tiles &self.tile_type);
            }
        };
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TileData {
    pub bounds: Rect,
    pub is_solid: bool, // Useful to distinguish between solid ground and background walls
                        // Add other fields here later (e.g., texture ID, variant)
}
impl TileData {
    pub fn new(x: f32, y: f32, size: f32, is_solid: bool) -> Self {
        Self {
            bounds: Rect::new(x, y, size, size),
            is_solid,
        }
    }
}
