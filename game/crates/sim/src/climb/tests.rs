use std::sync::LazyLock;

use data::assets;
use data::items::HeldWeapon;
use data::params::Params;

use super::*;
use crate::balance::{Balance, Stability};
use crate::creature::Creature;
use crate::helper::direction::Direction;
use crate::kinematics::{BodyPart, Drawn, LimbPart, Turn};
use crate::player::{Actions, Player};
use crate::test_scenes;

const DT: f32 = 1.0 / 60.0;
static PARAMS: LazyLock<Params> = LazyLock::new(Params::for_tests);
const SIDES: [Facing; 2] = [Facing::Right, Facing::Left];

/// `flat`, whose ground is row 16, moved down so that there is room above for a ledge.
const GROUND: usize = 30;

/// Level ground with these columns raised by so many blocks from the 20th on, or the mirror
/// image of that.
fn ledges(heights: &[usize], side: Facing) -> SceneMap {
    assets::init();
    let mut map = SceneMap::new(40, 34);
    for (y, row) in map.tiles.iter_mut().enumerate() {
        for x in 0..40 {
            let height = if x < 20 {
                0
            } else {
                heights.get(x - 20).or(heights.last()).copied().unwrap()
            };
            if y >= GROUND - height {
                let at = match side {
                    Facing::Right => x,
                    Facing::Left => 39 - x,
                };
                row[at].update("test:grass".to_string());
            }
        }
    }
    map
}

fn fill(map: &mut SceneMap, x: usize, y: usize) {
    map.tiles[y][x].update("test:grass".to_string());
}

fn way(side: Facing) -> Direction {
    match side {
        Facing::Right => Direction::Right,
        Facing::Left => Direction::Left,
    }
}

/// The player on the ground, with this much between it and the ledge.
fn beside(gap: f32, side: Facing) -> Creature {
    let mut creature = Player::new(&PARAMS).creature;
    let size = creature.movement.size;
    let x = match side {
        Facing::Right => 20.0 - gap - size.x,
        Facing::Left => 20.0 + gap,
    };
    creature.movement.position = vec2(x, GROUND as f32 - size.y);
    creature.movement.is_grounded = true;
    creature.face(side);
    creature
}

fn tick(creature: &mut Creature, map: &SceneMap, actions: &Actions) {
    creature.actions = actions.clone();
    creature.update(map, DT, &PARAMS);
    creature.settle(&[], &[], 0, false, map, &PARAMS);
    let hitbox = creature.movement.hitbox();
    assert!(map.is_clear(hitbox.shrunk(0.021)), "{hitbox:?}");
}

fn state(creature: &Creature) -> Option<HoldState> {
    creature.hold.map(|hold| hold.state())
}

fn grab() -> Actions {
    Actions {
        grab: true,
        ..Actions::new()
    }
}

/// W pressed, with left Shift held.
fn go_up() -> Actions {
    Actions {
        jump: true,
        ..grab()
    }
}

/// A jump at the ledge with these held, until it hangs or is on the ground again.
fn jump_at(creature: &mut Creature, map: &SceneMap, held: &Actions) {
    let press = Actions {
        jump: true,
        ..held.clone()
    };
    tick(creature, map, &press);
    for _ in 0..90 {
        if creature.hold.is_some() || creature.movement.is_grounded {
            return;
        }
        tick(creature, map, held);
    }
    panic!("it neither hangs nor lands");
}

/// The player hanging from a ledge of 7 blocks, for long enough to be still.
fn hanging(side: Facing) -> (Creature, SceneMap) {
    let map = ledges(&[7], side);
    let mut creature = beside(1.0, side);
    let held = Actions {
        direction: way(side),
        ..grab()
    };
    jump_at(&mut creature, &map, &held);
    for _ in 0..20 {
        tick(&mut creature, &map, &grab());
        assert_eq!(state(&creature), Some(HoldState::Hanging));
    }
    (creature, map)
}

/// The same with the climb begun, and this many of its ticks done.
fn climbing(side: Facing, ticks: usize) -> (Creature, SceneMap) {
    let (mut creature, map) = hanging(side);
    tick(&mut creature, &map, &go_up());
    for _ in 1..ticks {
        tick(&mut creature, &map, &Actions::new());
    }
    assert!(matches!(state(&creature), Some(HoldState::Climbing { .. })));
    (creature, map)
}

#[test]
fn ledges_of_six_to_eight_blocks_are_climbed_and_one_of_nine_isnt() {
    for side in SIDES {
        for height in 6..=9 {
            let map = ledges(&[height], side);
            // Right beside it, and out of a run.
            for gap in [0.0, 0.3, 1.0, 2.5, 4.0] {
                let mut creature = beside(gap, side);
                let held = Actions {
                    direction: way(side),
                    ..grab()
                };
                jump_at(&mut creature, &map, &held);
                let what = format!("{side:?} {height} {gap}");
                if height == 9 {
                    assert!(creature.movement.is_grounded, "{what}");
                    assert_eq!(creature.movement.position.y, GROUND as f32 - 4.0);
                    continue;
                }
                assert_eq!(state(&creature), Some(HoldState::Hanging), "{what}");
                assert_eq!(creature.movement.velocity, Vec2::ZERO);
                tick(&mut creature, &map, &go_up());
                for left in (1..30).rev() {
                    let expected = HoldState::Climbing { left };
                    assert_eq!(state(&creature), Some(expected), "{what}");
                    assert!(!creature.movement.is_grounded);
                    tick(&mut creature, &map, &Actions::new());
                }
                assert_eq!(state(&creature), None, "{what}");
                assert!(creature.movement.is_grounded);
                let x = if side == Facing::Right { 20.0 } else { 18.0 };
                let top = vec2(x, (GROUND - height) as f32 - 4.0);
                assert_eq!(creature.movement.position, top, "{what}");
                tick(&mut creature, &map, &Actions::new());
                assert_eq!(creature.movement.position, top, "{what}");
                assert!(creature.movement.is_grounded);
            }
        }
    }
}

/// Without the key, facing away, too far away, on the ground, or with no pose for it.
#[test]
fn nothing_is_caught_unless_the_player_reaches_for_it() {
    for side in SIDES {
        let map = ledges(&[7], side);
        let towards = Actions {
            direction: way(side),
            ..Actions::new()
        };
        let away = Actions {
            direction: way(side.other()),
            ..grab()
        };
        for (gap, held) in [(1.0, &towards), (0.0, &away), (0.6, &grab())] {
            let mut creature = beside(gap, side);
            jump_at(&mut creature, &map, held);
            assert_eq!(creature.hold, None, "{side:?} {held:?}");
        }
        // Near enough, with nothing else held.
        let mut creature = beside(0.4, side);
        jump_at(&mut creature, &map, &grab());
        assert!(creature.hold.is_some());
        // It is pulled in to the wall.
        for _ in 0..5 {
            tick(&mut creature, &map, &grab());
        }
        assert_eq!(
            creature.movement.position.x,
            beside(0.0, side).movement.position.x
        );
    }
}

#[test]
fn a_rising_and_a_falling_player_both_catch() {
    let map = ledges(&[6], Facing::Right);
    for (from, speed) in [(4.5, -20.0), (7.5, 5.0), (12.0, 40.0)] {
        let mut creature = beside(0.0, Facing::Right);
        creature.movement.position.y = GROUND as f32 - 4.0 - from;
        creature.movement.velocity.y = speed;
        creature.movement.is_grounded = false;
        if speed < 0.0 {
            creature.movement.position.y = GROUND as f32 - 4.0 - 1.0;
        }
        for _ in 0..30 {
            tick(&mut creature, &map, &grab());
        }
        assert_eq!(state(&creature), Some(HoldState::Hanging), "{speed}");
        let top = GROUND as f32 - 6.0 - 0.75;
        assert_eq!(creature.movement.position.y, top, "{speed}");
    }
}

#[test]
fn letting_go_drops_a_player_who_hangs_and_doesnt_stop_a_climb() {
    for side in SIDES {
        let (mut creature, map) = hanging(side);
        let from = creature.movement.position;
        tick(&mut creature, &map, &Actions::new());
        assert_eq!(creature.hold, None);
        assert!(creature.movement.position.y > from.y);
        // The key again doesn't catch the ledge that is above the hands by now.
        for _ in 0..60 {
            tick(&mut creature, &map, &grab());
            assert_eq!(creature.hold, None);
        }
        assert!(creature.movement.is_grounded);
        assert_eq!(creature.movement.position.y, GROUND as f32 - 4.0);

        let (mut creature, map) = climbing(side, 1);
        for _ in 0..29 {
            tick(&mut creature, &map, &Actions::new());
        }
        assert_eq!(creature.hold, None);
        assert_eq!(creature.movement.position.y, GROUND as f32 - 11.0);
    }
}

/// W held since the jump isn't a press, and one held through the climb doesn't jump on top.
#[test]
fn a_held_w_neither_climbs_nor_jumps_on_top() {
    let map = ledges(&[7], Facing::Right);
    let mut creature = beside(1.0, Facing::Right);
    let held = Actions {
        direction: Direction::Right,
        vertical: Direction::Up,
        ..grab()
    };
    jump_at(&mut creature, &map, &held);
    for _ in 0..60 {
        tick(&mut creature, &map, &held);
        assert_eq!(state(&creature), Some(HoldState::Hanging));
    }
    let still = Actions {
        direction: Direction::None,
        ..held
    };
    let press = Actions {
        jump: true,
        ..still.clone()
    };
    tick(&mut creature, &map, &press);
    for _ in 0..60 {
        tick(&mut creature, &map, &still);
    }
    assert!(creature.movement.is_grounded);
    assert_eq!(creature.movement.position.y, GROUND as f32 - 11.0);
    // Let go and held again, it jumps as ever.
    tick(&mut creature, &map, &grab());
    tick(&mut creature, &map, &still);
    assert!(!creature.movement.is_grounded);
}

/// W pressed with the way away from the wall held.
fn go_away(side: Facing) -> Actions {
    Actions {
        direction: way(side.other()),
        ..go_up()
    }
}

/// As high as a jump from the ground, and as far. It faces the way it goes, and the press
/// doesn't count again as it lands.
#[test]
fn w_and_the_way_away_jump_off_the_wall() {
    for side in SIDES {
        let (mut creature, map) = hanging(side);
        let from = creature.movement.position;
        tick(&mut creature, &map, &go_away(side));
        assert_eq!(creature.hold, None);
        assert_eq!(creature.facing, side.other());
        assert_eq!(creature.movement.velocity.x, -9.0 * side.sign());
        assert_eq!(creature.movement.velocity.y, -28.0 + 71.0 * DT);
        assert_eq!(creature.movement.press_left, 0);
        let mut top = from.y;
        let mut across = 0.0;
        let away = Actions {
            direction: way(side.other()),
            ..grab()
        };
        for _ in 0..90 {
            top = top.min(creature.movement.position.y);
            if creature.movement.position.y < from.y {
                across = (creature.movement.position.x - from.x).abs();
            }
            tick(&mut creature, &map, &away);
        }
        assert!((5.2..5.4).contains(&(from.y - top)), "{top}");
        assert!((6.8..7.3).contains(&across), "{across}");
        assert!(creature.movement.is_grounded);
    }
}

/// W alone, or with the way to the wall, still climbs. Away alone does nothing, and nor
/// does the jump during a climb.
#[test]
fn only_w_with_the_way_away_jumps_off() {
    for side in SIDES {
        let towards = Actions {
            direction: way(side),
            ..go_up()
        };
        for actions in [go_up(), towards] {
            let (mut creature, map) = hanging(side);
            tick(&mut creature, &map, &actions);
            assert_eq!(state(&creature), Some(HoldState::Climbing { left: 29 }));
        }
        let (mut creature, map) = hanging(side);
        let held = Actions {
            jump: false,
            vertical: Direction::Up,
            ..go_away(side)
        };
        for _ in 0..10 {
            tick(&mut creature, &map, &held);
            assert_eq!(state(&creature), Some(HoldState::Hanging));
        }
        let (mut creature, map) = climbing(side, 5);
        tick(&mut creature, &map, &go_away(side));
        assert_eq!(state(&creature), Some(HoldState::Climbing { left: 24 }));
    }
}

/// Whatever is held after it. Back towards the wall, it rises far enough to land on top.
#[test]
fn a_jump_away_doesnt_catch_the_same_ledge_again() {
    for side in SIDES {
        for direction in [way(side), Direction::None, way(side.other())] {
            let (mut creature, map) = hanging(side);
            let held = Actions {
                direction: direction.clone(),
                ..grab()
            };
            tick(&mut creature, &map, &go_away(side));
            for _ in 0..90 {
                tick(&mut creature, &map, &held);
                assert_eq!(creature.hold, None, "{side:?} {direction:?}");
            }
            assert!(creature.movement.is_grounded);
            let is_on_top = creature.movement.position.y == GROUND as f32 - 11.0;
            assert_eq!(is_on_top, direction == way(side));
        }
    }
}

/// From either side, hanging and in every tick of a climb.
#[test]
fn a_heavy_hit_throws_the_player_off() {
    let params = &*PARAMS;
    for side in SIDES {
        for ticks in 0..30 {
            for push in [-6.0, 6.0] {
                let (mut creature, map) = match ticks {
                    0 => hanging(side),
                    _ => climbing(side, ticks),
                };
                let weight = Stability::of(&creature, params.movement.gravity).weight;
                let from = creature.movement.position;
                let hit = [(BodyPart::Torso, push * weight)];
                creature.settle(&hit, &[], 0, false, &map, params);
                assert_eq!(creature.hold, None);
                assert_eq!(creature.balance.push, push);
                creature.actions = grab();
                creature.update(&map, DT, params);
                let moved = creature.movement.position - from;
                assert!(moved.y > 0.0 || creature.movement.is_grounded, "{ticks}");
                // Away from the wall nothing is in its way.
                if push * side.sign() < 0.0 {
                    assert!((moved.x - push * DT).abs() < 1e-3, "{ticks} {moved}");
                }
                // The key is still held, and it doesn't catch the same ledge again.
                for _ in 0..90 {
                    creature.update(&map, DT, params);
                    creature.settle(&[], &[], 0, false, &map, params);
                    assert_eq!(creature.hold, None, "{side:?} {ticks} {push}");
                }
                assert!(creature.movement.is_grounded || creature.balance.is_down());
            }
        }
    }
}

/// The end of a tick with hits of these pushes, in blocks per second.
fn hit(creature: &mut Creature, map: &SceneMap, pushes: &[f32], params: &Params) {
    let weight = Stability::of(creature, params.movement.gravity).weight;
    let hits: Vec<_> = pushes
        .iter()
        .map(|push| (BodyPart::Torso, push * weight))
        .collect();
    creature.settle(&hits, &[], 0, false, map, params);
}

/// Just under the line, from either side, hanging and in every tick of a climb. The climb
/// waits while the body shakes, and ends as far on as ever.
#[test]
fn a_light_hit_only_shakes_the_player() {
    for side in SIDES {
        for ticks in 0..30 {
            for push in [-5.99, 0.0, 5.99] {
                let (mut creature, map) = match ticks {
                    0 => hanging(side),
                    _ => climbing(side, ticks),
                };
                let (from, before) = (creature.movement.position, state(&creature));
                hit(&mut creature, &map, &[push], &PARAMS);
                for _ in 0..10 {
                    tick(&mut creature, &map, &grab());
                    assert_eq!(state(&creature), before, "{side:?} {ticks} {push}");
                    assert_eq!(creature.movement.position, from);
                    assert!(creature.balance == Balance::default());
                }
                assert_eq!(creature.kinematics.flinch, 0.0);
                for _ in ticks..30 {
                    assert!(creature.hold.is_some());
                    let held = if ticks == 0 { go_up() } else { Actions::new() };
                    tick(&mut creature, &map, &held);
                }
                assert_eq!(creature.hold, None);
                assert_eq!(creature.movement.position.y, GROUND as f32 - 11.0);
            }
        }
    }
}

/// Those of one tick, and those of a short time. The push dies away as on the ground.
#[test]
fn light_hits_add_up_if_they_are_close_together() {
    let (mut creature, map) = hanging(Facing::Right);
    hit(&mut creature, &map, &[4.0, 4.0], &PARAMS);
    assert_eq!(creature.hold, None);
    assert_eq!(creature.balance.push, 8.0);
    // From both sides they cancel.
    let (mut creature, map) = hanging(Facing::Right);
    hit(&mut creature, &map, &[4.0, -4.0], &PARAMS);
    assert!(creature.hold.is_some());

    // 4.0 is down to 2.0 after 6.2 ticks.
    for (apart, holds) in [(1, false), (6, false), (7, true), (30, true)] {
        let (mut creature, map) = hanging(Facing::Right);
        hit(&mut creature, &map, &[4.0], &PARAMS);
        let omega = Stability::of(&creature, PARAMS.movement.gravity).omega;
        for _ in 1..apart {
            tick(&mut creature, &map, &grab());
        }
        creature.actions = grab();
        creature.update(&map, DT, &PARAMS);
        hit(&mut creature, &map, &[4.0], &PARAMS);
        assert_eq!(creature.hold.is_some(), holds, "{apart}");
        if !holds {
            let left = 4.0 * (-omega * DT * apart as f32).exp();
            assert!((creature.balance.push - left - 4.0).abs() < 1e-3);
        }
    }
}

/// First the way of the push, then back. The hand stays on the edge.
#[test]
fn a_light_hit_can_be_seen_in_the_body() {
    for side in SIDES {
        for push in [-4.0, 4.0] {
            let (mut creature, map) = hanging(side);
            hit(&mut creature, &map, &[push], &PARAMS);
            let mut leans = Vec::new();
            for _ in 0..10 {
                tick(&mut creature, &map, &grab());
                leans.push(creature.kinematics.flinch * f32::signum(push));
                assert!(hand_off(&creature) < 0.05, "{}", hand_off(&creature));
            }
            assert!(leans[0] > 0.15, "{leans:?}");
            assert!(leans.iter().any(|lean| *lean < -0.05), "{leans:?}");
            assert_eq!(leans[9], 0.0);
        }
    }
}

/// With no `hp` left it falls, however light the last hit was.
#[test]
fn a_creature_with_no_hp_left_holds_on_to_nothing() {
    let (mut creature, map) = hanging(Facing::Right);
    let light = [(BodyPart::Torso, 0.0)];
    creature.settle(&light, &[], 0, true, &map, &PARAMS);
    assert_eq!(creature.hold, None);
    assert!(creature.balance.is_down());
}

#[test]
fn a_shaken_player_can_jump_away() {
    let (mut creature, map) = hanging(Facing::Right);
    hit(&mut creature, &map, &[4.0], &PARAMS);
    tick(&mut creature, &map, &go_away(Facing::Right));
    assert_eq!(creature.hold, None);
    assert_eq!(creature.movement.velocity.x, -9.0);
}

#[test]
fn each_number_of_a_light_hit_changes_it() {
    let run = |params: &Params| {
        let (mut creature, map) = climbing(Facing::Right, 5);
        hit(&mut creature, &map, &[4.0], params);
        let mut ticks = 0;
        while creature.hold.is_some() {
            creature.actions = Actions::new();
            creature.update(&map, DT, params);
            ticks += 1;
        }
        ticks
    };
    let mut params = Params::for_tests();
    assert_eq!(run(&params), 35);
    for shake in [0, 1, 20] {
        params.movement.shake = shake;
        assert_eq!(run(&params), 25 + shake);
    }
    params.movement.hold_push = 3.9;
    assert_eq!(run(&params), 0);

    let mut params = Params::for_tests();
    let lean = |params: &Params| {
        let (mut creature, map) = hanging(Facing::Right);
        hit(&mut creature, &map, &[4.0], params);
        creature.actions = grab();
        creature.update(&map, DT, params);
        creature.kinematics.flinch
    };
    let usual = lean(&params);
    params.movement.shake_lean *= 2.0;
    assert_eq!(lean(&params), 2.0 * usual);
}

/// Once the key is let go and pressed again, another ledge can save it.
#[test]
fn a_player_thrown_off_catches_again_only_with_a_new_press() {
    for lets_go in [false, true] {
        let (mut creature, map) = climbing(Facing::Right, 15);
        // One of no strength, so that nothing else keeps it from the ledge.
        let hit = [(BodyPart::Torso, 0.0)];
        let mut params = Params::for_tests();
        params.movement.hold_push = 0.0;
        creature.settle(&hit, &[], 0, false, &map, &params);
        assert_eq!(creature.hold, None);
        if lets_go {
            tick(&mut creature, &map, &Actions::new());
        }
        for _ in 0..90 {
            tick(&mut creature, &map, &grab());
        }
        assert_eq!(creature.hold.is_some(), lets_go);
    }
}

/// A creature in the air with a push has other things to do than to catch a ledge.
#[test]
fn a_pushed_creature_catches_nothing() {
    let map = ledges(&[7], Facing::Right);
    let mut creature = beside(0.4, Facing::Right);
    creature.movement.position.y -= 5.0;
    creature.movement.is_grounded = false;
    creature.balance.push = -0.5;
    for _ in 0..20 {
        tick(&mut creature, &map, &grab());
        assert_eq!(creature.hold, None);
    }
}

#[test]
fn a_climb_with_no_room_on_top_doesnt_start() {
    for side in SIDES {
        let column = |x: usize| if side == Facing::Right { x } else { 39 - x };
        let ledge = GROUND - 7;
        // A roof over the ledge, and one over the player, as low as they can be and still
        // be in the way.
        for (x, y) in [(20, ledge - 4), (18, ledge - 4), (20, ledge - 2)] {
            let (mut creature, mut map) = hanging(side);
            fill(&mut map, column(x), y);
            for _ in 0..3 {
                tick(&mut creature, &map, &go_up());
                assert_eq!(state(&creature), Some(HoldState::Hanging), "{x} {y}");
            }
        }
        // A block higher there is room.
        let (mut creature, mut map) = hanging(side);
        for x in 15..25 {
            fill(&mut map, column(x), ledge - 5);
        }
        for _ in 0..30 {
            tick(&mut creature, &map, &go_up());
        }
        assert!(creature.movement.is_grounded);
        // With a tile right on it there is nothing to hold, and what is caught is that tile.
        let mut map = ledges(&[7], side);
        fill(&mut map, column(20), ledge - 1);
        let mut creature = beside(0.0, side);
        jump_at(&mut creature, &map, &grab());
        let caught = creature.hold.map(|hold| hold.edge.y);
        assert_eq!(caught, Some(ledge as f32 - 1.0));
    }
}

/// Where the ground goes on up a block at a time there is room for half the body.
#[test]
fn a_climb_onto_a_slope_ends_a_block_over_the_ledge() {
    for side in SIDES {
        let map = ledges(&[7, 8, 9, 10], side);
        let mut creature = beside(0.0, side);
        jump_at(&mut creature, &map, &grab());
        for _ in 0..30 {
            tick(&mut creature, &map, &go_up());
        }
        assert!(creature.movement.is_grounded);
        let x = beside(0.0, side).movement.position.x + side.sign();
        let top = vec2(x, GROUND as f32 - 11.0);
        assert_eq!(creature.movement.position, top);
        // And it walks on up.
        let on = Actions {
            direction: way(side),
            ..Actions::new()
        };
        for _ in 0..30 {
            tick(&mut creature, &map, &on);
            assert!(creature.movement.is_grounded);
        }
        assert_eq!(creature.movement.position.y, GROUND as f32 - 14.0);
    }
}

#[test]
fn a_player_on_a_ledge_does_nothing_else() {
    let everything = Actions {
        direction: Direction::Left,
        vertical: Direction::Down,
        strike: true,
        parry: true,
        ..grab()
    };
    for ticks in [0, 1, 15] {
        let (mut asked, map) = match ticks {
            0 => hanging(Facing::Right),
            _ => climbing(Facing::Right, ticks),
        };
        assert!(!asked.can_act());
        let mut plain = asked.clone();
        tick(&mut asked, &map, &everything);
        tick(&mut plain, &map, &grab());
        asked.actions = plain.actions.clone();
        assert!(asked == plain, "{ticks}");
    }
}

/// The hands aren't free then.
#[test]
fn nothing_is_caught_in_a_move() {
    let map = ledges(&[7], Facing::Right);
    let mut creature = beside(0.0, Facing::Right);
    creature.hold(Some(HeldWeapon::OneHand("test:iron_axe".to_string())));
    let press = Actions {
        jump: true,
        ..grab()
    };
    tick(&mut creature, &map, &press);
    let strike = Actions {
        strike: true,
        ..grab()
    };
    tick(&mut creature, &map, &strike);
    assert!(creature.is_in_a_move());
    while creature.is_in_a_move() {
        tick(&mut creature, &map, &grab());
        assert_eq!(creature.hold, None);
    }
}

/// How far the nearer hand is from where it lies on the edge that is held.
fn hand_off(creature: &Creature) -> f32 {
    let (front, _) = creature.kinematics.arm_pairs[0].front_and_back(creature.facing);
    creature
        .parts()
        .iter()
        .filter_map(|drawn| match drawn {
            Drawn::Part(part) => match part.which {
                BodyPart::Limb(_, LimbPart::Connection)
                    if part.sprite == front.connection.blueprint().sprite =>
                {
                    Some(creature.movement.position + part.centre)
                }
                _ => None,
            },
            Drawn::Weapon(_) => None,
        })
        .map(|at| at.distance(creature.hold.unwrap().edge - vec2(0.0, 0.1875)))
        .fold(f32::INFINITY, f32::min)
}

/// From the end of the catch until the body goes over the ledge.
#[test]
fn the_front_hand_stays_on_the_edge() {
    for side in SIDES {
        for ticks in 0..=20 {
            let (creature, _) = match ticks {
                0 => hanging(side),
                _ => climbing(side, ticks),
            };
            let hand = hand_off(&creature);
            assert!(hand < 0.02, "{side:?} {ticks}: {hand}");
        }
    }
}

/// One that catches a ledge as it turns to it. The turn goes on, and once the body hangs
/// the hand is on the edge, however far the turn is.
#[test]
fn the_hand_reaches_the_edge_during_a_turn() {
    assert!(PARAMS.poses.blend < PARAMS.poses.turn);
    for side in SIDES {
        let mut creature = beside(0.2, side);
        let map = ledges(&[7], side);
        jump_at(&mut creature, &map, &grab());
        assert!(creature.hold.is_some());
        creature.kinematics.turn = Turn::new(side.other());
        for i in 1..=PARAMS.poses.turn {
            tick(&mut creature, &map, &grab());
            let hand = hand_off(&creature);
            assert!(
                i < PARAMS.poses.blend || hand < 0.02,
                "{side:?} {i}: {hand}"
            );
        }
        assert_eq!(creature.kinematics.turn, Turn::new(side));
    }
}

/// `tick` asserts it: in random terrain, whatever is pressed, no hitbox is ever in a tile.
#[test]
fn no_climb_goes_through_a_tile() {
    let mut seed = 7_u32;
    let mut random = move |below: u32| {
        // xorshift32
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % below
    };
    let mut climbs = 0;
    for _ in 0..150 {
        let heights: Vec<usize> = (0..20).map(|_| random(9) as usize).collect();
        let side = SIDES[random(2) as usize];
        let mut map = ledges(&heights, side);
        for _ in 0..12 {
            fill(&mut map, random(40) as usize, random(24) as usize);
        }
        let mut creature = beside(3.0, side);
        if !map.is_clear(creature.movement.hitbox()) {
            continue;
        }
        let mut held = grab();
        for at in 0..900 {
            if at % 20 == 0 {
                held.direction = match random(5) {
                    0 => way(side.other()),
                    1 => Direction::None,
                    _ => way(side),
                };
                held.grab = random(8) > 0;
            }
            let before = creature.hold;
            let press = Actions {
                jump: random(12) == 0,
                ..held.clone()
            };
            tick(&mut creature, &map, &press);
            climbs += u32::from(before.is_some() && creature.movement.is_grounded);
        }
    }
    assert!(climbs > 100, "{climbs}");
}

#[test]
fn each_number_of_the_jump_away_changes_it() {
    let run = |params: &Params| {
        let (mut creature, map) = hanging(Facing::Right);
        creature.actions = go_away(Facing::Right);
        creature.update(&map, DT, params);
        creature.movement.velocity
    };
    let mut params = Params::for_tests();
    params.movement.ledge_jump_speed = -20.0;
    params.movement.ledge_jump_away = 13.0;
    let velocity = run(&params);
    assert_eq!(velocity.y, -20.0 + 71.0 * DT);
    // The held key brings it down to the walk's.
    assert_eq!(velocity.x, -13.0 + 90.0 * DT);
}

#[test]
fn each_number_of_a_ledge_changes_a_climb() {
    let map = ledges(&[8], Facing::Right);
    let run = |params: &Params| {
        let mut creature = beside(0.4, Facing::Right);
        let mut ticks = 0;
        let update = |creature: &mut Creature, actions: Actions| {
            creature.actions = actions;
            creature.update(&map, DT, params);
        };
        update(&mut creature, go_up());
        while creature.hold.is_none() && !creature.movement.is_grounded {
            update(&mut creature, grab());
        }
        creature.hold?;
        while creature.hold.is_some() {
            update(&mut creature, go_up());
            ticks += 1;
        }
        Some((ticks, creature.movement.position))
    };
    let mut params = Params::for_tests();
    let top = vec2(20.0, GROUND as f32 - 12.0);
    assert_eq!(run(&params), Some((30, top)));
    // At any length, and 0 is a tick.
    for (climb, ticks) in [(0, 1), (1, 1), (2, 2), (3, 3), (90, 90)] {
        params.movement.climb = climb;
        assert_eq!(run(&params), Some((ticks, top)));
    }
    params.movement.grab_reach = 0.3;
    assert_eq!(run(&params), None);
    params.movement.grab_reach = 0.5;
    params.movement.hang = 1.4;
    assert_eq!(run(&params), None);
}

/// The scene asks what its question says.
#[test]
fn the_ledges_of_the_scene_are_what_it_says() {
    assets::init();
    let scene = test_scenes::get("ledge").unwrap();
    let map = scene.map();
    let mut creature = Player::new(&PARAMS).creature;
    let mut climb = |side: Facing, place: Vec2| {
        creature.movement.position = place;
        creature.movement.is_grounded = true;
        let held = Actions {
            direction: way(side),
            ..grab()
        };
        jump_at(&mut creature, &map, &held);
        let caught = creature.hold.is_some();
        for _ in 0..30 {
            tick(&mut creature, &map, &go_up());
        }
        let stands = creature.hold.is_none() && creature.movement.is_grounded;
        creature.hold = None;
        (caught, stands.then_some(creature.movement.position))
    };
    let six = climb(Facing::Right, vec2(25.0, 22.0));
    assert_eq!(six, (true, Some(vec2(28.0, 16.0))));
    let eight = climb(Facing::Right, vec2(39.0, 16.0));
    assert_eq!(eight, (true, Some(vec2(42.0, 8.0))));
    assert!(!climb(Facing::Right, vec2(53.0, 8.0)).0);
    assert_eq!(climb(Facing::Left, vec2(11.0, 22.0)), (true, None));
}

/// Every ledge of 6 to 8 blocks in `rough` that has room to stand below it is a way up.
#[test]
fn the_ledges_of_rough_can_be_climbed() {
    assets::init();
    let map = test_scenes::get("rough").unwrap().map();
    let is_solid = |x: i32, y: i32| map.tiles[y as usize][x as usize].tile_data.is_solid;
    let mut climbed = Vec::new();
    for side in SIDES {
        let ahead = side.sign() as i32;
        for (x, y) in (3..197).flat_map(|x| (5..36).map(move |y| (x, y))) {
            // The corner's tile, with nothing beside it down to the ground.
            let beside = x - ahead;
            let is_corner = is_solid(x, y) && !is_solid(x, y - 1) && !is_solid(beside, y);
            let Some(drop) = (1..12).find(|down| y + down < 44 && is_solid(beside, y + down))
            else {
                continue;
            };
            if !is_corner || !(6..=8).contains(&drop) {
                continue;
            }
            let mut creature = Player::new(&PARAMS).creature;
            let left = if ahead > 0 { x - 2 } else { x + 1 };
            creature.movement.position = vec2(left as f32, (y + drop - 4) as f32);
            if !map.is_clear(creature.movement.hitbox()) {
                continue;
            }
            creature.movement.is_grounded = true;
            creature.face(side);
            jump_at(&mut creature, &map, &grab());
            for _ in 0..30 {
                tick(&mut creature, &map, &go_up());
            }
            let stands = creature.hold.is_none() && creature.movement.is_grounded;
            assert!(stands, "{side:?} ({x}, {y})");
            assert_eq!(creature.movement.position.y, (y - 4) as f32);
            climbed.push((x, y));
        }
    }
    assert!(climbed.len() >= 3, "{climbed:?}");
}
