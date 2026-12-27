use super::*;

/// The report's lines for these files, in memory.
fn report(files: &[(&str, &str)]) -> Vec<String> {
    let files = files
        .iter()
        .map(|(path, text)| (Path::new(*path), text.as_bytes()));
    check(files).iter().map(AssetProblem::to_string).collect()
}

#[test]
fn a_file_that_does_not_parse_is_reported() {
    let lines = report(&[
        ("test/tiles/air.ron", r#"(name: "Air", tile_type: Empty)"#),
        ("test/tiles/bad.ron", r#"(name: "Bad")"#),
        ("test/window/bad/data.json", r#"{"border_size": 20}"#),
    ]);
    assert_eq!(lines.len(), 2, "{lines:#?}");
    assert!(lines[0].starts_with("test:bad (test/tiles/bad.ron): doesn't parse: "));
    assert!(lines[0].contains("tile_type"), "{}", lines[0]);
    assert!(lines[1].starts_with("test:bad (test/window/bad/data.json): doesn't parse: "));
    assert!(lines[1].contains("padding"), "{}", lines[1]);
}

/// Files with no problem, for the cases to be compared with.
const GRASS: (&str, &str) = ("a/tiles/grass/main.png", "");
const WHITE: (&str, &str) = ("a/colors/white.ron", "(hex: 0xFFFFFF)");
const PLAIN: (&str, &str) = (
    "a/palettes/plain.ron",
    r#"(name: "Plain", colors: {"main": "a:white"}, thresholds: [(0, "main")])"#,
);

#[test]
fn sound_files_have_no_problems() {
    let tile = r#"(name: "Grass", tile_type: Solid("a:grass"))"#;
    let axe = r#"(
        name: "Axe", sprite: "a:axe", rarity: Common, palette: "a:plain", item_type: Material,
        integrated_sprite: (layers: [(base: "a:grass", palette: "a:own")]),
    )"#;
    let own = r#"(
        name: "Own", colors: {"main": "self/main"}, thresholds: [(0, "main")],
        integrated_colors: {"main": 0},
    )"#;
    let lines = report(&[
        GRASS,
        WHITE,
        PLAIN,
        ("a/tiles/grass/data.ron", tile),
        ("a/items/axe.ron", axe),
        ("a/palettes/own.ron", own),
    ]);
    assert!(lines.is_empty(), "{lines:#?}");
}

#[test]
fn a_tiles_missing_sprite_is_reported_with_the_closest_keys() {
    let tile = r#"(name: "Grass", tile_type: Solid("a:gras"))"#;
    assert_eq!(
        report(&[
            GRASS,
            ("a/tiles/x/main.png", ""),
            ("a/tiles/grass/data.ron", tile)
        ]),
        [
            "a:grass (a/tiles/grass/data.ron): `tile_type` needs `a:gras`, \
          which isn't in sprites. Closest: a:grass, a:x"
        ]
    );
}

#[test]
fn an_items_missing_references_are_reported() {
    let axe = r#"(
        name: "Axe", sprite: "a:one", rarity: Common, palette: "a:plan",
        item_type: Weapon((
            sprite: "a:two", weight_index: 1, moveset: "a:none", length: 1, grip: (0, 1), tip: (1, 0),
            edge: (0, 1),
        )),
    )"#;
    assert_eq!(
        report(&[WHITE, PLAIN, ("a/items/axe.ron", axe)]),
        [
            "a:axe (a/items/axe.ron): `item_type.moveset` needs `a:none`, which isn't in movesets",
            "a:axe (a/items/axe.ron): `item_type.sprite` needs `a:two`, which isn't in sprites",
            "a:axe (a/items/axe.ron): `palette` needs `a:plan`, which isn't in palette. \
             Closest: a:plain",
            "a:axe (a/items/axe.ron): `sprite` needs `a:one`, which isn't in sprites",
        ]
    );
}

#[test]
fn a_weapon_with_numbers_that_cant_work_is_reported() {
    let weapon = |weight: &str, length: &str, grip: &str, tip: &str, edge: &str| {
        let axe = format!(
            r#"(
            name: "Axe", sprite: "a:grass", rarity: Common, palette: "a:plain",
            item_type: Weapon((
                sprite: "a:grass", weight_index: {weight},
                length: {length}, grip: {grip}, tip: {tip}, edge: {edge},
            )),
        )"#
        );
        report(&[GRASS, WHITE, PLAIN, ("a/items/axe.ron", &axe)])
    };
    let problems = |length: &str, grip: &str, tip: &str| weapon("1", length, grip, tip, "(0, 1)");
    assert_eq!(problems("0.7", "(0.5, 1)", "(0.5, 0)"), [""; 0]);
    let start = "a:axe (a/items/axe.ron): `item_type.";
    for weight in ["0", "-1", "inf", "NaN"] {
        assert_eq!(
            weapon(weight, "0.7", "(0, 1)", "(1, 0)", "(0, 1)"),
            [format!(
                "{start}weight_index` must be more than 0, not {weight}"
            )]
        );
    }
    for length in ["0", "-1", "inf", "NaN"] {
        let lines = problems(length, "(0, 1)", "(1, 0)");
        assert_eq!(lines.len(), 1, "{lines:#?}");
        let expected = format!("{start}length` must be more than 0, not ");
        assert!(lines[0].starts_with(&expected), "{}", lines[0]);
    }
    for tip in ["(0.2, 0.8)", "(NaN, 0)", "(0, inf)"] {
        assert_eq!(
            problems("0.7", "(0.2, 0.8)", tip),
            [format!(
                "{start}grip` and `item_type.tip` must be two points"
            )]
        );
    }
    let edge = |edge: &str| weapon("1", "0.7", "(0, 1)", "(1, 0)", edge);
    assert_eq!(edge("(0.3, 0.31)"), [""; 0]);
    for unsound in [
        "(0.5, 0.5)",
        "(1, 0)",
        "(-0.1, 1)",
        "(0, 1.1)",
        "(NaN, 1)",
        "(0, NaN)",
    ] {
        assert_eq!(
            edge(unsound),
            [format!(
                "{start}edge` must be two fractions from 0 to 1, the smaller first"
            )],
            "{unsound}"
        );
    }
}

#[test]
fn what_refers_to_a_file_that_does_not_parse_is_not_a_second_problem() {
    let axe = r#"(
        name: "Axe", sprite: "a:grass", rarity: Common, palette: "a:plain", item_type: Material,
    )"#;
    let lines = report(&[
        GRASS,
        ("a/palettes/plain.ron", "()"),
        ("a/items/axe.ron", axe),
    ]);
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(lines[0].starts_with("a:plain (a/palettes/plain.ron): doesn't parse"));
}

#[test]
fn a_palettes_missing_references_are_reported() {
    let palette = r#"(
        name: "Bad", colors: {"main": "a:whit"}, thresholds: [(0, "man")], background: "a:dark",
    )"#;
    let empty = r#"(name: "Empty", colors: {}, thresholds: [])"#;
    assert_eq!(
        report(&[
            WHITE,
            ("a/palettes/bad.ron", palette),
            ("a/palettes/empty.ron", empty),
            ("a/window/dark/side.png", ""),
            ("a/window/dark/center.png", ""),
        ]),
        [
            "a:bad (a/palettes/bad.ron): `background` needs `a:dark/corner`, \
             which isn't in sprites. Closest: a:dark/center, a:dark/side",
            "a:bad (a/palettes/bad.ron): `background` needs `a:dark`, which isn't in threepatch",
            "a:bad (a/palettes/bad.ron): `colors.main` needs `a:whit`, which isn't in hexcolor. \
             Closest: a:white",
            "a:bad (a/palettes/bad.ron): `thresholds` needs `man`, which isn't in `colors`. \
             Closest: main",
            "a:empty (a/palettes/empty.ron): `thresholds` is empty",
        ]
    );
}

#[test]
fn a_modular_sprites_missing_references_are_reported() {
    // `a:baked` is itself baked, so it can't be a base.
    let baked = r#"(layers: [(base: "a:baked", palette: "a:none")])"#;
    assert_eq!(
        report(&[
            ("a/modular_sprites/baked.ron", baked),
            ("a/modular_sprites/empty.ron", "(layers: [])"),
        ]),
        [
            "a:baked (a/modular_sprites/baked.ron): `base` needs `a:baked`, \
             which isn't in sprites",
            "a:baked (a/modular_sprites/baked.ron): `palette` needs `a:none`, \
             which isn't in palette",
            "a:empty (a/modular_sprites/empty.ron): `layers` is empty",
        ]
    );
}

#[test]
fn an_integrated_sprites_problem_is_in_the_items_file() {
    let axe = r#"(
        name: "Axe", sprite: "a:axe", rarity: Common, palette: "a:plain", item_type: Material,
        integrated_sprite: (layers: [(base: "a:none", palette: "a:plain")]),
    )"#;
    assert_eq!(
        report(&[WHITE, PLAIN, ("a/items/axe.ron", axe)]),
        ["a:axe (a/items/axe.ron): `base` needs `a:none`, which isn't in sprites"]
    );
}

/// The keys a screen's missing textures would have, each once.
fn missing_from_screen(window: &str, kind: &str) -> Vec<String> {
    let widget = format!("(position: Mouse, size: (1, 1), kind: {kind})");
    let screen = format!("(window: {window}, widgets: (list: [{widget}, {widget}]))");
    report(&[("a/gui/menu.ron", &screen)])
        .iter()
        .map(|line| line.split('`').nth(3).expect("a missing key").to_string())
        .collect()
}

#[test]
fn a_screens_missing_references_are_reported() {
    let parts = |keys: &[&str]| -> Vec<String> {
        keys.iter()
            .flat_map(|key| ["center", "corner", "side"].map(|part| format!("{key}/{part}")))
            .collect()
    };
    let group =
        |background: &str| format!("Group(widgets: (list: []), background_type: {background})");
    let ui = r#"Ui((sprite: "a:w", centering: Center, w: 1, h: 1))"#;

    assert_eq!(missing_from_screen(ui, &group("None")), parts(&["a:w"]));
    assert_eq!(missing_from_screen("None", &group(ui)), parts(&["a:w"]));
    assert_eq!(
        missing_from_screen(r#"Background("a:b")"#, &group("None")),
        ["a:b"]
    );
    assert_eq!(
        missing_from_screen(
            "None",
            r#"SpriteButton(action: OpenMenu("a:gone"), sprite: "a:s")"#
        ),
        ["a:gone", "a:s/hover", "a:s/normal", "a:s/pressed"]
    );
    assert_eq!(
        missing_from_screen(
            "None",
            r#"TextButton(text: "", action: CloseCurrentMenu, slice: "a:t",
                text_color: (0, 0, 0, 0), font_size: 8)"#
        ),
        parts(&["a:t/hover", "a:t/normal", "a:t/pressed"])
    );
    // A slot has no pressed look.
    assert_eq!(
        missing_from_screen("None", r#"InventorySlot(binding: Mouse, sprite: "a:i")"#),
        parts(&["a:i/hover", "a:i/normal"])
    );
    assert_eq!(
        missing_from_screen(
            "None",
            r#"SlotGrid(slots: [Mouse], columns: 1, gap: 0, sprite: "a:i")"#
        ),
        parts(&["a:i/hover", "a:i/normal"])
    );
    assert_eq!(
        missing_from_screen(
            "None",
            r#"SlotGrid(slots: [Mouse], columns: 1, gap: 0, picked: "a:p")"#
        ),
        parts(&["a:p"])
    );
}

/// In each place that names one: play would panic when it is drawn or used.
#[test]
fn a_slot_that_isnt_there_is_reported() {
    let problems = |slot: &str| {
        let screen = format!(
            r#"(window: None, widgets: (list: [
                (position: Center, size: (1, 1), kind: InventorySlot(binding: {slot})),
                (position: Center, size: (1, 1), kind: SlotGrid(slots: [Mouse, {slot}],
                    columns: 2, gap: 0)),
            ]), keys: [(R, SwitchItemWithMouse({slot}))])"#
        );
        report(&[("a/gui/menu.ron", &screen)])
    };
    for sound in ["Hotbar(8)", "Inventory(17)", "Armor(Feet)", "Mouse"] {
        assert_eq!(problems(sound), [""; 0], "{sound}");
    }
    for (slot, slots) in [
        ("Hotbar(9)", "the hotbar's slots are 0 to 8"),
        ("Inventory(18)", "the inventory's slots are 0 to 17"),
    ] {
        let expected = ["action", "binding", "slots"]
            .map(|field| format!("a:menu (a/gui/menu.ron): `{field}` has {slot}, and {slots}"));
        assert_eq!(problems(slot), expected);
    }
}

#[test]
fn a_grid_with_no_room_for_its_slots_is_reported() {
    let problems = |grid: &str| {
        let widget = format!("(position: Center, size: (100, 50), kind: SlotGrid({grid}))");
        let screen = format!("(window: None, widgets: (list: [{widget}]))");
        report(&[("a/gui/menu.ron", &screen)])
    };
    let sound = "slots: [Mouse, Mouse], columns: 2, gap: 20";
    assert_eq!(problems(sound), [""; 0]);
    for (grid, message) in [
        ("slots: [], columns: 2, gap: 20", "`slots` is empty"),
        (
            "slots: [Mouse, Mouse], columns: 1, gap: 60",
            "`size` leaves each slot of a grid 100x-5",
        ),
    ] {
        assert_eq!(
            problems(grid),
            [format!("a:menu (a/gui/menu.ron): {message}")]
        );
    }
}

#[test]
fn a_bodys_missing_references_are_reported() {
    let body = r#"(
        width: 1, height: 2, torso: "a:t", head: "a:h", leg_set: "a:l", arm_pairs: ["a:a"],
        other_limbs: ["a:o"], duck: "a:d", stumble: "a:st", get_up: "a:g",
        hang: "a:ha", climb: "a:cl",
    )"#;
    let legs = r#"(
        legs: ["a:leg"], walk_speed: 1, friction: [1], stride: 1, step_height: 1, pace_change: 1,
    )"#;
    let limb = r#"(
        connection_point: (0, 0), upper: "a:u", lower: "a:l", connection: "a:c", bend: "a:b",
    )"#;
    let torso = r#"(width: 1, height: 1, vertical_offset: 0, weight: 1, sprite: "a:s")"#;
    let head = r#"(width: 1, height: 1, weight: 1, sprite: "a:s")"#;
    let segment = r#"(length: 1, width: 1, weight: 1, sprite: "a:s")"#;
    let joint = r#"(length: 1, width: 1, weight: 1, sprite: "a:s", balance: Flat)"#;
    let missing: Vec<String> = report(&[
        ("a/arms/x.ron", r#"(arms: ("a:left", "a:right"))"#),
        ("a/head/x.ron", head),
        ("a/joints/x.ron", joint),
        ("a/kinematics/x.ron", body),
        ("a/legs/x.ron", legs),
        ("a/limbs/x.ron", limb),
        ("a/segments/x.ron", segment),
        ("a/torso/x.ron", torso),
    ])
    .iter()
    .map(|line| {
        let (before, registry) = line.split_once(", which isn't in ").unwrap();
        let (_, field) = before.split_once(": ").unwrap();
        format!(
            "{} {}",
            field.replace('`', ""),
            registry.split('.').next().unwrap()
        )
    })
    .collect();
    assert_eq!(
        missing,
        [
            "arms needs a:left limb",
            "arms needs a:right limb",
            "sprite needs a:s sprites",
            "sprite needs a:s sprites",
            "arm_pairs needs a:a armpair",
            "climb needs a:cl pose",
            "duck needs a:d pose",
            "get_up needs a:g pose",
            "hang needs a:ha pose",
            "head needs a:h head",
            "leg_set needs a:l legset",
            "other_limbs needs a:o limb",
            "stumble needs a:st pose",
            "torso needs a:t torso",
            "legs needs a:leg limb",
            "bend needs a:b joint",
            "connection needs a:c joint",
            "lower needs a:l segment",
            "upper needs a:u segment",
            "sprite needs a:s sprites",
            "sprite needs a:s sprites",
        ]
    );
}

#[test]
fn a_weight_has_to_be_more_than_0() {
    let more = [
        ("torso", "height: 1, vertical_offset: 0,"),
        ("head", "height: 1,"),
        ("segments", "length: 1,"),
        ("joints", "length: 1, balance: Flat,"),
    ];
    for (folder, more) in more {
        let path = format!("a/{folder}/x.ron");
        let problems = |weight: &str| {
            let part = format!(r#"(width: 1, {more} weight: {weight}, sprite: "a:grass")"#);
            report(&[GRASS, (&path, &part)])
        };
        assert_eq!(problems("0.5"), [""; 0]);
        for weight in ["0", "-1", "inf", "NaN"] {
            let message = format!("`weight` must be more than 0, not {weight}");
            assert_eq!(problems(weight), [format!("a:x ({path}): {message}")]);
        }
    }
}

/// An arm can join as low as it likes.
#[test]
fn a_leg_whose_hip_is_on_the_ground_is_reported() {
    let legs = r#"(
        legs: ["a:leg"], walk_speed: 1, friction: [1], stride: 1, step_height: 1, pace_change: 1,
    )"#;
    let segment = r#"(length: 1, width: 1, weight: 1, sprite: "a:grass")"#;
    let joint = r#"(length: 1, width: 1, weight: 1, sprite: "a:grass", balance: Flat)"#;
    let problems = |hip: &str| {
        let limb = |height: &str| {
            format!(
                r#"(
                    connection_point: (0, {height}), upper: "a:x", lower: "a:x",
                    connection: "a:x", bend: "a:x",
                )"#
            )
        };
        report(&[
            GRASS,
            ("a/joints/x.ron", joint),
            ("a/legs/x.ron", legs),
            ("a/limbs/arm.ron", &limb("1.5")),
            ("a/limbs/leg.ron", &limb(hip)),
            ("a/segments/x.ron", segment),
        ])
    };
    assert_eq!(problems("0.99"), [""; 0]);
    for hip in ["1", "1.5", "NaN", "-inf"] {
        let message = "`legs` has `a:leg`, whose hip isn't above the ground";
        assert_eq!(problems(hip), [format!("a:x (a/legs/x.ron): {message}")]);
    }
}

#[test]
fn a_poses_numbers_have_to_be_finite() {
    let sound = "(hips: 0.1, front_hand: (0.2, 0.3), weapon: 0.4)";
    assert_eq!(report(&[("a/poses/x.ron", sound)]), [""; 0]);
    for (field, value) in [
        ("hips", "inf"),
        ("lean", "NaN"),
        ("front_hand", "(inf, 0)"),
        ("back_hand", "(0, NaN)"),
        ("weapon", "-inf"),
        ("front_foot", "(0, inf)"),
        ("back_foot", "(NaN, 0)"),
    ] {
        let pose = format!("({field}: {value})");
        assert_eq!(
            report(&[("a/poses/x.ron", &pose)]),
            [format!(
                "a:x (a/poses/x.ron): `{field}` must be finite numbers"
            )]
        );
    }
}

/// A strike and a parry with no problem, and the poses they name.
const CHOP: &str = r#"(
    kind: Strike(damage: 5, own_push: 80, line: High), cost: 5, startup: 10, active: 4, recovery: 6,
    walk: (0.4, 0, 1), push: 100, reach: (0.9, 0.5, 0),
    poses: [(tick: 9, pose: "a:up"), (tick: 14, pose: "a:down"), (tick: 20, pose: "a:rest")],
)"#;
const BLOCK: &str = r#"(
    kind: Parry(ticks: (1, 4), lines: [High], stumble: 0), cost: 0, startup: 0, active: 4, recovery: 0,
    walk: (0, 0, 0), push: 0, reach: (1, 1, 1),
    poses: [(tick: 4, pose: "a:rest")],
)"#;
const UP: (&str, &str) = ("a/poses/up.ron", "(weapon: -4)");
const DOWN: (&str, &str) = ("a/poses/down.ron", "(weapon: -1)");
const REST: (&str, &str) = ("a/poses/rest.ron", "()");

/// Beside those, with this as `a:chop`.
fn move_problems(chop: &str) -> Vec<String> {
    let start = "a:chop (a/moves/chop.ron): ";
    let block = ("a/moves/block.ron", BLOCK);
    let lines = report(&[UP, DOWN, REST, block, ("a/moves/chop.ron", chop)]);
    lines
        .iter()
        .map(|line| line.strip_prefix(start).expect(line).to_string())
        .collect()
}

#[test]
fn a_movesets_missing_references_are_reported() {
    let problems = |moveset: &str| {
        report(&[
            UP,
            DOWN,
            REST,
            ("a/moves/block.ron", BLOCK),
            ("a/moves/chop.ron", CHOP),
            ("a/movesets/axe.ron", moveset),
        ])
    };
    let sound = r#"(strikes: ["a:chop"], parries: ["a:block"], stance: "a:rest")"#;
    assert_eq!(problems(sound), [""; 0]);
    assert_eq!(problems("(strikes: [], parries: [])"), [""; 0]);
    let start = "a:axe (a/movesets/axe.ron): ";
    let missing = r#"(strikes: ["a:chp"], parries: ["a:none"], stance: "a:rst")"#;
    assert_eq!(
        problems(missing),
        [
            "`parries` needs `a:none`, which isn't in moves. Closest: a:block, a:chop",
            "`stance` needs `a:rst`, which isn't in pose. Closest: a:rest, a:up, a:down",
            "`strikes` needs `a:chp`, which isn't in moves. Closest: a:chop, a:block",
        ]
        .map(|message| format!("{start}{message}"))
    );
    // Each in the other's list, and not only as the first.
    let mixed = r#"(strikes: ["a:chop", "a:block"], parries: ["a:chop"])"#;
    assert_eq!(
        problems(mixed),
        [
            "`parries` has `a:chop`, which is a strike",
            "`strikes` has `a:block`, which is a parry",
        ]
        .map(|message| format!("{start}{message}"))
    );
}

#[test]
fn a_move_that_doesnt_fit_together_is_reported() {
    assert_eq!(move_problems(CHOP), [""; 0]);
    let order = "They go in order, one for each tick";
    for (from, to, message) in [
        (
            r#""a:down""#,
            r#""a:dwn""#,
            "`poses` needs `a:dwn`, which isn't in pose. Closest: a:down, a:up, a:rest".to_string(),
        ),
        (
            "tick: 9",
            "tick: 0",
            "`poses` has tick 0, and ticks count from 1".to_string(),
        ),
        (
            "tick: 9",
            "tick: 15",
            format!("`poses` has tick 14 after tick 15. {order}"),
        ),
        (
            "tick: 9",
            "tick: 14",
            format!("`poses` has tick 14 after tick 14. {order}"),
        ),
        (
            "tick: 20",
            "tick: 21",
            "`poses` has tick 21, and the move ends at tick 20".to_string(),
        ),
        (
            "recovery: 6",
            "recovery: 5",
            "`poses` has tick 20, and the move ends at tick 19".to_string(),
        ),
    ] {
        assert_eq!(move_problems(&CHOP.replace(from, to)), [message]);
    }
}

#[test]
fn a_move_with_no_active_ticks_or_no_poses_is_reported() {
    let never = "`active` is 0, so the move never does anything";
    let still = CHOP.replace("active: 4, recovery: 6", "active: 0, recovery: 10");
    assert_eq!(move_problems(&still), [never]);
    let (before, _) = CHOP.split_once("poses:").unwrap();
    assert_eq!(
        move_problems(&format!("{before} poses: [])")),
        ["`poses` is empty"]
    );
}

/// A strike of no damage only shoves.
#[test]
fn a_strikes_damage_and_startup_are_checked() {
    let damage = |damage: &str| {
        let chop = CHOP.replace("damage: 5", &format!("damage: {damage}"));
        move_problems(&chop)
    };
    assert_eq!(damage("0"), [""; 0]);
    for unsound in ["-1", "inf", "NaN"] {
        let message = format!("`damage` must be 0 or more, not {unsound}");
        assert_eq!(damage(unsound), [message]);
    }
    // `BLOCK`, a parry, has none and is sound.
    let sudden = CHOP.replace("startup: 10, active: 4", "startup: 0, active: 14");
    let message = "`startup` is 0, and a strike needs a tick for its weapon to start from";
    assert_eq!(move_problems(&sudden), [message]);
}

/// One of 0 is free.
#[test]
fn what_a_move_costs_is_checked() {
    for (cost, sound) in [("0", true), ("-1", false), ("inf", false), ("NaN", false)] {
        let chop = CHOP.replace("cost: 5", &format!("cost: {cost}"));
        let message = format!("`cost` must be 0 or more, not {cost}");
        let expected = if sound { vec![] } else { vec![message] };
        assert_eq!(move_problems(&chop), expected);
    }
}

/// One below 0 pushes its owner back.
#[test]
fn a_strikes_own_push_can_be_any_number() {
    for (own_push, sound) in [("0", true), ("-50", true), ("inf", false), ("NaN", false)] {
        let chop = CHOP.replace("own_push: 80", &format!("own_push: {own_push}"));
        let message = format!("`own_push` must be a finite number, not {own_push}");
        let expected = if sound { vec![] } else { vec![message] };
        assert_eq!(move_problems(&chop), expected);
    }
}

/// From the first tick of `active` to the last is sound, and so is one tick.
#[test]
fn a_parrys_working_ticks_are_two_of_its_active_ones() {
    let problems = |phases: &str, ticks: &str| {
        let block = BLOCK
            .replace("startup: 0, active: 4, recovery: 0", phases)
            .replace("(1, 4)", ticks);
        report(&[REST, ("a/moves/block.ron", &block)])
    };
    let phases = "startup: 2, active: 4, recovery: 3";
    for sound in ["(3, 6)", "(3, 3)", "(6, 6)", "(4, 5)"] {
        assert_eq!(problems(phases, sound), [""; 0]);
    }
    let start = "a:block (a/moves/block.ron): ";
    // Before `active`, after it, the wrong way round, and 0.
    for unsound in ["(2, 6)", "(3, 7)", "(5, 4)", "(0, 0)"] {
        let message = format!(
            "`ticks` must be two ticks of `active`, which is 3 to 6, the earlier first, \
             not {unsound}"
        );
        assert_eq!(problems(phases, unsound), [format!("{start}{message}")]);
    }
    // Then `active` is the only problem.
    let never = format!("{start}`active` is 0, so the move never does anything");
    let phases = "startup: 2, active: 0, recovery: 3";
    assert_eq!(problems(phases, "(3, 6)"), [never]);
}

#[test]
fn a_parry_that_covers_no_line_is_reported() {
    let problems = |lines: &str| {
        let block = BLOCK.replace("[High]", lines);
        report(&[REST, ("a/moves/block.ron", &block)])
    };
    assert_eq!(problems("[Low, Mid, High]"), [""; 0]);
    let message = "a:block (a/moves/block.ron): `lines` is empty, so it parries nothing";
    assert_eq!(problems("[]"), [message]);
}

/// `BLOCK`, a parry, has a push of 0 and is sound.
#[test]
fn a_moves_push_is_checked() {
    for unsound in ["-1", "inf", "NaN"] {
        let chop = CHOP.replace("push: 100", &format!("push: {unsound}"));
        let message = format!("`push` must be 0 or more, not {unsound}");
        assert_eq!(move_problems(&chop), [message]);
    }
}

#[test]
fn a_walk_or_a_reach_that_isnt_a_fraction_is_reported() {
    for (field, sound) in [("walk", "0.4, 0, 1"), ("reach", "0.9, 0.5, 0")] {
        let message = format!("`{field}` must be fractions from 0 to 1");
        for unsound in ["-0.1, 0, 1", "0.4, 1.1, 1", "0.4, 0, NaN", "inf, 0, 1"] {
            let chop = CHOP.replace(sound, unsound);
            assert_eq!(move_problems(&chop), [message.as_str()], "{unsound}");
        }
    }
}

/// `a:rest` leaves `weapon` out, so it is straight ahead, at -1.57.
#[test]
fn a_weapon_that_would_turn_the_other_way_round_is_reported() {
    let problems = |up: &str| {
        let up = format!("(weapon: {up})");
        report(&[
            ("a/poses/up.ron", &up),
            DOWN,
            REST,
            ("a/moves/chop.ron", CHOP),
        ])
    };
    assert_eq!(problems("-4.14"), [""; 0]);
    let start = "a:chop (a/moves/chop.ron): `poses` turns the weapon";
    let end = "Half a turn or more goes the other way round";
    assert_eq!(
        problems("-4.3"),
        [format!("{start} 3.30 from `a:up` to `a:down`. {end}")]
    );
    // One that isn't finite is a problem of the pose alone.
    assert_eq!(
        problems("-inf"),
        ["a:up (a/poses/up.ron): `weapon` must be finite numbers"]
    );
    let back = CHOP
        .replace("a:down", "a:rest")
        .replace("tick: 20, pose: \"a:rest\"", "tick: 20, pose: \"a:up\"");
    let up = ("a/poses/up.ron", "(weapon: 1.6)");
    assert_eq!(
        report(&[up, REST, ("a/moves/chop.ron", &back)]),
        [
            format!("{start} 3.17 from `a:rest` to `a:up`. {end}"),
            format!("{start} 3.17 from `a:up` to `a:rest`. {end}"),
        ]
    );
}

/// Neither for the move that names the pose, nor for the moveset that names the move.
#[test]
fn a_pose_or_a_move_that_doesnt_parse_is_one_problem() {
    let moveset = (
        "a/movesets/axe.ron",
        r#"(strikes: ["a:chop"], parries: [])"#,
    );
    for (up, chop, path) in [
        ("(hip: 1)", CHOP, "a/poses/up.ron"),
        ("(weapon: -4)", "()", "a/moves/chop.ron"),
    ] {
        let lines = report(&[
            ("a/poses/up.ron", up),
            DOWN,
            REST,
            ("a/moves/chop.ron", chop),
            moveset,
        ]);
        assert_eq!(lines.len(), 1, "{lines:#?}");
        assert!(lines[0].contains(path), "{}", lines[0]);
    }
}

#[test]
fn a_file_that_nothing_reads_is_reported() {
    let tile = r#"(name: "Air", tile_type: Empty)"#;
    assert_eq!(
        report(&[
            ("a/tils/air.ron", tile),
            ("a/tils/air.png", ""),
            ("a/air.ron", tile),
            ("air.png", ""),
            (FONT_PATH, ""),
            (".DS_Store", ""),
            ("a/.DS_Store", ""),
        ]),
        [
            "a/air.ron: isn't read: it isn't in `<namespace>/<type>/`",
            "a:air (a/tils/air.ron): isn't read: no registry reads the type folder `tils`. \
             Closest: tile, tiles, arms",
            "air.png: isn't read: it isn't in `<namespace>/<type>/`",
        ]
    );
}

#[test]
fn two_files_with_one_key_and_kind_are_reported() {
    let air = r#"(name: "Air", tile_type: Empty)"#;
    // The colour that the palette holds has the key of the colour's own file.
    let palette = r#"(
        name: "P", colors: {"main": "self/main"}, thresholds: [(0, "main")],
        integrated_colors: {"main": 0},
    )"#;
    assert_eq!(
        report(&[
            // One key in three kinds is how an item and its sprite are named.
            ("a/tiles/air.png", ""),
            (
                "a/tiles/air.json",
                r#"{"name": "Air", "tile_type": "Empty"}"#
            ),
            ("a/sounds/air.ogg", ""),
            ("a/tile/air/data.ron", air),
            ("a/items/air/main.png", ""),
            ("a/colors/p/main/data.ron", "(hex: 0)"),
            ("a/palettes/p.ron", palette),
        ]),
        [
            "a:air (a/items/air/main.png): has the same key in sprites as a/tiles/air.png, \
             so only one of them is used",
            "a:p/main (a/palettes/p.ron): has the same key in hexcolor as \
             a/colors/p/main/data.ron, so only one of them is used",
            "a:air (a/tile/air/data.ron): has the same key in tiles as a/tiles/air.json, \
             so only one of them is used",
        ]
    );
}

#[test]
fn an_unsound_params_file_is_reported() {
    let sound = include_str!("../../test_values/params.ron");
    let lines = |text: &str| report(&[("config/params.ron", text)]);
    assert_eq!(lines(sound), [""; 0]);
    for (from, to, named) in [
        ("gravity:", "gravty:", "`gravty`"),
        ("octaves: 4", "octaves: 0", "`terrain.octaves`"),
    ] {
        let lines = lines(&sound.replace(from, to));
        assert_eq!(lines.len(), 1, "{lines:#?}");
        let start = "config/params.ron: doesn't parse: ";
        assert!(lines[0].starts_with(start), "{}", lines[0]);
        assert!(lines[0].contains(named), "{}", lines[0]);
    }
    // Only that one file is read by its path there.
    let other = report(&[("config/other.ron", sound)]);
    assert_eq!(
        other,
        ["config/other.ron: isn't read: it isn't in `<namespace>/<type>/`"]
    );
}

/// The same check as `cargo run -- --check assets`.
#[test]
fn the_games_own_assets_have_no_problems() {
    let lines: Vec<String> = check_assets().iter().map(AssetProblem::to_string).collect();
    assert!(lines.is_empty(), "{lines:#?}");
}

#[test]
fn a_screens_keys_are_checked() {
    let screen = r#"(window: None, widgets: (list: []), keys: [
        (Space, OpenMenu("a:menu")), (R, OpenMenu("a:gone")), (Escape, CloseCurrentMenu),
        (E, CloseCurrentMenu),
    ])"#;
    let start = "a:menu (a/gui/menu.ron): ";
    assert_eq!(
        report(&[("a/gui/menu.ron", screen)]),
        [
            "`action` needs `a:gone`, which isn't in uiscreen. Closest: a:menu",
            "`keys` can't have E, which the game uses on every screen",
            "`keys` can't have Escape, which the game uses on every screen",
        ]
        .map(|message| format!("{start}{message}"))
    );
}
