use super::*;
use crate::headless::DEFAULT_TICKS;

fn parse(args: &[&str]) -> Result<Args, String> {
    Args::parse(args.iter().map(|arg| arg.to_string())).map_err(|e| e.to_string())
}

#[test]
fn no_arguments_open_the_game() {
    assert_eq!(parse(&[]), Ok(Args::default()));
}

#[test]
fn check_assets_is_understood() {
    let expected = Args {
        check: Some(Check::Assets),
        ..Args::default()
    };
    assert_eq!(parse(&["--check", "assets"]), Ok(expected));
}

#[test]
fn help_is_given_whatever_else_is_there() {
    let expected = Args {
        help: true,
        ..Args::default()
    };
    let cases: [&[&str]; 4] = [
        &["--help"],
        &["--headless", "--help"],
        &["--nonsense", "--help"],
        &["--ticks", "--help"],
    ];
    for args in cases {
        assert_eq!(parse(args).as_ref(), Ok(&expected), "{args:?}");
    }
}

#[test]
fn a_headless_run_is_understood() {
    let headless = |ticks| Args {
        headless: true,
        ticks,
        ..Args::default()
    };
    let cases: [(&[&str], Option<u32>); 4] = [
        (&["--headless"], None),
        (&["--headless", "--ticks", "120"], Some(120)),
        (&["--ticks", "120", "--headless"], Some(120)),
        (&["--headless", "--ticks", "0"], Some(0)),
    ];
    for (args, ticks) in cases {
        assert_eq!(parse(args), Ok(headless(ticks)), "{args:?}");
    }
}

#[test]
fn every_is_understood() {
    let expected = Args {
        headless: true,
        every: NonZeroU32::new(5),
        ..Args::default()
    };
    assert_eq!(parse(&["--headless", "--every", "5"]), Ok(expected));
}

#[test]
fn hold_is_understood() {
    use Direction::{Down, Left, None, Right, Up};
    let cases = [
        ("left", Left, None, false),
        ("right", Right, None, false),
        ("up", None, Up, false),
        ("down", None, Down, false),
        ("left,up", Left, Up, false),
        ("down,right", Right, Down, false),
        ("grab", None, None, true),
        ("up,grab,right", Right, Up, true),
    ];
    for (names, direction, vertical, grab) in cases {
        let hold = Actions {
            direction,
            vertical,
            grab,
            ..Actions::new()
        };
        let expected = Args {
            headless: true,
            hold: Some(hold),
            ..Args::default()
        };
        assert_eq!(parse(&["--headless", "--hold", names]), Ok(expected));
    }
}

#[test]
fn out_is_understood() {
    let expected = Args {
        headless: true,
        out: Some("some/a.png".into()),
        ..Args::default()
    };
    assert_eq!(parse(&["--headless", "--out", "some/a.png"]), Ok(expected));
}

#[test]
fn a_screen_is_understood_with_and_without_the_mouse() {
    let expected = |mouse| Args {
        headless: true,
        out: Some("a.png".into()),
        screen: Some("a:b".to_string()),
        mouse,
        ..Args::default()
    };
    assert_eq!(parse(&SCREEN), Ok(expected(None)));
    for (point, mouse) in [
        ("400,210", vec2(400.0, 210.0)),
        ("0,0", Vec2::ZERO),
        ("1920,1080", vec2(1920.0, 1080.0)),
    ] {
        let args = [&SCREEN[..], &["--mouse", point]].concat();
        assert_eq!(parse(&args), Ok(expected(Some(mouse))), "{point}");
    }
}

#[test]
fn press_and_click_are_understood() {
    let expected = |press, click| Args {
        headless: true,
        out: Some("a.png".into()),
        screen: Some("a:b".to_string()),
        mouse: Some(vec2(1.0, 2.0)),
        press,
        click,
        ..Args::default()
    };
    let with = |option| parse(&[&SCREEN[..], &["--mouse", "1,2", option]].concat());
    assert_eq!(with("--press"), Ok(expected(true, false)));
    assert_eq!(with("--click"), Ok(expected(false, true)));
}

/// `parse` doesn't look for the key: no assets are parsed yet.
const SCREEN: [&str; 5] = ["--headless", "--out", "a.png", "--screen", "a:b"];

#[test]
fn a_mouse_off_the_canvas_is_an_error() {
    for point in ["-1,0", "0,-0.5", "1921,0", "0,1081"] {
        let message = format!("'--mouse' can't be '{point}': the canvas is from 0,0 to 1920,1080.");
        let args = [&SCREEN[..], &["--mouse", point]].concat();
        assert_eq!(parse(&args), Err(message));
    }
}

#[test]
fn every_slot_can_be_given_an_item() {
    let slots = Inventory::new().slots();
    let items: Vec<_> = slots
        .into_iter()
        .map(|slot| (slot, "c:d".to_string()))
        .collect();
    let mut args: Vec<String> = SCREEN.map(str::to_string).into();
    for (slot, key) in &items {
        args.extend(["--item".to_string(), format!("{}={key}", slot_name(slot))]);
    }
    assert_eq!(args[6], "armor:head=c:d");
    assert_eq!(Args::parse(args).unwrap().items, items);
}

#[test]
fn the_usage_has_the_last_slots() {
    let inventory = Inventory::new();
    for (slot, count) in [
        ("hotbar", inventory.hotbar.len()),
        ("inventory", inventory.inventory.len()),
    ] {
        let slots = format!("{slot}:0 to {slot}:{}", count - 1);
        assert!(USAGE.contains(&slots), "{slots}");
    }
}

#[test]
fn an_item_that_isnt_a_slot_and_a_key_is_an_error() {
    let item = |text| parse(&[&SCREEN[..], &["--item", text]].concat()).unwrap_err();
    for text in ["hotbar:0", "hotbar:0=", "=test:iron_axe", ""] {
        let message =
            format!("'--item' can't be '{text}': it is SLOT=KEY, such as hotbar:0=test:iron_axe.");
        assert_eq!(item(text), message);
    }
    assert_eq!(
        item("hotbar:9=test:iron_axe"),
        "'--item' has no slot 'hotbar:9'. \
         The closest slots are: hotbar:0, hotbar:1, hotbar:2."
    );
}

/// It is drawn over a new instance, and no tick is run.
#[test]
fn a_screen_isnt_a_run() {
    for (option, value) in [
        ("--ticks", "5"),
        ("--every", "5"),
        ("--hold", "left"),
        ("--camera", "1,2"),
        ("--script", "a.ron"),
        ("--test-scene", "wall"),
    ] {
        let message = format!("'--screen' and '{option}' can't be used together.");
        let args = [&SCREEN[..], &[option, value]].concat();
        assert_eq!(parse(&args), Err(message));
    }
}

/// The error of `check_keys`, for a command line that `parse` takes.
fn check_keys(args: &[&str]) -> Result<(), String> {
    assets::init();
    parse(args)?.check_keys().map_err(|e| e.to_string())
}

#[test]
fn an_unknown_screen_names_the_closest_ones() {
    let screen = |key| check_keys(&["--headless", "--out", "a.png", "--screen", key]);
    assert_eq!(screen("soulrend:inventory"), Ok(()));
    let message = screen("soulrend:inventry").unwrap_err();
    let expected = "'--screen' can't be 'soulrend:inventry'. \
                    The closest screens are: soulrend:inventory";
    assert!(message.starts_with(expected), "{message}");
    // Anything else has no keys to look for.
    assert_eq!(check_keys(&["--headless"]), Ok(()));
}

#[test]
fn an_unknown_item_or_a_screen_with_no_slots_is_an_error() {
    let item = |screen, item| {
        check_keys(&[
            "--headless",
            "--out",
            "a.png",
            "--screen",
            screen,
            "--item",
            item,
        ])
    };
    let inventory = "soulrend:inventory";
    assert_eq!(item(inventory, "hotbar:0=test:iron_axe"), Ok(()));
    let message = item(inventory, "hotbar:0=test:iron_ax").unwrap_err();
    let expected = "'--item' can't be 'test:iron_ax'. The closest items are: test:iron_axe";
    assert!(message.starts_with(expected), "{message}");
    assert_eq!(
        item("soulrend:background/main_menu", "hotbar:0=test:iron_axe"),
        Err("'--item' needs a screen with inventory slots, \
             and 'soulrend:background/main_menu' has none."
            .to_string())
    );
}

#[test]
fn list_screens_is_understood() {
    let expected = Args {
        headless: true,
        list_screens: true,
        ..Args::default()
    };
    assert_eq!(parse(&["--headless", "--list-screens"]), Ok(expected));
}

/// It does nothing else, so an option that would be ignored is an error.
#[test]
fn list_screens_is_used_by_itself() {
    for (option, value) in [
        ("--ticks", "5"),
        ("--every", "5"),
        ("--hold", "left"),
        ("--out", "a.png"),
        ("--screen", "a:b"),
        ("--script", "a.ron"),
        ("--test-scene", "wall"),
    ] {
        let message = format!("'--list-screens' and '{option}' can't be used together.");
        let args = ["--headless", "--list-screens", option, value];
        assert_eq!(parse(&args), Err(message));
    }
}

/// With no `--headless` it is for the window, which no test opens.
#[test]
fn a_script_is_understood_with_and_without_headless() {
    for headless in [false, true] {
        for ticks in [None, Some(200)] {
            let mut args = vec!["--script", "some/a.ron"];
            if headless {
                args.push("--headless");
            }
            if ticks.is_some() {
                args.extend(["--ticks", "200"]);
            }
            let expected = Args {
                headless,
                ticks,
                script: Some("some/a.ron".into()),
                ..Args::default()
            };
            assert_eq!(parse(&args), Ok(expected), "{args:?}");
        }
    }
}

#[test]
fn record_is_understood_with_and_without_a_test_scene() {
    let expected = |test_scene| Args {
        record: Some("some/a.ron".into()),
        test_scene,
        ..Args::default()
    };
    let args = ["--record", "some/a.ron", "--test-scene", "gap"];
    assert_eq!(parse(&args[..2]), Ok(expected(None)));
    assert_eq!(parse(&args), Ok(expected(test_scenes::get("gap"))));
}

/// With no `--headless` it is for the window, which no test opens.
#[test]
fn the_overlay_is_understood_in_the_window_and_with_out() {
    let args = |args: &[&str]| parse(&[args, &["--overlay"]].concat()).unwrap();
    let expected = Args {
        overlay: true,
        ..Args::default()
    };
    assert_eq!(args(&[]), expected);
    for more in [
        &["--test-scene", "wall"][..],
        &["--script", "a.ron"],
        &["--record", "a.ron"],
        &["--headless", "--out", "a.png", "--camera", "1,2"],
        &["--headless", "--out", "a.png", "--script", "a.ron"],
    ] {
        let expected = Args {
            overlay: true,
            ..parse(more).unwrap()
        };
        assert_eq!(args(more), expected, "{more:?}");
    }
}

/// Without `--headless` they are for the window, which no test opens.
/// With each thing that has a use for the params. Several of these open the
/// window, so they are only parsed here.
#[test]
fn data_is_understood_with_what_uses_the_params() {
    let data = ["--data", "some/dir"];
    let alone = Args {
        data: Some("some/dir".into()),
        ..Args::default()
    };
    assert_eq!(parse(&data), Ok(alone));
    let cases: [&[&str]; 12] = [
        &["--test-scene", "wall"],
        &["--overlay"],
        &["--seconds", "5"],
        &["--no-vsync"],
        &["--script", "a.ron"],
        &["--headless"],
        &["--headless", "--ticks", "5", "--every", "2"],
        &["--headless", "--hold", "right"],
        &["--headless", "--test-scene", "wall"],
        &["--headless", "--script", "a.ron"],
        &[
            "--headless",
            "--out",
            "a.png",
            "--camera",
            "1,2",
            "--overlay",
        ],
        &[
            "--headless",
            "--out",
            "a.png",
            "--screen",
            "a:b",
            "--mouse",
            "1,2",
        ],
    ];
    for args in cases {
        let mut expected = parse(args).unwrap();
        expected.data = Some("some/dir".into());
        let before = parse(&[&data[..], args].concat());
        let after = parse(&[args, &data[..]].concat());
        assert_eq!(before.as_ref(), Ok(&expected), "{args:?}");
        assert_eq!(after.as_ref(), Ok(&expected), "{args:?}");
    }
}

#[test]
fn data_is_an_error_with_what_doesnt_use_it_or_cant_say_so() {
    let cases: [(&[&str], &str); 4] = [
        (&["--record", "a.ron"], "--record"),
        (&["--record", "a.ron", "--test-scene", "wall"], "--record"),
        (&["--check", "assets"], "--check"),
        (&["--headless", "--list-screens"], "--list-screens"),
    ];
    for (args, other) in cases {
        let args = [args, &["--data", "some/dir"]].concat();
        let message = format!("'{other}' and '--data' can't be used together.");
        assert_eq!(parse(&args), Err(message));
    }
    for args in [&["--data"][..], &["--data", ""], &["--data", "--headless"]] {
        let message = "'--data' needs a value.".to_string();
        assert_eq!(parse(args), Err(message), "{args:?}");
    }
}

#[test]
fn seconds_and_no_vsync_are_understood_with_what_opens_the_window() {
    for more in [
        &[][..],
        &["--script", "a.ron"],
        &["--script", "a.ron", "--ticks", "90"],
        &["--record", "a.ron", "--test-scene", "gap"],
        &["--overlay"],
    ] {
        let expected = Args {
            seconds: Some(30),
            ..parse(more).unwrap()
        };
        let args = [more, &["--seconds", "30"]].concat();
        assert_eq!(parse(&args), Ok(expected), "{more:?}");
        for seconds in [None, Some(30)] {
            let expected = Args {
                seconds,
                no_vsync: true,
                ..parse(more).unwrap()
            };
            let args = match seconds {
                None => [more, &["--no-vsync"]].concat(),
                Some(_) => [more, &["--no-vsync", "--seconds", "30"]].concat(),
            };
            assert_eq!(parse(&args), Ok(expected), "{args:?}");
        }
    }
    assert_eq!(parse(&["--seconds", "2"]).unwrap().seconds, Some(2));
}

/// The first second isn't measured, so one would measure nothing.
#[test]
fn seconds_is_a_whole_number_from_2() {
    for value in ["x", "-1", "1.5", "0", "1", ""] {
        let message =
            format!("'--seconds' can't be '{value}': it is a whole number from 2 to 4294967295.");
        assert_eq!(parse(&["--seconds", value]), Err(message));
    }
    let message = "'--seconds' needs a value.".to_string();
    assert_eq!(parse(&["--seconds"]), Err(message));
}

/// Nothing else has frame times.
#[test]
fn what_measures_frames_is_for_the_window_only() {
    for option in [&["--seconds", "30"][..], &["--no-vsync"]] {
        for other in [
            &["--headless"][..],
            &["--check", "assets"],
            &["--list-screens"],
        ] {
            let message = format!("'{}' and '{}' can't be used together.", option[0], other[0]);
            assert_eq!(parse(&[option, other].concat()), Err(message.clone()));
            assert_eq!(parse(&[other, option].concat()), Err(message));
        }
        for other in ["--out", "--screen"] {
            let args = [option, &[other, "a"]].concat();
            assert_eq!(parse(&args), Err(format!("'{other}' needs '--headless'.")));
        }
    }
}

#[test]
fn camera_is_understood() {
    for (point, camera) in [
        ("12.5,8", vec2(12.5, 8.0)),
        ("-3,0", vec2(-3.0, 0.0)),
        ("0,-0.5", vec2(0.0, -0.5)),
    ] {
        let expected = Args {
            headless: true,
            out: Some("a.png".into()),
            camera: Some(camera),
            ..Args::default()
        };
        let args = ["--headless", "--out", "a.png", "--camera", point];
        assert_eq!(parse(&args), Ok(expected), "{point}");
    }
}

#[test]
fn a_camera_that_isnt_a_point_is_an_error() {
    for point in ["12", "1,2,3", "a,b", "1, 2", ",", "", "nan,0", "0,inf"] {
        let args = ["--headless", "--out", "a.png", "--camera", point];
        let message = format!("'--camera' can't be '{point}': it is X,Y, such as 12.5,8.");
        assert_eq!(parse(&args), Err(message));
    }
}

#[test]
fn the_usage_has_the_default_number_of_ticks() {
    assert!(USAGE.contains(&format!("The default is {DEFAULT_TICKS}.")));
}

/// With no `--headless` it is for the window, which no test opens.
#[test]
fn a_test_scene_is_understood_with_and_without_headless() {
    for scene in &test_scenes::TEST_SCENES {
        for headless in [false, true] {
            let mut args = vec!["--test-scene", scene.name];
            if headless {
                args.push("--headless");
            }
            let expected = Args {
                headless,
                test_scene: Some(scene),
                ..Args::default()
            };
            assert_eq!(parse(&args), Ok(expected), "{args:?}");
        }
    }
}

#[test]
fn the_usage_lists_the_test_scenes() {
    // They can go on in the next line.
    let words: Vec<&str> = USAGE.split_whitespace().collect();
    let names = format!(" {}.", test_scenes::names());
    assert!(words.join(" ").contains(&names));
}

#[test]
fn a_bad_command_line_is_an_error_that_says_what_is_wrong() {
    let cases: [(&[&str], &str); 64] = [
        (&["--chek", "assets"], "Unknown option '--chek'."),
        (&["assets"], "Unknown option 'assets'."),
        (&["--check"], "'--check' needs a value."),
        (
            &["--check", "asset"],
            "'--check' can't check 'asset', only 'assets'.",
        ),
        (&["--check", "assets", "more"], "Unknown option 'more'."),
        (&["--headless", "--ticks"], "'--ticks' needs a value."),
        (&["--ticks", "--headless"], "'--ticks' needs a value."),
        (
            &["--headless", "--ticks", "-1"],
            "'--ticks' can't be '-1': it is a whole number from 0 to 4294967295.",
        ),
        (
            &["--headless", "--ticks", "4294967296"],
            "'--ticks' can't be '4294967296': it is a whole number from 0 to 4294967295.",
        ),
        (&["--headless", "--ticks=5"], "Unknown option '--ticks=5'."),
        (
            &["--ticks", "5"],
            "'--ticks' needs '--headless' or '--script'.",
        ),
        (
            &["--headless", "--every", "0"],
            "'--every' can't be '0': it is a whole number from 1 to 4294967295.",
        ),
        (
            &["--headless", "--every", "x"],
            "'--every' can't be 'x': it is a whole number from 1 to 4294967295.",
        ),
        (&["--every", "5"], "'--every' needs '--headless'."),
        (&["--headless", "--hold"], "'--hold' needs a value."),
        (
            &["--headless", "--hold", "dash"],
            "'--hold' can't hold 'dash', only 'left', 'right', 'up', 'down' and 'grab'.",
        ),
        (
            &["--headless", "--hold", "left,"],
            "'--hold' can't hold '', only 'left', 'right', 'up', 'down' and 'grab'.",
        ),
        (
            &["--headless", "--hold", "left,right"],
            "'--hold' can't be 'left,right': those are opposite directions.",
        ),
        (
            &["--headless", "--hold", "up,left,down"],
            "'--hold' can't be 'up,left,down': those are opposite directions.",
        ),
        (&["--hold", "left"], "'--hold' needs '--headless'."),
        (&["--headless", "--out"], "'--out' needs a value."),
        (&["--headless", "--out", ""], "'--out' needs a value."),
        (&["--out", "--headless"], "'--out' needs a value."),
        (&["--out", "a.png"], "'--out' needs '--headless'."),
        (
            &["--headless", "--out", "a.png", "--camera"],
            "'--camera' needs a value.",
        ),
        (
            &["--headless", "--camera", "1,2"],
            "'--camera' needs '--out'.",
        ),
        (&["--camera", "1,2"], "'--camera' needs '--out'."),
        (&["--headless", "--overlay"], "'--overlay' needs '--out'."),
        (
            &["--overlay", "--out", "a.png"],
            "'--out' needs '--headless'.",
        ),
        (
            &["--check", "assets", "--overlay"],
            "'--check' and '--overlay' can't be used together.",
        ),
        (
            &[
                "--headless",
                "--out",
                "a.png",
                "--screen",
                "a:b",
                "--overlay",
            ],
            "'--screen' and '--overlay' can't be used together.",
        ),
        (
            &["--headless", "--list-screens", "--overlay"],
            "'--list-screens' and '--overlay' can't be used together.",
        ),
        (
            &["--check", "assets", "--out", "a.png"],
            "'--out' needs '--headless'.",
        ),
        (
            &["--check", "assets", "--headless"],
            "'--check' and '--headless' can't be used together.",
        ),
        (
            &["--check", "assets", "--test-scene", "wall"],
            "'--check' and '--test-scene' can't be used together.",
        ),
        (&["--headless", "--script"], "'--script' needs a value."),
        (&["--headless", "--script", ""], "'--script' needs a value."),
        (&["--script", "--headless"], "'--script' needs a value."),
        (
            &["--script", "a.ron", "--every", "5"],
            "'--every' needs '--headless'.",
        ),
        (
            &["--script", "a.ron", "--out", "a.png"],
            "'--out' needs '--headless'.",
        ),
        (
            &["--headless", "--script", "a.ron", "--hold", "left"],
            "'--script' and '--hold' can't be used together.",
        ),
        (
            &["--headless", "--script", "a.ron", "--test-scene", "gap"],
            "'--script' and '--test-scene' can't be used together.",
        ),
        (
            &["--check", "assets", "--script", "a.ron"],
            "'--check' and '--script' can't be used together.",
        ),
        (&["--headless", "--screen"], "'--screen' needs a value."),
        (
            &["--screen", "a:b", "--out", "a.png"],
            "'--out' needs '--headless'.",
        ),
        (&["--screen", "a:b"], "'--screen' needs '--headless'."),
        (
            &["--headless", "--screen", "a:b"],
            "'--screen' needs '--out'.",
        ),
        (&["--mouse", "1,2"], "'--mouse' needs '--screen'."),
        (
            &["--headless", "--out", "a.png", "--mouse", "1,2"],
            "'--mouse' needs '--screen'.",
        ),
        (
            &["--headless", "--item", "mouse=a:b"],
            "'--item' needs '--screen'.",
        ),
        (&["--press"], "'--press' needs '--mouse'."),
        (
            &["--headless", "--out", "a.png", "--screen", "a:b", "--press"],
            "'--press' needs '--mouse'.",
        ),
        (&["--click"], "'--click' needs '--mouse'."),
        (
            &["--press", "--click"],
            "'--press' and '--click' can't be used together.",
        ),
        (&["--list-screens"], "'--list-screens' needs '--headless'."),
        (
            &["--check", "assets", "--list-screens"],
            "'--list-screens' needs '--headless'.",
        ),
        (&["--record"], "'--record' needs a value."),
        (&["--record", ""], "'--record' needs a value."),
        (
            &["--record", "a.ron", "--headless"],
            "'--record' and '--headless' can't be used together.",
        ),
        (
            &["--record", "a.ron", "--script", "b.ron"],
            "'--record' and '--script' can't be used together.",
        ),
        (
            &["--check", "assets", "--record", "a.ron"],
            "'--check' and '--record' can't be used together.",
        ),
        (&["--test-scene"], "'--test-scene' needs a value."),
        (
            &["--test-scene", "--headless"],
            "'--test-scene' needs a value.",
        ),
        (
            &["--test-scene", "nope"],
            "'--test-scene' can't be 'nope'. \
             The scenes are: flat, wall, step, gap, ceiling, corner, edge, dummy, brink, duel, pen, crawl, rough, ledge, shaft.",
        ),
    ];
    for (args, message) in cases {
        assert_eq!(parse(args), Err(message.to_string()), "{args:?}");
    }
}
