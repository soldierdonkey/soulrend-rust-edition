//! One frame: the current state drawn on the canvas, and the canvas drawn on
//! the window. Neither needs a window, so tests and headless runs can use them.

#[cfg(test)]
mod tests;

use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH, PROMPT_FONT_SIZE};
use data::debug::{debug_frame, set_debug_frame};
use render::canvas::{Canvas, SpriteParams};
use render::color::{Color, RED};
use render::gpu::Gpu;
use render::painter::{Painter, Sprite};
use render::sprites;
use render::text::draw_line_of_text;
use sim::rect::Rect;

use crate::menu::instance_creator::instance_creator;
use crate::menu::instance_manager::instance_manager;
use crate::menu::main_menu::main_menu;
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
/// runs.
pub fn draw_frame(
    game: &mut Runtime,
    painter: &Painter,
    target: &Sprite,
    inputs: &Inputs,
    frame_time: f32,
) {
    set_debug_frame(inputs.is_pressed(Key::Period));
    let mut canvas = Canvas::new(painter, &target.texture, BACKGROUND);
    match &mut game.current_state {
        GameState::MainMenu => {
            main_menu(game, &mut canvas, inputs);
        }
        GameState::InstanceManager => {
            instance_manager(game, &mut canvas, inputs);
        }
        GameState::InstanceCreator => {
            instance_creator(game, &mut canvas, inputs);
        }
        GameState::InGame(in_game_state) => {
            in_game_state.read_inputs(inputs);
            in_game_state.advance(frame_time);
            in_game_state.draw(&mut canvas);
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
            draw_line_of_text(
                &mut canvas,
                "Press Escape to exit the instance!",
                10.0,
                72.0,
                PROMPT_FONT_SIZE,
                RED,
            );
            if inputs.is_pressed(Key::Escape) {
                game.current_state = GameState::InstanceManager;
            }
            // game.render_screen(&mut canvas, "soulrend:inventory".to_string(), inputs);
        }
    }
    canvas.finish();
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
