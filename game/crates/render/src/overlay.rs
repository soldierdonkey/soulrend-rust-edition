//! The debug overlay: what the simulation knows, drawn over what it looks like
//! (docs/spec/debug-tools.md#the-overlay). It only reads the instance.

#[cfg(test)]
mod tests;

use data::consts::TILE_SIZE;
use data::params::{Params, TextParams};
use glam::{Vec2, vec2};
use sim::balance::BalanceState;
use sim::combat::EdgePlace;
use sim::creature::Creature;
use sim::instance::Instance;
use sim::kinematics::{Drawn, Part};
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
const PUSH_COLOR: Color = Color::from_rgba(64, 128, 255, 255);
const SWEPT_COLOR: Color = Color::from_rgba(255, 0, 255, 255);
const HIT_COLOR: Color = Color::from_rgba(255, 0, 0, 255);
const PANEL_COLOR: Color = Color::from_rgba(0, 0, 0, 160);

/// The thickness of every line, in canvas pixels.
const LINE: f32 = 2.0;
/// In seconds. The velocity line ends where the body would be after this long
/// at its present speed, and the push's line where the push alone would take it.
const VELOCITY_LINE_TIME: f32 = 0.2;

/// The top-left corner of the panel that holds the numbers, in canvas pixels:
/// under the prompt of play.
const PANEL: Vec2 = Vec2::new(0.0, 96.0);
/// The panel's least width, so that it keeps still while the numbers change. A line
/// that is longer makes it wider.
const PANEL_WIDTH: f32 = 448.0;
/// The numbers are this much smaller than other text, so that the panel stays clear of
/// the bodies in the test scenes.
const TEXT_SCALE: f32 = 0.5;
/// From the panel's edge to the text. The prompt starts as far in.
const PADDING: f32 = 10.0;

/// Draws the solid tiles near each creature in the player's scene, its hitbox, its
/// velocity and its push, what its strike has swept and hit, and the numbers of all of them,
/// what a parry met among them.
/// `shown` are the instance's creatures, in its order, as `draw_creature` drew them
/// in the same view: the hitboxes, their lines and the parts that were hit are drawn
/// there, and everything else is from the last tick.
pub fn draw_overlay(
    canvas: &mut Canvas,
    instance: &Instance,
    shown: &[Creature],
    central_coordinates: (f32, f32),
    params: &Params,
) {
    let map = &instance.scene().tiles;
    let corner = view_corner(map, central_coordinates);
    let creatures: Vec<(&Creature, &Creature)> = instance
        .creatures()
        .zip(shown)
        .filter(|(current, _)| current.shares_scene(&instance.player.creature))
        .collect();
    // All the tiles first, so that none is over a hitbox.
    for (current, _) in &creatures {
        outline_tiles(canvas, map, corner, current, params.movement.skin);
    }
    // The player last, as it is drawn.
    for (current, shown) in creatures.iter().rev() {
        outline_body(canvas, corner, current, shown);
    }
    let moves = || {
        let current = creatures.iter().map(|(current, _)| current);
        current.filter_map(|current| current.current_move.as_ref())
    };
    for current in moves() {
        draw_swept(canvas, corner, &current.swept);
    }
    for hit in moves().flat_map(|current| &current.hits) {
        // Only a creature in the same scene can be hit.
        let Some(target) = shown.get(hit.creature) else {
            continue;
        };
        let origin = to_canvas(target.movement.position, corner);
        for drawn in target.parts() {
            if let Drawn::Part(part) = drawn
                && part.which == hit.part
            {
                outline_part(canvas, origin, &part);
            }
        }
    }
    draw_numbers(canvas, &numbers(instance), &params.text);
}

fn outline_tiles(canvas: &mut Canvas, map: &SceneMap, corner: Vec2, current: &Creature, skin: f32) {
    let hitbox = current.movement.hitbox();
    for checking_x in [true, false] {
        for tile in map.solid_tiles_near(hitbox, checking_x, skin) {
            outline(canvas, on_canvas(tile, corner), TILE_COLOR);
        }
    }
}

/// The hitbox, the velocity from its middle, and the push under that.
fn outline_body(canvas: &mut Canvas, corner: Vec2, current: &Creature, shown: &Creature) {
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
    let push = vec2(current.balance.push, 0.0) * VELOCITY_LINE_TIME * TILE_SIZE;
    let under = middle + vec2(0.0, LINE);
    canvas.line(under, under + push, LINE, PUSH_COLOR);
}

/// The weapon's edge where each tick left it, and the way of its two ends from each
/// place to the next, which is what the hits go by.
fn draw_swept(canvas: &mut Canvas, corner: Vec2, swept: &[EdgePlace]) {
    let mut line = |from, to| {
        let (from, to) = (to_canvas(from, corner), to_canvas(to, corner));
        canvas.line(from, to, LINE, SWEPT_COLOR);
    };
    for place in swept {
        let [near, far] = place.ends();
        line(near, far);
    }
    for places in swept.windows(2) {
        let way: Vec<[Vec2; 2]> = places[0]
            .way(&places[1])
            .map(|place| place.ends())
            .collect();
        for step in way.windows(2) {
            line(step[0][0], step[1][0]);
            line(step[0][1], step[1][1]);
        }
    }
}

/// Inside the part's edges, and turned with it. `origin` is the corner of its
/// creature's hitbox on the canvas.
fn outline_part(canvas: &mut Canvas, origin: Vec2, part: &Part) {
    let centre = origin + part.centre * TILE_SIZE;
    let half = part.size * TILE_SIZE / 2.0;
    let middle = half - LINE / 2.0;
    let turn = Vec2::from_angle(part.angle);
    let at = |x, y| centre + turn.rotate(vec2(x, y));
    for side in [-1.0, 1.0] {
        let (x, y) = (side * middle.x, side * middle.y);
        canvas.line(at(-half.x, y), at(half.x, y), LINE, HIT_COLOR);
        canvas.line(at(x, -half.y), at(x, half.y), LINE, HIT_COLOR);
    }
}

/// A box on the map, in canvas pixels. Its corner is rounded, as a tile's and
/// a body's are.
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

/// Named as in a state dump, which has the exact numbers. The player's come first,
/// under the tick. Then come those of each other creature in its scene, under its
/// name. `hp` and the state of balance share a line, so that the panel ends above the
/// bodies.
fn numbers(instance: &Instance) -> Vec<String> {
    let player = &instance.player.creature;
    let left =
        |creature: &Creature| format!("hp: {:.1}, stamina: {:.1}", creature.hp, creature.stamina);
    let mut lines = vec![format!("tick: {}, {}", instance.tick, left(player))];
    lines.extend(numbers_of(player));
    for creature in instance.creatures().skip(1) {
        if creature.shares_scene(player) {
            lines.push(format!("{}, {}", creature.name, left(creature)));
            lines.extend(numbers_of(creature));
        }
    }
    lines
}

fn numbers_of(creature: &Creature) -> [String; 4] {
    let movement = &creature.movement;
    let (position, velocity) = (movement.position, movement.velocity);
    // Without its key, which would make the panel wider than half the canvas.
    let current = creature.current_move.as_ref();
    let current = current.map_or("none".to_string(), |current| {
        // Of a parry, what the last strike that met it came to.
        let parry = match current.met.last() {
            Some(met) => format!(", {:?}", met.result),
            None if current.is_parried => ", is parried".to_string(),
            None => String::new(),
        };
        format!("{:?} {}{parry}", current.phase(), current.tick)
    });
    let state = match creature.balance.state {
        BalanceState::Steady => "Steady".to_string(),
        BalanceState::Perturbed => "Perturbed".to_string(),
        BalanceState::Stumbling { left } => format!("Stumbling {left}"),
        BalanceState::Falling { left } => format!("Falling {left}"),
        BalanceState::GettingUp { left } => format!("Getting up {left}"),
    };
    [
        format!("position: {:.3}, {:.3}", position.x, position.y),
        format!("velocity: {:.3}, {:.3}", velocity.x, velocity.y),
        format!("push: {:.3}, {state}", creature.balance.push),
        format!("move: {current}"),
    ]
}

fn draw_numbers(canvas: &mut Canvas, lines: &[String], style: &TextParams) {
    let (size, line_height) = (style.size * TEXT_SCALE, style.line_height * TEXT_SCALE);
    let widths = lines
        .iter()
        .map(|line| measure_line_of_text(line, size).width + 2.0 * PADDING);
    let width = widths.fold(PANEL_WIDTH, f32::max);
    let height = lines.len() as f32 * line_height + 2.0 * PADDING;
    canvas.rect(Rect::new(PANEL.x, PANEL.y, width, height), PANEL_COLOR);

    let mut baseline = PANEL.y + PADDING + size;
    for line in lines {
        draw_line_of_text(canvas, line, PANEL.x + PADDING, baseline, size, WHITE);
        baseline += line_height;
    }
}
