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
use crate::menu::instance_creator::instance_creator;
use crate::menu::instance_manager::instance_manager;
use crate::menu::main_menu::main_menu;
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
/// runs. Returns how long each part took.
pub fn draw_frame(
    game: &mut Runtime,
    painter: &Painter,
    target: &Sprite,
    inputs: &Inputs,
    frame_time: f32,
) -> Parts {
    set_debug_frame(inputs.is_pressed(Key::Period));
    let mut canvas = Canvas::new(painter, &target.texture, BACKGROUND);
    let (_, parts) = draw_state(game, &mut canvas, inputs, frame_time);
    canvas.finish();
    parts
}

/// Draws the screen with this key on `target`: opened over play if that is the
/// current state, and by itself if not. No time passes. Returns the actions that
/// it carried out.
pub fn draw_screen(
    game: &mut Runtime,
    painter: &Painter,
    target: &Sprite,
    screen: &str,
    inputs: &Inputs,
) -> Vec<UiAction> {
    set_debug_frame(inputs.is_pressed(Key::Period));
    let mut canvas = Canvas::new(painter, &target.texture, BACKGROUND);
    let actions = if let GameState::InGame(in_game_state) = &mut game.current_state {
        in_game_state.open_screen = Some(screen.to_string());
        draw_state(game, &mut canvas, inputs, 0.0).0
    } else {
        game.render_screen(&mut canvas, screen.to_string(), inputs)
    };
    canvas.finish();
    actions
}

/// Updates the current state and draws it. Returns the actions that a screen open
/// over play carried out, and how long each part took.
fn draw_state(
    game: &mut Runtime,
    canvas: &mut Canvas,
    inputs: &Inputs,
    frame_time: f32,
) -> (Vec<UiAction>, Parts) {
    let start = Instant::now();
    match &mut game.current_state {
        GameState::MainMenu => {
            main_menu(game, canvas, inputs);
        }
        GameState::InstanceManager => {
            instance_manager(game, canvas, inputs);
        }
        GameState::InstanceCreator => {
            instance_creator(game, canvas, inputs);
        }
        GameState::InGame(in_game_state) => {
            in_game_state.read_inputs(inputs);
            in_game_state.advance(frame_time, &game.params);
            let ticked = Instant::now();
            if inputs.is_pressed(Key::Comma) {
                game.overlay = !game.overlay;
            }
            in_game_state.draw(canvas, game.overlay, &game.params);
            let drawn = Instant::now();
            if debug_frame() {
                let player = &in_game_state.instance.player;
                let movement = &player.creature.movement;
                println!(
                    "Player velocity: x={}, y={}, Player position: x={}, y={}",
                    movement.velocity.x,
                    movement.velocity.y,
                    movement.position.x,
                    movement.position.y
                );
                println!("[Player] => {player:#?}")
            }
            let prompts = &game.params.prompts;
            let open_screen = in_game_state.open_screen.clone();
            let screen_was_open = open_screen.is_some();
            let text = if screen_was_open {
                "Press Escape to close the menu!"
            } else {
                "Press Escape to exit the instance!"
            };
            draw_prompt(canvas, text, prompts.play_x, 0, prompts);
            // Before Escape, so that a click in the same frame still counts.
            let actions = open_screen.map(|screen| game.render_screen(canvas, screen, inputs));
            if inputs.is_pressed(Key::Escape) {
                game.escape(screen_was_open);
            }
            let parts = Parts {
                ticks: ticked - start,
                scene: drawn - ticked,
                screen: drawn.elapsed(),
            };
            return (actions.unwrap_or_default(), parts);
        }
    }
    // A menu updates and draws in one call.
    let parts = Parts {
        screen: start.elapsed(),
        ..Parts::default()
    };
    (vec![], parts)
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
