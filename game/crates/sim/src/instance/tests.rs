use data::assets;
use data::items::HeldWeapon;
use data::params::Params;
use glam::Vec2;

use super::*;
use crate::player::Actions;

#[test]
fn a_new_instance_has_a_player_in_a_scene_of_100_by_50() {
    assets::init();
    let instance = Instance::new(&Params::for_tests());
    let map = &instance.scene().tiles;
    assert_eq!((map.width, map.height), (100, 50));
}

/// In the first hotbar slot, which is picked.
#[test]
fn a_new_instances_player_holds_an_axe_and_has_nothing_else() {
    assets::init();
    let player = Instance::new(&Params::for_tests()).player;
    let inventory = &player.inventory;
    let filled: Vec<_> = inventory
        .slots()
        .into_iter()
        .filter(|slot| inventory.read_slot(slot).is_some())
        .collect();
    assert_eq!(filled, [SlotBinding::Hotbar(0)]);
    assert_eq!(inventory.hotbar[0].as_ref().unwrap().id, "test:iron_axe");
    assert_eq!(inventory.hotbar_selected, 0);
    let held = HeldWeapon::OneHand("test:iron_axe".to_string());
    let hands = &player.creature.kinematics.arm_pairs[0];
    assert_eq!(hands.weapon, Some(held));
}

/// It can be drawn before its first step, so it has to look as it does after
/// one of standing still.
#[test]
fn a_new_instances_player_already_stands() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = Instance::new(&params);
    let before = instance.player.creature.kinematics.clone();
    let foot = &before.leg_set.legs[0];
    assert!(foot.lower.end(foot.upper.end(Vec2::ZERO)).x.abs() < 1e-4);
    assert!(foot.upper.angle != 0.0, "the knee is bent");

    let scene = instance.environment.scene_of(&instance.player.creature);
    let creature = &mut instance.player.creature;
    creature.update(&Actions::new(), &scene.tiles, 1.0 / 60.0, &params);
    assert!(creature.movement.is_grounded);
    assert!(creature.kinematics == before);
}
