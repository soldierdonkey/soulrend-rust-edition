use data::assets;
use data::params::Params;

use super::*;
use crate::helper::direction::Direction;
use crate::player::Actions;
use crate::step;

fn new_instance() -> Instance {
    assets::init();
    Instance::new(&Params::for_tests())
}

/// The hash's published test values.
#[test]
fn the_hash_is_fnv_1a() {
    let cases = [
        ("", 0xcbf2_9ce4_8422_2325),
        ("a", 0xaf63_dc4c_8601_ec8c),
        ("foobar", 0x8594_4171_f739_67e8),
    ];
    for (text, expected) in cases {
        let mut hash = Fnv1a::new();
        hash.write_str(text).unwrap();
        assert_eq!(hash.0, expected, "{text:?}");
    }
}

#[test]
fn equal_runs_have_equal_digests() {
    let mut actions = Actions::new();
    actions.direction = Direction::Right;
    let params = Params::for_tests();
    let run = || {
        let mut instance = new_instance();
        let start = instance.digest();
        for _ in 0..120 {
            step(&mut instance, &actions, &params);
        }
        (start, instance.digest())
    };
    let (start, end) = run();
    assert_eq!((start, end), run());
    assert_ne!(start, end);
}

#[test]
fn any_change_to_the_state_changes_the_digest() {
    type Change = fn(&mut Instance);
    let changes: [(&str, Change); 7] = [
        ("position", |i| {
            let x = &mut i.player.creature.movement.position.x;
            *x = x.next_up();
        }),
        ("the sign of a zero", |i| {
            i.player.creature.movement.velocity.x = -0.0;
        }),
        ("a limb", |i| {
            i.player.creature.kinematics.leg_set.legs[0].upper.angle += 0.001;
        }),
        ("an inventory slot", |i| i.player.inventory.hotbar[0] = None),
        ("the picked slot", |i| {
            i.player.inventory.hotbar_selected = 1
        }),
        ("the weapon in hand", |i| {
            i.player.creature.kinematics.arm_pairs[0].weapon = None;
        }),
        ("a tile", |i| {
            let tile = &mut i.environment.worlds[0].scenes[0].tiles.tiles[0][0];
            tile.update("test:grass".to_string());
        }),
    ];
    let unchanged = new_instance().digest();
    for (what, change) in changes {
        let mut instance = new_instance();
        change(&mut instance);
        assert_ne!(instance.digest(), unchanged, "{what}");
    }
}
