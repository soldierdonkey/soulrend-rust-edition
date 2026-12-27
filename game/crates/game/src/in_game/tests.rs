use std::fs;
use std::path::PathBuf;

use data::assets;
use data::params::Params;
use glam::vec2;
use sim::dummy::{Dummy, DummyStart};
use sim::helper::direction::Direction;
use sim::instance::Instance;
use sim::kinematics::Facing;
use sim::player::Actions;
use sim::scene::{Scene, SceneMap};
use sim::test_scenes;
use winit::keyboard::KeyCode;

use super::*;
use crate::input_state::InputState;
use crate::replay::{self, Playback, Recording};
use crate::runtime::{Key, Runtime};
use crate::state::GameState;

fn new_game() -> InGameState {
    assets::init();
    InGameState::new(Instance::new(&Params::for_tests()))
}

/// The same, with a dummy in the air to the player's right.
fn new_game_with_a_dummy() -> InGameState {
    assets::init();
    let params = Params::for_tests();
    let mut instance = Instance::new(&params);
    let start = DummyStart {
        start: vec2(16.0, 4.0),
        facing: Facing::Left,
        weapon: None,
        swings_every: None,
    };
    instance.dummies.push(Dummy::new(&start, &params));
    InGameState::new(instance)
}

/// One frame, without drawing it.
fn frame(state: &mut InGameState, inputs: &Inputs, frame_time: f32) {
    state.read_inputs(inputs);
    state.advance(frame_time, &Params::for_tests());
}

/// Counted in ticks from the last one, and still there after the press is gone.
#[test]
fn a_press_with_no_stamina_is_remembered_for_the_bar() {
    let mut state = new_game();
    let tick = 1.0 / 60.0;
    state.advance(tick, &Params::for_tests());
    assert_eq!(state.refused, None);
    state.instance.player.creature.stamina = 0.0;
    for expected in [Some(0), Some(1), Some(2)] {
        state.actions.strike = expected == Some(0);
        state.advance(tick, &Params::for_tests());
        assert_eq!(state.refused, expected);
    }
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

/// Runs, then turns back and jumps, while a dummy falls and lands.
#[test]
fn the_same_keys_give_the_same_state_at_any_frame_rate() {
    /// After 120 ticks. The keys change after 60, which each of the frame times
    /// below has a frame end on.
    fn play(frame_time: f32) -> InGameState {
        let mut state = new_game_with_a_dummy();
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
    assert_eq!(expected.previous.len(), 2);
    assert!(expected.instance.dummies[0].creature.movement.is_grounded);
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
    let params = Params::for_tests();
    let mut scene = Scene::new("a".into(), "b".into(), "c".into(), &params.terrain);
    scene.tiles = SceneMap::new(20, 40);
    for tile in &mut scene.tiles.tiles[20] {
        tile.update("test:grass".to_string());
    }
    let mut state = InGameState::new(Instance::with_scene(scene, &params));
    let creature = &mut state.instance.player.creature;
    creature.movement.position = vec2(8.0, 15.0);
    creature.movement.velocity.y = 80.0;

    // In one step of the whole stall it would pass through.
    let mut in_one_step = creature.clone();
    in_one_step.update(&state.instance.scene().tiles, STALL, &params);
    assert!(in_one_step.movement.position.y > 21.0);

    frame(&mut state, &Inputs::default(), STALL);
    let movement = &state.instance.player.creature.movement;
    assert_eq!(movement.position, vec2(8.0, 16.0));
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
    assert!(state.instance.player.creature.actions.dash);
    for _ in 0..4 {
        frame(&mut state, &Inputs::default(), QUARTER);
    }
    assert_eq!(state.instance.tick, 2);
    assert!(!state.instance.player.creature.actions.dash);

    // With two ticks in the frame, only the first gets it.
    frame(&mut state, &pressing(Key::R), 1.0 / 30.0);
    assert_eq!(state.instance.tick, 4);
    assert!(!state.instance.player.creature.actions.dash);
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
        assert!(state.instance.player.creature.actions.jump);
        assert!(is_rising(&state));
        frame(&mut state, &Inputs::default(), 1.0 / 60.0);
        assert!(!state.instance.player.creature.actions.jump);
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
    assert_eq!(state.instance.player.creature.actions, Actions::new());
    for _ in 0..90 {
        frame(&mut state, &Inputs::default(), 1.0 / 60.0);
        assert!(!state.instance.player.creature.actions.jump);
    }
    let movement = &state.instance.player.creature.movement;
    assert!(movement.is_grounded);
    assert_eq!(movement.position.y, 17.0);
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
    assert_eq!(
        state.instance.player.creature.actions.direction,
        Direction::Right
    );
}

const SCRIPT: &str = "(version: 1, scene: \"gap\", ticks: 61, inputs: [
    (tick: 1, actions: (direction: Right)),
    (tick: 10, actions: (direction: Right, jump: true, dash: true)),
    (tick: 40, actions: (direction: Left)),
])";

/// The script in play, before its first tick.
fn scripted(text: &str) -> InGameState {
    assets::init();
    let mut runtime = Runtime::new(Params::for_tests());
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
    let mut headless = playback.instance(&Params::for_tests());
    while headless.tick < playback.end() {
        playback.step(&mut headless, &Params::for_tests());
    }

    let mut live = pressing(Key::A);
    live.keys_pressed.insert(Key::W);
    state.swap_with_mouse(&SlotBinding::Hotbar(0));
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

/// By the keyboard's own events, since it repeats a key that is held.
#[test]
fn e_opens_and_closes_the_inventory_once_for_each_press() {
    let mut state = new_game();
    let mut keyboard = InputState::default();
    let window = vec2(1920.0, 1080.0);
    for expected in [Some("soulrend:inventory"), None] {
        keyboard.key(KeyCode::KeyE, true, false);
        for _ in 0..5 {
            frame(&mut state, &keyboard.frame(window), 1.0 / 60.0);
            assert_eq!(state.open_screens.last().map(String::as_str), expected);
            keyboard.key(KeyCode::KeyE, true, true);
        }
        keyboard.key(KeyCode::KeyE, false, false);
        frame(&mut state, &keyboard.frame(window), 1.0 / 60.0);
        assert_eq!(state.open_screens.last().map(String::as_str), expected);
    }
}

/// It doesn't open the inventory over them.
#[test]
fn e_closes_only_the_screen_on_top() {
    let mut state = new_game();
    state.open_screens = ["a:below", "a:above"].map(str::to_string).into();
    state.read_inputs(&pressing(Key::E));
    assert_eq!(state.open_screens, ["a:below"]);
    state.read_inputs(&pressing(Key::E));
    assert!(state.open_screens.is_empty());
}

/// Every key that asks the player for something.
const PLAYER_KEYS: [Key; 7] = [
    Key::W,
    Key::A,
    Key::S,
    Key::D,
    Key::R,
    Key::Digit2,
    Key::ShiftLeft,
];

#[test]
fn the_keys_for_the_player_are_ignored_under_a_screen() {
    for key in PLAYER_KEYS {
        // Without a screen each of them asks for something.
        let mut state = standing();
        frame(&mut state, &pressing(key), 1.0 / 60.0);
        assert_ne!(
            state.instance.player.creature.actions,
            Actions::new(),
            "{key:?}"
        );

        // In the frame of E too, with E and the key down, and from its first tick.
        let mut state = standing();
        let mut both = pressing(Key::E);
        both.keys_down.insert(key);
        both.keys_pressed.insert(key);
        frame(&mut state, &both, 1.0 / 60.0);
        assert_eq!(state.instance.tick, 2);
        assert_eq!(
            state.instance.player.creature.actions,
            Actions::new(),
            "{key:?}"
        );
        frame(&mut state, &pressing(key), 1.0 / 60.0);
        assert_eq!(
            state.instance.player.creature.actions,
            Actions::new(),
            "{key:?}"
        );
        // It closes with the key let go: the press isn't kept.
        frame(&mut state, &pressing(Key::E), 1.0 / 60.0);
        assert!(state.open_screens.is_empty());
        assert_eq!(
            state.instance.player.creature.actions,
            Actions::new(),
            "{key:?}"
        );
    }
}

/// W, R and 2 wait for a tick, and the inventory opens before there is one.
#[test]
fn a_press_that_no_tick_has_had_is_dropped_when_a_screen_opens() {
    const QUARTER: f32 = 1.0 / 240.0;
    for key in [Key::W, Key::R, Key::Digit2] {
        let mut state = standing();
        frame(&mut state, &pressing(key), QUARTER);
        assert_eq!(state.instance.tick, 1);
        assert_ne!(state.actions, Actions::new());
        frame(&mut state, &pressing(Key::E), QUARTER);
        frame(&mut state, &pressing(Key::E), QUARTER);
        assert!(state.open_screens.is_empty());
        // No tick came while it was open.
        assert_eq!(state.instance.tick, 1);
        frame(&mut state, &Inputs::default(), 1.0 / 60.0);
        assert_eq!(state.instance.tick, 2);
        assert_eq!(
            state.instance.player.creature.actions,
            Actions::new(),
            "{key:?}"
        );
        assert_eq!(state.instance.player.inventory.hotbar_selected, 0);
    }
}

/// In the frame in which the mouse button goes down.
fn clicking(right: bool) -> Inputs {
    Inputs {
        mouse_pressed: !right,
        right_pressed: right,
        ..Default::default()
    }
}

#[test]
fn a_mouse_button_between_two_ticks_counts_once() {
    const HALF: f32 = 1.0 / 120.0;
    for right in [false, true] {
        let mut state = standing();
        frame(&mut state, &clicking(right), HALF);
        assert_eq!(state.instance.tick, 1);
        frame(&mut state, &Inputs::default(), HALF);
        assert_eq!(state.instance.tick, 2);
        let asked = Actions {
            strike: !right,
            parry: right,
            ..Actions::new()
        };
        assert_eq!(state.instance.player.creature.actions, asked);
        frame(&mut state, &Inputs::default(), 1.0 / 60.0);
        assert_eq!(state.instance.player.creature.actions, Actions::new());
    }
}

fn move_tick(state: &InGameState) -> Option<u32> {
    let current = state.instance.player.creature.current_move.as_ref();
    current.map(|current| current.tick)
}

/// Over the hotbar of play too, which the mouse does nothing to. Two clicks before
/// a tick are one, and those during the swing are dropped.
#[test]
fn a_click_swings_the_axe_once() {
    const HALF: f32 = 1.0 / 120.0;
    let click = Inputs {
        mouse_position: vec2(530.0, 1020.0),
        ..clicking(false)
    };
    let mut state = standing();
    frame(&mut state, &click, HALF);
    assert_eq!(move_tick(&state), None);
    frame(&mut state, &click, HALF);
    assert_eq!(move_tick(&state), Some(1));
    let mut last = 1;
    // It hits nothing, and a miss that makes a stumble would end it sooner.
    let swings_on = |state: &InGameState| {
        let player = &state.instance.player.creature;
        player.is_in_a_move() && player.balance.can_act()
    };
    while swings_on(&state) {
        frame(&mut state, &click, 1.0 / 60.0);
        last += 1;
        assert!(last < 1000);
        assert_eq!(move_tick(&state), Some(last));
    }
    frame(&mut state, &Inputs::default(), 1.0 / 60.0);
    assert_eq!(move_tick(&state), None);
}

/// Not even in the frame in which E opens or closes it: the click is on the last
/// picture, or under the next.
#[test]
fn a_mouse_button_under_a_screen_is_the_screens() {
    for right in [false, true] {
        let click = clicking(right);
        let with_e = Inputs {
            keys_pressed: [Key::E].into(),
            ..click.clone()
        };
        let mut state = standing();
        for (inputs, open) in [(&with_e, true), (&click, true), (&with_e, false)] {
            frame(&mut state, inputs, 1.0 / 60.0);
            assert_eq!(!state.open_screens.is_empty(), open);
            assert_eq!(state.instance.player.creature.actions, Actions::new());
        }
        assert_eq!(state.instance.tick, 4);
        // It isn't kept either, and the next one counts.
        frame(&mut state, &Inputs::default(), 1.0 / 60.0);
        assert_eq!(state.instance.player.creature.actions, Actions::new());
        frame(&mut state, &click, 1.0 / 60.0);
        assert_ne!(state.instance.player.creature.actions, Actions::new());
    }
}

/// From the first tick of the frame that closes it.
#[test]
fn a_held_key_counts_again_when_the_screen_closes() {
    let mut state = standing();
    let mut with_e = pressing(Key::E);
    with_e.keys_down.insert(Key::D);
    frame(&mut state, &with_e, 1.0 / 60.0);
    frame(&mut state, &holding(&[Key::D]), 1.0 / 60.0);
    let movement = &state.instance.player.creature.movement;
    assert_eq!((movement.position.x, movement.velocity.x), (8.0, 0.0));
    frame(&mut state, &with_e, 1.0 / 60.0);
    assert!(state.instance.player.creature.movement.velocity.x > 0.0);
}

#[test]
fn the_player_stands_up_when_a_screen_opens() {
    let mut state = standing();
    let hips = |state: &InGameState| state.instance.player.creature.kinematics.held().hips;
    let ducking = holding(&[Key::S]);
    for _ in 0..10 {
        frame(&mut state, &ducking, 1.0 / 60.0);
    }
    assert!(hips(&state) > 0.0);
    let mut opening = ducking.clone();
    opening.keys_pressed.insert(Key::E);
    frame(&mut state, &opening, 1.0 / 60.0);
    for _ in 0..10 {
        frame(&mut state, &ducking, 1.0 / 60.0);
    }
    assert_eq!(hips(&state), 0.0);
    // S is still held when it closes.
    frame(&mut state, &opening, 1.0 / 60.0);
    assert!(hips(&state) > 0.0);
}

/// Opened in the middle of a jump to the right, with the keys still held.
#[test]
fn the_player_falls_and_stops_under_a_screen() {
    let keys = holding(&[Key::D, Key::W]);
    let mut state = standing();
    for _ in 0..10 {
        frame(&mut state, &keys, 1.0 / 60.0);
    }
    let before = state.instance.player.creature.movement.clone();
    assert!(!before.is_grounded && before.velocity.x > 0.0);
    let mut opening = keys.clone();
    opening.keys_pressed.insert(Key::E);
    frame(&mut state, &opening, 1.0 / 60.0);
    for _ in 0..119 {
        frame(&mut state, &keys, 1.0 / 60.0);
    }
    assert_eq!(state.instance.tick, 131);
    let after = &state.instance.player.creature.movement;
    assert!(after.is_grounded);
    assert!(after.velocity.x.abs() < 0.01, "{}", after.velocity);
}

/// As one that does nothing with no screen open, and the screen stays. It stands where the
/// dummy in `duel` hits it, which is looked for so that tuning the axe moves it too.
#[test]
fn a_dummy_hits_the_player_under_an_open_screen() {
    assets::init();
    let params = Params::for_tests();
    let with_a_gap_of = |gap: f32| {
        let mut instance = Instance::starting_in(test_scenes::get("duel"), &params);
        let dummy = instance.dummies[0].creature.movement.position.x;
        let player = &mut instance.player.creature.movement;
        player.position.x = dummy - player.size.x - gap;
        instance
    };
    let was_hit = |instance: &Instance| {
        let current = instance.dummies[0].creature.current_move.as_ref();
        current.is_some_and(|current| !current.hits.is_empty())
    };
    let hit = (0..30).map(|tenths| tenths as f32 / 10.0).find_map(|gap| {
        let mut instance = with_a_gap_of(gap);
        // To the end of its first swing, or to where the next would start.
        let every = instance.dummies[0].swings_every.unwrap();
        while instance.tick < 2 * every - 1 && !was_hit(&instance) {
            sim::step(&mut instance, &Actions::new(), &params);
        }
        was_hit(&instance).then_some((gap, instance))
    });
    let (gap, expected) = hit.expect("the dummy reaches no place in front of it");

    let mut state = InGameState::new(with_a_gap_of(gap));
    let keys = [Key::A, Key::W];
    let mut opening = holding(&keys);
    opening.keys_pressed.insert(Key::E);
    opening.keys_down.insert(Key::E);
    frame(&mut state, &opening, 1.0 / 60.0);
    while state.instance.tick < expected.tick {
        frame(&mut state, &holding(&keys), 1.0 / 60.0);
        assert_eq!(state.open_screens, ["soulrend:inventory"]);
    }
    assert!(was_hit(&state.instance));
    assert!(state.instance == expected);
}

/// It is seen, and the script goes on: its `Actions` aren't the keyboard's.
#[test]
fn e_opens_the_inventory_in_a_script_and_changes_nothing_in_it() {
    let play = |e: bool| {
        let mut state = scripted(SCRIPT);
        for number in 0..61 {
            let inputs = if e && [5, 30, 45].contains(&number) {
                pressing(Key::E)
            } else {
                Inputs::default()
            };
            frame(&mut state, &inputs, 1.0 / 60.0);
            let open = e && ((5..30).contains(&number) || number >= 45);
            assert_eq!(!state.open_screens.is_empty(), open);
        }
        assert!(state.script_is_over());
        replay::digest(&state.instance)
    };
    assert_eq!(play(true), play(false));
}

/// A file of its own for one test, in the system's folder for such files.
fn temporary(name: &str) -> PathBuf {
    let folder = format!("soulrend-{name}-{}", std::process::id());
    std::env::temp_dir().join(folder).join("replay.ron")
}

fn is_armed(state: &InGameState) -> bool {
    let hands = &state.instance.player.creature.kinematics.arm_pairs[0];
    hands.weapon.is_some()
}

/// Plays as a window would, for 150 frames at uneven frame times, and on until the
/// player can act again, however heavy the axe. It ends in a tick with a dash, and then
/// empties the hand with no tick after it.
fn play_by_hand(runtime: &mut Runtime) -> String {
    let GameState::InGame(state) = &mut runtime.current_state else {
        panic!("play hasn't started");
    };
    let start = state.instance.player.creature.movement.position;
    // The axe, taken before the first tick and put down in play.
    state.swap_with_mouse(&SlotBinding::Hotbar(0));
    let mut swung = false;
    for number in 0..150 {
        if number == 70 {
            state.swap_with_mouse(&SlotBinding::Hotbar(3));
        }
        let mut inputs = match number {
            0..30 => holding(&[Key::D]),
            // With A and D nothing is asked for.
            30..40 => holding(&[Key::A, Key::D]),
            40..80 => holding(&[Key::W, Key::D]),
            80..100 => holding(&[Key::S]),
            _ => holding(&[Key::A]),
        };
        if number == 40 {
            inputs.keys_pressed.insert(Key::W);
        }
        // Two dashes and a tap on W, with the key up again by the next frame.
        // These frames are too short to have a tick each time.
        if [21, 61].contains(&number) {
            inputs.keys_pressed.insert(Key::R);
        }
        // The slot that the axe is put in.
        if number == 50 {
            inputs.keys_pressed.insert(Key::Digit4);
        }
        // Each in a frame with no tick.
        if number == 80 {
            inputs.mouse_pressed = true;
        }
        if number == 86 {
            inputs.right_pressed = true;
        }
        if number == 121 {
            inputs.keys_pressed.insert(Key::W);
        }
        let times = [1.0 / 144.0, 1.0 / 240.0, 1.0 / 30.0, 1.0 / 60.0, 0.2];
        frame(state, &inputs, times[number % 5]);
        swung |= state.instance.player.creature.is_in_a_move();
    }
    for _ in 0..300 {
        if state.instance.player.creature.can_act() {
            break;
        }
        frame(state, &holding(&[Key::A]), 1.0 / 60.0);
    }
    assert!(swung && state.instance.player.creature.can_act());
    let last = pressing(Key::R);
    frame(state, &last, 1.0 / 60.0);
    assert!(state.instance.player.creature.actions.dash);
    let end = state.instance.player.creature.movement.position;
    assert!((end - start).length() > 1.0);
    let player = &state.instance.player;
    assert!(player.inventory.hotbar[3].is_some());
    assert!(is_armed(state));
    // The digest has what is in hand, and no tick puts it right after this.
    state.swap_with_mouse(&SlotBinding::Hotbar(3));
    assert!(!is_armed(state));
    replay::digest(&state.instance)
}

/// The file is played as `--headless --script` does. Its own test runs the
/// program (`game/crates/game/tests/headless.rs`).
#[test]
fn a_recording_plays_back_to_the_same_state() {
    assets::init();
    for scene in [None, test_scenes::get("gap"), test_scenes::get("flat")] {
        let mut runtime = Runtime {
            recording: true,
            ..Runtime::new(Params::for_tests())
        };
        runtime.start(scene);
        let end = play_by_hand(&mut runtime);
        runtime.open_instance_manager();
        let replay = runtime.finished.take().unwrap();
        let path = temporary("recording");
        replay.save(&path).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
        assert_eq!(text.matches("dash: true").count(), 3, "{text}");
        assert!(text.matches("jump: true").count() >= 2, "{text}");
        assert_eq!(text.matches("pick: 3").count(), 1, "{text}");
        assert_eq!(text.matches("strike: true").count(), 1, "{text}");
        assert_eq!(text.matches("parry: true").count(), 1, "{text}");
        assert_eq!(text.matches("after: ").count(), 3, "{text}");
        assert!(text.contains(&end));

        let mut playback = Playback::of(&text);
        let mut instance = playback.instance(&Params::for_tests());
        while instance.tick < playback.end() {
            playback.step(&mut instance, &Params::for_tests());
        }
        assert_eq!(replay::digest(&instance), end);
        assert_eq!(playback.take_mismatch(), None);
    }
}

/// The dummy has so little `hp` that the first hit makes it fall. The recording goes on
/// until it is up again, at uneven frame times.
#[test]
fn a_recording_of_a_fall_plays_back_to_the_same_state() {
    assets::init();
    let mut params = Params::for_tests();
    params.player.attributes.max_hp = 1.0;
    let mut runtime = Runtime {
        recording: true,
        ..Runtime::new(params.clone())
    };
    runtime.start(test_scenes::get("dummy"));
    let GameState::InGame(state) = &mut runtime.current_state else {
        panic!("play hasn't started");
    };
    let mut fell = false;
    for number in 0..3000 {
        let mut inputs = holding(if number < 8 { &[Key::D] } else { &[] });
        inputs.mouse_pressed = number >= 8;
        frame(
            state,
            &inputs,
            [1.0 / 144.0, 1.0 / 25.0, 1.0 / 60.0][number % 3],
        );
        let is_down = state.instance.dummies[0].creature.balance.is_down();
        if fell && !is_down {
            break;
        }
        fell |= is_down;
    }
    assert!(fell && state.instance.dummies[0].creature.can_act());
    let end = replay::digest(&state.instance);
    runtime.open_instance_manager();
    let replay = runtime.finished.take().unwrap();
    let path = temporary("fall");
    replay.save(&path).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    fs::remove_dir_all(path.parent().unwrap()).unwrap();

    let mut playback = Playback::of(&text);
    let mut instance = playback.instance(&params);
    while instance.tick < playback.end() {
        playback.step(&mut instance, &params);
    }
    assert_eq!(replay::digest(&instance), end);
}

/// In `crawl`, where everyone starts down, and until the player is out of it.
#[test]
fn a_recording_of_a_crawl_plays_back_to_the_same_state() {
    assets::init();
    let params = Params::for_tests();
    let mut runtime = Runtime {
        recording: true,
        ..Runtime::new(params.clone())
    };
    runtime.start(test_scenes::get("crawl"));
    let GameState::InGame(state) = &mut runtime.current_state else {
        panic!("play hasn't started");
    };
    let times = [1.0 / 144.0, 1.0 / 25.0, 1.0 / 60.0];
    for number in 0..3000 {
        frame(state, &holding(&[Key::A]), times[number % 3]);
        if state.instance.player.creature.can_act() {
            break;
        }
    }
    assert!(state.instance.player.creature.can_act());
    let end = replay::digest(&state.instance);
    runtime.open_instance_manager();
    let replay = runtime.finished.take().unwrap();
    let path = temporary("crawl");
    replay.save(&path).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    fs::remove_dir_all(path.parent().unwrap()).unwrap();

    let mut playback = Playback::of(&text);
    let mut instance = playback.instance(&params);
    while instance.tick < playback.end() {
        playback.step(&mut instance, &params);
    }
    assert_eq!(replay::digest(&instance), end);
    assert_eq!(playback.take_mismatch(), None);
}

/// Keys held and pressed under the inventory, and slots swapped in it, the last two
/// after the last tick. What is recorded is what the ticks were given, so the file asks for nothing there.
#[test]
fn a_recording_with_the_inventory_open_plays_back_to_the_same_state() {
    assets::init();
    let mut runtime = Runtime {
        recording: true,
        ..Runtime::new(Params::for_tests())
    };
    runtime.start(test_scenes::get("gap"));
    let GameState::InGame(state) = &mut runtime.current_state else {
        panic!("play hasn't started");
    };
    let times = [1.0 / 144.0, 1.0 / 30.0, 1.0 / 240.0, 1.0 / 60.0];
    for number in 0..120 {
        let mut inputs = holding(&[Key::D]);
        match number {
            20 => inputs = pressing(Key::E),
            30 | 40 => inputs.keys_pressed.extend([Key::W, Key::R]),
            35 => state.swap_with_mouse(&SlotBinding::Hotbar(0)),
            45 => state.swap_with_mouse(&SlotBinding::Hotbar(3)),
            60 => inputs.keys_pressed.extend([Key::E]),
            _ => {}
        }
        frame(state, &inputs, times[number % 4]);
        assert_eq!(!state.open_screens.is_empty(), (20..60).contains(&number));
    }
    assert!(state.instance.player.inventory.hotbar[3].is_some());
    // Back to the picked slot.
    assert!(!is_armed(state));
    state.swap_with_mouse(&SlotBinding::Hotbar(3));
    state.swap_with_mouse(&SlotBinding::Hotbar(0));
    assert!(is_armed(state));
    let end = replay::digest(&state.instance);
    runtime.open_instance_manager();
    let path = temporary("inventory");
    runtime.finished.take().unwrap().save(&path).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
    assert_eq!(text.matches("after: ").count(), 4, "{text}");
    assert!(!text.contains("jump") && !text.contains("dash"), "{text}");

    let mut playback = Playback::of(&text);
    let mut instance = playback.instance(&Params::for_tests());
    while instance.tick < playback.end() {
        playback.step(&mut instance, &Params::for_tests());
    }
    assert_eq!(replay::digest(&instance), end);
    assert_eq!(playback.take_mismatch(), None);
}

/// The owner's choice (docs/spec/debug-tools.md#recording-one).
#[test]
fn the_last_instance_played_replaces_the_file() {
    assets::init();
    let path = temporary("second");
    // As before the window opens. It makes the folder.
    replay::check_writable(&path).unwrap();
    let mut runtime = Runtime {
        recording: true,
        ..Runtime::new(Params::for_tests())
    };
    for ticks in [50, 3] {
        runtime.start(None);
        let GameState::InGame(state) = &mut runtime.current_state else {
            panic!("play hasn't started");
        };
        for tick in 0..ticks {
            let keys: &[Key] = if tick % 2 == 0 { &[Key::D] } else { &[] };
            frame(state, &holding(keys), 1.0 / 60.0);
        }
        runtime.open_instance_manager();
        runtime.finished.take().unwrap().save(&path).unwrap();
        // The check leaves a recording that is there alone.
        replay::check_writable(&path).unwrap();
        assert_eq!(Playback::load(&path, None).unwrap().end(), ticks);
    }
    // A folder can't be replaced by a file.
    let folder = path.parent().unwrap();
    let message = replay::check_writable(folder).unwrap_err();
    assert!(
        message.starts_with("Replay Error: Could not write"),
        "{message}"
    );
    fs::remove_dir_all(folder).unwrap();
}

/// A tick that panics is the one a recording is wanted for.
#[test]
fn a_tick_that_panicked_is_in_the_recording() {
    assets::init();
    let mut recording = Recording::new(None);
    recording.tick(&Actions::new());
    let replay = recording.finish(&Instance::new(&Params::for_tests()));
    assert_eq!(replay.ticks(), 1);
}

/// Leaving a menu or a game that isn't recorded gives nothing to save.
#[test]
fn only_a_recorded_instance_is_finished() {
    assets::init();
    let mut runtime = Runtime::new(Params::for_tests());
    runtime.open_instance_manager();
    assert!(runtime.finished.is_none());
    runtime.start(None);
    runtime.open_instance_manager();
    assert!(runtime.finished.is_none());
}

/// A frame of no time draws the instance exactly as it is, as a headless run
/// needs.
#[test]
fn a_new_game_shows_its_instance_as_it_is() {
    let mut state = new_game_with_a_dummy();
    frame(&mut state, &Inputs::default(), 0.0);
    assert_eq!(state.instance.tick, 0);
    assert!(state.shown().iter().eq(state.instance.creatures()));
}

#[test]
fn each_creature_shown_is_part_of_the_way_from_the_last_tick() {
    let mut state = new_game_with_a_dummy();
    frame(&mut state, &holding(&[Key::D]), 1.0 / 60.0);
    frame(&mut state, &holding(&[Key::D]), 1.0 / 120.0);
    assert_eq!(state.instance.tick, 1);
    let place = |creature: &Creature| creature.movement.position;
    let from: Vec<_> = state.previous.iter().map(place).collect();
    let to: Vec<_> = state.instance.creatures().map(place).collect();
    // The player walks, and the dummy falls.
    assert!(to[0].x > from[0].x && to[1].y > from[1].y);
    let shown: Vec<_> = state.shown().iter().map(place).collect();
    assert_eq!(shown.len(), 2);
    for (index, shown) in shown.into_iter().enumerate() {
        let half = from[index].lerp(to[index], 0.5);
        assert!(shown.abs_diff_eq(half, 1e-4), "{index}: {shown}");
    }

    // The next tick starts from the last one, and not from the start of play.
    let before: Vec<Creature> = state.instance.creatures().cloned().collect();
    frame(&mut state, &holding(&[Key::D]), 1.0 / 60.0);
    assert_eq!(state.instance.tick, 2);
    assert!(state.previous == before);
}
