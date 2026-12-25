//! The window, through winit: opening it, drawing a frame whenever the display
//! is ready for one, passing on the keyboard and mouse, and closing.

#[cfg(test)]
mod tests;

use std::any::Any;
use std::fmt::Display;
use std::io::{self, Write};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use data::assets;
use data::params::Params;
use glam::vec2;
use render::gpu::Gpu;
use render::painter::{Painter, Sprite};
use render::sprites;
use render::window_surface::WindowSurface;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};

use crate::args::Args;
use crate::config::window_attributes;
use crate::frame::{draw_canvas_on_window, draw_frame, new_canvas, new_painter};
use crate::frame_log::FrameLog;
use crate::input_state::InputState;
use crate::replay::{self, Playback};
use crate::runtime::Runtime;

/// How long the first frame counts as, and how long after a frame the next one
/// starts if the display doesn't start it: the game goes on while the window is
/// hidden.
const UNSHOWN_FRAME: Duration = Duration::from_micros(16_667);

/// Runs the game until the player closes it, or until the end of a script. The
/// error is a message for them. `data::assets::init` comes first.
pub fn run(args: &Args, params: Params) -> Result<(), String> {
    let mut app = App {
        // Before the window opens, so that a bad file is an error without one.
        first_state: Some(first_state(args, params)?),
        record: args.record.clone(),
        seconds: args.seconds,
        no_vsync: args.no_vsync,
        ..App::default()
    };
    EventLoop::new()
        .and_then(|event_loop| event_loop.run_app(&mut app))
        .map_err(window_error)?;
    if let Some(panic) = app.panicked {
        resume_unwind(panic);
    }
    app.failed.map_or(Ok(()), Err)
}

/// What the window shows first: a script, a test scene or the main menu.
fn first_state(args: &Args, params: Params) -> Result<Runtime, String> {
    let mut runtime = Runtime::new(params);
    runtime.overlay = args.overlay;
    if let Some(path) = &args.record {
        replay::check_writable(path)?;
        runtime.recording = true;
    }
    if let Some(path) = &args.script {
        runtime.play(Playback::load(path, args.ticks)?);
    } else if args.test_scene.is_some() {
        runtime.start(args.test_scene);
    }
    Ok(runtime)
}

fn window_error(error: impl Display) -> String {
    format!("Window Error: Could not open the window: {error}")
}

#[derive(Default)]
struct App {
    /// Until `game` takes it.
    first_state: Option<Runtime>,
    /// `None` until winit says that a window can be opened.
    game: Option<OpenGame>,
    /// Where recordings are saved.
    record: Option<PathBuf>,
    /// How long after the first frame to close the window, if not by hand.
    seconds: Option<u32>,
    no_vsync: bool,
    /// One has ended, whether or not it could be saved.
    has_recorded: bool,
    /// Why the game couldn't start, or that a recording wasn't saved.
    failed: Option<String>,
    /// A panic while starting, such as a PNG that doesn't decode.
    panicked: Option<Box<dyn Any + Send>>,
}

/// The game, once it has a window.
struct OpenGame {
    window: Arc<Window>,
    surface: WindowSurface,
    painter: Painter,
    canvas: Sprite,
    runtime: Runtime,
    input: InputState,
    first_frame: Option<Instant>,
    last_frame: Option<Instant>,
    log: FrameLog,
    vsync: bool,
}

impl OpenGame {
    fn new(event_loop: &ActiveEventLoop, runtime: Runtime, vsync: bool) -> Result<Self, String> {
        let window = event_loop
            .create_window(window_attributes())
            .map_err(window_error)?;
        let window = Arc::new(window);
        let (gpu, surface) = Gpu::with_surface(window.clone(), vsync).map_err(|e| e.to_string())?;
        let painter = new_painter(&gpu);

        assets::print_all();
        sprites::print_counts();
        sprites::dump_keys();
        assets::dump_all_diagnostics();

        Ok(Self {
            window,
            surface,
            canvas: new_canvas(&painter),
            painter,
            runtime,
            input: InputState::default(),
            first_frame: None,
            last_frame: None,
            log: FrameLog::default(),
            vsync,
        })
    }

    /// False if the window is hidden, so the display wasn't waited for.
    fn frame(&mut self) -> bool {
        let now = Instant::now();
        let frame_time = frame_time(self.last_frame, now);
        self.last_frame = Some(now);
        let first = *self.first_frame.get_or_insert(now);
        // Asked for every frame, so a resize or another display needs no event.
        let size = self.window.inner_size();
        let inputs = self
            .input
            .frame(vec2(size.width as f32, size.height as f32));
        let (_, parts) = draw_frame(
            &mut self.runtime,
            &self.painter,
            &self.canvas,
            &inputs,
            frame_time,
        );
        let waited = self.surface.show(&self.painter, size.into(), |window| {
            draw_canvas_on_window(window, &self.canvas)
        });
        self.log.add(now - first, first.elapsed(), parts, waited);
        waited.is_some()
    }
}

/// In seconds, from the start of the last frame to the start of this one. A
/// long stall isn't cut short.
fn frame_time(last: Option<Instant>, now: Instant) -> f32 {
    last.map_or(UNSHOWN_FRAME, |last| now - last).as_secs_f32()
}

/// Whether `--seconds` have gone by since the first frame started.
fn time_is_up(seconds: Option<u32>, first_frame: Option<Instant>, now: Instant) -> bool {
    let (Some(seconds), Some(first)) = (seconds, first_frame) else {
        return false;
    };
    now - first >= Duration::from_secs(seconds.into())
}

impl App {
    /// Draws a frame, and sees to it that there is a next one.
    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let Some(game) = &mut self.game else {
            return;
        };
        match catch_unwind(AssertUnwindSafe(|| game.frame())) {
            Ok(true) => game.window.request_redraw(),
            Ok(false) => {}
            Err(panic) => {
                // What led to it is what a recording is for.
                game.runtime.open_instance_manager();
                self.save_recording();
                resume_unwind(panic);
            }
        }
        if game.runtime.script_is_over() {
            if let Some(warning) = game.runtime.take_mismatch() {
                eprintln!("{warning}");
            }
            event_loop.exit();
        }
        if time_is_up(self.seconds, game.first_frame, Instant::now()) {
            event_loop.exit();
        }
        // Escape can have ended one.
        self.save_recording();
        // Set after a shown frame too, though the redraw comes long before it.
        // Windows drops the request if the window is minimised first, and the
        // game would stand still until it is opened again.
        let next = Instant::now() + UNSHOWN_FRAME;
        event_loop.set_control_flow(ControlFlow::WaitUntil(next));
    }

    /// Saves the recording of an instance that has ended, if there is one. A
    /// later one replaces it.
    fn save_recording(&mut self) {
        let (Some(game), Some(path)) = (&mut self.game, &self.record) else {
            return;
        };
        let Some(replay) = game.runtime.finished.take() else {
            return;
        };
        self.has_recorded = true;
        // Printed at once: after Cmd+Q on macOS `run` never returns.
        self.failed = match replay.save(path) {
            Ok(()) => {
                eprintln!("Recorded {} ticks to '{}'.", replay.ticks(), path.display());
                None
            }
            Err(message) => {
                eprintln!("{message}");
                Some("Replay Error: The recording wasn't saved.".to_string())
            }
        };
    }
}

impl ApplicationHandler for App {
    /// Once, at the start, on a computer. A panic is carried on in `run`: macOS
    /// calls this from code that a panic can't pass through, so the game would
    /// abort, with its message above a page of backtrace.
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let Some(runtime) = self.first_state.take() else {
            return;
        };
        let vsync = !self.no_vsync;
        match catch_unwind(AssertUnwindSafe(|| {
            OpenGame::new(event_loop, runtime, vsync)
        })) {
            Ok(Ok(game)) => {
                game.window.request_redraw();
                self.game = Some(game);
                return;
            }
            Ok(Err(message)) => self.failed = Some(message),
            Err(panic) => self.panicked = Some(panic),
        }
        event_loop.exit();
    }

    /// The end of `UNSHOWN_FRAME`. The frame is drawn here because a minimised
    /// window on Windows never gets a `RedrawRequested`.
    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. }) {
            self.frame(event_loop);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(game) = &mut self.game else {
            return;
        };
        match event {
            WindowEvent::RedrawRequested => self.frame(event_loop),
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    // A synthetic press is a key that was held before the
                    // window got focus.
                    let repeat = event.repeat || is_synthetic;
                    game.input.key(code, event.state.is_pressed(), repeat);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let cursor = vec2(position.x as f32, position.y as f32);
                game.input.mouse_moved(cursor);
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => game.input.mouse_button(state.is_pressed()),
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => game.input.right_button_pressed(),
            WindowEvent::Focused(false) => game.input.let_go(),
            _ => {}
        }
    }

    /// However the game is closed. A recording ends with it, and then the frame
    /// times are printed: after Cmd+Q on macOS there is no later place to.
    ///
    /// The window's surface has to go before the event loop does: on Wayland
    /// the loop holds the connection that the surface uses.
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(game) = &mut self.game {
            game.runtime.open_instance_manager();
            self.save_recording();
            if self.record.is_some() && !self.has_recorded {
                eprintln!("No instance was played, so nothing was recorded.");
            }
        }
        let Some(game) = self.game.take() else {
            return;
        };
        let summary = game
            .log
            .summary(game.vsync, game.window.inner_size().into());
        drop(game);
        // Not `println!`, which panics if nothing reads stdout any more. macOS
        // calls this from code that a panic can't pass through.
        let mut stdout = io::stdout();
        let _ = stdout
            .write_all(summary.as_bytes())
            .and_then(|()| stdout.flush());
    }
}
