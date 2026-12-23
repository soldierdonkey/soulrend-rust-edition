use data::assets;
use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH, TILE_SIZE};
use macroquad::prelude::*;
use sim::player::Player;

/// Draws nothing yet: it works out where the player goes on screen, and the
/// kinematics that draw it there are being reworked
/// (docs/todo/kinematics-rework.md).
///
// If you keep the signature identical, pass map_width and map_height so the player
// code can perform the identical camera-boundary edge clamping calculations.
pub fn draw_player(
    player: &Player,
    central_coordinates: (f32, f32),
    map_width: usize,
    map_height: usize,
) {
    let registry = match assets::kinematics::get("soulrend:test") {
        Some(data) => data,
        None => return,
    };
    let (player_x, player_y) = (
        player.creature.movement.position.x,
        player.creature.movement.position.y,
    ); // in block units
    let (camera_x, camera_y) = central_coordinates;

    // Render target pixel sizes for high-res combat sprite sheets
    let visual_width = registry.width * TILE_SIZE;
    let visual_height = registry.height * TILE_SIZE;

    let view_width_blocks = LOGICAL_WIDTH / TILE_SIZE;
    let view_height_blocks = LOGICAL_HEIGHT / TILE_SIZE;

    // Emulate the exact camera viewport offset mapping used by the tile map
    let mut screen_left = camera_x - (view_width_blocks / 2.0);
    let mut screen_top = camera_y - (view_height_blocks / 2.0);

    let max_screen_left = map_width as f32 - view_width_blocks;
    let max_screen_top = map_height as f32 - view_height_blocks;

    screen_left = screen_left.clamp(0.0, max_screen_left.max(0.0));
    screen_top = screen_top.clamp(0.0, max_screen_top.max(0.0));

    // Scale your physics bounding dimensions into matching pixel structures
    let physics_w_px = registry.width * TILE_SIZE;
    let physics_h_px = registry.height * TILE_SIZE;

    // Apply visual buffer offsets so larger combat sprites frame the rigid bounding box accurately
    let waist_offset_x = (visual_width - physics_w_px) / 2.0;
    let waist_offset_y = (visual_height - physics_h_px) / 2.0;

    // Project logic positions to screenspace coordinates, subtract visual offsets, and round
    let _screen_x = (((player_x - screen_left) * TILE_SIZE) - waist_offset_x).round();
    let _screen_y = (((player_y - screen_top) * TILE_SIZE) - waist_offset_y).round();

    // 1. Evaluate world-space leg targets from the creature's shuffle system
    // let (left_target, right_target) = self.creature.evaluate_leg_targets();

    // 2. Camera-space adjustment: subtract screen camera offset (in block units)
    // so top_left_pos + (camera_relative_target * TILE_SIZE) maps accurately to screen space
    let _camera_offset = Vec2::new(screen_left, screen_top);
    // let leg_overrides = (
    //     LegTarget { world_pos: left_target.world_pos - camera_offset },
    //     LegTarget { world_pos: right_target.world_pos - camera_offset },
    // );

    // 3. Draw kinematics with the calculated leg overrides
    // self.creature.kinematics.draw(Vec2::new(screen_x, screen_y), Some(leg_overrides));
}
