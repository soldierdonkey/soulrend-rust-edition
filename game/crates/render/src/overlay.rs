//! The debug overlay: what the simulation knows, drawn over what it looks like
//! (docs/spec/debug-tools.md#the-overlay). It only reads the instance.

#[cfg(test)]
mod tests;

use data::consts::TILE_SIZE;
use data::params::{Params, TextParams};
use glam::Vec2;
use sim::creature::Creature;
use sim::instance::Instance;
use sim::rect::Rect;
use sim::scene::SceneMap;

use crate::canvas::Canvas;
use crate::color::{Color, WHITE};
use crate::scene::{to_canvas, view_corner};
use crate::text::{draw_line_of_text, measure_line_of_text};

const TILE_COLOR: Color = Color::from_rgba(0, 255, 255, 255);
const GROUNDED_COLOR: Color = Color::from_rgba(0, 255, 0, 255);
const AIRBORNE_COLOR: Color = Color::from_rgba(255, 128, 0, 255);
const VELOCITY_COLOR: Color = Color::from_rgba(255, 255, 0, 255);
const PANEL_COLOR: Color = Color::from_rgba(0, 0, 0, 160);

/// The thickness of an outline and of the velocity line, in canvas pixels.
const LINE: f32 = 4.0;
/// In seconds. The velocity line ends where the body would be after this long
/// at its present speed.
const VELOCITY_LINE_TIME: f32 = 0.2;

/// The top-left corner of the panel that holds the numbers, in canvas pixels:
/// under the prompt of play.
const PANEL: Vec2 = Vec2::new(0.0, 96.0);
/// The panel's least width, so that it keeps still while the numbers change.
const PANEL_WIDTH: f32 = 560.0;
/// From the panel's edge to the text. The prompt starts as far in.
const PADDING: f32 = 10.0;

/// Draws the solid tiles near the player, its hitbox and velocity, and its
/// numbers. `shown` is the player's creature as `draw_creature` drew it, in the
/// same view: the hitbox and the velocity are drawn there, and everything else
/// is from the last tick.
pub fn draw_overlay(
    canvas: &mut Canvas,
    instance: &Instance,
    shown: &Creature,
    central_coordinates: (f32, f32),
    params: &Params,
) {
    let map = &instance.scene().tiles;
    let corner = view_corner(map, central_coordinates);
    // Only the player exists. Other creatures are drawn in the same way.
    let skin = params.movement.skin;
    draw_creature(canvas, map, corner, &instance.player.creature, shown, skin);
    draw_numbers(canvas, &numbers(instance), &params.text);
}

fn draw_creature(
    canvas: &mut Canvas,
    map: &SceneMap,
    corner: Vec2,
    current: &Creature,
    shown: &Creature,
    skin: f32,
) {
    let hitbox = current.movement.hitbox();
    for checking_x in [true, false] {
        for tile in map.solid_tiles_near(hitbox, checking_x, skin) {
            outline(canvas, on_canvas(tile, corner), TILE_COLOR);
        }
    }

    let hitbox = on_canvas(shown.movement.hitbox(), corner);
    let color = if current.movement.is_grounded {
        GROUNDED_COLOR
    } else {
        AIRBORNE_COLOR
    };
    outline(canvas, hitbox, color);

    let middle = Vec2::new(hitbox.x + hitbox.w / 2.0, hitbox.y + hitbox.h / 2.0);
    let reach = current.movement.velocity * VELOCITY_LINE_TIME * TILE_SIZE;
    canvas.line(middle, middle + reach, LINE, VELOCITY_COLOR);
}

/// A box on the map, in canvas pixels. Its corner is rounded, as a tile's and
/// the player's are.
fn on_canvas(rect: Rect, view_corner: Vec2) -> Rect {
    let at = to_canvas(Vec2::new(rect.x, rect.y), view_corner);
    Rect::new(at.x, at.y, rect.w * TILE_SIZE, rect.h * TILE_SIZE)
}

/// Inside the edges of `rect`, so that the outlines of two boxes that touch are
/// side by side.
fn outline(canvas: &mut Canvas, rect: Rect, color: Color) {
    let Rect { x, y, w, h } = rect;
    canvas.rect(Rect::new(x, y, w, LINE), color);
    canvas.rect(Rect::new(x, y + h - LINE, w, LINE), color);
    canvas.rect(Rect::new(x, y, LINE, h), color);
    canvas.rect(Rect::new(x + w - LINE, y, LINE, h), color);
}

/// Named as in a state dump, which has the exact numbers.
fn numbers(instance: &Instance) -> [String; 4] {
    let movement = &instance.player.creature.movement;
    let (position, velocity) = (movement.position, movement.velocity);
    [
        format!("tick: {}", instance.tick),
        format!("position: {:.3}, {:.3}", position.x, position.y),
        format!("velocity: {:.3}, {:.3}", velocity.x, velocity.y),
        format!("is_grounded: {}", movement.is_grounded),
    ]
}

fn draw_numbers(canvas: &mut Canvas, lines: &[String], style: &TextParams) {
    let widths = lines
        .iter()
        .map(|line| measure_line_of_text(line, style.size).width + 2.0 * PADDING);
    let width = widths.fold(PANEL_WIDTH, f32::max);
    let height = lines.len() as f32 * style.line_height + 2.0 * PADDING;
    canvas.rect(Rect::new(PANEL.x, PANEL.y, width, height), PANEL_COLOR);

    let mut baseline = PANEL.y + PADDING + style.size;
    for line in lines {
        draw_line_of_text(canvas, line, PANEL.x + PADDING, baseline, style.size, WHITE);
        baseline += style.line_height;
    }
}
