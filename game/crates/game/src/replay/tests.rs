use data::assets;

use super::*;

/// The replay in `text`, played to its end.
fn play(text: &str, ticks: Option<u32>) -> Instance {
    assets::init();
    let mut playback = Playback::new(Replay::parse(text).unwrap(), ticks);
    let mut instance = playback.instance();
    while instance.tick < playback.end() {
        playback.step(&mut instance);
    }
    instance
}

fn walking(direction: Direction) -> Actions {
    Actions {
        direction,
        ..Actions::new()
    }
}

#[test]
fn a_script_needs_only_a_version_and_ticks() {
    let instance = play("(version: 1, ticks: 5)", None);
    assert_eq!(instance.tick, 5);
    assert_eq!(instance.scene().scene_id, "first_scene");
    assert_eq!(instance.player.actions, Actions::new());
}

#[test]
fn an_input_lasts_until_the_next_and_a_press_for_one_tick() {
    assets::init();
    let text = "(version: 1, scene: \"flat\", ticks: 6, inputs: [
        (tick: 2, actions: (direction: Right)),
        (tick: 3, actions: (direction: Right, vertical: Up, jump: true, dash: true)),
        (tick: 6),
    ])";
    let mut playback = Playback::new(Replay::parse(text).unwrap(), None);
    let mut instance = playback.instance();
    let given: Vec<Actions> = (0..6)
        .map(|_| {
            playback.step(&mut instance);
            instance.player.actions.clone()
        })
        .collect();
    let right = walking(Direction::Right);
    let held = Actions {
        vertical: Direction::Up,
        ..right.clone()
    };
    let pressed = Actions {
        jump: true,
        dash: true,
        ..held.clone()
    };
    let nothing = Actions::new();
    let expected = [nothing.clone(), right, pressed, held.clone(), held, nothing];
    assert_eq!(given, expected);
}

/// The last tick of the replay still has what is held: a recording ends so.
#[test]
fn everything_is_let_go_after_the_last_tick() {
    let text = "(version: 1, scene: \"flat\", ticks: 10,
        inputs: [(tick: 1, actions: (direction: Right))])";
    // An earlier `--ticks` doesn't cut it short.
    for ticks in [None, Some(5), Some(10)] {
        let instance = play(text, ticks);
        assert_eq!(instance.tick, 10);
        assert_eq!(instance.player.actions, walking(Direction::Right));
    }
    let instance = play(text, Some(40));
    assert_eq!(instance.tick, 40);
    assert_eq!(instance.player.actions, Actions::new());
    assert_eq!(instance.player.creature.movement.velocity.x, 0.0);
}

#[test]
fn another_version_is_refused_even_with_new_fields() {
    let text = "(version: 2, ticks: 1, new_field: Some(Right), other: (a: [1]))";
    let message = "it is version 2, and this build reads version 1.";
    assert_eq!(Replay::parse(text), Err(message.to_string()));
}

#[test]
fn only_another_build_is_worth_a_warning() {
    let other = |build: &str| {
        let replay = Replay::parse(&format!("(version: 1, {build} ticks: 1)")).unwrap();
        replay.other_build().map(str::to_string)
    };
    assert_eq!(other(""), None);
    assert_eq!(other(&format!("build: \"{BUILD}\",")), None);
    assert_eq!(other("build: \"abc\","), Some("abc".to_string()));
    assert_eq!(BUILD.len(), 16);
}

#[test]
fn a_bad_script_says_what_is_wrong() {
    let cases = [
        ("ticks: 1", "missing field"),
        ("version: 1", "missing field"),
        ("version: 1, ticks: 1, tikcs: 2", "tikcs"),
        (
            "version: 1, ticks: 1, scene: \"nope\"",
            "The scenes are: flat,",
        ),
        ("version: 1, ticks: 9, inputs: [(tick: 0)]", "from tick 1"),
        (
            "version: 1, ticks: 9, inputs: [(tick: 5), (tick: 5)]",
            "the input for tick 5 comes after tick 5",
        ),
        (
            "version: 1, ticks: 9, inputs: [(tick: 5), (tick: 4)]",
            "the input for tick 4 comes after tick 5",
        ),
        (
            "version: 1, ticks: 9, inputs: [(tick: 10)]",
            "an input for tick 10, and it ends at tick 9",
        ),
        (
            "version: 1, ticks: 9, inputs: [(tick: 3, actions: (direction: Up))]",
            "the direction at tick 3 is Up",
        ),
        (
            "version: 1, ticks: 9, inputs: [(tick: 3, actions: (vertical: Left))]",
            "the vertical at tick 3 is Left",
        ),
        (
            "version: 1, ticks: 9, inputs: [(tick: 3, actions: (jmup: true))]",
            "jmup",
        ),
    ];
    for (fields, expected) in cases {
        let message = Replay::parse(&format!("({fields})")).unwrap_err();
        assert!(message.contains(expected), "{fields}: {message}");
    }
}
