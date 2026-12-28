//! Runs the game's own program with no window.
//!
//! Every command line here has `--headless` or `--help`. One with neither can
//! open the game fullscreen if its parsing breaks: test those in `args/tests.rs`.
//!
//! The runs with `--out` need a GPU or a software graphics driver. CI has neither,
//! so mark a test that has one with `#[cfg_attr(no_graphics, ignore = "draws")]`.

use std::collections::HashSet;
use std::fs;
use std::mem;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use data::items::{ItemType, WeaponType};
use data::moves::MoveKind;
use data::ui::{SlotBinding, UiAction};
use render::pixels::Pixels;
use serde::Deserialize;

/// A state dump, as a program that reads one would write it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    scene: String,
    tick: u64,
    digest: String,
    creatures: Vec<Creature>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Creature {
    name: String,
    position: Vec2,
    velocity: Vec2,
    #[serde(default)]
    push: f32,
    is_grounded: bool,
    hp: f32,
    stamina: f32,
    #[serde(default)]
    is_refused: bool,
    #[serde(default)]
    balance: Balance,
    #[serde(default)]
    ledge: Option<Ledge>,
    facing: Facing,
    #[serde(default)]
    turn: u32,
    #[serde(default)]
    weapon: Option<String>,
    #[serde(default)]
    r#move: Option<Move>,
}

#[derive(Debug, Deserialize, PartialEq)]
enum Ledge {
    Hanging,
    Climbing { left: u32 },
}

#[derive(Debug, Default, Deserialize, PartialEq)]
enum Balance {
    #[default]
    Steady,
    Perturbed,
    Stumbling {
        left: u32,
    },
    Falling {
        left: u32,
    },
    GettingUp {
        left: u32,
    },
}

#[derive(Debug, Deserialize, PartialEq)]
enum Facing {
    Left,
    Right,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Move {
    key: String,
    tick: u32,
    phase: Phase,
    #[serde(default)]
    hits: Vec<Hit>,
    #[serde(default)]
    is_parried: bool,
    #[serde(default)]
    met: Vec<Met>,
}

/// One strike that met a parry.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Met {
    creature: usize,
    tick: u32,
    result: ParryResult,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
enum ParryResult {
    Parried,
    NotWorking,
    FacesAway,
    LineNotCovered,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Hit {
    creature: usize,
    part: ron::Value,
    tick: u32,
}

#[derive(Debug, Deserialize, PartialEq)]
enum Phase {
    Startup,
    Active,
    Recovery,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Vec2 {
    x: f32,
    y: f32,
}

/// The params that never change, so that tuning the game breaks no test.
const TEST_VALUES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/test_values");

/// A headless run with those params.
fn game(args: &[&str]) -> Output {
    assert!(args.contains(&"--headless"));
    game_as_it_is(&[args, &["--data", TEST_VALUES]].concat())
}

/// With exactly these arguments, so with the game's own params unless they say
/// otherwise. With no display to find, on the systems that name theirs in a
/// variable.
fn game_as_it_is(args: &[&str]) -> Output {
    assert!(args.contains(&"--headless") || args.contains(&"--help"));
    Command::new(env!("CARGO_BIN_EXE_game"))
        .args(args)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

/// The state on each line of a run that works.
fn states(args: &[&str]) -> Vec<State> {
    states_in(args, &game(args))
}

fn states_in(args: &[&str], output: &Output) -> Vec<State> {
    let stderr = text(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{args:?}: {stderr}");
    let lines = text(&output.stdout).lines();
    lines.map(|line| ron::from_str(line).unwrap()).collect()
}

#[test]
fn a_run_is_60_ticks_unless_it_is_told() {
    for (args, tick) in [
        (&["--headless"][..], 60),
        (&["--headless", "--ticks", "7"], 7),
    ] {
        let states = states(args);
        assert_eq!(states.len(), 1);
        assert_eq!(states[0].tick, tick);
    }
}

#[test]
fn the_player_stands_where_it_started() {
    let start = states(&["--headless", "--ticks", "0"]).remove(0);
    let state = states(&["--headless", "--ticks", "120"]).remove(0);
    assert_eq!(state.scene, "first_scene");
    assert_eq!(state.digest.len(), 16);
    assert_eq!(state.creatures.len(), 1);
    let player = &state.creatures[0];
    assert_eq!(player.name, "Player");
    assert_eq!(player.position, start.creatures[0].position);
    assert_eq!(player.velocity, Vec2 { x: 0.0, y: 0.0 });
    assert!(player.is_grounded);
}

#[test]
fn every_nth_tick_is_a_line_of_its_own() {
    let states = states(&["--headless", "--ticks", "10", "--every", "4"]);
    let ticks: Vec<u64> = states.iter().map(|state| state.tick).collect();
    assert_eq!(ticks, [0, 4, 8, 10]);
}

#[test]
fn held_directions_move_the_player() {
    let end = |hold| {
        let args = ["--headless", "--ticks", "5", "--every", "5", "--hold", hold];
        let mut states = states(&args);
        let mut player = |line: usize| states[line].creatures.remove(0);
        let (start, end) = (player(0).position, player(1).position);
        (end.x - start.x, end.y - start.y)
    };
    let (x, y) = end("right");
    assert!(x > 0.0 && y == 0.0, "({x}, {y})");
    let (x, y) = end("left,up");
    assert!(x < 0.0 && y < 0.0, "({x}, {y})");
}

/// The player walks past the dummy, which a dump lists after it.
#[test]
fn a_dump_has_every_creature_and_only_the_player_walks() {
    let args = ["--headless", "--test-scene", "dummy", "--hold", "right"];
    let states = states(&[&args[..], &["--every", "30", "--ticks", "90"]].concat());
    assert_eq!(states.len(), 4);
    let mut last = 0.0;
    for state in &states {
        let [player, dummy] = &state.creatures[..] else {
            panic!("{} creatures", state.creatures.len());
        };
        assert_eq!((&player.name[..], &dummy.name[..]), ("Player", "Dummy"));
        assert!(player.position.x > last);
        last = player.position.x;
        assert_eq!(dummy.position, Vec2 { x: 20.0, y: 12.0 });
        assert_eq!(dummy.velocity, Vec2 { x: 0.0, y: 0.0 });
        assert_eq!(dummy.is_grounded, state.tick > 0);
    }
    assert!(last > 22.0, "{last}");
}

/// The scenes' own tests are in `sim`: this one is about the option.
#[test]
fn a_test_scene_is_where_the_run_starts() {
    let args = ["--headless", "--test-scene", "wall", "--hold", "right"];
    let states = states(&[&args[..], &["--every", "60"]].concat());
    assert!(states.iter().all(|state| state.scene == "wall"));
    let [start, end] = [0, 1].map(|line| &states[line].creatures[0]);
    assert_eq!(start.position, Vec2 { x: 16.0, y: 12.0 });
    assert_eq!(end.position, Vec2 { x: 22.0, y: 12.0 });
    assert_eq!(end.velocity, Vec2 { x: 0.0, y: 0.0 });
    assert!(end.is_grounded);
}

#[test]
fn an_unknown_test_scene_lists_the_ones_there_are() {
    let output = game(&["--headless", "--test-scene", "nope"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(text(&output.stdout), "");
    let scenes = "The scenes are: flat, wall, step, gap, ceiling, corner, edge, dummy, brink, duel, \
                  pen, crawl, rough, ledge, shaft.";
    let stderr = text(&output.stderr);
    assert!(stderr.contains("'nope'") && stderr.contains(scenes));
}

/// Beside the files of these tests.
const JUMP_THE_GAP: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/scripts/jump_the_gap.ron"
);

/// Every tick of a script beside these tests.
///
/// Each of the axe's scripts shows one outcome of a fight, with the axe as its files have
/// it, which the owner tunes. If that takes the outcome away, the script's test fails and
/// says what to change. The rules themselves are tested in `sim`, and tuning breaks none of
/// those tests.
fn play(script: &str) -> Vec<State> {
    let path = format!("{}/tests/scripts/{script}", env!("CARGO_MANIFEST_DIR"));
    states(&["--headless", "--script", &path, "--every", "1"])
}

/// Of 6 blocks, from the ground to standing on it. The top is row 20.
#[test]
fn the_climb_script_hangs_and_gets_up() {
    let states = play("climb_a_ledge.ron");
    let ledge = |tick: usize| &states[tick].creatures[0].ledge;
    assert_eq!(*ledge(60), None);
    for tick in 95..110 {
        assert_eq!(*ledge(tick), Some(Ledge::Hanging), "{tick}");
    }
    assert!(matches!(ledge(110), Some(Ledge::Climbing { left: 1.. })));
    let player = &states.last().unwrap().creatures[0];
    assert_eq!(player.ledge, None);
    assert!(player.is_grounded);
    assert_eq!(player.position, Vec2 { x: 28.0, y: 16.0 });
}

/// From one wall to the other three times, each ledge higher than the last, and up.
#[test]
fn the_jump_script_goes_up_between_two_walls() {
    let states = play("jump_between_ledges.ron");
    for (tick, x, y) in [
        (169, 32.0, 18.25),
        (219, 27.0, 15.25),
        (269, 32.0, 12.25),
        (319, 27.0, 9.25),
    ] {
        let player = &states[tick].creatures[0];
        assert_eq!(player.ledge, Some(Ledge::Hanging), "{tick}");
        assert_eq!(player.position, Vec2 { x, y }, "{tick}");
        assert_eq!(states[tick + 1].creatures[0].ledge.is_none(), tick != 319);
    }
    let player = &states.last().unwrap().creatures[0];
    assert!(player.is_grounded);
    assert_eq!(player.position, Vec2 { x: 25.0, y: 6.0 });
}

/// If tuning the sword or `hold_push` breaks it, the sword's hit isn't a light one any more.
#[test]
fn the_shake_script_holds_on_through_the_sword() {
    let states = play("shaken_on_a_ledge.ron");
    let player = |tick: usize| &states[tick].creatures[0];
    let hit: Vec<usize> = (1..states.len())
        .filter(|tick| player(*tick).hp < player(tick - 1).hp)
        .collect();
    assert_eq!(hit.len(), 2, "{hit:?}");
    assert_eq!(player(hit[0]).ledge, Some(Ledge::Hanging));
    for tick in hit[0]..245 {
        assert_eq!(player(tick).ledge, Some(Ledge::Hanging), "{tick}");
    }
    // The climb waits.
    assert!(matches!(player(hit[1]).ledge, Some(Ledge::Climbing { .. })));
    assert_eq!(player(hit[1]).ledge, player(hit[1] + 10).ledge);
    assert_ne!(player(hit[1]).ledge, player(hit[1] + 11).ledge);
    let last = &states.last().unwrap().creatures[0];
    assert!(last.is_grounded);
    assert_eq!(last.position, Vec2 { x: 2.0, y: 16.0 });
}

/// At a walk, in the air, and with the sword: it faces and goes the new way at once, and
/// its body is round a few ticks later.
#[test]
fn a_script_turns_back_and_forth() {
    let states = play("turn.ron");
    let player = |tick: usize| &states[tick].creatures[0];
    let mut turns = Vec::new();
    for tick in 1..states.len() {
        let (before, now) = (player(tick - 1), player(tick));
        if before.facing == now.facing {
            assert!(now.turn == 0 || now.turn == before.turn + 1, "{tick}");
            continue;
        }
        let towards = if now.facing == Facing::Right {
            1.0
        } else {
            -1.0
        };
        assert!((now.velocity.x - before.velocity.x) * towards > 0.0);
        assert_eq!(now.turn, 1);
        let end = (tick..states.len()).find(|&later| player(later).turn == 0);
        let ticks = end.expect("scripts/turn.ron: it ends in a turn") - tick + 1;
        turns.push((ticks, now.is_grounded, now.weapon.as_deref()));
    }
    let (axe, sword) = (Some("test:iron_axe"), Some("test:iron_sword"));
    let expected = [(true, axe), (true, axe), (false, axe), (true, sword)];
    assert_eq!(turns.len(), expected.len(), "{turns:?}");
    for (turn, expected) in turns.iter().zip(expected) {
        assert_eq!((turn.1, turn.2), expected);
        assert_eq!(turn.0, turns[0].0);
    }
}

/// Swings until none is left, clicks in vain, and swings again once some is back.
#[test]
fn a_script_runs_out_of_stamina() {
    let states = play("out_of_stamina.ron");
    let player = |tick: usize| &states[tick].creatures[0];
    let refused: Vec<usize> = (0..states.len())
        .filter(|&tick| player(tick).is_refused)
        .collect();
    let [refused] = refused[..] else {
        panic!("scripts/out_of_stamina.ron: one press is refused, not {refused:?}");
    };
    assert_eq!(player(refused).stamina, 0.0);
    assert!(player(refused).r#move.is_none());
    let starts = |tick: &usize| {
        let current = player(*tick).r#move.as_ref();
        current.is_some_and(|current| current.tick == 1)
    };
    let swings: Vec<usize> = (0..states.len()).filter(starts).collect();
    let (before, after): (Vec<usize>, Vec<usize>) =
        swings.iter().partition(|&&tick| tick < refused);
    assert!(before.len() > 1 && after.len() == 1, "{swings:?}");
    for tick in swings {
        assert!(player(tick).stamina < player(tick - 1).stamina);
    }
}

fn axe() -> &'static WeaponType {
    data::assets::init();
    match &data::assets::items::get("test:iron_axe").unwrap().item_type {
        ItemType::Weapon(axe) => axe,
        _ => panic!("the axe isn't a weapon"),
    }
}

/// The key of the axe's strike, and of its parry.
fn axe_moves() -> [&'static str; 2] {
    let moveset = axe().moveset.as_ref().unwrap();
    let moveset = data::assets::movesets::get(moveset).unwrap();
    [&moveset.strikes[0], &moveset.parries[0]]
}

fn has_hit(creature: &Creature) -> bool {
    let swing = creature.r#move.as_ref();
    swing.is_some_and(|swing| !swing.hits.is_empty())
}

/// How long the swing is, and what it takes, comes from the move's and the axe's files.
#[test]
fn a_script_swings_the_axe_at_the_dummy() {
    let axe = axe();
    let [key, _] = axe_moves();
    let swing = data::assets::moves::get(key).unwrap();
    let [startup, active, end] = swing
        .last_ticks()
        .map(|tick| (tick as f32 * axe.weight_index).round() as u32);
    let MoveKind::Strike { damage, .. } = swing.kind else {
        panic!("the axe's strike is a parry");
    };
    let hp_after = (100.0 - damage * axe.weight_index).max(0.0);

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/scripts/axe_overhead.ron"
    );
    // The script can be shorter than a swing that has been made longer.
    let ticks = (end + 40).to_string();
    let output = game(&[
        "--headless",
        "--script",
        path,
        "--every",
        "1",
        "--ticks",
        &ticks,
    ]);
    assert_eq!(output.status.code(), Some(0));
    let mut pressed = None;
    let mut swung = 0;
    let mut last_hits = Vec::new();
    let mut was_out = false;
    let mut moved_by = 0.0;
    for line in text(&output.stdout).lines() {
        let state: State = ron::from_str(line).unwrap();
        let [mut player, dummy]: [Creature; 2] = state.creatures.try_into().unwrap();
        let hits = player
            .r#move
            .as_mut()
            .map(|swing| mem::take(&mut swing.hits));
        if let Some(hits) = hits {
            let new = hits.len() - last_hits.len();
            assert!(new == 0 || player.r#move.as_ref().unwrap().phase == Phase::Active);
            assert!(hits.iter().all(|hit| hit.creature == 1));
            last_hits = hits;
        }
        if player.r#move.is_some() {
            pressed.get_or_insert(state.tick);
        }
        let tick = pressed.map_or(0, |pressed| state.tick - pressed + 1) as u32;
        assert!(
            !last_hits.is_empty() || tick < active,
            "scripts/axe_overhead.ron: the axe misses the dummy. Change `tick: 26`, in which the \
             player stops and swings: later is nearer to the dummy"
        );
        // A hit pushes the way the player faces, and moves from the next tick on.
        assert_eq!((player.push, &player.balance), (0.0, &Balance::Steady));
        let moved = dummy.position.x - 20.0;
        if last_hits.is_empty() {
            assert_eq!((dummy.push, &dummy.balance), (0.0, &Balance::Steady));
            assert_eq!(moved, 0.0);
        }
        // A body that is down can roll or slide back a little.
        let is_down = matches!(
            dummy.balance,
            Balance::Falling { .. } | Balance::GettingUp { .. }
        );
        let least = if is_down { 0.0 } else { moved_by };
        assert!(dummy.push >= 0.0 && moved >= least, "{line}");
        moved_by = moved;
        if let Balance::Stumbling { .. } = dummy.balance {
            panic!("a hit alone makes no stumble: {line}");
        }
        assert_eq!(player.hp, 100.0);
        let hp = if last_hits.is_empty() {
            100.0
        } else {
            hp_after
        };
        was_out |= dummy.hp == 0.0;
        // One that a single hit brings to 0 can have got up already.
        assert!(dummy.hp == hp || was_out && dummy.hp == 100.0, "{line}");
        assert_eq!(player.weapon.as_deref(), Some("test:iron_axe"));
        assert_eq!(player.facing, Facing::Right);
        assert_eq!((&dummy.weapon, &dummy.r#move), (&None, &None));
        assert_eq!(dummy.facing, Facing::Left);

        let expected = (1..=end).contains(&tick).then(|| Move {
            key: key.to_string(),
            tick,
            phase: if tick <= startup {
                Phase::Startup
            } else if tick <= active {
                Phase::Active
            } else {
                Phase::Recovery
            },
            hits: Vec::new(),
            is_parried: false,
            met: Vec::new(),
        });
        swung += u32::from(expected.is_some());
        assert_eq!(player.r#move, expected, "tick {}", state.tick);
    }
    assert_eq!(swung, end);
}

#[test]
fn a_script_misses_the_dummy() {
    let swing = data::assets::moves::get(axe_moves()[0]).unwrap();
    let MoveKind::Strike { own_push, .. } = swing.kind else {
        panic!("the axe's strike is a parry");
    };
    let states = play("axe_miss.ron");
    for state in &states {
        assert!(
            !has_hit(&state.creatures[0]),
            "scripts/axe_miss.ron: the axe reaches the dummy. Step back from it before the \
             swing: begin `inputs` with `(tick: 1, actions: (direction: Left)), (tick: 16, \
             actions: (direction: Right)), (tick: 17),`, or walk for longer than those 15 \
             ticks and swing later"
        );
        let dummy = &state.creatures[1];
        assert_eq!((dummy.hp, dummy.push), (100.0, 0.0));
        assert_eq!(dummy.balance, Balance::Steady);
    }
    // What it costs comes as the blow ends, and not before.
    let strikes = |player: &Creature| {
        let swing = player.r#move.as_ref();
        swing.is_some_and(|swing| swing.phase == Phase::Active)
    };
    let mut players = states.iter().map(|state| &state.creatures[0]);
    assert!(players.clone().any(strikes));
    let pushed = players.find(|player| player.push != 0.0);
    assert_eq!(
        pushed.is_some(),
        own_push != 0.0,
        "is the player pushed, by an `own_push` of {own_push}?"
    );
    assert!(pushed.is_none_or(strikes));
}

/// The sword's light swing: a hit on the move, which leaves the dummy on its feet.
#[test]
fn a_script_slashes_the_dummy_on_the_way() {
    let states = play("sword_slash.ron");
    let is_slash = |state: &&State| {
        let slash = state.creatures[0].r#move.as_ref();
        slash.is_some_and(|slash| slash.key == "soulrend:sword/slash")
    };
    let slash: Vec<&State> = states.iter().filter(is_slash).collect();
    assert!(!slash.is_empty(), "the pick or the click does nothing");
    let hit = slash.iter().find(|state| has_hit(&state.creatures[0]));
    let hit = hit.expect(
        "scripts/sword_slash.ron: the sword misses the dummy. Click in a later tick than `tick: 20`, \
         nearer to it",
    );
    assert_eq!(hit.creatures[0].weapon.as_deref(), Some("test:iron_sword"));
    assert!(hit.creatures[1].hp < 100.0);
    for pair in slash.windows(2) {
        assert!(pair[1].creatures[0].position.x > pair[0].creatures[0].position.x);
    }
    let down = |state: &State| {
        let balance = &state.creatures[1].balance;
        matches!(balance, Balance::Falling { .. } | Balance::GettingUp { .. })
    };
    assert!(!states.iter().any(down));
}

/// A parry with the sword opens the same chance as one with the axe.
#[test]
fn a_script_makes_the_dummy_fall_with_the_sword() {
    let states = play("sword_fall.ron");
    let blow = states.iter().position(|state| {
        let swing = state.creatures[1].r#move.as_ref();
        swing.is_some_and(|swing| swing.is_parried)
    });
    let blow = blow.expect("scripts/sword_fall.ron: move `parry: true` to 6 ticks before the blow");
    let dummy = |tick: usize| &states[tick].creatures[1];
    assert!(matches!(dummy(blow).balance, Balance::Stumbling { .. }));
    let hit = states.iter().position(|state| has_hit(&state.creatures[0]));
    let hit = hit.expect("scripts/sword_fall.ron: move `strike: true` to an earlier tick");
    assert!(matches!(dummy(hit - 1).balance, Balance::Stumbling { .. }));
    assert!(matches!(dummy(hit).balance, Balance::Falling { .. }));
    assert!(states.iter().all(|state| state.creatures[0].hp == 100.0));
}

/// The state in which the player parries the dummy's first blow.
fn parried<'a>(script: &str, states: &'a [State]) -> &'a State {
    let blow = states.iter().find(|state| {
        let dummy = &state.creatures[1];
        has_hit(dummy) || dummy.r#move.as_ref().is_some_and(|swing| swing.is_parried)
    });
    let blow = blow.unwrap_or_else(|| {
        panic!(
            "scripts/{script}: the dummy never hits the player. Look at `tick: 29`, in which they stop: \
             later is nearer to the dummy. And at `ticks`: the script can end before the blow"
        )
    });
    let met = blow.creatures[0].r#move.as_ref();
    let met = met.and_then(|parry| parry.met.first());
    let result = met.map(|met| met.result);
    assert_ne!(
        result,
        Some(ParryResult::LineNotCovered),
        "scripts/{script}: no tick helps, since `lines` in the axe's parry, moves/axe/parry.ron, \
         doesn't have the `line` of its strike, moves/axe/overhead.ron"
    );

    let parry = &data::assets::moves::get(axe_moves()[1]).unwrap().kind;
    let MoveKind::Parry { ticks, .. } = parry else {
        panic!("the axe's parry is a strike");
    };
    let middle = (ticks.0 + ticks.1) as f32 / 2.0 * axe().weight_index;
    assert_eq!(
        result,
        Some(ParryResult::Parried),
        "scripts/{script}: the dummy's blow comes in tick {}, and the parry doesn't stop it. Move \
         the line with `parry: true` to tick {}, and any line after it by as much",
        blow.tick,
        blow.tick + 1 - middle.round() as u64
    );
    blow
}

/// The first blow is parried, so what takes `hp` is a later one.
fn assert_keeps_hp(script: &str, states: &[State]) {
    assert!(
        states.iter().all(|state| state.creatures[0].hp == 100.0),
        "scripts/{script}: a later blow hits the player. Give it fewer `ticks`, to end before that"
    );
}

#[test]
fn a_script_parries_the_dummys_swing() {
    let states = play("axe_parry.ron");
    let blow = parried("axe_parry.ron", &states);
    let [player, dummy] = &blow.creatures[..] else {
        panic!("{} creatures", blow.creatures.len());
    };
    let parry = player.r#move.as_ref().unwrap();
    assert_eq!((parry.met[0].creature, parry.met[0].tick), (1, parry.tick));
    assert_eq!((&parry.key[..], parry.hits.len()), (axe_moves()[1], 0));
    let swing = dummy.r#move.as_ref().unwrap();
    assert!(swing.is_parried && swing.hits.is_empty());
    assert_keeps_hp("axe_parry.ron", &states);
}

/// The reward of a parry: any hit on a creature that stumbles makes it fall.
#[test]
fn a_script_makes_the_dummy_fall() {
    let states = play("axe_fall.ron");
    let blow = parried("axe_fall.ron", &states).tick;
    let [strike, parry] = axe_moves();
    let last_in = |key: &str| {
        let is_in = |state: &&State| {
            let now = state.creatures[0].r#move.as_ref();
            now.is_some_and(|now| now.key == key)
        };
        states.iter().filter(is_in).map(|state| state.tick).max()
    };
    assert!(
        last_in(strike).is_some(),
        "scripts/axe_fall.ron: the click does nothing, since it comes during the parry. Move the line \
         with `strike: true` to tick {} or a little later",
        last_in(parry).unwrap() + 1
    );

    let stumbles = |state: &&State| matches!(state.creatures[1].balance, Balance::Stumbling { .. });
    let stumble = states.iter().filter(stumbles).map(|state| state.tick).max();
    let stumble = stumble.expect(
        "scripts/axe_fall.ron: the parry doesn't make the dummy stumble, so no hit makes it fall. Give \
         moves/axe/parry.ron a higher `push`",
    );
    let hit = states.iter().position(|state| has_hit(&state.creatures[0]));
    let hit = hit.expect(
        "scripts/axe_fall.ron: the axe never hits the dummy. Move the line with `strike: true` to an \
         earlier tick, or walk up to the dummy before it. Or the script ends before the hit: give it \
         more `ticks`",
    );
    assert!(
        stumbles(&&states[hit - 1]),
        "scripts/axe_fall.ron: the axe hits in tick {}, too late: the dummy stumbles from {blow} to \
         {stumble}. Move the line with `strike: true` to an earlier tick, but not before {}, when \
         the parry is over, or give moves/axe/parry.ron a higher `stumble`",
        states[hit].tick,
        last_in(parry).unwrap() + 1
    );

    let kind = |balance: &Balance| mem::discriminant(balance);
    let mut kinds: Vec<_> = states[hit..]
        .iter()
        .map(|state| kind(&state.creatures[1].balance))
        .collect();
    kinds.dedup();
    // What comes after that doesn't matter.
    kinds.truncate(3);
    let expected = [
        Balance::Falling { left: 0 },
        Balance::GettingUp { left: 0 },
        Balance::Steady,
    ];
    assert_eq!(
        kinds,
        expected.each_ref().map(kind),
        "scripts/axe_fall.ron: the dummy doesn't fall, get up and stand. If the script ends before it \
         stands, give it more `ticks`"
    );
    assert_keeps_hp("axe_fall.ron", &states);
}

/// The example in docs/spec/debug-tools.md#replays.
#[test]
fn a_script_jumps_the_gap() {
    let run = |path: &str| {
        let output = game(&["--headless", "--script", path]);
        assert_eq!(output.status.code(), Some(0));
        // It has no build and no digest to warn about.
        let warnings = text(&output.stderr).lines();
        assert_eq!(
            warnings.filter(|line| !line.starts_with("Using ")).count(),
            0
        );
        text(&output.stdout).to_string()
    };
    let printed = run(JUMP_THE_GAP);
    let state: State = ron::from_str(&printed).unwrap();
    assert_eq!((state.scene.as_str(), state.tick), ("gap", 100));
    let player = &state.creatures[0];
    // The far side starts at 19.
    assert!(player.position.x > 19.0, "{player:?}");
    assert_eq!(player.position.y, 12.0);
    assert_eq!(player.velocity, Vec2 { x: 0.0, y: 0.0 });
    assert!(player.is_grounded);
    assert_eq!(run(JUMP_THE_GAP), printed);

    // It is the jump that crosses.
    let script = fs::read_to_string(JUMP_THE_GAP).unwrap();
    let walk = script.replace(", jump: true", "");
    assert_ne!(walk, script);
    let path = folder("walk_the_gap").join("walk.ron");
    fs::write(&path, walk).unwrap();
    let state: State = ron::from_str(&run(path.to_str().unwrap())).unwrap();
    assert!(state.creatures[0].position.y > 20.0);
}

/// It has to give every frame a scene to draw, and not the same one: the map is
/// 400 blocks by 100. It plays with the game's own params, as it does when frames
/// are measured. If it fails after tuning, change the ticks in the script.
#[test]
fn the_frame_log_script_stays_on_the_map_and_covers_it() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/scripts/frame_log.ron");
    let args = ["--headless", "--script", script, "--every", "10"];
    let states = states_in(&args, &game_as_it_is(&args));
    let end = states.last().unwrap().tick;
    assert!(end > 30 * 60, "--seconds 30 ends after the script: {end}");
    let places = states.iter().map(|state| &state.creatures[0].position);
    assert!(places.clone().all(|at| (0.0..398.0).contains(&at.x)));
    assert!(places.clone().all(|at| (0.0..96.0).contains(&at.y)));
    let left = places.clone().map(|at| at.x).fold(f32::MAX, f32::min);
    let right = places.map(|at| at.x).fold(f32::MIN, f32::max);
    assert!(right - left > 60.0, "from {left} to {right}");
}

#[test]
fn a_replay_from_another_build_plays_with_a_warning() {
    let path = folder("other_build").join("old.ron");
    fs::write(&path, "(version: 1, build: \"old\", ticks: 5)").unwrap();
    let output = game(&["--headless", "--script", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(0));
    assert!(text(&output.stdout).contains("tick:5,"));
    let warning = "was recorded with build old, and this is build ";
    assert!(text(&output.stderr).contains(warning));
}

#[test]
fn a_script_that_cant_be_read_is_named() {
    let folder = folder("bad_script");
    let version_2 = folder.join("2.ron");
    fs::write(&version_2, "(version: 2, ticks: 1)").unwrap();
    let reason = "it is version 2, and this build reads version 1.";
    for (path, reason) in [(folder.join("none.ron"), ""), (version_2, reason)] {
        let path = path.to_str().unwrap();
        let output = game_as_it_is(&["--headless", "--script", path]);
        let stderr = text(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{stderr}");
        assert_eq!(text(&output.stdout), "");
        let message = format!("Replay Error: Could not read '{path}': {reason}");
        assert!(stderr.starts_with(&message), "{stderr}");
        assert!(!stderr.contains("panicked"), "{stderr}");
    }
}

/// A copy of the test values in a new folder, with one piece of text in place of
/// another.
fn edited(test: &str, from: &str, to: &str) -> PathBuf {
    let values = fs::read_to_string(Path::new(TEST_VALUES).join("params.ron")).unwrap();
    assert!(values.contains(from), "{from} isn't in the file");
    let folder = folder(test);
    fs::write(folder.join("params.ron"), values.replace(from, to)).unwrap();
    folder
}

/// The one program, with no rebuild in between.
#[test]
fn data_changes_a_run() {
    let slow = edited("slow", "walk_speed: 9.0", "walk_speed: 4.5");
    let walked = |folder: &str| {
        let args = ["--headless", "--test-scene", "flat", "--hold", "right"];
        let args = [&args[..], &["--ticks", "20", "--data", folder]].concat();
        let output = game_as_it_is(&args);
        let using = format!("Using params.ron in '{folder}', not the game's own.\n");
        assert_eq!(text(&output.stderr), using);
        states_in(&args, &output)[0].creatures[0].position.x - 8.0
    };
    let (usual, slow) = (walked(TEST_VALUES), walked(slow.to_str().unwrap()));
    // A little less than at full speed from the first tick on.
    assert!((2.5..3.0).contains(&usual), "{usual}");
    assert!((1.3..1.5).contains(&slow), "{slow}");
}

/// And not a run with the game's own values, which would look like an answer
/// about the ones that were meant.
#[test]
fn a_bad_data_folder_is_an_error() {
    let (gravity, octaves) = ("        gravity: 71.0,\n", "octaves: 4");
    // (folder, what the message names)
    let cases = [
        (folder("no_params"), ""),
        (folder("no_params").join("none"), ""),
        (edited("broken", gravity, "gravity 22"), "Expected colon"),
        (edited("missing", gravity, ""), "`gravity`"),
        (edited("unknown", "gravity:", "gravty:"), "`gravty`"),
        (
            edited("unsound", octaves, "octaves: 0"),
            "`terrain.octaves`",
        ),
    ];
    for (folder, named) in cases {
        let data = folder.to_str().unwrap();
        let output = game_as_it_is(&["--headless", "--ticks", "1", "--data", data]);
        let stderr = text(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{stderr}");
        assert_eq!(text(&output.stdout), "");
        let path = folder.join("params.ron");
        let message = format!("Params Error: Could not read '{}': ", path.display());
        let reason = stderr.strip_prefix(&message);
        assert!(reason.is_some_and(|text| text.contains(named)), "{stderr}");
        assert!(!stderr.contains("panicked"), "{stderr}");
    }
}

/// Every other run here has the test values.
#[test]
fn the_games_own_params_run() {
    let args = ["--headless", "--ticks", "60"];
    let states = states_in(&args, &game_as_it_is(&args));
    assert_eq!(states[0].tick, 60);
}

#[test]
fn list_screens_prints_each_key_on_a_line() {
    let output = game_as_it_is(&["--headless", "--list-screens"]);
    assert_eq!(output.status.code(), Some(0));
    let keys: Vec<&str> = text(&output.stdout).lines().collect();
    assert!(keys.is_sorted(), "{keys:?}");
    for key in ["soulrend:background/main_menu", "soulrend:inventory"] {
        assert!(keys.contains(&key), "{key} isn't in {keys:?}");
    }
}

#[test]
fn an_unknown_screen_exits_2_with_the_closest_keys() {
    let path = folder("unknown_screen").join("a.png");
    let out = path.to_str().unwrap();
    let output = game(&["--headless", "--out", out, "--screen", "soulrend:inventry"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(text(&output.stdout), "");
    let stderr = text(&output.stderr);
    assert!(stderr.contains("screens are: soulrend:inventory, "));
    assert!(stderr.contains("\n\nUsage: game"));
    assert!(!path.exists());
}

const BACKGROUND: [u8; 4] = [20, 20, 25, 255];

/// An empty folder for one test's files.
fn folder(test: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// The state that a run ends in, and the picture it saves at `path`.
fn picture(args: &[&str], path: &Path) -> (State, Pixels) {
    let out = ["--headless", "--out", path.to_str().unwrap()];
    let state = states(&[&out, args].concat()).pop().unwrap();
    (state, Pixels::from_png(&fs::read(path).unwrap()).unwrap())
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn out_saves_the_last_tick_as_a_png() {
    // Two folders that aren't there yet.
    let path = folder("out_saves").join("a/b/wall.png");
    let (state, picture) = picture(&["--test-scene", "wall"], &path);
    assert_eq!((state.scene.as_str(), state.tick), ("wall", 60));
    assert_eq!((picture.width, picture.height), (1920, 1080));
    let pixels = picture.bytes.as_chunks::<4>().0;
    let colours: HashSet<&[u8; 4]> = pixels.iter().collect();
    assert!(colours.len() > 10, "{} colours", colours.len());
    assert!(colours.iter().all(|colour| colour[3] == 255));
    // The wall is the map's columns 24 and 25, and the view starts at its left end.
    let row = |x| picture.get(x, 300);
    assert_eq!([row(767), row(832)], [BACKGROUND; 2]);
    assert_ne!(row(800), BACKGROUND);
}

/// What a run with `--screen` prints, and the picture it saves at `path`.
fn screen(key: &str, args: &[&str], path: &Path) -> (String, Pixels) {
    let start = ["--headless", "--out", path.to_str().unwrap()];
    let output = game(&[&start[..], &["--screen", key], args].concat());
    let stderr = text(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{args:?}: {stderr}");
    let picture = Pixels::from_png(&fs::read(path).unwrap()).unwrap();
    assert_eq!((picture.width, picture.height), (1920, 1080));
    (text(&output.stdout).to_string(), picture)
}

/// How many pixels differ in these columns and rows.
fn differences(a: &Pixels, b: &Pixels, columns: Range<u32>, rows: Range<u32>) -> usize {
    let pixels = rows.flat_map(|y| columns.clone().map(move |x| (x, y)));
    pixels.filter(|&(x, y)| a.get(x, y) != b.get(x, y)).count()
}

/// A new instance has an axe in the first hotbar slot, whose middle is at 400,870.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_screen_with_slots_is_drawn_over_a_new_instance() {
    let path = folder("inventory").join("a.png");
    let (printed, away) = screen("soulrend:inventory", &[], &path);
    assert_eq!(printed, "");
    // Beside the screen's window, which starts at 310, is play, without its bars.
    let (_, play) = picture(&["--ticks", "0"], &path);
    assert_eq!(differences(&away, &play, 0..310, 0..1000), 0);
    assert_ne!(differences(&away, &play, 0..310, 1000..1080), 0);
    assert_ne!(differences(&away, &play, 310..1610, 120..960), 0);
    // The tooltip reaches out of the slot, to the right of the mouse.
    let (_, over) = screen("soulrend:inventory", &["--mouse", "400,870"], &path);
    assert_ne!(differences(&over, &away, 460..800, 0..1080), 0);
}

/// The hotbar's third slot, since a new player has an axe and a sword in the first two.
/// It is 120x120 about 680,870.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn an_item_is_drawn_in_its_slot() {
    let path = folder("item").join("a.png");
    let inventory = |args: &[&str]| screen("soulrend:inventory", args, &path).1;
    let filled = inventory(&["--item", "hotbar:2=test:iron_axe"]);
    let empty = inventory(&[]);
    let changed = |columns, rows| differences(&filled, &empty, columns, rows);
    let slot = changed(620..740, 810..930);
    assert_ne!(slot, 0);
    assert_eq!(changed(0..1920, 0..1080), slot);
}

/// The actions on the one line that a click prints.
fn actions(printed: &str) -> Vec<UiAction> {
    assert_eq!(printed.lines().count(), 1, "{printed}");
    ron::from_str(printed).unwrap()
}

/// Both ways: into an empty hand, and from the hand into an empty slot.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn clicking_a_slot_swaps_it_with_the_mouse() {
    let path = folder("click_slot").join("a.png");
    let inventory = |args: &[&str]| screen("soulrend:inventory", args, &path);
    let first = SlotBinding::Hotbar(0);
    let (printed, taken) = inventory(&["--mouse", "400,870", "--click"]);
    assert_eq!(actions(&printed), [UiAction::SwitchItemWithMouse(first)]);
    // The hand has the axe now, and an empty slot has no tooltip.
    let (_, before) = inventory(&["--mouse", "400,870"]);
    assert_ne!(differences(&taken, &before, 460..1610, 0..1080), 0);

    let third = SlotBinding::Hotbar(2);
    let mouse = ["--mouse", "680,870"];
    let click = ["--item", "mouse=test:iron_axe", "--click"];
    let (printed, put) = inventory(&[&mouse[..], &click].concat());
    assert_eq!(actions(&printed), [UiAction::SwitchItemWithMouse(third)]);
    // As if it had been there from the start.
    let item = ["--item", "hotbar:2=test:iron_axe"];
    assert!(inventory(&[&mouse[..], &item].concat()).1 == put);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_main_slots_are_clicked_from_the_first_to_the_last() {
    let path = folder("click_main_slots").join("a.png");
    for (mouse, slot) in [("820,210", 0), ("1520,490", 17)] {
        let args = ["--mouse", mouse, "--click"];
        let (printed, _) = screen("soulrend:inventory", &args, &path);
        let swap = UiAction::SwitchItemWithMouse(SlotBinding::Inventory(slot));
        assert_eq!(actions(&printed), [swap]);
    }
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_click_on_nothing_changes_nothing() {
    let path = folder("click_nothing").join("a.png");
    let inventory = |args: &[&str]| screen("soulrend:inventory", args, &path);
    let (printed, clicked) = inventory(&["--mouse", "1400,660", "--click"]);
    assert_eq!(printed, "[]\n");
    assert!(inventory(&["--mouse", "1400,660"]).1 == clicked);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_click_that_leaves_the_screen_shows_what_comes_next() {
    let path = folder("click_play").join("a.png");
    let args = ["--mouse", "960,840", "--click"];
    let (printed, picture) = screen("soulrend:background/main_menu", &args, &path);
    let manager = "soulrend:instance_manager";
    assert_eq!(actions(&printed), [UiAction::OpenMenu(manager.to_string())]);
    // As it is drawn by itself.
    assert!(screen(manager, &[], &path).1 == picture);
}

/// What comes next is play, as a run of no ticks draws it.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn clicking_close_shows_play_without_the_inventory() {
    let folder = folder("click_close");
    let args = ["--mouse", "1080,660", "--click"];
    let (printed, closed) = screen("soulrend:inventory", &args, &folder.join("a.png"));
    assert_eq!(actions(&printed), [UiAction::CloseCurrentMenu]);
    let (_, play) = picture(&["--ticks", "0"], &folder.join("b.png"));
    assert!(closed == play);
}

/// The play button is 960x240 about 960,840.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_screen_with_no_slots_is_drawn_by_itself() {
    let path = folder("main_menu").join("a.png");
    let menu = |args: &[&str]| screen("soulrend:background/main_menu", args, &path).1;
    let away = menu(&[]);
    for (x, y) in [(0, 0), (1919, 0), (0, 1079), (1919, 1079)] {
        assert_ne!(away.get(x, y), BACKGROUND, "{x}, {y}");
    }
    let hovered = menu(&["--mouse", "960,840"]);
    assert_ne!(differences(&hovered, &away, 480..1440, 720..960), 0);
    assert_eq!(differences(&hovered, &away, 0..1920, 0..720), 0);
    // Nothing is clicked: that would leave the menu.
    let pressed = menu(&["--mouse", "960,840", "--press"]);
    assert_ne!(differences(&pressed, &hovered, 480..1440, 720..960), 0);
    assert_ne!(differences(&pressed, &away, 480..1440, 720..960), 0);
    assert_eq!(differences(&pressed, &away, 0..1920, 0..720), 0);
}

/// A slot has no pressed look, and only letting go swaps.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn pressing_on_a_slot_changes_nothing() {
    let path = folder("press_slot").join("a.png");
    let hovered = screen("soulrend:inventory", &["--mouse", "400,870"], &path);
    let args = ["--mouse", "400,870", "--press"];
    assert!(screen("soulrend:inventory", &args, &path) == hovered);
}

/// The axe is in the first slot, and the third leaves the hand empty.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_script_picks_a_slot_and_the_picture_shows_it() {
    let folder = folder("pick");
    let run = |pick: usize| {
        let script = folder.join(format!("{pick}.ron"));
        let text = format!(
            "(version: 1, scene: \"flat\", ticks: 30, inputs: [(tick: 5, actions: (pick: {pick}))])"
        );
        fs::write(&script, text).unwrap();
        let args = ["--script", script.to_str().unwrap()];
        picture(&args, &folder.join("a.png")).1
    };
    let (first, third) = (run(0), run(2));
    let changed = |columns, rows| differences(&first, &third, columns, rows);
    // The player's hitbox ends at column 320. The axe reaches out in front of it, and
    // with an empty hand the body leaves its stance. How far is for the axe's files.
    let axe = changed(320..1920, 0..972);
    let (above, slots) = (changed(0..1920, 0..972), changed(480..792, 972..1068));
    assert!(axe > 0 && slots > 0, "{axe}, {slots}");
    assert_eq!(changed(0..1920, 0..1080), above + slots);
}

/// Not between the last two, as in the window. A tick of walking is 5 pixels.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_picture_is_of_the_last_tick_itself() {
    let folder = folder("last_tick");
    let script = folder.join("walk.ron");
    // With an empty hand it is upright by then.
    let text = "(version: 1, ticks: 20, inputs: [(tick: 1, actions: (direction: Right, pick: 2))])";
    fs::write(&script, text).unwrap();
    let args = ["--script", script.to_str().unwrap()];
    let (state, picture) = picture(&args, &folder.join("walk.png"));
    // The view is still at the map's left edge. The head's sprite is 16 pixels
    // into the hitbox, and nothing else near it is on this row.
    let hitbox = (state.creatures[0].position.x * 32.0).round() as u32;
    let head = (300..600).find(|&x| picture.get(x, 486) != BACKGROUND);
    assert_eq!(head, Some(hitbox + 16));
}

/// The view is 60 blocks wide and 33.75 high, and the map 64 by 36.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_camera_moves_the_picture_and_stays_on_the_map() {
    let folder = folder("camera");
    let wall = |camera: &[&str]| {
        let args = [&["--test-scene", "wall", "--ticks", "1"], camera].concat();
        picture(&args, &folder.join("a.png")).1
    };
    // Where the wall starts, on a row that nothing else is on.
    let left = |picture: &Pixels| (0..1920).find(|&x| picture.get(x, 300) != BACKGROUND);
    let player = wall(&[]);
    assert_eq!(left(&player), Some(24 * 32));
    // The middle of the player, who is at 16,12: the same picture.
    assert!(wall(&["--camera", "17,14"]) == player);
    // The view starts at 2, and the wall is at 24.
    assert_eq!(left(&wall(&["--camera", "32,14"])), Some(22 * 32));
    // The last 60 of the map's 64 blocks.
    let corner = wall(&["--camera", "100,100"]);
    assert_eq!(left(&corner), Some(20 * 32));
    assert!(wall(&["--camera", "34,19.125"]) == corner);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_picture_changes_nothing_in_the_dump() {
    let path = folder("same_dump").join("a.png");
    let args = ["--headless", "--ticks", "30", "--every", "10"];
    let out = [&args[..], &["--out", path.to_str().unwrap()]].concat();
    assert_eq!(text(&game(&out).stdout), text(&game(&args).stdout));
}

/// The player stands at 22,12 against the wall. The view's corner is at 0,0.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_overlay_is_in_the_picture_and_not_in_the_state() {
    let folder = folder("overlay");
    let wall = |name: &str, more: &[&str]| {
        let path = folder.join(name);
        let start = ["--headless", "--test-scene", "wall", "--hold", "right"];
        let out = ["--out", path.to_str().unwrap()];
        let output = game(&[&start[..], &out, more].concat());
        assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
        let picture = Pixels::from_png(&fs::read(&path).unwrap()).unwrap();
        (text(&output.stdout).to_string(), picture)
    };
    let (state, without) = wall("without.png", &[]);
    let (state_with, with) = wall("with.png", &["--overlay"]);
    assert_eq!(state_with, state);
    // The corners of the hitbox and of the wall's tile beside its head.
    let (green, cyan) = ([0, 255, 0, 255], [0, 255, 255, 255]);
    for (x, colour) in [(704, green), (768, cyan)] {
        assert_eq!(with.get(x, 384), colour, "{x}");
        assert_ne!(without.get(x, 384), colour, "{x}");
    }
    // The prompt is over the overlay, and above it.
    assert_eq!(differences(&with, &without, 0..1920, 0..96), 0);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_picture_that_cant_be_written_is_named() {
    let folder = folder("cant_write");
    let file = folder.join("file");
    fs::write(&file, "").unwrap();
    // In a file as if it were a folder, and in place of a folder.
    for path in [file.join("a.png"), folder] {
        let path = path.to_str().unwrap();
        let output = game(&["--headless", "--ticks", "5", "--out", path]);
        let stderr = text(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{stderr}");
        assert!(stderr.contains(&format!("Could not write '{path}'")));
        assert!(!stderr.contains("panicked"), "{stderr}");
        // The state is right all the same.
        assert!(text(&output.stdout).contains("tick:5,"));
    }
}

#[test]
fn the_same_run_prints_the_same() {
    let run = || game(&["--headless", "--ticks", "120"]).stdout;
    assert_eq!(text(&run()), text(&run()));
}

#[test]
fn help_goes_to_stdout() {
    let output = game_as_it_is(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(text(&output.stdout).starts_with("Usage: game"));
    assert_eq!(text(&output.stderr), "");
}

#[test]
fn a_bad_command_line_exits_2_with_the_usage_on_stderr() {
    let cases: [&[&str]; 10] = [
        &["--headless", "--nonsense"],
        &["--headless", "--ticks"],
        &["--headless", "--ticks", "-1"],
        &["--headless", "--ticks", "many"],
        &["--headless", "--every", "0"],
        &["--headless", "--hold", "jump"],
        &["--headless", "--hold", "up,down"],
        &["--headless", "--out"],
        &["--headless", "--camera", "1,2"],
        &["--headless", "--check", "assets"],
    ];
    for args in cases {
        let output = game_as_it_is(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert_eq!(text(&output.stdout), "", "{args:?}");
        assert!(text(&output.stderr).contains("\n\nUsage: game"), "{args:?}");
    }
}
