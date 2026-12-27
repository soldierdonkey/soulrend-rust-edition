use std::sync::LazyLock;

use super::BalanceState::{Falling, GettingUp, Perturbed, Steady, Stumbling};
use super::*;
use crate::player::Player;

const DT: f32 = 1.0 / 60.0;

static PARAMS: LazyLock<Params> = LazyLock::new(Params::for_tests);

/// The feet end at a push of 2, and a whole step at one of 4.5.
const BODY: Stability = Stability {
    weight: 50.0,
    omega: 5.0,
    feet: 0.4,
    step: 0.5,
};
const FEET: f32 = 2.0;
/// How many ticks the move of these tests has left.
const LEFT: u32 = 7;
/// A little to each side of a boundary.
const BIT: f32 = 0.001;

/// Standing, in a move that leaves this much of a step.
fn now(reach: f32) -> Now<'static> {
    Now {
        body: BODY,
        is_grounded: true,
        reach,
        move_left: LEFT,
        stumble: 0,
        is_lying: false,
        out_of_hp: false,
        params: &PARAMS,
    }
}

/// Fallen, with its body at rest.
fn lying() -> Now<'static> {
    Now {
        is_lying: true,
        ..now(1.0)
    }
}

fn in_the_air() -> Now<'static> {
    Now {
        is_grounded: false,
        ..now(1.0)
    }
}

fn wait() -> u32 {
    PARAMS.fall.wait
}

fn fallen() -> BalanceState {
    Falling { left: wait() }
}

/// On the ground, with this state and no push.
fn in_state(state: BalanceState) -> Balance {
    Balance {
        state,
        ..Balance::default()
    }
}

/// With this push from before this tick.
fn pushed(state: BalanceState, push: f32) -> Balance {
    Balance {
        push,
        ..in_state(state)
    }
}

/// In a tick with a parry that holds whom it makes stumble for this long.
fn parried(stumble: u32, now: Now<'static>) -> Now<'static> {
    Now { stumble, ..now }
}

/// How far a push goes that starts on the ground, and how many ticks it takes.
fn slide_to_rest(push: f32) -> (f32, u32) {
    let mut balance = pushed(Steady, push);
    let (mut distance, mut ticks) = (0.0, 0);
    while balance.push != 0.0 {
        let before = balance.push;
        let speed = balance.slide(&BODY, true, DT);
        assert!(speed * push > 0.0);
        assert!(balance.push.abs() < before.abs());
        distance += speed * DT;
        ticks += 1;
        assert!(ticks < 1000, "it never ends");
    }
    (distance, ticks)
}

#[test]
fn on_the_ground_a_push_dies_away_and_carries_as_far_as_it_says() {
    for push in [0.005, 0.02, 0.3, 2.0, 5.5, 30.0] {
        for push in [push, -push] {
            let (distance, ticks) = slide_to_rest(push);
            let expected = push / BODY.omega;
            assert!((distance - expected).abs() < 1e-4, "{push}: {distance}");
            // To 0.02, as e^(-5t).
            let time = (push.abs() / 0.02).ln() / 5.0;
            assert!((ticks as f32 - time * 60.0).abs() <= 1.0 || ticks == 1);
        }
    }
}

#[test]
fn in_the_air_a_push_stays_as_it_is() {
    let mut balance = pushed(Steady, -3.0);
    for _ in 0..200 {
        assert_eq!(balance.slide(&BODY, false, DT), -3.0);
        assert_eq!(balance.push, -3.0);
    }
}

/// Every state, with the push it can have beside no new one.
fn states() -> [BalanceState; 5] {
    [
        Steady,
        Perturbed,
        Stumbling { left: 5 },
        Falling { left: 5 },
        GettingUp { left: 5 },
    ]
}

/// At a boundary and past it, the push given in one tick, to either side.
#[test]
fn a_hit_makes_a_step_or_a_fall_and_never_a_stumble() {
    for (reach, limit) in [(1.0, 4.5), (0.5, 3.25), (0.0, 2.0)] {
        for (push, expected) in [
            (limit - BIT, if reach == 0.0 { Steady } else { Perturbed }),
            (limit + BIT, fallen()),
            (FEET - BIT, Steady),
            (50.0, fallen()),
        ] {
            for push in [push, -push] {
                let mut balance = Balance::default();
                balance.settle(&[push], &[], &now(reach));
                assert_eq!(balance.state, expected, "{push}, {reach}");
                assert_eq!(balance.push, push);
                // From a step it is the same, but for one that is as good as over.
                let mut balance = in_state(Perturbed);
                balance.settle(&[push], &[], &now(reach));
                let expected = if expected == Steady {
                    Perturbed
                } else {
                    expected
                };
                assert_eq!(balance.state, expected, "{push}, {reach}");
            }
        }
    }
}

#[test]
fn its_own_push_makes_a_step_or_a_stumble_and_never_a_fall() {
    for (reach, limit) in [(1.0, 4.5), (0.5, 3.25), (0.0, 2.0)] {
        let stumble = Stumbling { left: LEFT };
        for (push, expected) in [
            (limit - BIT, if reach == 0.0 { Steady } else { Perturbed }),
            (limit + BIT, stumble),
            (FEET - BIT, Steady),
            (50.0, stumble),
        ] {
            for push in [push, -push] {
                let mut balance = Balance::default();
                balance.settle(&[], &[push], &now(reach));
                assert_eq!(balance.state, expected, "{push}, {reach}");
                assert_eq!(balance.push, push);
            }
        }
        // One that stumbles goes on, and one that lies or gets up does too.
        for push in [0.1, 50.0] {
            let mut balance = in_state(Stumbling { left: 5 });
            balance.settle(&[], &[push], &now(reach));
            assert_eq!(balance.state, Stumbling { left: 4 });
            let mut balance = in_state(Falling { left: 5 });
            balance.settle(&[], &[push], &lying());
            assert_eq!(balance.state, Falling { left: 4 });
            let mut balance = in_state(GettingUp { left: 5 });
            balance.settle(&[], &[push], &now(reach));
            assert_eq!(balance.state, GettingUp { left: 4 });
        }
    }
}

/// From either side, even if the sum would steady it, and one of 0 too.
#[test]
fn any_hit_on_a_stumbling_creature_makes_it_fall() {
    for left in [0, 1, 5] {
        for hit in [0.0, 0.1, -0.1, -3.0, 50.0] {
            let mut balance = pushed(Stumbling { left }, 3.0);
            balance.settle(&[hit], &[], &now(1.0));
            assert_eq!(balance.state, fallen(), "{hit}, {left}");
        }
    }
}

/// The sum would leave it standing, and so would some of the hits alone, but without the
/// hit it would stumble.
#[test]
fn a_hit_in_the_tick_a_stumble_would_begin_makes_a_fall() {
    for (own, hit) in [
        (4.0, -3.9),
        (-4.0, 3.9),
        (4.0, -1.0),
        (-4.0, 1.0),
        (4.0, 0.1),
    ] {
        let mut balance = Balance::default();
        balance.settle(&[hit], &[own], &now(0.5));
        assert_eq!(balance.state, fallen(), "{own}, {hit}");
        // What is left of an older push of its own counts too.
        let mut balance = pushed(Perturbed, own / 2.0);
        balance.settle(&[hit], &[own / 2.0], &now(0.5));
        assert_eq!(balance.state, fallen(), "{own}, {hit}");
    }
    // With one that a step catches, the hit does what it would alone. The two pushes
    // cancel, so the step is over a tick later.
    let mut balance = Balance::default();
    balance.settle(&[-3.0], &[3.0], &now(0.5));
    assert_eq!((balance.state, balance.push), (Perturbed, 0.0));
    balance.settle(&[], &[], &now(0.5));
    assert_eq!(balance, Balance::default());
}

/// In the tick of the miss, and in each tick until nothing is left of its push.
#[test]
fn a_miss_never_softens_a_hit_from_the_front() {
    for side in [1.0, -1.0] {
        for ticks in 0..=120 {
            for (hit, expected) in [
                (3.25 + BIT, Some(fallen())),
                (2.5, Some(Perturbed)),
                // Within the feet, so the state stays what the ticks before made it.
                (FEET - BIT, None),
            ] {
                let (hit, own) = (-hit * side, 3.0 * side);
                let mut balance = Balance::default();
                let mut new = vec![own];
                for _ in 0..ticks {
                    balance.settle(&[], &new, &now(0.5));
                    new.clear();
                    balance.slide(&BODY, true, DT);
                }
                let before = balance;
                balance.settle(&[hit], &new, &now(0.5));
                let expected = expected.unwrap_or(before.state);
                assert_eq!(balance.state, expected, "{hit}, {ticks}");
                // It still moves by the sum.
                let sum = before.push + hit + new.iter().sum::<f32>();
                assert_eq!(balance.push, sum, "{hit}, {ticks}");
            }
        }
    }
}

/// What is left of an earlier hit softens the next one no more than a miss does.
#[test]
fn hits_from_two_sides_cancel_only_in_one_tick() {
    let mut balance = Balance::default();
    balance.settle(&[4.0, -4.0], &[], &now(0.5));
    assert_eq!(balance, Balance::default());

    balance.settle(&[3.0], &[], &now(0.5));
    assert_eq!(balance.state, Perturbed);
    balance.slide(&BODY, true, DT);
    balance.settle(&[-3.3], &[], &now(0.5));
    assert!(balance.push.abs() < FEET);
    assert_eq!(balance.state, fallen());
}

/// A shorter `reach` alone takes nobody's balance, and neither does a push from
/// before it.
#[test]
fn a_state_gets_worse_only_by_a_new_push() {
    for state in [Steady, Perturbed] {
        let mut balance = pushed(state, 4.4);
        balance.was_hit = true;
        let before = balance;
        balance.settle(&[], &[], &now(0.0));
        assert_eq!(balance, before);
    }
}

/// `leave` is 0.8 in the values for tests, so from a push of 1.6 down.
#[test]
fn a_step_is_over_once_the_push_is_well_within_the_feet() {
    assert_eq!(PARAMS.balance.leave, 0.8);
    for (push, state) in [
        (FEET - BIT, Perturbed),
        (1.6 + BIT, Perturbed),
        (1.6 - BIT, Steady),
    ] {
        for push in [push, -push] {
            let mut balance = pushed(Perturbed, push);
            balance.settle(&[], &[], &now(1.0));
            assert_eq!(balance.state, state, "{push}");
            assert_eq!(balance.push, push);
        }
    }
}

/// How many ticks after this one a creature can't act, standing on the ground.
fn ticks_out_of_action(mut balance: Balance) -> u32 {
    let mut ticks = 0;
    while !balance.can_act() {
        ticks += 1;
        balance.slide(&BODY, true, DT);
        balance.settle(&[], &[], &now(1.0));
        assert!(ticks < 10_000);
    }
    ticks
}

/// The longest of the three: what its move had left, what the parry says, and its push.
#[test]
fn a_stumble_lasts_as_long_as_its_move_and_as_its_push() {
    // From 4.6 to 1.6 is 0.211 s, so 13 ticks.
    for (move_left, stumble, ticks) in [
        (0, 0, 13),
        (12, 0, 13),
        (13, 0, 13),
        (14, 0, 14),
        (40, 0, 40),
        (0, 12, 13),
        (0, 14, 14),
        (12, 40, 40),
        (40, 12, 40),
    ] {
        let mut balance = Balance::default();
        let now = Now {
            move_left,
            ..parried(stumble, now(1.0))
        };
        balance.settle(&[], &[4.6], &now);
        let left = move_left.max(stumble);
        assert_eq!(balance.state, Stumbling { left });
        let found = ticks_out_of_action(balance);
        assert_eq!(found, ticks, "{move_left} {stumble}");
    }
}

/// One that a parry only makes flinch or step isn't held: it does the same in every tick
/// as with a parry that says nothing.
#[test]
fn a_parry_holds_only_a_creature_that_it_makes_stumble() {
    for push in [1.0, 4.4] {
        let run = |stumble| {
            let mut balance = Balance::default();
            balance.settle(&[], &[push], &parried(stumble, now(1.0)));
            let mut ticks = Vec::new();
            while balance != Balance::default() {
                assert!(balance.can_act());
                ticks.push((balance.push, balance.state));
                balance.slide(&BODY, true, DT);
                balance.settle(&[], &[], &now(1.0));
            }
            ticks
        };
        assert_eq!(run(90), run(0), "{push}");
    }
}

/// What a parry says counts for the pushes that are judged with its own, as a hit does:
/// those of a tick, or of a whole flight.
#[test]
fn a_parrys_stumble_waits_for_the_landing_and_is_then_forgotten() {
    // The longer of two, whichever comes first. A push of its own in between says nothing.
    for [first, second] in [[30, 20], [20, 30]] {
        let mut balance = Balance::default();
        balance.settle(&[], &[2.5], &parried(first, in_the_air()));
        balance.settle(&[], &[0.1], &in_the_air());
        balance.settle(&[], &[2.5], &parried(second, in_the_air()));
        for _ in 0..50 {
            balance.settle(&[], &[], &in_the_air());
            assert_eq!(balance.state, Steady);
        }
        balance.settle(&[], &[], &now(1.0));
        assert_eq!(balance.state, Stumbling { left: 30 });
    }

    // A step that goes over a ledge is judged again below it.
    let step = || {
        let mut balance = Balance::default();
        balance.settle(&[], &[4.0], &parried(30, now(1.0)));
        assert_eq!(balance.state, Perturbed);
        balance
    };
    let mut balance = step();
    for _ in 0..50 {
        balance.settle(&[], &[], &in_the_air());
    }
    let over_the_ledge = balance;
    balance.settle(&[], &[], &now(0.5));
    assert_eq!(balance.state, Stumbling { left: 30 });

    // A later push is another one, on the ground and in the next flight.
    let mut balance = step();
    balance.settle(&[], &[2.0], &now(1.0));
    assert_eq!(balance.state, Stumbling { left: LEFT });
    let mut balance = over_the_ledge;
    balance.settle(&[], &[], &now(1.0));
    assert_eq!(balance.state, Perturbed);
    balance.settle(&[], &[], &in_the_air());
    balance.settle(&[], &[2.0], &in_the_air());
    balance.settle(&[], &[], &now(1.0));
    assert_eq!(balance.state, Stumbling { left: LEFT });
}

/// Only the ticks in which its body is at rest count, and each hit starts them again. At
/// 0 it waits for room, which isn't for the balance to say.
#[test]
fn a_fall_lasts_until_the_body_has_lain_its_wait() {
    let mut balance = Balance::default();
    balance.settle(&[50.0], &[], &now(1.0));
    for now in [now(1.0), in_the_air()] {
        for _ in 0..500 {
            balance.settle(&[], &[], &now);
            assert_eq!(balance.state, fallen());
        }
    }
    for left in (1..wait()).rev() {
        balance.settle(&[], &[], &lying());
        assert_eq!(balance.state, Falling { left });
    }
    let mut hit = balance;
    hit.settle(&[0.1], &[], &lying());
    assert_eq!(hit.state, fallen());
    for _ in 0..3 {
        balance.settle(&[], &[], &lying());
        assert_eq!(balance.state, Falling { left: 0 });
        assert!(balance.is_down() && !balance.can_act());
    }
}

/// It ends at rest, whatever is left of the push. Any hit before that makes it fall again,
/// even one with no push.
#[test]
fn getting_up_takes_its_ticks_and_ends_steady() {
    for now in [now(1.0), in_the_air()] {
        let mut balance = pushed(GettingUp { left: 3 }, 1.0);
        balance.was_hit = true;
        for left in [2, 1] {
            balance.settle(&[], &[], &now);
            assert_eq!(balance.state, GettingUp { left });
            assert!(balance.is_down() && !balance.can_act());
            let mut hit = balance;
            hit.settle(&[0.0], &[], &now);
            assert_eq!(hit.state, fallen());
        }
        balance.settle(&[], &[], &now);
        assert_eq!(balance, Balance::default());
    }
    // One that takes no time is over in its first tick.
    let mut balance = in_state(GettingUp { left: 0 });
    balance.settle(&[], &[], &now(1.0));
    assert_eq!(balance, Balance::default());
}

/// It is read once, on the landing, by all of them.
#[test]
fn a_push_in_the_air_waits_for_the_landing() {
    let stumble = Stumbling { left: LEFT };
    // (the hits and the own pushes of some ticks, the state after the landing)
    type Ticks = &'static [(&'static [f32], &'static [f32])];
    let cases: [(Ticks, BalanceState); 12] = [
        (&[(&[2.5], &[])], Perturbed),
        (&[(&[2.5], &[]), (&[2.5], &[])], fallen()),
        (&[(&[], &[2.5]), (&[], &[2.5])], stumble),
        // One hit among them, before or after.
        (&[(&[0.1], &[]), (&[], &[5.0])], fallen()),
        (&[(&[], &[5.0]), (&[0.1], &[])], fallen()),
        (&[(&[], &[5.0]), (&[-5.0], &[])], fallen()),
        // The hit alone, before or after a push of its own that would soften it.
        (&[(&[], &[3.0]), (&[-4.6], &[])], fallen()),
        (&[(&[-4.6], &[]), (&[], &[3.0])], fallen()),
        (&[(&[], &[3.0]), (&[-3.0], &[])], Perturbed),
        // Neither the hit nor the sum is beyond a step, but without the hit it would
        // stumble.
        (&[(&[], &[5.0]), (&[-1.0], &[])], fallen()),
        (&[(&[5.0], &[]), (&[-5.0], &[])], Steady),
        (&[(&[], &[5.0]), (&[], &[-5.0])], Steady),
    ];
    for (ticks, expected) in cases {
        let mut balance = Balance::default();
        for (hits, own) in ticks {
            balance.settle(hits, own, &in_the_air());
            balance.settle(&[], &[], &in_the_air());
            assert_eq!(balance.state, Steady, "{ticks:?}");
        }
        balance.settle(&[], &[], &now(1.0));
        assert_eq!(balance.state, expected, "{ticks:?}");
        assert_eq!(balance.flight, Flight::None);
    }
}

/// A push that began on the ground is judged again as the creature lands, by what it
/// was then: a hit makes a fall and its own a stumble.
#[test]
fn a_push_from_before_the_ledge_is_judged_by_its_last_tick() {
    for (hits, own, expected) in [
        (&[4.0][..], &[][..], fallen()),
        (&[], &[4.0], Stumbling { left: LEFT }),
        (&[2.0], &[2.0], fallen()),
    ] {
        let mut balance = Balance::default();
        balance.settle(hits, own, &now(1.0));
        assert_eq!(balance.state, Perturbed);
        for _ in 0..30 {
            balance.settle(&[], &[], &in_the_air());
            assert_eq!(balance.state, Perturbed);
        }
        // In a phase that leaves less of a step.
        balance.settle(&[], &[], &now(0.5));
        assert_eq!(balance.state, expected);
    }
}

#[test]
fn a_flight_forgets_the_one_before_it() {
    let mut balance = Balance::default();
    balance.settle(&[4.0], &[], &in_the_air());
    balance.settle(&[], &[], &now(1.0));
    assert_eq!(balance.state, Perturbed);
    // Off again, and pushed by itself. The hit is of another flight.
    balance.settle(&[], &[], &in_the_air());
    balance.settle(&[], &[4.0], &in_the_air());
    balance.settle(&[], &[], &now(1.0));
    assert_eq!(balance.state, Stumbling { left: LEFT });
}

/// Rising, falling and landing with no push leave nothing behind.
#[test]
fn a_jump_leaves_a_creature_at_rest() {
    let mut balance = Balance::default();
    for now in [in_the_air(), in_the_air(), now(0.0)] {
        assert_eq!(balance.slide(&BODY, now.is_grounded, DT), 0.0);
        balance.settle(&[], &[], &now);
        assert_eq!(balance, Balance::default());
    }
}

#[test]
fn a_fast_push_into_a_wall_makes_a_fall_from_any_state() {
    let speed = PARAMS.balance.wall_speed;
    for state in states() {
        for (began, falls) in [(speed - BIT, false), (speed, true), (speed + BIT, true)] {
            for began in [began, -began] {
                // What is left of it doesn't count.
                let mut balance = pushed(state, began * 0.9);
                balance.stop_at_wall(began, &PARAMS);
                assert_eq!(balance.push, 0.0);
                // A wall doesn't start a wait again.
                let expected = match state {
                    Falling { .. } | GettingUp { .. } => state,
                    _ if falls => fallen(),
                    _ => state,
                };
                assert_eq!(balance.state, expected, "{state:?} {began}");
            }
        }
    }
}

#[test]
fn a_wall_in_the_air_leaves_nothing_to_judge() {
    let mut balance = Balance::default();
    balance.settle(&[4.9], &[4.9], &in_the_air());
    balance.stop_at_wall(PARAMS.balance.wall_speed - BIT, &PARAMS);
    balance.settle(&[], &[], &in_the_air());
    balance.settle(&[], &[], &now(1.0));
    assert_eq!(balance, Balance::default());
}

/// Any hit on a stumbling creature makes it fall. A slow wall takes the push of that hit,
/// and not the hit.
#[test]
fn a_wall_in_the_air_doesnt_undo_a_hit_on_a_stumbling_creature() {
    for (hits, expected) in [(&[0.1][..], fallen()), (&[], Stumbling { left: 2 })] {
        let mut balance = pushed(Stumbling { left: 5 }, 1.0);
        balance.settle(hits, &[], &in_the_air());
        balance.stop_at_wall(PARAMS.balance.wall_speed - BIT, &PARAMS);
        balance.settle(&[], &[], &in_the_air());
        balance.settle(&[], &[], &now(1.0));
        assert_eq!(balance.state, expected);
    }
}

/// The move would have been over by then wherever the creature is. A fall's wait counts
/// only once the body lies.
#[test]
fn a_stumbles_ticks_count_in_the_air_too() {
    let mut balance = pushed(Stumbling { left: 5 }, 3.0);
    for left in [4, 3, 2, 1, 0, 0] {
        balance.settle(&[], &[], &in_the_air());
        assert_eq!(balance.state, Stumbling { left });
    }
    // Its push is over too, so it can act as soon as it lands.
    balance.push = 0.0;
    balance.settle(&[], &[], &now(1.0));
    assert_eq!(balance, Balance::default());
}

#[test]
fn a_creature_out_of_hp_falls_with_no_push() {
    for now in [now(1.0), in_the_air()] {
        for state in [Steady, Perturbed, Stumbling { left: 3 }] {
            let mut balance = in_state(state);
            let now = Now {
                out_of_hp: true,
                ..now
            };
            balance.settle(&[], &[], &now);
            assert_eq!(balance.state, fallen());
        }
        // One that is down goes on, still with none.
        for (state, expected) in [
            (Falling { left: 3 }, Falling { left: 2 }),
            (GettingUp { left: 3 }, GettingUp { left: 2 }),
        ] {
            let mut balance = in_state(state);
            let now = Now {
                out_of_hp: true,
                is_lying: true,
                ..now
            };
            balance.settle(&[], &[], &now);
            assert_eq!(balance.state, expected);
        }
    }
}

/// These three round to another sum in another order.
#[test]
fn pushes_in_any_order_come_to_the_same() {
    assert_ne!((0.1_f32 + 3.3) + 30.7, (30.7_f32 + 3.3) + 0.1);
    let orders = [
        [0.1, 3.3, 30.7],
        [0.1, 30.7, 3.3],
        [3.3, 0.1, 30.7],
        [3.3, 30.7, 0.1],
        [30.7, 0.1, 3.3],
        [30.7, 3.3, 0.1],
    ];
    for now in [now(1.0), in_the_air()] {
        let ends = orders.map(|order| {
            let mut balance = pushed(Steady, 0.7);
            balance.settle(&order, &order, &now);
            balance
        });
        assert!(ends.iter().all(|end| *end == ends[0]), "{ends:?}");
    }
}

#[test]
fn no_push_is_more_than_a_block_in_a_tick() {
    let mut balance = Balance::default();
    for _ in 0..3 {
        balance.settle(&[1e30, 1e30, f32::MAX], &[f32::MAX], &now(1.0));
        assert_eq!(balance.push, MOST);
    }
    assert_eq!(balance.slide(&BODY, false, DT), MOST);
    balance.settle(&[-1e30, f32::MIN], &[f32::MAX], &now(1.0));
    assert!(balance.push.abs() <= MOST);
}

/// Values that the params allow. The body floats, so nothing brakes a push.
#[test]
fn without_gravity_a_push_never_dies_away() {
    assets::init();
    let creature = Player::new(&PARAMS).creature;
    for gravity in [0.0, -1.0] {
        let body = Stability::of(&creature, gravity);
        assert_eq!(body.omega, 0.0);
        let now = Now { body, ..now(1.0) };
        let mut balance = Balance::default();
        balance.settle(&[], &[], &now);
        assert_eq!(balance, Balance::default());
        balance.settle(&[0.5], &[], &now);
        assert_eq!(balance.state, fallen());
        assert_eq!(balance.slide(&body, true, DT), 0.5);
        assert_eq!(balance.push, 0.5);
        assert_eq!((body.carries(0.0), body.most_caught()), (0.0, 0.0));
    }
}

/// Summed again here from its files, so it holds for whatever they say.
#[test]
fn a_bodys_stability_comes_from_its_files() {
    assets::init();
    let creature = Player::new(&PARAMS).creature;
    let body = assets::kinematics::get("soulrend:test").unwrap();
    let mut weight = assets::torso::get(&body.torso).unwrap().weight;
    weight += assets::head::get(body.head.as_ref().unwrap())
        .unwrap()
        .weight;
    let leg_set = assets::legset::get(&body.leg_set).unwrap();
    let arms = &assets::armpair::get(&body.arm_pairs[0]).unwrap().arms;
    for key in leg_set.legs.iter().chain([&arms.0, &arms.1]) {
        let limb = assets::limb::get(key).unwrap();
        for key in [&limb.upper, &limb.lower] {
            weight += assets::segment::get(key).unwrap().weight;
        }
        for key in [&limb.connection, &limb.bend] {
            weight += assets::joint::get(key).unwrap().weight;
        }
    }
    let leg = assets::limb::get(&leg_set.legs[0]).unwrap();
    let foot = assets::joint::get(&leg.connection).unwrap();
    let hips = (1.0 - leg.connection_point.1) * body.height;
    let feet = (leg.connection_point.0 - 0.5).abs() * body.width + foot.width / 2.0;

    let stability = Stability::of(&creature, 20.0);
    assert!((stability.weight - weight).abs() < 1e-3);
    assert!((stability.omega - (20.0 / hips).sqrt()).abs() < 1e-4);
    assert!((stability.feet - feet).abs() < 1e-5);
    assert_eq!(stability.step, leg_set.stride / 2.0);
}

#[test]
fn a_body_with_no_legs_stands_on_its_hitbox_and_cant_step() {
    assets::init();
    let mut creature = Player::new(&PARAMS).creature;
    creature.kinematics.leg_set.legs.clear();
    creature.movement.size = glam::vec2(3.0, 4.0);
    let stability = Stability::of(&creature, 8.0);
    assert_eq!(stability.omega, 2.0);
    assert_eq!((stability.feet, stability.step), (1.5, 0.0));
}
