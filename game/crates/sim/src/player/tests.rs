use data::assets;
use data::items::{HeldWeapon, ItemType};
use data::params::{AttributeParams, Params, PlayerParams, StatParams};
use glam::Vec2;

use super::*;
use crate::balance::BalanceState;
use crate::helper::direction::Direction;
use crate::item::Item;
use crate::movement::Walk;
use crate::scene::Scene;
use crate::test_scenes;

#[test]
fn a_new_player_is_two_blocks_wide_and_four_tall() {
    assets::init();
    let player = Player::new(&Params::for_tests());
    assert_eq!(player.creature.movement.size, Vec2::new(2.0, 4.0));
}

/// In the instance creator's scene, with the game's own params: `player.start`
/// has to fit `terrain`. A body that starts inside solid tiles is moved out of
/// them in its first step.
#[test]
fn a_new_player_starts_on_the_ground_and_not_in_it() {
    const DT: f32 = 1.0 / 60.0;
    assets::init();
    let params = Params::embedded().unwrap();
    let map = Scene::new("a".into(), "b".into(), "c".into(), &params.terrain).tiles;
    for direction in [Direction::None, Direction::Right, Direction::Left] {
        let mut player = Player::new(&params);
        let start = player.creature.movement.position;
        let walks = !matches!(direction, Direction::None);
        player.creature.actions.direction = direction;
        player.creature.update(&map, DT, &params);
        let movement = &player.creature.movement;
        assert!(movement.is_grounded, "`player.start` isn't on the ground");
        assert_eq!(movement.velocity.x != 0.0, walks);
        let expected = Vec2::new(start.x + movement.velocity.x * DT, start.y);
        assert_eq!(
            movement.position, expected,
            "`player.start` is in the ground"
        );
    }
}

/// Posing the creature's limbs leaves its movement alone.
#[test]
fn moving_the_player_moves_only_as_movement_does() {
    assets::init();
    let map = test_scenes::get("flat").unwrap().map();
    let params = Params::for_tests();
    let mut player = Player::new(&params);
    player.creature.movement.position = Vec2::new(8.0, 10.0);
    let mut movement = player.creature.movement.clone();

    // (direction, vertical, steps)
    let script = [
        (Direction::None, Direction::None, 40),
        (Direction::Right, Direction::None, 40),
        (Direction::Right, Direction::Up, 30),
        (Direction::Left, Direction::None, 40),
        (Direction::None, Direction::None, 30),
        (Direction::None, Direction::Up, 60),
    ];
    let mut jumped = false;
    for (direction, vertical, steps) in script {
        player.creature.actions.direction = direction;
        player.creature.actions.vertical = vertical;
        for _ in 0..steps {
            player.creature.update(&map, 1.0 / 60.0, &params);
            movement.update(
                &player.creature.actions,
                &map,
                1.0 / 60.0,
                &params.movement,
                Walk::Free(1.0),
                0.0,
            );
            let moved = &player.creature.movement;
            assert_eq!(moved.position, movement.position);
            assert_eq!(moved.velocity, movement.velocity);
            assert_eq!(moved.is_grounded, movement.is_grounded);
            jumped |= movement.velocity.y < 0.0;
        }
    }
    assert!(jumped && movement.position.x != 8.0, "the script moves it");
}

#[test]
fn every_slot_holds_its_own_item() {
    let mut inventory = Inventory::new();
    let slots = inventory.slots();
    assert_eq!(slots.len(), 4 + 9 + 18 + 1);
    let item = |index: usize| Some(Item::new(index.to_string()));
    for (index, slot) in slots.iter().enumerate() {
        inventory.set_slot(slot, item(index));
    }
    for (index, slot) in slots.iter().enumerate() {
        assert_eq!(inventory.read_slot(slot), &item(index), "{slot:?}");
    }
}

const AXE: &str = "test:iron_axe";

fn axe() -> Option<Item> {
    Some(Item::new(AXE.to_string()))
}

fn in_hand(player: &Player) -> Option<&HeldWeapon> {
    player.creature.kinematics.arm_pairs[0].weapon.as_ref()
}

#[test]
fn a_pick_puts_what_is_in_its_slot_in_the_hand() {
    assets::init();
    let mut player = Player::new(&Params::for_tests());
    player.set_slot(&SlotBinding::Hotbar(1), axe());
    assert_eq!(in_hand(&player), None, "slot 0 is picked");
    let held = HeldWeapon::OneHand(AXE.to_string());
    for (pick, expected) in [
        (Some(1), Some(&held)),
        // It stays there with nothing picked.
        (None, Some(&held)),
        (Some(0), None),
        (Some(1), Some(&held)),
        (Some(2), None),
    ] {
        player.creature.actions.pick = pick;
        player.take_in_hand();
        assert_eq!(in_hand(&player), expected, "{pick:?}");
    }
}

/// With no tick in between.
#[test]
fn only_a_change_to_the_picked_slot_changes_the_hand() {
    use SlotBinding::{Hotbar, Mouse};
    assets::init();
    let mut player = Player::new(&Params::for_tests());
    player.set_slot(&Hotbar(3), axe());
    player.swap_slots((&Hotbar(3), &Mouse));
    player.swap_slots((&Hotbar(4), &Mouse));
    assert_eq!(in_hand(&player), None);
    player.swap_slots((&Hotbar(0), &Hotbar(4)));
    assert!(in_hand(&player).is_some());
    player.swap_slots((&Hotbar(5), &Hotbar(6)));
    assert!(in_hand(&player).is_some());
    player.swap_slots((&Hotbar(0), &Mouse));
    assert_eq!(in_hand(&player), None);
    player.set_slot(&Hotbar(0), axe());
    assert!(in_hand(&player).is_some());
    player.set_slot(&Hotbar(0), None);
    assert_eq!(in_hand(&player), None);
}

/// A tick with these actions, in `flat`.
fn tick(player: &mut Player, actions: Actions) {
    let map = test_scenes::get("flat").unwrap().map();
    player.creature.actions = actions;
    player.take_in_hand();
    player
        .creature
        .update(&map, 1.0 / 60.0, &Params::for_tests());
}

/// With an axe in the first hotbar slot, and the rest empty.
fn armed_player() -> Player {
    assets::init();
    let mut player = Player::new(&Params::for_tests());
    player.set_slot(&SlotBinding::Hotbar(0), axe());
    player
}

/// Until the move has had its last tick, which is one that it is in.
#[test]
fn a_move_keeps_its_weapon_and_drops_picks() {
    use SlotBinding::{Hotbar, Mouse};
    let strike = Actions {
        strike: true,
        ..Actions::new()
    };
    let pick = |slot| Actions {
        pick: Some(slot),
        ..Actions::new()
    };
    let mut player = armed_player();
    tick(&mut player, strike.clone());
    // The axe goes to another slot under it.
    player.swap_slots((&Hotbar(0), &Mouse));
    let mut ticks = 1;
    while player.creature.is_in_a_move() {
        assert!(in_hand(&player).is_some(), "{ticks}");
        tick(&mut player, pick(5));
        assert_eq!(player.inventory.hotbar_selected, 0, "{ticks}");
        ticks += 1;
        assert!(ticks < 1000);
    }
    assert!(ticks > 1);
    // Its last tick is done, and the hand is right with the next.
    assert!(in_hand(&player).is_some());
    let mut picked = player.clone();
    tick(&mut picked, pick(5));
    assert_eq!(in_hand(&picked), None);
    assert_eq!(picked.inventory.hotbar_selected, 5);
    // Or at once with a swap.
    player.swap_slots((&Hotbar(0), &Mouse));
    player.swap_slots((&Hotbar(0), &Mouse));
    assert_eq!(in_hand(&player), None);
    // And then there is nothing to strike with.
    tick(&mut player, strike);
    assert_eq!(player.creature.current_move, None);
}

/// As in a move: the pick is dropped, and a slot that changes meanwhile counts after.
#[test]
fn a_creature_off_its_balance_keeps_its_weapon_and_drops_picks() {
    use SlotBinding::{Hotbar, Mouse};
    for state in [
        BalanceState::Stumbling { left: 3 },
        BalanceState::Falling { left: 3 },
        BalanceState::GettingUp { left: 3 },
    ] {
        let mut player = armed_player();
        player.creature.balance.state = state;
        let pick = Actions {
            pick: Some(5),
            ..Actions::new()
        };
        tick(&mut player, pick);
        assert_eq!(player.inventory.hotbar_selected, 0);
        player.swap_slots((&Hotbar(0), &Mouse));
        assert!(in_hand(&player).is_some());
        player.creature.balance.state = BalanceState::Steady;
        tick(&mut player, Actions::new());
        assert_eq!(in_hand(&player), None);
    }
}

#[test]
fn a_pick_comes_before_a_strike_in_the_same_tick() {
    let pick_and_strike = |slot| Actions {
        pick: Some(slot),
        strike: true,
        ..Actions::new()
    };
    let mut player = armed_player();
    tick(&mut player, pick_and_strike(1));
    assert_eq!(player.creature.current_move, None, "an empty hand");
    tick(&mut player, pick_and_strike(0));
    assert!(player.creature.current_move.is_some());
}

/// Every item in the assets is a weapon, and a test can't add another.
#[test]
fn only_a_weapon_is_held() {
    assets::init();
    let axe = &assets::items::get(AXE).unwrap().item_type;
    let held = HeldWeapon::OneHand(AXE.to_string());
    assert_eq!(as_weapon(AXE, axe), Some(held));
    assert_eq!(as_weapon("a:stone", &ItemType::Material), None);
}

#[test]
#[should_panic(expected = "Could not find items blueprint 'test:missing'")]
fn an_item_that_isnt_registered_panics_when_it_is_picked() {
    assets::init();
    let mut player = Player::new(&Params::for_tests());
    let missing = Item::new("test:missing".to_string());
    player.set_slot(&SlotBinding::Hotbar(0), Some(missing));
}

/// Each number is another one, so that none can stand in for another.
#[test]
fn a_new_player_has_what_the_params_say() {
    assets::init();
    let mut params = Params::for_tests();
    params.movement.friction = 1.0;
    params.player = PlayerParams {
        start: (2.0, 3.0),
        attributes: AttributeParams {
            max_hp: 4.0,
            max_mp: 5.0,
            max_stamina: 6.0,
            stamina_regen: 7.0,
        },
        stats: StatParams {
            hp: 8.0,
            mp: 9.0,
            stamina: 10.0,
        },
    };
    let player = Player::new(&params);
    let movement = &player.creature.movement;
    assert_eq!(movement.friction, 1.0);
    assert_eq!(movement.position, Vec2::new(2.0, 3.0));
    let creature = &player.creature;
    assert_eq!(creature.name, "Player");
    assert_eq!((creature.hp, creature.max_hp), (8.0, 4.0));
    let attributes = player.attributes;
    assert_eq!(attributes.max_mp, 5.0);
    assert_eq!(attributes.max_stamina, 6.0);
    assert_eq!(attributes.stamina_regen, 7.0);
    let stats = player.stats;
    assert_eq!((stats.mp, stats.stamina), (9.0, 10.0));
}
