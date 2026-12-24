//! Runs the game's own program with no window.
//!
//! Every command line here has `--headless` or `--help`. One with neither can
//! open the game fullscreen if its parsing breaks: test those in `args/tests.rs`.

use std::process::{Command, Output};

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
    is_grounded: bool,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Vec2 {
    x: f32,
    y: f32,
}

/// With no display to find, on the systems that name theirs in a variable.
fn game(args: &[&str]) -> Output {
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
    let output = game(args);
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

/// The scenes' own tests are in `sim`: this one is about the option.
#[test]
fn a_test_scene_is_where_the_run_starts() {
    let args = ["--headless", "--test-scene", "wall", "--hold", "right"];
    let states = states(&[&args[..], &["--every", "60"]].concat());
    assert!(states.iter().all(|state| state.scene == "wall"));
    let [start, end] = [0, 1].map(|line| &states[line].creatures[0]);
    assert_eq!(start.position, Vec2 { x: 8.0, y: 6.0 });
    assert_eq!(end.position, Vec2 { x: 11.0, y: 6.0 });
    assert_eq!(end.velocity, Vec2 { x: 0.0, y: 0.0 });
    assert!(end.is_grounded);
}

#[test]
fn an_unknown_test_scene_lists_the_ones_there_are() {
    let output = game(&["--headless", "--test-scene", "nope"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(text(&output.stdout), "");
    let scenes = "The scenes are: flat, wall, step, gap, ceiling, corner, edge.";
    let stderr = text(&output.stderr);
    assert!(stderr.contains("'nope'") && stderr.contains(scenes));
}

#[test]
fn the_same_run_prints_the_same() {
    let run = || game(&["--headless", "--ticks", "120"]).stdout;
    assert_eq!(text(&run()), text(&run()));
}

#[test]
fn help_goes_to_stdout() {
    let output = game(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(text(&output.stdout).starts_with("Usage: game"));
    assert_eq!(text(&output.stderr), "");
}

#[test]
fn a_bad_command_line_exits_2_with_the_usage_on_stderr() {
    let cases: [&[&str]; 8] = [
        &["--headless", "--nonsense"],
        &["--headless", "--ticks"],
        &["--headless", "--ticks", "-1"],
        &["--headless", "--ticks", "many"],
        &["--headless", "--every", "0"],
        &["--headless", "--hold", "jump"],
        &["--headless", "--hold", "up,down"],
        &["--headless", "--check", "assets"],
    ];
    for args in cases {
        let output = game(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert_eq!(text(&output.stdout), "", "{args:?}");
        assert!(text(&output.stderr).contains("\n\nUsage: game"), "{args:?}");
    }
}
