//! Replays: the `Actions` of a run, in a file that can be written by hand, and
//! playing them back (docs/spec/debug-tools.md#replays).

#[cfg(test)]
mod tests;

use std::fs;
use std::path::Path;

use ron::Options;
use ron::extensions::Extensions;
use serde::{Deserialize, Serialize};
use sim::helper::direction::Direction;
use sim::instance::Instance;
use sim::player::Actions;
use sim::test_scenes::{self, TestScene};

/// The format's version. Raise it when an old file would no longer mean the
/// same thing.
const VERSION: u32 = 1;

/// This build, from `build.rs`. Two with the same one play a replay the same.
const BUILD: &str = env!("GAME_BUILD");

/// What a run was given. Ticks count from 1: `Instance::tick` after the step.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Replay {
    version: u32,
    /// The `BUILD` it was recorded with. A script written by hand has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    build: Option<String>,
    /// The name of a test scene. `None` is a new instance, as the menus make.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scene: Option<String>,
    /// How many ticks it lasts. After them everything is let go.
    ticks: u64,
    /// In the order of their ticks.
    #[serde(default)]
    inputs: Vec<Input>,
}

/// Everything asked for from this tick on, until the next `Input`. A press
/// counts for this tick only.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    tick: u64,
    #[serde(default, skip_serializing_if = "is_nothing")]
    actions: Actions,
}

fn is_nothing(actions: &Actions) -> bool {
    *actions == Actions::new()
}

/// The part that every version has. It is read first, so that a file of another
/// version says so, and not that one of its fields is unknown.
#[derive(Deserialize)]
struct Header {
    version: u32,
}

/// With no `Some(…)` around what can be left out, as in the asset files.
fn format() -> Options {
    Options::default().with_default_extension(Extensions::IMPLICIT_SOME)
}

impl Replay {
    /// The error says what is wrong with the text, and where.
    fn parse(text: &str) -> Result<Self, String> {
        let header: Header = format().from_str(text).map_err(|e| e.to_string())?;
        if header.version != VERSION {
            return Err(format!(
                "it is version {}, and this build reads version {VERSION}.",
                header.version
            ));
        }
        let replay: Self = format().from_str(text).map_err(|e| e.to_string())?;
        replay.check()?;
        Ok(replay)
    }

    /// What parsing alone lets through.
    fn check(&self) -> Result<(), String> {
        if let Some(name) = &self.scene
            && test_scenes::get(name).is_none()
        {
            return Err(format!(
                "there is no test scene '{name}'. The scenes are: {}.",
                test_scenes::names()
            ));
        }
        let mut last = 0;
        for Input { tick, actions } in &self.inputs {
            if *tick <= last {
                return Err(format!(
                    "the input for tick {tick} comes after tick {last}. They go in order, \
                     one for each tick, from tick 1."
                ));
            }
            last = *tick;
            if last > self.ticks {
                return Err(format!(
                    "there is an input for tick {tick}, and it ends at tick {}.",
                    self.ticks
                ));
            }
            // One type serves both, and the simulation ignores a wrong one.
            use Direction::{Down, Left, Right, Up};
            if let Up | Down = actions.direction {
                return Err(format!(
                    "the direction at tick {tick} is {:?}. It is Left, Right or None.",
                    actions.direction
                ));
            }
            if let Left | Right = actions.vertical {
                return Err(format!(
                    "the vertical at tick {tick} is {:?}. It is Up, Down or None.",
                    actions.vertical
                ));
            }
        }
        Ok(())
    }

    /// The build it was recorded with, if it isn't this one.
    fn other_build(&self) -> Option<&str> {
        self.build.as_deref().filter(|build| *build != BUILD)
    }

    fn scene(&self) -> Option<&'static TestScene> {
        self.scene.as_deref().and_then(test_scenes::get)
    }
}

/// Where the `Actions` of an instance in play come from.
#[derive(Default)]
pub enum Tape {
    /// The keyboard.
    #[default]
    Off,
    Play(Playback),
}

/// Plays a replay, for a headless run and the window alike.
pub struct Playback {
    replay: Replay,
    end: u64,
    /// The first of `replay.inputs` that no tick has had.
    next_input: usize,
    /// What the next tick is given, unless there is an `Input` for it.
    held: Actions,
}

impl Playback {
    /// Reads the file, and warns on stderr if another build recorded it. It ends with the replay, or at `ticks` if that is later.
    pub fn load(path: &Path, ticks: Option<u32>) -> Result<Self, String> {
        let replay = fs::read_to_string(path)
            .map_err(|error| error.to_string())
            .and_then(|text| Replay::parse(&text))
            .map_err(|error| {
                format!("Replay Error: Could not read '{}': {error}", path.display())
            })?;
        if let Some(build) = replay.other_build() {
            eprintln!(
                "Replay Warning: '{}' was recorded with build {build}, and this is build \
                 {BUILD}, so it may play differently.",
                path.display()
            );
        }
        Ok(Self::new(replay, ticks))
    }

    /// The replay in `text`.
    #[cfg(test)]
    pub fn of(text: &str) -> Self {
        Self::new(Replay::parse(text).unwrap(), None)
    }

    fn new(replay: Replay, ticks: Option<u32>) -> Self {
        Self {
            end: replay.ticks.max(ticks.unwrap_or(0).into()),
            replay,
            next_input: 0,
            held: Actions::new(),
        }
    }

    /// What it starts from.
    pub fn instance(&self) -> Instance {
        Instance::starting_in(self.replay.scene())
    }

    /// The last tick.
    pub fn end(&self) -> u64 {
        self.end
    }

    /// Runs the next tick of an instance from `instance`.
    pub fn step(&mut self, instance: &mut Instance) {
        let tick = instance.tick + 1;
        if tick > self.replay.ticks {
            self.held = Actions::new();
        } else if let Some(input) = self.replay.inputs.get(self.next_input)
            && input.tick == tick
        {
            self.held = input.actions.clone();
            self.next_input += 1;
        }
        sim::step(instance, &self.held);
        self.held.clear_presses();
    }
}
