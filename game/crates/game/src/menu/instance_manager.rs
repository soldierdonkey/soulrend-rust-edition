use render::canvas::Canvas;

use crate::menu::prompt::draw_prompt;
use crate::runtime::{Inputs, Key, Runtime};
use crate::state::GameState;

pub fn instance_manager(game: &mut Runtime, canvas: &mut Canvas, inputs: &Inputs) {
    let prompts = &game.params.prompts;
    draw_prompt(
        canvas,
        "Press Space to enter the instance!",
        prompts.x,
        0,
        prompts,
    );
    draw_prompt(
        canvas,
        "Press Escape to exit to the main menu!",
        prompts.x,
        1,
        prompts,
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
