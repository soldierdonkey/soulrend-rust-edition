use std::collections::HashSet;

use data::assets;
use data::params::Params;
use glam::vec2;

use super::*;
use crate::balance::{BalanceState, Flight};
use crate::climb::{Climb, Hold};
use crate::combat::{CurrentMove, EdgePlace, Hit, Met, ParryResult};
use crate::dummy::{Dummy, DummyStart};
use crate::fall::{Fallen, Limp, Point};
use crate::helper::direction::Direction;
use crate::kinematics::{BodyPart, Facing};
use crate::player::Actions;
use crate::step;

/// With a dummy.
fn new_instance() -> Instance {
    assets::init();
    let params = Params::for_tests();
    let mut instance = Instance::new(&params);
    let start = DummyStart {
        start: vec2(7.0, 9.0),
        facing: Facing::Left,
        weapon: None,
        swings_every: None,
    };
    instance.dummies.push(Dummy::new(&start, &params));
    instance
}

/// With one point at `x`, and as calm as this.
fn limp(x: f32, calm: u32) -> Fallen {
    let point = Point {
        at: vec2(x, 8.0),
        velocity: vec2(1.0, 0.0),
    };
    Fallen::Limp(Limp {
        points: vec![point],
        topples: Facing::Left,
        is_new: false,
        is_grounded: true,
        touched: 5,
        calm,
        crawls: false,
    })
}

fn hold(climb: Option<Climb>) -> Hold {
    Hold {
        edge: vec2(3.0, 8.0),
        side: Facing::Left,
        climb,
        push: 0.0,
        shake: 0,
    }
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
    let changes: [(&str, Change); 42] = [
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
        ("a move", |i| {
            i.player.creature.current_move = Some(CurrentMove::new("a:x", 1.0));
        }),
        ("a move's tick", |i| {
            let mut current = CurrentMove::new("a:x", 1.0);
            current.tick = 2;
            i.player.creature.current_move = Some(current);
        }),
        ("where a strike has been", |i| {
            let mut current = CurrentMove::new("a:x", 1.0);
            current.swept.push(EdgePlace {
                grip: vec2(1.0, 2.0),
                angle: 0.5,
                stretch: (0.2, 0.7),
            });
            i.player.creature.current_move = Some(current);
        }),
        ("what a strike has hit", |i| {
            let mut current = CurrentMove::new("a:x", 1.0);
            current.hits.push(Hit {
                creature: 1,
                part: BodyPart::Head,
                tick: 3,
            });
            i.player.creature.current_move = Some(current);
        }),
        ("that a strike was parried", |i| {
            let mut current = CurrentMove::new("a:x", 1.0);
            current.is_parried = true;
            i.player.creature.current_move = Some(current);
        }),
        ("what a parry has met", |i| {
            let mut current = CurrentMove::new("a:x", 1.0);
            current.met.push(Met {
                creature: 1,
                tick: 3,
                result: ParryResult::Parried,
            });
            i.player.creature.current_move = Some(current);
        }),
        ("what came of it", |i| {
            let mut current = CurrentMove::new("a:x", 1.0);
            current.met.push(Met {
                creature: 1,
                tick: 3,
                result: ParryResult::FacesAway,
            });
            i.player.creature.current_move = Some(current);
        }),
        ("a push", |i| i.player.creature.balance.push = 0.5),
        ("a state of balance", |i| {
            i.player.creature.balance.state = BalanceState::Falling { left: 3 };
        }),
        ("how long it lasts", |i| {
            i.player.creature.balance.state = BalanceState::Falling { left: 4 };
        }),
        ("that it gets up", |i| {
            i.player.creature.balance.state = BalanceState::GettingUp { left: 4 };
        }),
        ("a limp body", |i| {
            i.player.creature.fallen = Some(limp(3.0, 0))
        }),
        ("where a point of it is", |i| {
            i.player.creature.fallen = Some(limp(3.0_f32.next_up(), 0));
        }),
        ("for how long it is at rest", |i| {
            i.player.creature.fallen = Some(limp(3.0, 1));
        }),
        ("where it gets up to", |i| {
            let to = vec2(3.0, 8.0);
            i.player.creature.fallen = Some(Fallen::GettingUp { to });
        }),
        ("that a push was a hit", |i| {
            i.player.creature.balance.was_hit = true;
        }),
        ("how long a stumble from it lasts", |i| {
            i.player.creature.balance.stumble = 60;
        }),
        ("a push in the air", |i| {
            i.player.creature.balance.flight = Flight::Pushed { without_hits: 0.0 };
        }),
        ("a ledge it holds", |i| {
            i.player.creature.hold = Some(hold(None));
        }),
        ("a climb", |i| {
            i.player.creature.hold = Some(hold(Some(Climb::new(30, 2.0))));
        }),
        ("a push that it held on through", |i| {
            let push = 1.0;
            i.player.creature.hold = Some(Hold { push, ..hold(None) });
        }),
        ("how long that still shakes it", |i| {
            let shake = 3;
            i.player.creature.hold = Some(Hold {
                shake,
                ..hold(None)
            });
        }),
        ("that it was thrown off one", |i| {
            i.player.creature.thrown_off = true;
        }),
        ("stamina", |i| i.player.creature.stamina -= 1.0),
        ("how long until it comes back", |i| {
            i.player.creature.stamina_pause = 3;
        }),
        ("that a press found none", |i| {
            i.player.creature.is_refused = true;
        }),
        ("a flinch", |i| i.player.creature.kinematics.flinch = 0.1),
        ("a turn", |i| {
            i.player.creature.kinematics.turn.step(Facing::Left, 8);
        }),
        ("how long ago it began", |i| {
            i.player.creature.kinematics.turn.tick = 1;
        }),
        ("that points place the body", |i| {
            i.player.creature.kinematics.is_down = true;
        }),
        ("a catching step", |i| {
            i.player.creature.kinematics.leg_set.catch(0.5, 6);
        }),
        ("a dummy's position", |i| {
            let x = &mut i.dummies[0].creature.movement.position.x;
            *x = x.next_up();
        }),
        ("a dummy's hp", |i| i.dummies[0].creature.hp -= 1.0),
        ("a dummy's swings", |i| i.dummies[0].swings_every = Some(7)),
        ("no dummy", |i| i.dummies.clear()),
        ("a tile", |i| {
            let tile = &mut i.environment.worlds[0].scenes[0].tiles.tiles[0][0];
            tile.update("test:grass".to_string());
        }),
    ];
    let mut seen = HashSet::from([new_instance().digest()]);
    for (what, change) in changes {
        let mut instance = new_instance();
        change(&mut instance);
        assert!(seen.insert(instance.digest()), "{what}");
    }
}
