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
        if debug_frame() {
            // println!("{:?}", &self.environment.worlds[self.player.world].scenes[self.player.scene].tiles);
            println!(
                "Player velocity: x={}, y={}, Player position: x={}, y={}",
                self.player.creature.movement.velocity.x,
                self.player.creature.movement.velocity.y,
                self.player.creature.movement.position.x,
                self.player.creature.movement.position.y
            );
        }
        update_controls(&mut self.player.actions, inputs);
        self.player.move_player(
            &self.environment.worlds[self.player.creature.world].scenes[self.player.creature.scene]
                .tiles,
            frame_time,
        );
        // println!("Player position: x={}, y={}", self.player.movement.position.x, self.player.movement.position.y);
        let camera_center_x =
            self.player.creature.movement.position.x + (self.player.creature.movement.size.x / 2.0);
        let camera_center_y =
            self.player.creature.movement.position.y + (self.player.creature.movement.size.y / 2.0);

        let scene =
            &self.environment.worlds[self.player.creature.world].scenes[self.player.creature.scene];
        draw_scene(canvas, scene, (camera_center_x, camera_center_y));
        draw_player(
            &self.player,
            (camera_center_x, camera_center_y),
            scene.tiles.width as usize,
            scene.tiles.height as usize,
        );
        // self.player.creature.kinematics.update(frame_time);
    }
}
