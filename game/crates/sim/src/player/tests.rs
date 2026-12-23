use data::assets;
use glam::Vec2;

use super::*;

#[test]
fn a_new_player_is_half_a_block_wide_and_one_tall() {
    assets::init();
    let player = Player::new();
    assert_eq!(player.creature.movement.size, Vec2::new(0.5, 1.0));
}
