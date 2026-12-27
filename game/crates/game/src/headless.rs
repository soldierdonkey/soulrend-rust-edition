//! A run of the simulation with no window, and a picture of its end or of a menu
//! screen. stdout is for the result only, so that it can be parsed: messages go to stderr.

#[cfg(test)]
mod tests;

use std::fmt::Display;
use std::fs;
use std::io::{self, Write};
use std::num::NonZeroU32;
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;

use data::assets;
use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use data::items::HeldWeapon;
use data::moves::Phase;
use data::params::Params;
use data::ui::{SlotBinding, UiAction};
use glam::{Vec2, vec2};
use render::gpu::{Gpu, GpuError};
use render::painter::{Painter, Sprite};
use render::pixels::Pixels;
use serde::Serialize;
use sim::balance::BalanceState;
use sim::climb::HoldState;
use sim::combat::{Hit, Met};
use sim::creature::Creature;
use sim::helper::Vec2Def;
use sim::instance::Instance;
use sim::item::Item;
use sim::kinematics::Facing;

use crate::args::Args;
use crate::frame::{draw_frame, new_canvas, new_painter};
use crate::input_state::InputState;
use crate::replay::{Playback, digest};
use crate::runtime::{Inputs, MAIN_MENU, Runtime};
use crate::state::{GameState, InGameState};

/// How many ticks a run has without `--ticks`: a second.
pub const DEFAULT_TICKS: u32 = 60;

/// `data::assets::init` comes first.
pub fn run(args: &Args, params: Params) -> Result<(), String> {
    if args.list_screens {
        return list_screens(&mut io::stdout().lock())
            .map_err(|error| format!("Output Error: Could not write the screens: {error}"));
    }
    if let (Some(screen), Some(path)) = (&args.screen, &args.out) {
        return save_screen(screen, args, params, path);
    }
    let script = args.script.as_deref();
    let mut playback = script
        .map(|path| Playback::load(path, args.ticks))
        .transpose()?;
    // Before the run, so that a machine that can't draw says so before anything is run.
    let drawing = match args.out {
        Some(_) => Some(Drawing::open(Gpu::headless)?),
        None => None,
    };
    let mut instance = make_instance(|| match &mut playback {
        Some(playback) => playback.instance(&params),
        None => Instance::starting_in(args.test_scene, &params),
    })?;
    let out = &mut io::stdout().lock();
    match &mut playback {
        Some(playback) => simulate(&mut instance, playback.end(), args.every, out, |instance| {
            playback.step(instance, &params)
        }),
        None => {
            let actions = args.hold.clone().unwrap_or_default();
            let ticks = args.ticks.unwrap_or(DEFAULT_TICKS).into();
            simulate(&mut instance, ticks, args.every, out, |instance| {
                sim::step(instance, &actions, &params)
            })
        }
    }
    .map_err(|error| format!("Output Error: Could not write the state: {error}"))?;
    if let Some(warning) = playback.as_mut().and_then(Playback::take_mismatch) {
        eprintln!("{warning}");
    }

    if let (Some(path), Some(drawing)) = (&args.out, drawing) {
        // A new `InGameState`, which draws the instance exactly as it is: one
        // that has been played draws between its last two ticks.
        let mut in_game = InGameState::new(instance);
        in_game.camera = args.camera;
        let mut game = Runtime {
            current_state: GameState::InGame(in_game),
            overlay: args.overlay,
            ..Runtime::new(params)
        };
        save(&drawing.picture(&mut game, &Inputs::default()), path)?;
    }
    Ok(())
}

/// Every screen's key, one a line, in alphabetical order.
fn list_screens(out: &mut impl Write) -> io::Result<()> {
    let mut keys: Vec<&String> = assets::uiscreen::iter().map(|(key, _)| key).collect();
    keys.sort_unstable();
    for key in keys {
        writeln!(out, "{key}")?;
    }
    out.flush()
}

/// Draws a menu screen and saves the picture. `Args::check_keys` comes first.
fn save_screen(screen: &str, args: &Args, params: Params, path: &Path) -> Result<(), String> {
    let drawing = Drawing::open(Gpu::headless)?;
    let mut game = game_for(screen, &args.items, params)?;
    let canvas = new_canvas(&drawing.painter);
    // A key in the screen's file that names nothing is a panic, and whoever has
    // just edited the file needs its message, not a backtrace.
    let clicked = quietly(|| show_screen(&mut game, &drawing.painter, &canvas, args))
        .map_err(|error| format!("Screen Error: Could not draw '{screen}': {error}"))?;
    if let Some(actions) = clicked {
        write_actions(&actions, &mut io::stdout().lock())
            .map_err(|error| format!("Output Error: Could not write the actions: {error}"))?;
    }
    save(&drawing.gpu.read(&canvas.texture), path)
}

/// A game with this screen on top: over a new instance if it needs one, with these
/// items in its slots, and over the main menu if not.
fn game_for(
    screen: &str,
    items: &[(SlotBinding, String)],
    params: Params,
) -> Result<Runtime, String> {
    let mut game = Runtime::new(params);
    if assets::uiscreen::get(screen).is_some_and(|screen| screen.needs_instance()) {
        let mut instance = make_instance(|| Instance::starting_in(None, &game.params))?;
        for (slot, key) in items {
            let item = Item::new(key.clone());
            instance.player.set_slot(slot, Some(item));
        }
        game.current_state = GameState::InGame(InGameState::new(instance));
    }
    if screen != MAIN_MENU {
        game.open_screen(screen);
    }
    Ok(game)
}

/// Draws `game` on `canvas` with the mouse as the command line says. With a
/// click, it draws the frame after that one, and returns what the click did.
fn show_screen(
    game: &mut Runtime,
    painter: &Painter,
    canvas: &Sprite,
    args: &Args,
) -> Option<Vec<UiAction>> {
    // In a window of the canvas's size, its pixels are the canvas's.
    let window = vec2(LOGICAL_WIDTH, LOGICAL_HEIGHT);
    let mut input = InputState::default();
    input.mouse_moved(args.mouse.unwrap_or_default());
    input.mouse_button(args.press || args.click);
    if !args.click {
        draw_frame(game, painter, canvas, &input.frame(window), 0.0);
        return None;
    }

    input.mouse_button(false);
    // Actions are carried out after everything is drawn, so this frame shows the
    // screen as it was before them.
    let (actions, _) = draw_frame(game, painter, canvas, &input.frame(window), 0.0);
    draw_frame(game, painter, canvas, &input.frame(window), 0.0);
    Some(actions)
}

/// One line of RON: a list, which is empty if nothing was clicked.
fn write_actions(actions: &[UiAction], out: &mut impl Write) -> io::Result<()> {
    let line = ron::to_string(actions).map_err(io::Error::other)?;
    writeln!(out, "{line}")?;
    out.flush()
}

/// What pictures are drawn with. Only a run that saves one opens it, since it
/// needs a graphics driver.
struct Drawing {
    gpu: Gpu,
    painter: Painter,
}

impl Drawing {
    /// `open_gpu` is `Gpu::headless`, except in a test. Once in a run, as for
    /// `new_painter`.
    fn open(open_gpu: impl FnOnce() -> Result<Gpu, GpuError>) -> Result<Self, String> {
        let gpu = open_gpu().map_err(|error| error.to_string())?;
        // A sprite or a font that doesn't decode is a panic that names it.
        let painter = quietly(|| new_painter(&gpu))?;
        Ok(Self { gpu, painter })
    }

    /// One frame of `game`, in which no time passes.
    fn picture(&self, game: &mut Runtime, inputs: &Inputs) -> Pixels {
        let canvas = new_canvas(&self.painter);
        draw_frame(game, &self.painter, &canvas, inputs, 0.0);
        self.gpu.read(&canvas.texture)
    }
}

/// Saves a PNG, whatever the file's name ends in. It makes the folders, and
/// replaces a file that is there.
fn save(picture: &Pixels, path: &Path) -> Result<(), String> {
    let failed = |error: &dyn Display| {
        let path = path.display();
        format!("Output Error: Could not write '{path}': {error}")
    };
    let png = picture.to_png().map_err(|error| failed(&error))?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|error| failed(&error))?;
    }
    fs::write(path, png).map_err(|error| failed(&error))
}

/// What the run starts from, or why it can't be made: an asset it needs is
/// missing or didn't parse. In the window that is a panic (`global_panic!`).
fn make_instance(make: impl FnOnce() -> Instance) -> Result<Instance, String> {
    quietly(make).map_err(|error| format!("Instance Error: Could not make the instance: {error}"))
}

/// `catch`, with nothing printed by the panic itself: `main` prints the message,
/// with no backtrace.
fn quietly<T>(make: impl FnOnce() -> T) -> Result<T, String> {
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let made = catch(make);
    panic::set_hook(hook);
    made
}

/// What `make` returns, or the message of its panic. Tests call this and not
/// `quietly`, whose hook would hide the panics of tests beside them.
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

/// Calls `step`, which runs one tick, `ticks` times. Writes the state it ends in, and before
/// that the state at each multiple of `every`, the start included.
fn simulate(
    instance: &mut Instance,
    ticks: u64,
    every: Option<NonZeroU32>,
    out: &mut impl Write,
    mut step: impl FnMut(&mut Instance),
) -> io::Result<()> {
    for tick in 0..ticks {
        if every.is_some_and(|every| tick % u64::from(every.get()) == 0) {
            writeln!(out, "{}", dump(instance)?)?;
        }
        step(instance);
    }
    writeln!(out, "{}", dump(instance)?)?;
    out.flush()
}

/// The state, as one line of RON (docs/spec/headless-render.md#the-state-dump).
fn dump(instance: &Instance) -> io::Result<String> {
    ron::to_string(&StateDump {
        scene: &instance.scene().scene_id,
        tick: instance.tick,
        digest: digest(instance),
        creatures: instance.creatures().map(CreatureDump::new).collect(),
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
    /// Left out at 0, as is `balance` while it is steady.
    #[serde(skip_serializing_if = "is_no_push")]
    push: f32,
    is_grounded: bool,
    hp: f32,
    stamina: f32,
    /// Left out unless it was asked for a move and had no stamina for it.
    #[serde(skip_serializing_if = "is_false")]
    is_refused: bool,
    #[serde(skip_serializing_if = "is_steady")]
    balance: BalanceState,
    #[serde(skip_serializing_if = "Option::is_none")]
    ledge: Option<HoldState>,
    facing: Facing,
    /// The tick of the turn that its body is in. Left out without one.
    #[serde(skip_serializing_if = "is_none")]
    turn: u32,
    /// The key of what is in its front hand.
    #[serde(skip_serializing_if = "Option::is_none")]
    weapon: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    r#move: Option<MoveDump<'a>>,
}

fn is_no_push(push: &f32) -> bool {
    *push == 0.0
}

fn is_none(tick: &u32) -> bool {
    *tick == 0
}

fn is_false(yes: &bool) -> bool {
    !yes
}

fn is_steady(state: &BalanceState) -> bool {
    *state == BalanceState::Steady
}

#[derive(Serialize)]
struct MoveDump<'a> {
    key: &'a str,
    tick: u32,
    phase: Phase,
    #[serde(skip_serializing_if = "<[Hit]>::is_empty")]
    hits: &'a [Hit],
    /// Left out unless its strike was.
    #[serde(skip_serializing_if = "is_false")]
    is_parried: bool,
    #[serde(skip_serializing_if = "<[Met]>::is_empty")]
    met: &'a [Met],
}

impl<'a> CreatureDump<'a> {
    fn new(creature: &'a Creature) -> Self {
        let hands = creature.kinematics.arm_pairs.first();
        let weapon = hands.and_then(|pair| pair.weapon.as_ref());
        let current = creature.current_move.as_ref();
        Self {
            name: &creature.name,
            position: creature.movement.position,
            velocity: creature.movement.velocity,
            push: creature.balance.push,
            is_grounded: creature.movement.is_grounded,
            hp: creature.hp,
            stamina: creature.stamina,
            is_refused: creature.is_refused,
            balance: creature.balance.state,
            ledge: creature.hold.map(|hold| hold.state()),
            facing: creature.facing,
            turn: creature.kinematics.turn.tick,
            weapon: weapon.map(HeldWeapon::in_front),
            r#move: current.map(|current| MoveDump {
                key: &current.key,
                tick: current.tick,
                phase: current.phase(),
                hits: &current.hits,
                is_parried: current.is_parried,
                met: &current.met,
            }),
        }
    }
}
