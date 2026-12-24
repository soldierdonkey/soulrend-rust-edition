use super::*;

fn parse(args: &[&str]) -> Result<Args, String> {
    Args::parse(args.iter().map(|arg| arg.to_string())).map_err(|e| e.to_string())
}

#[test]
fn no_arguments_open_the_game() {
    assert_eq!(parse(&[]), Ok(Args { check: None }));
}

#[test]
fn check_assets_is_understood() {
    let check = Some(Check::Assets);
    assert_eq!(parse(&["--check", "assets"]), Ok(Args { check }));
}

#[test]
fn a_bad_command_line_is_an_error_that_says_what_is_wrong() {
    let cases: [(&[&str], &str); 5] = [
        (&["--chek", "assets"], "Unknown option '--chek'."),
        (&["assets"], "Unknown option 'assets'."),
        (&["--check"], "'--check' needs a value."),
        (
            &["--check", "asset"],
            "'--check' can't check 'asset', only 'assets'.",
        ),
        (&["--check", "assets", "more"], "Unknown option 'more'."),
    ];
    for (args, message) in cases {
        assert_eq!(parse(args), Err(message.to_string()), "{args:?}");
    }
}
