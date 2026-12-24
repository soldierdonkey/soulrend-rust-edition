use data::consts::PROMPT_FONT_SIZE;
use render::canvas::Canvas;
use render::color::RED;
use render::text::draw_line_of_text;
use sim::instance::Instance;

use crate::runtime::{Inputs, Key, Runtime};
use crate::state::{GameState, InGameState};

pub fn instance_creator(game: &mut Runtime, canvas: &mut Canvas, inputs: &Inputs) {
    draw_line_of_text(
        canvas,
        "Press Space to create an instance!",
        0.0,
        72.0,
        PROMPT_FONT_SIZE,
        RED,
    );
    draw_line_of_text(
        canvas,
        "Press Escape to exit to the manager!",
        0.0,
        152.0,
        PROMPT_FONT_SIZE,
        RED,
    );
    if inputs.is_pressed(Key::Space) {
        game.current_state = GameState::InGame(InGameState::new(Instance::new()));
    }
    if inputs.is_pressed(Key::Escape) {
        // Initialize the inner state data when transitioning
        game.current_state = GameState::InstanceManager;
    }
}
