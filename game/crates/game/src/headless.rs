//! A run of the simulation with no window. stdout is for the result only, so
//! that it can be parsed: messages go to stderr.

#[cfg(test)]
mod tests;

use std::io::{self, Write};
use std::num::NonZeroU32;
use std::panic::{self, AssertUnwindSafe};

use glam::Vec2;
use serde::Serialize;
use sim::creature::Creature;
use sim::helper::Vec2Def;
use sim::instance::Instance;
use sim::player::Actions;
use sim::test_scenes::TestScene;

use crate::args::Args;

/// How many ticks a run has without `--ticks`: a second.
pub const DEFAULT_TICKS: u32 = 60;

/// `data::assets::init` comes first.
pub fn run(args: &Args) -> Result<(), String> {
    let mut instance = make_instance(args.test_scene)?;
    let actions = args.hold.clone().unwrap_or_else(Actions::new);
    let ticks = args.ticks.unwrap_or(DEFAULT_TICKS);
    simulate(
        &mut instance,
        &actions,
        ticks,
        args.every,
        &mut io::stdout().lock(),
    )
    .map_err(|error| format!("Output Error: Could not write the state: {error}"))
}

/// A new instance, in a test scene if one is given, or why it can't be made: an
/// asset it needs is missing or didn't parse. In the window that is a panic
/// (`global_panic!`).
fn make_instance(test_scene: Option<&TestScene>) -> Result<Instance, String> {
    // The message is printed by `main`, with no backtrace.
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let instance = catch(|| test_scene.map_or_else(Instance::new, Instance::in_test_scene));
    panic::set_hook(hook);
    instance.map_err(|error| format!("Instance Error: Could not make the instance: {error}"))
}

/// What `make` returns, or the message of its panic. Tests call this and not
/// `make_instance`, whose hook would hide the panics of tests beside them.
fn catch<T>(make: impl FnOnce() -> T) -> Result<T, String> {
    panic::catch_unwind(AssertUnwindSafe(make)).map_err(|panic| {
        if let Some(message) = panic.downcast_ref::<String>() {
            message.clone()
        } else if let Some(message) = panic.downcast_ref::<&str>() {
            message.to_string()
        } else {
            "a panic with no message".to_string()
        }
    })
}

/// Steps the instance `ticks` times. Writes the state it ends in, and before
/// that the state at each multiple of `every`, the start included.
fn simulate(
    instance: &mut Instance,
    actions: &Actions,
    ticks: u32,
    every: Option<NonZeroU32>,
    out: &mut impl Write,
) -> io::Result<()> {
    for tick in 0..ticks {
        if every.is_some_and(|every| tick % every == 0) {
            writeln!(out, "{}", dump(instance)?)?;
        }
        sim::step(instance, actions);
    }
    writeln!(out, "{}", dump(instance)?)?;
    out.flush()
}

/// The state, as one line of RON (docs/spec/headless-render.md#the-state-dump).
fn dump(instance: &Instance) -> io::Result<String> {
    let player = &instance.player;
    ron::to_string(&StateDump {
        scene: &instance.scene().scene_id,
        tick: instance.tick,
        digest: format!("{:016x}", instance.digest()),
        creatures: vec![CreatureDump::new(&player.name, &player.creature)],
    })
    .map_err(io::Error::other)
}

#[derive(Serialize)]
struct StateDump<'a> {
    scene: &'a str,
    tick: u64,
    digest: String,
    creatures: Vec<CreatureDump<'a>>,
}

#[derive(Serialize)]
struct CreatureDump<'a> {
    name: &'a str,
    #[serde(with = "Vec2Def")]
    position: Vec2,
    #[serde(with = "Vec2Def")]
    velocity: Vec2,
    is_grounded: bool,
}

impl<'a> CreatureDump<'a> {
    fn new(name: &'a str, creature: &Creature) -> Self {
        Self {
            name,
            position: creature.movement.position,
            velocity: creature.movement.velocity,
            is_grounded: creature.movement.is_grounded,
        }
    }
}
