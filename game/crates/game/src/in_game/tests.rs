use data::assets;
use glam::vec2;
use sim::helper::direction::Direction;
use sim::instance::Instance;
use sim::player::Actions;
use sim::scene::{Scene, SceneMap};

use super::*;
use crate::replay::Playback;
use crate::runtime::{Key, Runtime};
use crate::state::GameState;

fn new_game() -> InGameState {
    assets::init();
    InGameState::new(Instance::new())
}

/// One frame, without drawing it.
fn frame(state: &mut InGameState, inputs: &Inputs, frame_time: f32) {
    state.read_inputs(inputs);
    state.advance(frame_time);
}

fn holding(keys: &[Key]) -> Inputs {
    Inputs {
        keys_down: keys.iter().copied().collect(),
        ..Default::default()
    }
}

/// In the frame in which it goes down.
fn pressing(key: Key) -> Inputs {
    Inputs {
        keys_pressed: [key].into(),
        ..holding(&[key])
    }
}

/// Runs, then turns back and jumps.
#[test]
fn the_same_keys_give_the_same_state_at_any_frame_rate() {
    /// After 120 ticks. The keys change after 60, which each of the frame times
    /// below has a frame end on.
    fn play(frame_time: f32) -> InGameState {
        let mut state = new_game();
        while state.instance.tick < 120 {
            let keys: &[Key] = if state.instance.tick < 60 {
                &[Key::D]
            } else {
                &[Key::A, Key::W]
            };
            frame(&mut state, &holding(keys), frame_time);
        }
        assert_eq!(state.instance.tick, 120);
        state
    }
    let expected = play(1.0 / 60.0);
    // The last is 6 ticks a frame, the most there can be.
    for frame_time in [1.0 / 30.0, 1.0 / 144.0, 1.0 / 240.0, 0.101] {
        let state = play(frame_time);
        assert!(state.instance == expected.instance, "{frame_time}");
        assert!(state.previous == expected.previous, "{frame_time}");
    }
}

/// The floor is one tile thick, and the player falls fast enough to be past it
/// after 100 ms.
#[test]
fn a_stall_doesnt_pass_the_player_through_a_tile() {
    const STALL: f32 = 0.1;
    assets::init();
    let mut scene = Scene::new("a".into(), "b".into(), "c".into(), (20, 40));
    scene.tiles = SceneMap::new(20, 40);
    for tile in &mut scene.tiles.tiles[20] {
        tile.update("test:grass".to_string());
    }
    let mut state = InGameState::new(Instance::with_scene(scene));
    let creature = &mut state.instance.player.creature;
    creature.movement.position = vec2(8.0, 17.0);
    creature.movement.velocity.y = 40.0;

    // In one step of the whole stall it would pass through.
    let mut in_one_step = creature.clone();
    in_one_step.update(&Actions::new(), &state.instance.scene().tiles, STALL);
    assert!(in_one_step.movement.position.y > 21.0);

    frame(&mut state, &Inputs::default(), STALL);
    let movement = &state.instance.player.creature.movement;
    assert_eq!(movement.position, vec2(8.0, 18.0));
    assert!(movement.is_grounded);
}

#[test]
fn a_dash_waits_for_the_next_tick_and_counts_once() {
    const QUARTER: f32 = 1.0 / 240.0;
    let mut state = new_game();
    frame(&mut state, &pressing(Key::R), QUARTER);
    // Held, and let go before the tick.
    frame(&mut state, &holding(&[Key::R]), QUARTER);
    frame(&mut state, &Inputs::default(), QUARTER);
    assert_eq!(state.instance.tick, 0);
    frame(&mut state, &Inputs::default(), QUARTER);
    assert_eq!(state.instance.tick, 1);
    assert!(state.instance.player.actions.dash);
    for _ in 0..4 {
        frame(&mut state, &Inputs::default(), QUARTER);
    }
    assert_eq!(state.instance.tick, 2);
    assert!(!state.instance.player.actions.dash);

    // With two ticks in the frame, only the first gets it.
    frame(&mut state, &pressing(Key::R), 1.0 / 30.0);
    assert_eq!(state.instance.tick, 4);
    assert!(!state.instance.player.actions.dash);
}

/// On the ground, with no time owed, so that a jump leaves in the next tick.
fn standing() -> InGameState {
    let mut state = new_game();
    frame(&mut state, &Inputs::default(), 1.0 / 60.0);
    assert!(state.instance.player.creature.movement.is_grounded);
    state
}

fn is_rising(state: &InGameState) -> bool {
    state.instance.player.creature.movement.velocity.y < 0.0
}

/// W goes down and up again between two frames, and no tick is due in the first
/// frame that hears of it.
#[test]
fn a_tap_on_w_between_two_ticks_jumps() {
    const HALF: f32 = 1.0 / 120.0;
    let tap = Inputs {
        keys_pressed: [Key::W].into(),
        ..Default::default()
    };
    // What is held in the frame after it, before the tick.
    for after in [Inputs::default(), pressing(Key::S)] {
        let mut state = standing();
        frame(&mut state, &tap, HALF);
        assert_eq!(state.instance.tick, 1);
        frame(&mut state, &after, HALF);
        assert_eq!(state.instance.tick, 2);
        // A recording of the tick's actions has the whole jump in it.
        assert!(state.instance.player.actions.jump);
        assert!(is_rising(&state));
        frame(&mut state, &Inputs::default(), 1.0 / 60.0);
        assert!(!state.instance.player.actions.jump);
    }
}

/// A tap that stayed would also jump again on landing.
#[test]
fn a_tap_counts_for_the_first_of_the_ticks_in_a_frame() {
    let tap = Inputs {
        keys_pressed: [Key::W].into(),
        ..Default::default()
    };
    let mut state = standing();
    frame(&mut state, &tap, 0.101);
    assert_eq!(state.instance.tick, 7);
    assert!(is_rising(&state));
    assert_eq!(state.instance.player.actions, Actions::new());
    for _ in 0..90 {
        frame(&mut state, &Inputs::default(), 1.0 / 60.0);
        assert!(!state.instance.player.actions.jump);
    }
    let movement = &state.instance.player.creature.movement;
    assert!(movement.is_grounded);
    assert_eq!(movement.position.y, 9.0);
}

/// It isn't kept for the landing.
#[test]
fn a_tap_in_the_air_does_nothing() {
    let play = |second: &Inputs| {
        let mut state = standing();
        frame(&mut state, &pressing(Key::W), 1.0 / 60.0);
        frame(&mut state, second, 1.0 / 60.0);
        for _ in 0..90 {
            frame(&mut state, &Inputs::default(), 1.0 / 60.0);
        }
        state.instance
    };
    let tap = Inputs {
        keys_pressed: [Key::W].into(),
        ..Default::default()
    };
    assert!(play(&tap) == play(&Inputs::default()));
}

/// The press adds nothing to a held W: it jumps in the same ticks as one that
/// was held from before, again on each landing.
#[test]
fn a_held_w_jumps_on_each_landing_as_without_the_press() {
    let play = |first: &Inputs| {
        let mut state = standing();
        let mut jumps = 0;
        for tick in 0..200 {
            let was_rising = is_rising(&state);
            let inputs = if tick == 0 {
                first
            } else {
                &holding(&[Key::W])
            };
            frame(&mut state, inputs, 1.0 / 60.0);
            jumps += u32::from(is_rising(&state) && !was_rising);
        }
        (state, jumps)
    };
    let (pressed, jumps) = play(&pressing(Key::W));
    let (held, held_jumps) = play(&holding(&[Key::W]));
    assert!(jumps > 1);
    assert_eq!(jumps, held_jumps);
    assert!(pressed.instance == held.instance);
}

#[test]
fn held_keys_go_to_every_tick_in_a_frame() {
    let mut state = new_game();
    frame(&mut state, &holding(&[Key::D]), 1.0 / 30.0);
    assert_eq!(state.instance.tick, 2);
    assert_eq!(state.instance.player.actions.direction, Direction::Right);
}

const SCRIPT: &str = "(version: 1, scene: \"gap\", ticks: 61, inputs: [
    (tick: 1, actions: (direction: Right)),
    (tick: 10, actions: (direction: Right, jump: true, dash: true)),
    (tick: 40, actions: (direction: Left)),
])";

/// The script in play, before its first tick.
fn scripted(text: &str) -> InGameState {
    assets::init();
    let mut runtime = Runtime::new();
    runtime.play(Playback::of(text));
    let GameState::InGame(state) = runtime.current_state else {
        panic!("the script hasn't started");
    };
    state
}

/// At uneven frame times, with keys held that a script ignores.
#[test]
fn a_script_ends_in_play_as_it_does_headless() {
    let mut playback = Playback::of(SCRIPT);
    let mut state = scripted(SCRIPT);
    let mut headless = playback.instance();
    while headless.tick < playback.end() {
        playback.step(&mut headless);
    }

    let mut live = pressing(Key::A);
    live.keys_pressed.insert(Key::W);
    let mut frames = 0;
    while !state.script_is_over() {
        // The last frame that has ticks owes more than there are left.
        frame(
            &mut state,
            &live,
            [1.0 / 144.0, 0.05, 1.0 / 60.0, 0.2][frames % 4],
        );
        frames += 1;
        assert!(frames < 1000);
    }
    assert_eq!(state.instance.tick, 61);
    assert!(state.instance == headless);
    // Nothing goes on after the end.
    frame(&mut state, &live, 0.1);
    assert!(state.instance == headless);
}

/// A frame of no time draws the instance exactly as it is, as a headless run
/// needs.
#[test]
fn a_new_game_shows_its_instance_as_it_is() {
    let mut state = new_game();
    frame(&mut state, &Inputs::default(), 0.0);
    assert_eq!(state.instance.tick, 0);
    assert!(state.shown() == state.instance.player.creature);
}

#[test]
fn the_creature_shown_is_part_of_the_way_from_the_last_tick() {
    let mut state = new_game();
    frame(&mut state, &holding(&[Key::D]), 1.0 / 60.0);
    frame(&mut state, &holding(&[Key::D]), 1.0 / 120.0);
    assert_eq!(state.instance.tick, 1);
    let (from, to) = (
        state.previous.movement.position,
        state.instance.player.creature.movement.position,
    );
    assert!(to.x > from.x);
    let shown = state.shown().movement.position;
    assert!(shown.abs_diff_eq(from.lerp(to, 0.5), 1e-4), "{shown}");
}
