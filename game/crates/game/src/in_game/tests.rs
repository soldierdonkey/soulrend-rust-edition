use data::assets;
use glam::vec2;
use sim::helper::direction::Direction;
use sim::instance::Instance;
use sim::player::Actions;
use sim::scene::{Scene, SceneMap};

use super::*;
use crate::runtime::Key;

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

#[test]
fn held_keys_go_to_every_tick_in_a_frame() {
    let mut state = new_game();
    frame(&mut state, &holding(&[Key::D]), 1.0 / 30.0);
    assert_eq!(state.instance.tick, 2);
    assert_eq!(state.instance.player.actions.direction, Direction::Right);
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
