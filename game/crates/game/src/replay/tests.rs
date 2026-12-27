use data::assets;

use super::*;

/// The replay in `text`, played to its end.
fn play(text: &str, ticks: Option<u32>) -> Instance {
    assets::init();
    let mut playback = Playback::new(Replay::parse(text).unwrap(), ticks);
    let mut instance = playback.instance(&Params::for_tests());
    while instance.tick < playback.end() {
        playback.step(&mut instance, &Params::for_tests());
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
    assert_eq!(instance.player.creature.actions, Actions::new());
}

#[test]
fn an_input_lasts_until_the_next_and_a_press_for_one_tick() {
    assets::init();
    let text = "(version: 1, scene: \"flat\", ticks: 6, inputs: [
        (tick: 2, actions: (direction: Right)),
        (tick: 3, actions: (direction: Right, vertical: Up, grab: true, jump: true, dash: true, pick: 2,
            strike: true, parry: true)),
        (tick: 6),
    ])";
    let mut playback = Playback::new(Replay::parse(text).unwrap(), None);
    let mut instance = playback.instance(&Params::for_tests());
    let given: Vec<Actions> = (0..6)
        .map(|_| {
            playback.step(&mut instance, &Params::for_tests());
            instance.player.creature.actions.clone()
        })
        .collect();
    let right = walking(Direction::Right);
    let held = Actions {
        vertical: Direction::Up,
        grab: true,
        ..right.clone()
    };
    let pressed = Actions {
        jump: true,
        dash: true,
        strike: true,
        parry: true,
        pick: Some(2),
        ..held.clone()
    };
    let nothing = Actions::new();
    let expected = [nothing.clone(), right, pressed, held.clone(), held, nothing];
    assert_eq!(given, expected);
    // The slot stays picked.
    assert_eq!(instance.player.inventory.hotbar_selected, 2);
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
        assert_eq!(instance.player.creature.actions, walking(Direction::Right));
    }
    let instance = play(text, Some(40));
    assert_eq!(instance.tick, 40);
    assert_eq!(instance.player.creature.actions, Actions::new());
    assert_eq!(instance.player.creature.movement.velocity.x, 0.0);
}

#[test]
fn another_version_is_refused_even_with_new_fields() {
    let text = "(version: 2, ticks: 1, new_field: Some(Right), other: (a: [1]))";
    let message = "it is version 2, and this build reads version 1.";
    assert_eq!(Replay::parse(text), Err(message.to_string()));
}

/// Each line of what a recording is written as.
#[test]
fn a_recording_is_written_as_a_script_is() {
    let mut recording = Recording::new(test_scenes::get("gap"));
    let right = walking(Direction::Right);
    let mut jump = right.clone();
    jump.jump = true;
    // The same slot picked twice is two presses.
    let pick = Actions {
        pick: Some(0),
        ..right.clone()
    };
    for actions in [&right, &pick, &pick, &jump, &right, &Actions::new()] {
        recording.tick(actions);
    }
    assets::init();
    let replay = recording.finish(&Instance::new(&Params::for_tests()));
    let expected = format!(
        "(
    version: 1,
    build: \"{BUILD}\",
    scene: \"gap\",
    ticks: 6,
    inputs: [
        (tick: 1, actions: (direction: Right)),
        (tick: 2, actions: (direction: Right, pick: 0)),
        (tick: 3, actions: (direction: Right, pick: 0)),
        (tick: 4, actions: (direction: Right, jump: true)),
        (tick: 6),
    ],
)
"
    );
    // No digest: the instance wasn't stepped with it, as after a panic.
    assert_eq!(replay.to_ron().unwrap().replace("\r\n", "\n"), expected);
}

#[test]
fn a_replay_reads_back_as_it_was_written() {
    let text = "(version: 1, build: \"b\", scene: \"gap\", ticks: 9, digest: \"d\",
    swaps: [(after: 0, slot: Armor(Head)), (after: 4, slot: Mouse)], inputs: [
        (tick: 1, actions: (direction: Left, vertical: Down, grab: true, jump: true, dash: true,
            strike: true, parry: true, pick: 8)),
        (tick: 4),
    ])";
    let replay = Replay::parse(text).unwrap();
    assert_eq!(Replay::parse(&replay.to_ron().unwrap()), Ok(replay));
}

/// The axe goes from the first hotbar slot to the mouse, and on to the last two slots.
#[test]
fn a_swap_is_made_between_two_ticks() {
    assets::init();
    let mut playback = Playback::of(
        "(version: 1, ticks: 3, swaps: [
            (after: 0, slot: Hotbar(0)),
            (after: 2, slot: Hotbar(8)),
            (after: 3, slot: Hotbar(8)),
            (after: 3, slot: Inventory(17)),
        ])",
    );
    let mut instance = playback.instance(&Params::for_tests());
    let mut slots = vec![];
    for tick in 0..=3 {
        if tick > 0 {
            playback.step(&mut instance, &Params::for_tests());
        }
        let inventory = &instance.player.inventory;
        slots.push([
            inventory.mouse_slot.is_some(),
            inventory.hotbar[8].is_some(),
            inventory.inventory[17].is_some(),
        ]);
    }
    let mouse = [true, false, false];
    let expected = [mouse, mouse, [false, true, false], [false, false, true]];
    assert_eq!(slots, expected);
}

#[test]
fn a_different_end_is_noticed_once() {
    let end = digest(&play("(version: 1, ticks: 5)", None));
    for (recorded, is_different) in [(end.as_str(), false), ("0", true)] {
        let text = format!("(version: 1, ticks: 5, digest: \"{recorded}\")");
        // What comes after the replay isn't compared.
        let mut playback = Playback::new(Replay::parse(&text).unwrap(), Some(8));
        let mut instance = playback.instance(&Params::for_tests());
        for _ in 0..8 {
            playback.step(&mut instance, &Params::for_tests());
        }
        assert_eq!(playback.take_mismatch().is_some(), is_different);
        assert_eq!(playback.take_mismatch(), None);
    }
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
        (
            "version: 1, ticks: 9, inputs: [(tick: 3, actions: (pick: 9))]",
            "the pick at tick 3 is slot 9. The hotbar's slots are 0 to 8.",
        ),
        (
            "version: 1, ticks: 9, swaps: [(after: 5, slot: Mouse), (after: 4, slot: Mouse)]",
            "the swap after tick 4 comes after one at tick 5",
        ),
        (
            "version: 1, ticks: 9, swaps: [(after: 10, slot: Mouse)]",
            "a swap after tick 10, and it ends at tick 9",
        ),
        (
            "version: 1, ticks: 9, swaps: [(after: 1, slot: Hotbar(9))]",
            "no slot Hotbar(9)",
        ),
        (
            "version: 1, ticks: 9, swaps: [(after: 1, slot: Inventory(18))]",
            "no slot Inventory(18)",
        ),
    ];
    for (fields, expected) in cases {
        let message = Replay::parse(&format!("({fields})")).unwrap_err();
        assert!(message.contains(expected), "{fields}: {message}");
    }
}
