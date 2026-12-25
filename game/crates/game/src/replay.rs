//! Replays: recording the `Actions` of a run in a file, which can also be written
//! by hand, and playing them back (docs/spec/debug-tools.md#replays).

#[cfg(test)]
mod tests;

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use data::params::Params;
use data::ui::SlotBinding;
use ron::Options;
use ron::extensions::Extensions;
use ron::ser::PrettyConfig;
use serde::{Deserialize, Serialize};
use sim::helper::direction::Direction;
use sim::instance::Instance;
use sim::player::{Actions, Inventory};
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
    /// In the order they were made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    swaps: Vec<Swap>,
    /// `Instance::digest` after the last tick, as a state dump prints it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    digest: Option<String>,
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

/// A slot of the inventory exchanged with what the mouse holds, once this many
/// ticks have run.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Swap {
    after: u64,
    slot: SlotBinding,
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

/// Opens the file to write to, having made its folders.
fn open(path: &Path, options: &mut OpenOptions) -> io::Result<File> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    options.create(true).open(path)
}

fn cannot_write(path: &Path, error: &io::Error) -> String {
    format!(
        "Replay Error: Could not write '{}': {error}",
        path.display()
    )
}

/// Finds out before anyone plays that `Replay::save` can't work. What the file
/// holds stays, until there is a recording to replace it. A new file is empty.
pub fn check_writable(path: &Path) -> Result<(), String> {
    open(path, OpenOptions::new().append(true))
        .map(|_| ())
        .map_err(|error| cannot_write(path, &error))
}

impl Replay {
    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// Replaces a file that is there.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.to_ron()
            .map_err(io::Error::other)
            .and_then(|text| {
                open(path, OpenOptions::new().write(true).truncate(true))?
                    .write_all(text.as_bytes())
            })
            .map_err(|error| cannot_write(path, &error))
    }

    /// One line for each input.
    fn to_ron(&self) -> ron::Result<String> {
        let config = PrettyConfig::new().depth_limit(2);
        format()
            .to_string_pretty(self, config)
            .map(|text| text + "\n")
    }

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
        let slots = Inventory::new().hotbar.len();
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
            if let Some(slot) = actions.pick
                && slot >= slots
            {
                return Err(format!(
                    "the pick at tick {tick} is slot {slot}. The hotbar's slots are 0 to {}.",
                    slots - 1
                ));
            }
        }
        self.check_swaps()
    }

    fn check_swaps(&self) -> Result<(), String> {
        let inventory = Inventory::new();
        let mut last = 0;
        for Swap { after, slot } in &self.swaps {
            if *after < last {
                return Err(format!(
                    "the swap after tick {after} comes after one at tick {last}. They go in order."
                ));
            }
            last = *after;
            if last > self.ticks {
                return Err(format!(
                    "there is a swap after tick {after}, and it ends at tick {}.",
                    self.ticks
                ));
            }
            let is_there = match slot {
                SlotBinding::Hotbar(index) => *index < inventory.hotbar.len(),
                SlotBinding::Inventory(index) => *index < inventory.inventory.len(),
                SlotBinding::Armor(_) | SlotBinding::Mouse => true,
            };
            if !is_there {
                return Err(format!(
                    "there is no slot {slot:?}, which is in the swap after tick {after}."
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
    /// The keyboard, and they are noted.
    Record(Recording),
    Play(Playback),
}

/// Notes what each tick of an instance is given.
pub struct Recording {
    scene: Option<&'static TestScene>,
    ticks: u64,
    /// What the next tick is given if nothing changes.
    held: Actions,
    inputs: Vec<Input>,
    swaps: Vec<Swap>,
}

impl Recording {
    /// Of an instance from `Instance::starting_in(scene)`, before its first tick.
    pub fn new(scene: Option<&'static TestScene>) -> Self {
        Self {
            scene,
            ticks: 0,
            held: Actions::new(),
            inputs: Vec::new(),
            swaps: Vec::new(),
        }
    }

    /// Goes just before each step, so that a tick that panics is in it.
    pub fn tick(&mut self, actions: &Actions) {
        self.ticks += 1;
        if *actions != self.held {
            self.inputs.push(Input {
                tick: self.ticks,
                actions: actions.clone(),
            });
        }
        self.held = actions.clone();
        self.held.clear_presses();
    }

    pub fn swap(&mut self, slot: &SlotBinding) {
        self.swaps.push(Swap {
            after: self.ticks,
            slot: slot.clone(),
        });
    }

    pub fn finish(self, instance: &Instance) -> Replay {
        // A tick that panicked left a state that means nothing.
        let is_whole = self.ticks == instance.tick;
        Replay {
            version: VERSION,
            build: Some(BUILD.to_string()),
            scene: self.scene.map(|scene| scene.name.to_string()),
            ticks: self.ticks,
            inputs: self.inputs,
            swaps: self.swaps,
            digest: is_whole.then(|| digest(instance)),
        }
    }
}

/// As a state dump prints it.
pub fn digest(instance: &Instance) -> String {
    format!("{:016x}", instance.digest())
}

/// Plays a replay, for a headless run and the window alike.
pub struct Playback {
    replay: Replay,
    end: u64,
    /// The first of `replay.inputs` that no tick has had.
    next_input: usize,
    /// The first of `replay.swaps` that isn't made.
    next_swap: usize,
    /// What the next tick is given, unless there is an `Input` for it.
    held: Actions,
    /// A warning, once the run has ended in another state than its recording.
    mismatch: Option<String>,
}

impl Playback {
    /// Reads the file, and warns on stderr if another build recorded it. `ticks`
    /// is as for `new`.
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

    /// It ends with the replay, or at `ticks` if that is later.
    pub fn new(replay: Replay, ticks: Option<u32>) -> Self {
        Self {
            end: replay.ticks.max(ticks.unwrap_or(0).into()),
            replay,
            next_input: 0,
            next_swap: 0,
            held: Actions::new(),
            mismatch: None,
        }
    }

    /// What it starts from, with the swaps made before the first tick.
    pub fn instance(&mut self, params: &Params) -> Instance {
        let mut instance = Instance::starting_in(self.replay.scene(), params);
        self.swap(&mut instance);
        instance
    }

    /// The last tick.
    pub fn end(&self) -> u64 {
        self.end
    }

    /// Runs the next tick of an instance from `instance`.
    pub fn step(&mut self, instance: &mut Instance, params: &Params) {
        let tick = instance.tick + 1;
        if tick > self.replay.ticks {
            self.held = Actions::new();
        } else if let Some(input) = self.replay.inputs.get(self.next_input)
            && input.tick == tick
        {
            self.held = input.actions.clone();
            self.next_input += 1;
        }
        sim::step(instance, &self.held, params);
        self.held.clear_presses();
        self.swap(instance);
        if tick == self.replay.ticks {
            self.compare(instance);
        }
    }

    /// Makes the swaps that come after the instance's last tick.
    fn swap(&mut self, instance: &mut Instance) {
        while let Some(swap) = self.replay.swaps.get(self.next_swap)
            && swap.after == instance.tick
        {
            let inventory = &mut instance.player.inventory;
            inventory.swap_slots_safe((&swap.slot, &SlotBinding::Mouse));
            self.next_swap += 1;
        }
    }

    fn compare(&mut self, instance: &Instance) {
        let end = digest(instance);
        if let Some(recorded) = &self.replay.digest
            && *recorded != end
        {
            self.mismatch = Some(format!(
                "Replay Warning: It ended in another state than its recording \
                 (digest {end}, not {recorded})."
            ));
        }
    }

    /// The warning, once, if it ended in another state than its recording.
    pub fn take_mismatch(&mut self) -> Option<String> {
        self.mismatch.take()
    }
}
