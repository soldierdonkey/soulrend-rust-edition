//! The command line. Nothing here exits or prints: `main` does.

#[cfg(test)]
mod tests;

use std::fmt;
use std::num::NonZeroU32;
use std::path::PathBuf;

use data::assets;
use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use data::items::ArmorSlot;
use data::levenshtein::closest;
use data::ui::SlotBinding;
use glam::{Vec2, vec2};
use sim::helper::direction::Direction;
use sim::player::{Actions, Inventory};
use sim::test_scenes::{self, TestScene};

pub const USAGE: &str = "\
Usage: game [OPTIONS]

With no options, the game opens fullscreen.

Options:
  --help          Print this and exit.
  --check assets  List what is wrong with the asset files, one problem a line, and exit.
                  The exit code is 1 if there are any, and 0 if not. Opens no window.
  --headless      Run the simulation with no window, print the state it ends in, and exit.
  --ticks N       How many ticks to run, 60 a second. The default is 60. Needs --headless
                  or --script.
  --every N       Print the state at each Nth tick too, from tick 0. Needs --headless.
  --hold KEYS     Hold keys all through the run: left, right, up (which jumps), down or
                  grab, with commas between them. Needs --headless.
  --out PATH      Save what a player would see at the last tick as a PNG. Needs --headless,
                  and a GPU or a software graphics driver.
  --camera X,Y    What the picture is centred on, in blocks from the map's top left,
                  such as 12.5,8. It stays on the map. The default is the player.
                  Needs --out.
  --overlay       Draw each creature's hitbox, velocity and numbers and the solid tiles
                  near it over play, in the window or in the picture of --out.
  --screen KEY    Draw a menu screen in place of a run, and save it at --out. One with
                  inventory slots is over a new instance. Needs --headless and --out.
  --mouse X,Y     Where the mouse is on the screen, in canvas pixels: 0,0 to 1920,1080.
                  The default is 0,0. Needs --screen.
  --item SLOT=KEY Put an item in a slot, such as hotbar:0=test:iron_axe. It can be given
                  more than once. The slots are armor:head, armor:chest, armor:legs,
                  armor:feet, hotbar:0 to hotbar:8, inventory:0 to inventory:17, and mouse,
                  what the mouse holds. Needs --screen, with a screen that has slots.
  --press         Hold the left button down at --mouse, for a button's pressed look.
                  Nothing is clicked. Needs --mouse.
  --click         Click at --mouse, print the actions, and draw what comes after them.
                  Needs --mouse.
  --list-screens  Print the key of every menu screen, one a line, and exit. Needs --headless.
  --record PATH   Save the input of what is played in the window, as a replay file. The
                  last instance played replaces the one before.
  --script PATH   Play the input in a replay file, in the window or with --headless. The
                  run ends with it, or at --ticks if that is later, and the window closes.
  --seconds N     Close the window by itself N seconds after its first frame, 2 or more.
                  The first second isn't in the frame times that are printed then.
  --no-vsync      Don't wait for the display, to measure how fast frames can be made.
  --data DIR      Use the numbers in DIR/params.ron in place of the game's own, to try some
                  without a rebuild. Start from a copy of assets/config/params.ron. It
                  can't go with --record: a replay doesn't say which numbers it had.
  --test-scene NAME
                  Start in a small map made to test movement or a fight, in the window
                  or with --headless. The window skips the menus. NAME is one of:
                  flat, wall, step, gap, ceiling, corner, edge, dummy, brink, duel,
                  pen, crawl, rough, ledge, shaft.";

/// What the command line asks for. The default is to open the game.
#[derive(Debug, Default, PartialEq)]
pub struct Args {
    /// Print the usage. The rest of the command line isn't read.
    pub help: bool,
    pub check: Option<Check>,
    /// Run with no window.
    pub headless: bool,
    /// `None` if it wasn't given.
    pub ticks: Option<u32>,
    pub every: Option<NonZeroU32>,
    /// The input held through the whole run.
    pub hold: Option<Actions>,
    /// Where to save a picture of the last tick.
    pub out: Option<PathBuf>,
    /// The middle of that picture, in blocks. `None` follows the player.
    pub camera: Option<Vec2>,
    /// Draw the debug overlay over play, in the window or in that picture.
    pub overlay: bool,
    /// The key of a menu screen to draw, in place of a run.
    pub screen: Option<String>,
    /// Where the mouse is on it, in canvas pixels.
    pub mouse: Option<Vec2>,
    /// The slots to fill before it is drawn, and the keys of the items.
    pub items: Vec<(SlotBinding, String)>,
    /// Hold the button down there.
    pub press: bool,
    /// Click there first.
    pub click: bool,
    /// Print every screen's key. Nothing is run.
    pub list_screens: bool,
    /// Where to save what is played in the window.
    pub record: Option<PathBuf>,
    /// A replay to play back.
    pub script: Option<PathBuf>,
    /// Close the window this long after its first frame.
    pub seconds: Option<u32>,
    /// Show frames as fast as they are made.
    pub no_vsync: bool,
    /// The folder whose `params.ron` replaces the game's own.
    pub data: Option<PathBuf>,
    /// Where the window or the headless run starts, in place of the menus or a
    /// new instance.
    pub test_scene: Option<&'static TestScene>,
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
        let args: Vec<String> = args.into_iter().collect();
        if args.iter().any(|arg| arg == "--help") {
            return Ok(Self {
                help: true,
                ..Self::default()
            });
        }
        let mut args = args.into_iter();
        let mut parsed = Self::default();
        while let Some(option) = args.next() {
            match option.as_str() {
                "--check" => parsed.check = Some(check(&value(&option, &mut args)?)?),
                "--headless" => parsed.headless = true,
                "--ticks" => parsed.ticks = Some(whole_number(&option, &mut args, 0)?),
                "--every" => parsed.every = Some(whole_number(&option, &mut args, 1)?),
                "--hold" => parsed.hold = Some(held(&value(&option, &mut args)?)?),
                "--out" => parsed.out = Some(path(&option, &mut args)?),
                "--camera" => parsed.camera = Some(point(&option, &mut args)?),
                "--overlay" => parsed.overlay = true,
                "--screen" => parsed.screen = Some(value(&option, &mut args)?),
                "--mouse" => parsed.mouse = Some(on_canvas(&option, &mut args)?),
                "--item" => parsed.items.push(item(&value(&option, &mut args)?)?),
                "--press" => parsed.press = true,
                "--click" => parsed.click = true,
                "--list-screens" => parsed.list_screens = true,
                "--record" => parsed.record = Some(path(&option, &mut args)?),
                "--script" => parsed.script = Some(path(&option, &mut args)?),
                "--seconds" => {
                    // One second would leave nothing to measure.
                    parsed.seconds = Some(whole_number(&option, &mut args, 2)?);
                }
                "--no-vsync" => parsed.no_vsync = true,
                "--data" => parsed.data = Some(path(&option, &mut args)?),
                "--test-scene" => {
                    parsed.test_scene = Some(test_scene(&value(&option, &mut args)?)?);
                }
                _ => return Err(ArgsError(format!("Unknown option '{option}'."))),
            }
        }
        parsed.check_together()?;
        Ok(parsed)
    }

    /// What only the registries can tell, so `data::assets::init` comes first. It
    /// is as much a bad command line as anything `parse` finds.
    pub fn check_keys(&self) -> Result<(), ArgsError> {
        let Some(key) = &self.screen else {
            return Ok(());
        };
        let Some(screen) = assets::uiscreen::get(key) else {
            return Err(ArgsError(format!(
                "'--screen' can't be '{key}'. The closest screens are: {}.",
                assets::uiscreen::find_similar(key).join(", ")
            )));
        };
        if !self.items.is_empty() && !screen.needs_instance() {
            return Err(ArgsError(format!(
                "'--item' needs a screen with inventory slots, and '{key}' has none."
            )));
        }
        for (_, item) in &self.items {
            if assets::items::get(item).is_none() {
                return Err(ArgsError(format!(
                    "'--item' can't be '{item}'. The closest items are: {}.",
                    assets::items::find_similar(item).join(", ")
                )));
            }
        }
        Ok(())
    }

    /// Options that are each right can still be wrong together. Any that is
    /// ignored without `--headless` would open the game's window by surprise.
    fn check_together(&self) -> Result<(), ArgsError> {
        let check = ("--check", self.check.is_some());
        let headless = ("--headless", self.headless);
        let test_scene = ("--test-scene", self.test_scene.is_some());
        let script = ("--script", self.script.is_some());
        let record = ("--record", self.record.is_some());
        let ticks = ("--ticks", self.ticks.is_some());
        let every = ("--every", self.every.is_some());
        let hold = ("--hold", self.hold.is_some());
        let out = ("--out", self.out.is_some());
        let camera = ("--camera", self.camera.is_some());
        let overlay = ("--overlay", self.overlay);
        let screen = ("--screen", self.screen.is_some());
        let mouse = ("--mouse", self.mouse.is_some());
        let item = ("--item", !self.items.is_empty());
        let press = ("--press", self.press);
        let click = ("--click", self.click);
        let list_screens = ("--list-screens", self.list_screens);
        let seconds = ("--seconds", self.seconds.is_some());
        let no_vsync = ("--no-vsync", self.no_vsync);
        let data = ("--data", self.data.is_some());
        let not_together = [
            // The frame times are the window's.
            (seconds, headless),
            (seconds, check),
            (seconds, list_screens),
            (no_vsync, headless),
            (no_vsync, check),
            (no_vsync, list_screens),
            (check, headless),
            (check, test_scene),
            (check, script),
            (check, record),
            (check, overlay),
            // Only what is played in the window is recorded.
            (record, headless),
            (record, script),
            // Its build says which params the game has, and not these.
            (record, data),
            // The check is of the game's own files.
            (check, data),
            // The script has its own scene and input.
            (script, test_scene),
            (script, hold),
            // A screen is drawn over a new instance, and no tick is run.
            (screen, ticks),
            (screen, every),
            (screen, hold),
            (screen, camera),
            (screen, script),
            (screen, test_scene),
            // The overlay is for play, and a screen is what is looked at.
            (screen, overlay),
            // A click lets go of the button, and a press holds it.
            (press, click),
            // It runs and draws nothing.
            (list_screens, ticks),
            (list_screens, every),
            (list_screens, hold),
            (list_screens, out),
            (list_screens, screen),
            (list_screens, script),
            (list_screens, test_scene),
            (list_screens, overlay),
            (list_screens, data),
        ];
        for ((one, one_given), (other, other_given)) in not_together {
            if one_given && other_given {
                return Err(ArgsError(format!(
                    "'{one}' and '{other}' can't be used together."
                )));
            }
        }
        if self.ticks.is_some() && !self.headless && self.script.is_none() {
            return Err(ArgsError(
                "'--ticks' needs '--headless' or '--script'.".to_string(),
            ));
        }
        // In the window it needs nothing.
        let headless_overlay = ("--overlay", self.overlay && self.headless);
        let needs = [
            (camera, out),
            (headless_overlay, out),
            (mouse, screen),
            (item, screen),
            (press, mouse),
            (click, mouse),
            (every, headless),
            (hold, headless),
            (out, headless),
            (list_screens, headless),
            (screen, headless),
            (screen, out),
        ];
        for ((option, given), (needed, needed_given)) in needs {
            if given && !needed_given {
                return Err(ArgsError(format!("'{option}' needs '{needed}'.")));
            }
        }
        Ok(())
    }
}

/// The argument after `option`. Another option there means it was left out.
fn value(option: &str, args: &mut impl Iterator<Item = String>) -> Result<String, ArgsError> {
    args.next()
        .filter(|value| !value.starts_with("--"))
        .ok_or_else(|| ArgsError(format!("'{option}' needs a value.")))
}

/// The path after `option`. An empty one, as from an unset variable in a script,
/// counts as left out.
fn path(option: &str, args: &mut impl Iterator<Item = String>) -> Result<PathBuf, ArgsError> {
    let path = value(option, args)?;
    if path.is_empty() {
        return Err(ArgsError(format!("'{option}' needs a value.")));
    }
    Ok(path.into())
}

/// The point after `option`: two numbers with a comma between them.
fn point(option: &str, args: &mut impl Iterator<Item = String>) -> Result<Vec2, ArgsError> {
    let value = value(option, args)?;
    // `parse` takes "nan" and "inf" for numbers.
    let number = |text: &str| text.parse().ok().filter(|number: &f32| number.is_finite());
    value
        .split_once(',')
        .and_then(|(x, y)| Some(vec2(number(x)?, number(y)?)))
        .ok_or_else(|| {
            ArgsError(format!(
                "'{option}' can't be '{value}': it is X,Y, such as 12.5,8."
            ))
        })
}

/// The point after `option`, which has to be on the canvas.
fn on_canvas(option: &str, args: &mut impl Iterator<Item = String>) -> Result<Vec2, ArgsError> {
    let point = point(option, args)?;
    let size = vec2(LOGICAL_WIDTH, LOGICAL_HEIGHT);
    if point.cmplt(Vec2::ZERO).any() || point.cmpgt(size).any() {
        return Err(ArgsError(format!(
            "'{option}' can't be '{},{}': the canvas is from 0,0 to {},{}.",
            point.x, point.y, size.x, size.y
        )));
    }
    Ok(point)
}

/// The number after `option`, which is `lowest` or more.
fn whole_number<T: TryFrom<u32>>(
    option: &str,
    args: &mut impl Iterator<Item = String>,
    lowest: u32,
) -> Result<T, ArgsError> {
    let value = value(option, args)?;
    let number: Option<u32> = value.parse().ok().filter(|number| *number >= lowest);
    number.and_then(|n| T::try_from(n).ok()).ok_or_else(|| {
        ArgsError(format!(
            "'{option}' can't be '{value}': it is a whole number from {lowest} to {}.",
            u32::MAX
        ))
    })
}

fn check(name: &str) -> Result<Check, ArgsError> {
    match name {
        "assets" => Ok(Check::Assets),
        _ => Err(ArgsError(format!(
            "'--check' can't check '{name}', only 'assets'."
        ))),
    }
}

fn test_scene(name: &str) -> Result<&'static TestScene, ArgsError> {
    test_scenes::get(name).ok_or_else(|| {
        ArgsError(format!(
            "'--test-scene' can't be '{name}'. The scenes are: {}.",
            test_scenes::names()
        ))
    })
}

/// Directions and `grab`, with commas between them. A dash isn't one: it is a press, which
/// counts for one tick.
fn held(names: &str) -> Result<Actions, ArgsError> {
    let mut actions = Actions::new();
    for name in names.split(',') {
        let (held, direction) = match name {
            "left" => (&mut actions.direction, Direction::Left),
            "right" => (&mut actions.direction, Direction::Right),
            "up" => (&mut actions.vertical, Direction::Up),
            "down" => (&mut actions.vertical, Direction::Down),
            "grab" => {
                actions.grab = true;
                continue;
            }
            _ => {
                return Err(ArgsError(format!(
                    "'--hold' can't hold '{name}', only 'left', 'right', 'up', 'down' \
                     and 'grab'."
                )));
            }
        };
        if *held != Direction::None && *held != direction {
            return Err(ArgsError(format!(
                "'--hold' can't be '{names}': those are opposite directions."
            )));
        }
        *held = direction;
    }
    Ok(actions)
}

/// A slot and the key of an item, from SLOT=KEY.
fn item(text: &str) -> Result<(SlotBinding, String), ArgsError> {
    let (name, key) = text
        .split_once('=')
        .filter(|(name, key)| !name.is_empty() && !key.is_empty())
        .ok_or_else(|| {
            ArgsError(format!(
                "'--item' can't be '{text}': it is SLOT=KEY, such as hotbar:0=test:iron_axe."
            ))
        })?;
    let slots = Inventory::new().slots();
    if let Some(slot) = slots.iter().find(|slot| slot_name(slot) == name) {
        return Ok((slot.clone(), key.to_string()));
    }
    let names: Vec<String> = slots.iter().map(slot_name).collect();
    let closest = closest(names.iter().map(String::as_str), name, 3);
    Err(ArgsError(format!(
        "'--item' has no slot '{name}'. The closest slots are: {}.",
        closest.join(", ")
    )))
}

/// What the command line calls a slot.
fn slot_name(slot: &SlotBinding) -> String {
    match slot {
        SlotBinding::Armor(ArmorSlot::Head) => "armor:head".to_string(),
        SlotBinding::Armor(ArmorSlot::Chest) => "armor:chest".to_string(),
        SlotBinding::Armor(ArmorSlot::Legs) => "armor:legs".to_string(),
        SlotBinding::Armor(ArmorSlot::Feet) => "armor:feet".to_string(),
        SlotBinding::Hotbar(index) => format!("hotbar:{index}"),
        SlotBinding::Inventory(index) => format!("inventory:{index}"),
        SlotBinding::Mouse => "mouse".to_string(),
    }
}
