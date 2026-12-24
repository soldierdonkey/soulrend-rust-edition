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
fn the_usage_has_the_default_number_of_ticks() {
    assert!(USAGE.contains(&format!("The default is {DEFAULT_TICKS}.")));
}

#[test]
fn a_bad_command_line_is_an_error_that_says_what_is_wrong() {
    let cases: [(&[&str], &str); 15] = [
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
        (&["--ticks", "5"], "'--ticks' needs '--headless'."),
        (
            &["--headless", "--every", "0"],
            "'--every' can't be '0': it is a whole number from 1 to 4294967295.",
        ),
        (
            &["--headless", "--every", "x"],
            "'--every' can't be 'x': it is a whole number from 1 to 4294967295.",
        ),
        (&["--every", "5"], "'--every' needs '--headless'."),
        (
            &["--check", "assets", "--headless"],
            "'--check' and '--headless' can't be used together.",
        ),
    ];
    for (args, message) in cases {
        assert_eq!(parse(args), Err(message.to_string()), "{args:?}");
    }
}
