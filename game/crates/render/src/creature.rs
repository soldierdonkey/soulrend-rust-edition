use data::consts::TILE_SIZE;
use glam::{Vec2, vec2};
use sim::creature::Creature;
use sim::kinematics::{Drawn, Facing, Part, WeaponInHand};
use sim::rect::Rect;
use sim::scene::Scene;

use crate::canvas::{Canvas, SpriteParams};
use crate::scene::{to_canvas, view_corner};
use crate::sprites;

/// Draws a creature's body (docs/spec/kinematics.md#drawing) in the view that
/// `draw_scene` shows for the same `central_coordinates`.
pub fn draw_creature(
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

    for drawn in creature.parts() {
        match drawn {
            Drawn::Part(part) => draw_part(canvas, origin, &part),
            Drawn::Weapon(held) => draw_weapon(canvas, origin, &held),
        }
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
        flip_x: part.facing == Facing::Left,
        ..Default::default()
    };
    canvas.sprite(sprite, dest, params);
}

fn draw_weapon(canvas: &mut Canvas, origin: Vec2, held: &WeaponInHand) {
    let key = &held.weapon.sprite;
    let sprite = sprites::get(key).unwrap_or_else(|| sprites::missing(key));
    let size = vec2(sprite.width(), sprite.height());
    let (dest, params) = place_weapon(held, size, origin);
    canvas.sprite(sprite, dest, params);
}

/// Scales and turns a weapon's sprite, `size` pixels large, until its grip is in
/// the hand and its tip is `length` away along the angle
/// (docs/spec/items.md#a-weapons-sprite).
fn place_weapon(held: &WeaponInHand, size: Vec2, origin: Vec2) -> (Rect, SpriteParams) {
    // The side that strikes is on the left of the line from the grip to the tip,
    // and a swing forward leads with the right side of it when facing right.
    let flip_x = held.facing == Facing::Right;
    let on_the_sprite = |(x, y): (f32, f32)| {
        let x = if flip_x { 1.0 - x } else { x };
        vec2(x, y) * size
    };
    let grip = on_the_sprite(held.weapon.grip);
    let line = on_the_sprite(held.weapon.tip) - grip;
    let scale = held.weapon.length * TILE_SIZE / line.length();
    // The angle it has as it is drawn, measured as a segment's.
    let drawn = (-line.x).atan2(line.y);

    let hand = origin + held.grip * TILE_SIZE;
    let corner = hand - grip * scale;
    let size = size * scale;
    let params = SpriteParams {
        rotation: held.angle - drawn,
        pivot: hand,
        flip_x,
        ..Default::default()
    };
    (Rect::new(corner.x, corner.y, size.x, size.y), params)
}

#[cfg(test)]
mod tests;
