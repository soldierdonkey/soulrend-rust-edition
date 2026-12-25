use std::collections::HashSet;
use std::mem;

use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use data::params::Params;
use glam::{Vec2, vec2};
use sim::instance::Instance;
use sim::test_scenes::TestScene;
use winit::keyboard::KeyCode;

use crate::replay::{Playback, Recording, Replay, Tape};
use crate::state::{GameState, InGameState};

#[cfg(test)]
mod tests;

pub struct Runtime {
    pub current_state: GameState,
    /// What the instance and everything drawn is given. They stay the same for
    /// the whole run.
    pub params: Params,
    /// Record every instance that is played.
    pub recording: bool,
    /// The recording of an instance that has ended, until it is saved.
    pub finished: Option<Replay>,
    /// Draw the debug overlay over play. It holds from one instance to the next.
    pub overlay: bool,
}
impl Runtime {
    pub fn new(params: Params) -> Self {
        Runtime {
            current_state: GameState::MainMenu,
            params,
            recording: false,
            finished: None,
            overlay: false,
        }
    }

    /// Starts play, in a test scene or in a new instance.
    pub fn start(&mut self, scene: Option<&'static TestScene>) {
        let mut game = InGameState::new(Instance::starting_in(scene, &self.params));
        if self.recording {
            game.tape = Tape::Record(Recording::new(scene));
        }
        self.current_state = GameState::InGame(game);
    }

    /// Starts a script.
    pub fn play(&mut self, mut playback: Playback) {
        let mut game = InGameState::new(playback.instance(&self.params));
        game.tape = Tape::Play(playback);
        self.current_state = GameState::InGame(game);
    }

    /// Goes to the instance manager. If that leaves an instance that was being
    /// recorded, the recording is `finished`.
    pub fn open_instance_manager(&mut self) {
        let left = mem::replace(&mut self.current_state, GameState::InstanceManager);
        if let GameState::InGame(InGameState {
            instance,
            tape: Tape::Record(recording),
            ..
        }) = left
        {
            self.finished = Some(recording.finish(&instance));
        }
    }

    /// Escape in play: closes the screen that is open, and with none leaves the
    /// instance. `screen_was_open` is from before the frame's click was carried
    /// out, which can have closed it: one press does one thing.
    pub fn escape(&mut self, screen_was_open: bool) {
        if !screen_was_open {
            self.open_instance_manager();
        } else if let GameState::InGame(game) = &mut self.current_state {
            game.open_screen = None;
        }
    }

    /// The warning, once, of a script that ended in another state than its
    /// recording.
    pub fn take_mismatch(&mut self) -> Option<String> {
        match &mut self.current_state {
            GameState::InGame(InGameState {
                tape: Tape::Play(playback),
                ..
            }) => playback.take_mismatch(),
            _ => None,
        }
    }

    pub fn script_is_over(&self) -> bool {
        matches!(&self.current_state, GameState::InGame(game) if game.script_is_over())
    }
}

/// Makes `Key` and `Key::from_code` from one list, so that a key can't be added
/// without saying where it is.
macro_rules! keys {
    ($($key:ident => $code:ident,)*) => {
        /// A key the game uses, named by its place on a US keyboard.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Key {
            $($key,)*
        }
        impl Key {
            /// From winit's name for the place. `None` if the game has no use
            /// for the key.
            pub fn from_code(code: KeyCode) -> Option<Self> {
                match code {
                    $(KeyCode::$code => Some(Self::$key),)*
                    _ => None,
                }
            }
        }
    };
}
keys! {
    W => KeyW,
    A => KeyA,
    S => KeyS,
    D => KeyD,
    R => KeyR,
    E => KeyE,
    Space => Space,
    Escape => Escape,
    Comma => Comma,
    Period => Period,
}

/// The keyboard and mouse for one frame. Every read in a frame sees the same
/// values: nothing uses up a press or a click.
#[derive(Clone, Debug, Default)]
pub struct Inputs {
    /// In canvas pixels. Over a black bar it is outside the canvas.
    pub mouse_position: Vec2,
    /// The left button is held, and this is where its press began, in canvas
    /// pixels.
    pub mouse_down: Option<Vec2>,
    /// The left button was let go since the last frame, and this is where that
    /// press began. It can be down again by now, somewhere else.
    pub mouse_released: Option<Vec2>,
    pub keys_down: HashSet<Key>,
    /// Went down since the last frame. Holding a key doesn't repeat it.
    pub keys_pressed: HashSet<Key>,
}
impl Inputs {
    pub fn is_down(&self, key: Key) -> bool {
        self.keys_down.contains(&key)
    }
    pub fn is_pressed(&self, key: Key) -> bool {
        self.keys_pressed.contains(&key)
    }
}

/// How the canvas sits in a window of this size: its scale, and its top-left
/// corner. It is as large as fits, centred, with black bars.
pub fn letterbox(window: Vec2) -> (f32, Vec2) {
    let canvas = vec2(LOGICAL_WIDTH, LOGICAL_HEIGHT);
    let scale = (window.x / canvas.x).min(window.y / canvas.y);
    (scale, (window - canvas * scale) / 2.0)
}

/// A point in the window, in canvas pixels.
pub fn window_to_canvas(point: Vec2, window: Vec2) -> Vec2 {
    let (scale, offset) = letterbox(window);
    (point - offset) / scale
}
