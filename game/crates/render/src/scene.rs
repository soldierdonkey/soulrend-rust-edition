use data::assets::tiles;
use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH, TILE_SIZE};
use data::tiles::TileType;
use glam::{Vec2, vec2};
use sim::rect::Rect;
use sim::scene::{Scene, SceneMap};

use crate::canvas::{Canvas, SpriteParams};
use crate::color::MAGENTA;
use crate::sprites;

/// Entry point to draw the entire scene, centred on `central_coordinates`
/// (blocks) and clamped to the map.
pub fn draw_scene(canvas: &mut Canvas, scene: &Scene, central_coordinates: (f32, f32)) {
    // You can add logic here later to draw background layers or parallax
    draw_tiles(canvas, &scene.tiles, central_coordinates);
}

/// The view's top-left corner on the map, in blocks, when it shows the map
/// around `centre`. It stays on the map.
pub(crate) fn view_corner(map: &SceneMap, centre: (f32, f32)) -> Vec2 {
    let (camera_x, camera_y) = centre;

    // Convert screen width and height constants from pixel space into block units
    let view_width_blocks = LOGICAL_WIDTH / TILE_SIZE;
    let view_height_blocks = LOGICAL_HEIGHT / TILE_SIZE;

    // 1. Derive the initial top-left corner of the screen in block units
    let screen_left = camera_x - (view_width_blocks / 2.0);
    let screen_top = camera_y - (view_height_blocks / 2.0);

    // 2. Calculate the maximum permissible top-left boundary limits in blocks
    let max_screen_left = map.width as f32 - view_width_blocks;
    let max_screen_top = map.height as f32 - view_height_blocks;

    // 3. Clamp values to prevent rendering out-of-bounds negative space
    vec2(
        screen_left.clamp(0.0, max_screen_left.max(0.0)),
        screen_top.clamp(0.0, max_screen_top.max(0.0)),
    )
}

/// The whole canvas pixel nearest to a point of the map, in blocks.
pub(crate) fn to_canvas(point: Vec2, view_corner: Vec2) -> Vec2 {
    ((point - view_corner) * TILE_SIZE).round()
}

fn draw_tiles(canvas: &mut Canvas, map: &SceneMap, central_coordinates: (f32, f32)) {
    let corner = view_corner(map, central_coordinates);

    // The view's right and bottom bounds in blocks
    let screen_right = corner.x + LOGICAL_WIDTH / TILE_SIZE;
    let screen_bottom = corner.y + LOGICAL_HEIGHT / TILE_SIZE;

    // 1. Bounding indices can be converted directly without division mutations
    let mut start_x = corner.x.floor() as i32 - 1;
    let mut end_x = screen_right.ceil() as i32 + 1;
    let mut start_y = corner.y.floor() as i32 - 1;
    let mut end_y = screen_bottom.ceil() as i32 + 1;

    // 2. Hard clamp the matrix indices to map limits to eliminate out-of-bounds panics
    start_x = start_x.clamp(0, map.width as i32);
    end_x = end_x.clamp(0, map.width as i32);
    start_y = start_y.clamp(0, map.height as i32);
    end_y = end_y.clamp(0, map.height as i32);

    // Render loop
    for y in (start_y as usize)..(end_y as usize) {
        for x in (start_x as usize)..(end_x as usize) {
            let tile = &map.tiles[y][x];
            let tile_type = if let Some(tile_data) = tiles::get(&tile.tile_type) {
                &tile_data.tile_type
            } else {
                continue;
            };
            if tile_type == &TileType::Empty {
                // Skip draw step if we encounter Air.
                continue;
            }
            let at = to_canvas(vec2(x as f32, y as f32), corner);

            let sprite_key = match tile_type {
                TileType::Solid(texture_path) => texture_path.as_str(),
                _ => "soulrend:unknown",
            };

            let dest = Rect::new(at.x, at.y, TILE_SIZE, TILE_SIZE);
            if let Some(sprite) = sprites::get(sprite_key) {
                canvas.sprite(sprite, dest, SpriteParams::default());
            } else {
                canvas.rect(dest, MAGENTA);
            }
        }
    }
}
