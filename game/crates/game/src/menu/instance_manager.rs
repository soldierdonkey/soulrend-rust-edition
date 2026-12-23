use data::consts::PROMPT_FONT_SIZE;
use macroquad::prelude::*;
use render::text::draw_line_of_text;

use crate::runtime::{Inputs, Key, Runtime};
use crate::state::GameState;

pub fn instance_manager(game: &mut Runtime, inputs: &Inputs) {
    draw_line_of_text(
        "Press Space to enter the instance!",
        0.0,
        72.0,
        PROMPT_FONT_SIZE,
        RED,
    );
    draw_line_of_text(
        "Press Escape to exit to the main menu!",
        0.0,
        152.0,
        PROMPT_FONT_SIZE,
        RED,
    );
    if inputs.is_pressed(Key::Space) {
        // Initialize the inner state data when transitioning
        game.current_state = GameState::InstanceCreator;
    }
    if inputs.is_pressed(Key::Escape) {
        // Initialize the inner state data when transitioning
        game.current_state = GameState::MainMenu;
    }
}
