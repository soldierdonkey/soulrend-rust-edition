use data::debug::debug_frame;
use render::canvas::Canvas;
use render::player::draw_player;
use render::scene::draw_scene;

use crate::controls::update_controls;
use crate::runtime::Inputs;
use crate::state::InGameState;

impl InGameState {
    /// `frame_time` is how long the last frame took, in seconds.
    pub fn in_game(&mut self, canvas: &mut Canvas, inputs: &Inputs, frame_time: f32) {
        let player = &mut self.instance.player;
        if debug_frame() {
            let movement = &player.creature.movement;
            println!(
                "Player velocity: x={}, y={}, Player position: x={}, y={}",
                movement.velocity.x, movement.velocity.y, movement.position.x, movement.position.y
            );
        }
        update_controls(&mut player.actions, inputs);
        let scene = self.instance.environment.scene_of(&player.creature);
        player.move_player(&scene.tiles, frame_time);

        let movement = &player.creature.movement;
        let centre = movement.position + movement.size / 2.0;
        draw_scene(canvas, scene, centre.into());
        draw_player(canvas, player, scene, centre.into());
    }
}
