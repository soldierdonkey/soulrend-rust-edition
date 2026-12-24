//! The command line. Nothing here exits or prints: `main` does.

#[cfg(test)]
mod tests;

use std::fmt;

pub const USAGE: &str = "\
Usage: game [OPTIONS]

With no options, the game opens fullscreen.

Options:
  --check assets  List what is wrong with the asset files, one problem a line, and exit.
                  The exit code is 1 if there are any, and 0 if not. Opens no window.";

/// What the command line asks for. The default is to open the game.
#[derive(Debug, Default, PartialEq)]
pub struct Args {
    pub check: Option<Check>,
}

/// Something to check in place of running the game.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Check {
    Assets,
}

/// What is wrong with a command line, as a message for whoever wrote it.
#[derive(Debug, PartialEq)]
pub struct ArgsError(String);

impl fmt::Display for ArgsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Args {
    /// `args` leaves out the program's own name.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, ArgsError> {
        let mut args = args.into_iter();
        let mut parsed = Self::default();
        while let Some(option) = args.next() {
            match option.as_str() {
                "--check" => parsed.check = Some(check(&value(&option, &mut args)?)?),
                _ => return Err(ArgsError(format!("Unknown option '{option}'."))),
            }
        }
        Ok(parsed)
    }
}

/// The argument after `option`.
fn value(option: &str, args: &mut impl Iterator<Item = String>) -> Result<String, ArgsError> {
    args.next()
        .ok_or_else(|| ArgsError(format!("'{option}' needs a value.")))
}

fn check(name: &str) -> Result<Check, ArgsError> {
    match name {
        "assets" => Ok(Check::Assets),
        _ => Err(ArgsError(format!(
            "'--check' can't check '{name}', only 'assets'."
        ))),
    }
}
