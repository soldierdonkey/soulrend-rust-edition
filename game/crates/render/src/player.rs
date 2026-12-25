use data::consts::TILE_SIZE;
use glam::Vec2;
use sim::creature::Creature;
use sim::kinematics::Part;
use sim::rect::Rect;
use sim::scene::Scene;

use crate::canvas::{Canvas, SpriteParams};
use crate::scene::{to_canvas, view_corner};
use crate::sprites;

/// Draws the player's body, from its `creature` (docs/spec/kinematics.md#drawing) in the view that
/// `draw_scene` shows for the same `central_coordinates`.
pub fn draw_player(
    canvas: &mut Canvas,
    creature: &Creature,
    scene: &Scene,
    central_coordinates: (f32, f32),
) {
    // Rounded once for the whole body, so its parts never shift against each other.
    let origin = to_canvas(
        creature.movement.position,
        view_corner(&scene.tiles, central_coordinates),
    );

    for part in creature.parts() {
        draw_part(canvas, origin, &part);
    }
}

/// Stretches a sprite over one part, turned about its centre. `origin` is the
/// hitbox's top-left corner on the canvas.
fn draw_part(canvas: &mut Canvas, origin: Vec2, part: &Part) {
    let sprite = sprites::get(part.sprite).unwrap_or_else(|| sprites::missing(part.sprite));
    let centre = origin + part.centre * TILE_SIZE;
    let size = part.size * TILE_SIZE;
    let corner = centre - size / 2.0;
    let dest = Rect::new(corner.x, corner.y, size.x, size.y);
    let params = SpriteParams {
        rotation: part.angle,
        pivot: centre,
        ..Default::default()
    };
    canvas.sprite(sprite, dest, params);
}

#[cfg(test)]
mod tests;
