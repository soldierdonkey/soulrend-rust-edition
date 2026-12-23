use data::assets;
use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH, PROMPT_FONT_SIZE};
use data::debug::{debug_frame, set_debug_frame};
use glam::vec2;
use macroquad::prelude::{
    Camera2D, DrawTextureParams, FilterMode, clear_background, draw_texture_ex, next_frame,
    render_target, screen_height, screen_width, set_camera, set_default_camera,
};
use render::color::{BLACK, Color, RED, WHITE};
use render::sprites;
use render::text::draw_line_of_text;

mod config;
mod controls;
mod in_game;
mod menu;
mod runtime;
mod state;
mod tooltip;

use crate::config::window_conf;
use crate::menu::instance_creator::instance_creator;
use crate::menu::instance_manager::instance_manager;
use crate::menu::main_menu::main_menu;
use crate::runtime::{Inputs, Key, Runtime, letterbox};
use crate::state::GameState;

#[macroquad::main(window_conf)]
async fn main() {
    // Initialize the game
    let mut game = Runtime::new();

    // 1. Create the fixed 1080p canvas
    let render_target = render_target(LOGICAL_WIDTH as u32, LOGICAL_HEIGHT as u32);

    // Crucial: Set texture filtering to Nearest so your scaled images stay crispy!
    render_target.texture.set_filter(FilterMode::Nearest);

    // Create a camera mapped specifically to our render target dimensions
    let mut game_camera = Camera2D::from_display_rect(macroquad::math::Rect::new(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
    ));
    game_camera.render_target = Some(render_target.clone());

    // 3. Populate the global registry right after Macroquad starts up (GPU context is ready)

    for error in assets::init() {
        eprintln!("{error}");
    }
    sprites::init();
    assets::print_all();
    sprites::print_counts();
    sprites::dump_keys();
    assets::dump_all_diagnostics();

    loop {
        let inputs = Inputs::from_macroquad();
        set_debug_frame(inputs.is_pressed(Key::Period));
        // --- 1. DRAW GAME AT FIXED RESOLUTION ---
        // Switch rendering to our virtual canvas
        set_camera(&game_camera);

        clear_background(Color::from_rgba(20, 20, 25, 255).into());

        match &mut game.current_state {
            GameState::MainMenu => {
                main_menu(&mut game, &inputs);
            }
            GameState::InstanceManager => {
                instance_manager(&mut game, &inputs);
            }
            GameState::InstanceCreator => {
                instance_creator(&mut game, &inputs);
            }
            GameState::InGame(in_game_state) => {
                in_game_state.in_game(&inputs);
                if debug_frame() {
                    println!("[Player] => {:#?}", in_game_state.player)
                }
                // Call the method defined in states.rs
                draw_line_of_text(
                    "Press Escape to exit the instance!",
                    10.0,
                    72.0,
                    PROMPT_FONT_SIZE,
                    RED,
                );
                if inputs.is_pressed(Key::Escape) {
                    game.current_state = GameState::InstanceManager;
                }
                // game.render_screen("soulrend:inventory".to_string(), &inputs);
            }
        }
        // FPS SECTION
        // let fps = macroquad::time::get_fps();
        // draw_text(&format!("FPS: {}", fps), 10.0, 230.0, 80.0, GREEN);

        // --- 2. SCALE CANVAS TO FIT WINDOW ---
        // Switch back to the default window camera
        set_default_camera();

        clear_background(BLACK.into()); // Black bars for letterboxing

        let (scale, offset) = letterbox(vec2(screen_width(), screen_height()));

        // Draw the finished virtual frame onto the physical monitor screen
        draw_texture_ex(
            &render_target.texture,
            offset.x,
            offset.y,
            WHITE.into(),
            DrawTextureParams {
                dest_size: Some(vec2(LOGICAL_WIDTH, LOGICAL_HEIGHT) * scale),
                // Flip the Y axis because render targets are natively inverted in OpenGL
                flip_y: true,
                ..Default::default()
            },
        );

        next_frame().await
    }
}
