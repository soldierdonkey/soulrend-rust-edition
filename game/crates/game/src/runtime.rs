use std::collections::HashSet;
use std::mem;

use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
pub use data::key::Key;
use data::params::Params;
use glam::{Vec2, vec2};
use sim::instance::Instance;
use sim::test_scenes::TestScene;
use winit::keyboard::KeyCode;

use crate::replay::{Playback, Recording, Replay, Tape};
use crate::state::{GameState, InGameState};

#[cfg(test)]
mod tests;

/// The screens that the code opens by itself. The rest are named by other screens.
pub const MAIN_MENU: &str = "soulrend:background/main_menu";
pub const INSTANCE_MANAGER: &str = "soulrend:instance_manager";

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
            current_state: GameState::Menu(vec![MAIN_MENU.to_string()]),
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
        self.enter(GameState::InGame(game));
    }

    /// Starts a script.
    pub fn play(&mut self, mut playback: Playback) {
        let mut game = InGameState::new(playback.instance(&self.params));
        game.tape = Tape::Play(playback);
        self.enter(GameState::InGame(game));
    }

    /// Goes to the instance manager, with the main menu below it. If that leaves
    /// an instance that was being recorded, the recording is `finished`.
    pub fn open_instance_manager(&mut self) {
        let screens = [MAIN_MENU, INSTANCE_MANAGER].map(str::to_string);
        self.enter(GameState::Menu(screens.into()));
    }

    /// Every change of state, so that no recording is lost.
    fn enter(&mut self, state: GameState) {
        let left = mem::replace(&mut self.current_state, state);
        if let GameState::InGame(InGameState {
            instance,
            tape: Tape::Record(recording),
            ..
        }) = left
        {
            self.finished = Some(recording.finish(&instance));
        }
    }

    /// The keys of the screens that are open, the one on top last. In play there
    /// can be none.
    pub fn screens(&self) -> &[String] {
        match &self.current_state {
            GameState::Menu(screens) => screens,
            GameState::InGame(game) => &game.open_screens,
        }
    }

    pub fn screens_mut(&mut self) -> &mut Vec<String> {
        match &mut self.current_state {
            GameState::Menu(screens) => screens,
            GameState::InGame(game) => &mut game.open_screens,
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

/// The key at this place on the keyboard, in winit's names. `None` if the game has
/// no use for it.
pub fn key_from_code(code: KeyCode) -> Option<Key> {
    Key::ALL.iter().copied().find(|&key| place_of(key) == code)
}

/// A key can't be added without saying where it is.
fn place_of(key: Key) -> KeyCode {
    match key {
        Key::W => KeyCode::KeyW,
        Key::A => KeyCode::KeyA,
        Key::S => KeyCode::KeyS,
        Key::D => KeyCode::KeyD,
        Key::R => KeyCode::KeyR,
        Key::E => KeyCode::KeyE,
        Key::Space => KeyCode::Space,
        Key::Escape => KeyCode::Escape,
        Key::Comma => KeyCode::Comma,
        Key::Period => KeyCode::Period,
        Key::ShiftLeft => KeyCode::ShiftLeft,
        Key::Digit1 => KeyCode::Digit1,
        Key::Digit2 => KeyCode::Digit2,
        Key::Digit3 => KeyCode::Digit3,
        Key::Digit4 => KeyCode::Digit4,
        Key::Digit5 => KeyCode::Digit5,
        Key::Digit6 => KeyCode::Digit6,
        Key::Digit7 => KeyCode::Digit7,
        Key::Digit8 => KeyCode::Digit8,
        Key::Digit9 => KeyCode::Digit9,
    }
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
    /// The left button went down since the last frame. It can be up again by now,
    /// and then `mouse_down` says nothing of it.
    pub mouse_pressed: bool,
    /// The same for the right button.
    pub right_pressed: bool,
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
