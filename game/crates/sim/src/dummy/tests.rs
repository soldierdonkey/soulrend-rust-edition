use data::assets;
use glam::vec2;

use super::*;
use crate::player::Actions;

#[test]
fn a_new_dummy_is_as_its_start_says_with_full_hp() {
    assets::init();
    let mut params = Params::for_tests();
    params.player.attributes.max_hp = 70.0;
    params.player.stats.hp = 30.0;
    for (facing, weapon) in [(Facing::Left, None), (Facing::Right, Some("test:iron_axe"))] {
        let start = DummyStart {
            start: vec2(3.0, 5.0),
            facing,
            weapon,
        };
        let creature = Dummy::new(&start, &params).creature;
        assert_eq!(creature.name, "Dummy");
        assert_eq!(creature.actions, Actions::new());
        assert_eq!(creature.movement.position, vec2(3.0, 5.0));
        assert_eq!(creature.facing, facing);
        // The player's most, and not what the player starts with.
        assert_eq!((creature.hp, creature.max_hp), (70.0, 70.0));
        let held = weapon.map(|key| HeldWeapon::OneHand(key.to_string()));
        assert_eq!(creature.kinematics.arm_pairs[0].weapon, held);
    }
}

/// It can be drawn before its first tick.
#[test]
fn a_new_dummy_already_stands() {
    assets::init();
    for facing in [Facing::Left, Facing::Right] {
        let start = DummyStart {
            start: vec2(3.0, 5.0),
            facing,
            weapon: Some("test:iron_axe"),
        };
        let dummy = Dummy::new(&start, &Params::for_tests());
        assert!(dummy.creature.kinematics.leg_set.legs[0].upper.angle != 0.0);
        let mut again = dummy.clone();
        again.creature.stand();
        assert!(again == dummy);
    }
}
