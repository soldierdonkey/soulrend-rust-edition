use data::consts::PROMPT_FONT_SIZE;
use render::canvas::Canvas;
use render::color::RED;
use render::text::draw_line_of_text;
use sim::item::Item;
use sim::scene::Scene;
use sim::world::World;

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
        // Initialize the inner state data when transitioning
        let mut in_game_state = InGameState::new();
        in_game_state.player.creature.world = 0; // Set to the first world
        in_game_state.player.creature.scene = 0; // Set to the first scene
        in_game_state.environment.worlds.push(World::new());
        in_game_state.environment.worlds[0].add_scene(Scene::new(
            "first_scene".to_string(),
            "First Scene".to_string(),
            "This is the first scene.".to_string(),
            (100, 50),
        ));
        in_game_state.player.inventory.armor[0] = Some(Item::new("test:iron_axe".to_string()));
        // println!("Created instance: {:?}", in_game_state.environment.worlds[0].scenes[0].tiles.tiles);
        game.current_state = GameState::InGame(in_game_state);
    }
    if inputs.is_pressed(Key::Escape) {
        // Initialize the inner state data when transitioning
        game.current_state = GameState::InstanceManager;
    }
}
