//! A run of the simulation with no window. stdout is for the result only, so
//! that it can be parsed: messages go to stderr.

#[cfg(test)]
mod tests;

use std::io::{self, Write};
use std::num::NonZeroU32;

use glam::Vec2;
use serde::Serialize;
use sim::creature::Creature;
use sim::helper::Vec2Def;
use sim::instance::Instance;
use sim::player::Actions;

use crate::args::Args;

/// How many ticks a run has without `--ticks`: a second.
pub const DEFAULT_TICKS: u32 = 60;

/// `data::assets::init` comes first.
pub fn run(args: &Args) -> Result<(), String> {
    let mut instance = Instance::new();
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
