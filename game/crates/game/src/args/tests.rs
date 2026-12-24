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
        ("left", Left, None),
        ("right", Right, None),
        ("up", None, Up),
        ("down", None, Down),
        ("left,up", Left, Up),
        ("down,right", Right, Down),
    ];
    for (names, direction, vertical) in cases {
        let hold = Actions {
            direction,
            vertical,
            jump: false,
            dash: false,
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
    assert!(USAGE.contains(&format!(" {}.", test_scenes::names())));
}

#[test]
fn a_bad_command_line_is_an_error_that_says_what_is_wrong() {
    let cases: [(&[&str], &str); 48] = [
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
            "'--hold' can't hold 'dash', only 'left', 'right', 'up' and 'down'.",
        ),
        (
            &["--headless", "--hold", "left,"],
            "'--hold' can't hold '', only 'left', 'right', 'up' and 'down'.",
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
             The scenes are: flat, wall, step, gap, ceiling, corner, edge.",
        ),
    ];
    for (args, message) in cases {
        assert_eq!(parse(args), Err(message.to_string()), "{args:?}");
    }
}
