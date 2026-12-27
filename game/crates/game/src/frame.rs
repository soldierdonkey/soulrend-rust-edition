//! One frame: the current state drawn on the canvas, and the canvas drawn on
//! the window. Neither needs a window, so tests and headless runs can use them.

#[cfg(test)]
mod tests;

use std::time::Instant;

use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use data::debug::{debug_frame, set_debug_frame};
use data::ui::UiAction;
use render::canvas::{Canvas, SpriteParams};
use render::color::Color;
use render::gpu::Gpu;
use render::painter::{Painter, Sprite};
use render::sprites;
use sim::rect::Rect;

use crate::frame_log::Parts;
use crate::menu::bars::draw_bars;
use crate::menu::hotbar::draw_hotbar;
use crate::menu::prompt::draw_prompt;
use crate::runtime::{Inputs, Key, Runtime, letterbox};
use crate::state::GameState;

/// What is on the canvas where nothing is drawn.
const BACKGROUND: Color = Color::from_rgba(20, 20, 25, 255);

/// What every frame is drawn with, with the sprites and the font ready. Call it
/// once in a run, after `data::assets::init`: the sprites are kept for the whole
/// run, and only this `Painter` can draw them.
pub fn new_painter(gpu: &Gpu) -> Painter {
    let painter = Painter::new(gpu);
    sprites::init(&painter);
    painter
}

/// The texture that `draw_frame` draws on. One is enough for every frame.
pub fn new_canvas(painter: &Painter) -> Sprite {
    painter.target(LOGICAL_WIDTH as u32, LOGICAL_HEIGHT as u32)
}

/// Updates the current state and draws it on `target`, from `new_canvas`.
/// `frame_time` is how long the last frame took, in seconds. At 0 no tick
/// runs. Returns the actions that a screen carried out, and how long each part
/// took.
pub fn draw_frame(
    game: &mut Runtime,
    painter: &Painter,
    target: &Sprite,
    inputs: &Inputs,
    frame_time: f32,
) -> (Vec<UiAction>, Parts) {
    set_debug_frame(inputs.is_pressed(Key::Period));
    let mut canvas = Canvas::new(painter, &target.texture, BACKGROUND);
    let drawn = draw_state(game, &mut canvas, inputs, frame_time);
    canvas.finish();
    drawn
}

/// Updates the current state and draws it. Returns what `draw_frame` does.
fn draw_state(
    game: &mut Runtime,
    canvas: &mut Canvas,
    inputs: &Inputs,
    frame_time: f32,
) -> (Vec<UiAction>, Parts) {
    let mut parts = Parts::default();
    let mut start = Instant::now();
    if let GameState::InGame(in_game_state) = &mut game.current_state {
        in_game_state.read_inputs(inputs);
        in_game_state.advance(frame_time, &game.params);
        let ticked = Instant::now();
        if inputs.is_pressed(Key::Comma) {
            game.overlay = !game.overlay;
        }
        in_game_state.draw(canvas, game.overlay, &game.params);
        let drawn = Instant::now();
        parts.ticks = ticked - start;
        parts.scene = drawn - ticked;
        start = drawn;
        if debug_frame() {
            let player = &in_game_state.instance.player;
            let movement = &player.creature.movement;
            println!(
                "Player velocity: x={}, y={}, Player position: x={}, y={}",
                movement.velocity.x, movement.velocity.y, movement.position.x, movement.position.y
            );
            println!("[Player] => {player:#?}")
        }
        let text = if in_game_state.open_screens.is_empty() {
            // Not under a screen: the inventory has the same slots
            // (docs/spec/menus.md#the-hotbar-in-play).
            let player = &in_game_state.instance.player;
            draw_hotbar(canvas, &player.inventory, &game.params);
            let refused = in_game_state.refused;
            draw_bars(canvas, &player.creature, refused, &game.params.bars);
            "Press Escape to exit the instance!"
        } else {
            "Press Escape to close the menu!"
        };
        draw_prompt(canvas, text, &game.params.prompts);
    }
    let actions = game.update_screen(canvas, inputs);
    parts.screen = start.elapsed();
    (actions, parts)
}

/// Draws the finished canvas as large as fits. What it doesn't cover keeps the
/// window's colour, which makes the black bars.
pub fn draw_canvas_on_window(window: &mut Canvas, canvas: &Sprite) {
    let (scale, offset) = letterbox(window.size());
    let dest = Rect::new(
        offset.x,
        offset.y,
        canvas.width() * scale,
        canvas.height() * scale,
    );
    window.sprite(canvas, dest, SpriteParams::default());
}
