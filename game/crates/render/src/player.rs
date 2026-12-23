use data::assets;
use data::consts::TILE_SIZE;
use data::kinematics::TorsoRegistryData;
use glam::{Vec2, vec2};
use sim::kinematics::Limb;
use sim::player::Player;
use sim::rect::Rect;
use sim::scene::Scene;

use crate::canvas::{Canvas, SpriteParams};
use crate::scene::{to_canvas, view_corner};
use crate::sprites;

/// Draws the player's body (docs/spec/kinematics.md#drawing) in the view that
/// `draw_scene` shows for the same `central_coordinates`.
pub fn draw_player(
    canvas: &mut Canvas,
    player: &Player,
    scene: &Scene,
    central_coordinates: (f32, f32),
) {
    let creature = &player.creature;
    let hitbox = creature.movement.size;
    let key = &creature.movement.kinematics_id;
    let body =
        assets::kinematics::get(key).unwrap_or_else(|| data::global_panic!(data kinematics key));
    // Rounded once for the whole body, so its parts never shift against each other.
    let origin = to_canvas(
        creature.movement.position,
        view_corner(&scene.tiles, central_coordinates),
    );

    let key = &body.torso;
    let torso = assets::torso::get(key).unwrap_or_else(|| data::global_panic!(data torso key));
    let centre = torso_centre(torso, hitbox);
    let size = vec2(torso.width, torso.height) * hitbox;
    draw_part(canvas, origin, &torso.sprite, centre, size, 0.0);

    if let Some(key) = &body.head {
        let head = assets::head::get(key).unwrap_or_else(|| data::global_panic!(data head key));
        let centre = centre - vec2(0.0, (size.y + head.height) / 2.0);
        let size = vec2(head.width, head.height);
        draw_part(canvas, origin, &head.sprite, centre, size, 0.0);
    }

    for limb in creature.kinematics.limbs() {
        draw_limb(canvas, origin, limb, hitbox);
    }
}

/// From the hitbox's top-left corner, in blocks.
fn torso_centre(torso: &TorsoRegistryData, hitbox: Vec2) -> Vec2 {
    vec2(0.5, 0.5 - torso.vertical_offset) * hitbox
}

/// The segments, then the joints over them.
fn draw_limb(canvas: &mut Canvas, origin: Vec2, limb: &Limb, hitbox: Vec2) {
    let start = Vec2::from(limb.blueprint().connection_point) * hitbox;
    let middle = limb.upper.end(start);
    let end = limb.lower.end(middle);
    for (segment, from, to) in [(&limb.upper, start, middle), (&limb.lower, middle, end)] {
        let part = segment.blueprint();
        let size = vec2(part.width, part.length);
        let centre = from.midpoint(to);
        draw_part(canvas, origin, &part.sprite, centre, size, segment.angle);
    }
    for (joint, centre) in [(&limb.bend, middle), (&limb.connection, end)] {
        let part = joint.blueprint();
        let size = vec2(part.width, part.length);
        draw_part(canvas, origin, &part.sprite, centre, size, joint.angle);
    }
}

/// Stretches a sprite over one part, turned about its centre. `origin` is the
/// hitbox's top-left corner on the canvas. `centre`, measured from there, and
/// `size` are in blocks.
fn draw_part(
    canvas: &mut Canvas,
    origin: Vec2,
    sprite: &str,
    centre: Vec2,
    size: Vec2,
    angle: f32,
) {
    let sprite = sprites::get(sprite).unwrap_or_else(|| sprites::missing(sprite));
    let centre = origin + centre * TILE_SIZE;
    let size = size * TILE_SIZE;
    let corner = centre - size / 2.0;
    let dest = Rect::new(corner.x, corner.y, size.x, size.y);
    let params = SpriteParams {
        rotation: angle,
        pivot: centre,
        ..Default::default()
    };
    canvas.sprite(sprite, dest, params);
}

#[cfg(test)]
mod tests;
