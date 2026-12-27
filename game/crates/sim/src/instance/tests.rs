use data::assets;
use data::items::HeldWeapon;
use data::params::Params;
use glam::{Vec2, vec2};

use super::*;
use crate::dummy::DummyStart;
use crate::kinematics::Facing;

#[test]
fn a_new_instance_has_a_player_in_a_scene_as_large_as_the_params_say() {
    assets::init();
    let params = Params::for_tests();
    let instance = Instance::new(&params);
    let map = &instance.scene().tiles;
    assert_eq!((map.width, map.height), params.terrain.size);
}

/// In the first two hotbar slots, and the first is picked.
#[test]
fn a_new_instances_player_holds_an_axe_and_has_a_sword() {
    assets::init();
    let player = Instance::new(&Params::for_tests()).player;
    let inventory = &player.inventory;
    let filled: Vec<_> = inventory
        .slots()
        .into_iter()
        .filter(|slot| inventory.read_slot(slot).is_some())
        .collect();
    assert_eq!(filled, [SlotBinding::Hotbar(0), SlotBinding::Hotbar(1)]);
    assert_eq!(inventory.hotbar[0].as_ref().unwrap().id, "test:iron_axe");
    assert_eq!(inventory.hotbar[1].as_ref().unwrap().id, "test:iron_sword");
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
    creature.update(&scene.tiles, 1.0 / 60.0, &params);
    assert!(creature.movement.is_grounded);
    assert!(creature.kinematics == before);
}

/// What is hit, and how a dump names it, goes by this order.
#[test]
fn the_creatures_are_the_player_and_then_the_dummies_in_order() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = Instance::new(&params);
    let places = |instance: &Instance| -> Vec<(String, f32)> {
        let place = |creature: &Creature| (creature.name.clone(), creature.movement.position.x);
        instance.creatures().map(place).collect()
    };
    assert_eq!(places(&instance), [("Player".to_string(), 8.0)]);
    for x in [18.0, 14.0] {
        let start = DummyStart {
            start: vec2(x, 18.0),
            facing: Facing::Left,
            weapon: None,
            swings_every: None,
        };
        instance.dummies.push(Dummy::new(&start, &params));
    }
    let expected = [("Player", 8.0), ("Dummy", 18.0), ("Dummy", 14.0)];
    assert_eq!(
        places(&instance),
        expected.map(|(name, x)| (name.to_string(), x))
    );
}
