//! A frame of the screen on top, and carrying out what is done on it.

use data::assets;
use data::debug::debug_frame;
use data::ui::{UiAction, UiScreenRegistryData};
use render::canvas::Canvas;

use crate::menu::interact::interact;
use crate::menu::layout::layout;
use crate::menu::widget::draw_widgets;
use crate::runtime::{Inputs, Key, Runtime};
use crate::state::GameState::InGame;

impl Runtime {
    /// Draws the screen on top, if one is open, and then carries out a click on
    /// it, its keys and Escape, in that order. Once one of them has left the
    /// screen, the rest aren't for the next one. Returns the actions that were
    /// carried out, without Escape.
    pub fn update_screen(&mut self, canvas: &mut Canvas, inputs: &Inputs) -> Vec<UiAction> {
        let shown = self.place();
        let mut done = Vec::new();
        if let Some(id) = self.screens().last().cloned() {
            let clicked = self.draw_screen(canvas, &id, inputs);
            let keys = &screen(&id).keys;
            let pressed = keys.iter().filter(|(key, _)| inputs.is_pressed(*key));
            for action in clicked.into_iter().chain(pressed.map(|(_, a)| a.clone())) {
                if self.place() != shown {
                    break;
                }
                self.process_ui_action(&action);
                done.push(action);
            }
        }
        if inputs.is_pressed(Key::Escape) && self.place() == shown {
            self.escape();
        }
        done
    }

    /// Whether the game is in play, and how many screens are open. Every action
    /// that leaves a screen changes it.
    fn place(&self) -> (bool, usize) {
        let in_play = matches!(self.current_state, InGame(_));
        (in_play, self.screens().len())
    }

    /// Draws the screen with this key, and returns what a click on it does.
    pub fn draw_screen(&self, canvas: &mut Canvas, id: &str, inputs: &Inputs) -> Option<UiAction> {
        let inventory = match &self.current_state {
            InGame(in_game_state) => Some(&in_game_state.instance.player.inventory),
            _ => None,
        };
        let placed = layout(screen(id), inputs.mouse_position);
        let interaction = interact(&placed, inputs);
        draw_widgets(
            canvas,
            &placed,
            &interaction,
            inventory,
            inputs.mouse_position,
            &self.params,
        );
        interaction.action
    }

    pub fn process_ui_action(&mut self, action: &UiAction) {
        match action {
            UiAction::CloseCurrentMenu => {
                self.close_screen();
            }
            UiAction::OpenMenu(id) => self.open_screen(id),
            UiAction::StartInstance => self.start(None),
            UiAction::SwitchItemWithMouse(slot) => {
                if debug_frame() {
                    println!("Item Switch Request Caught with binding: {:?}", slot);
                }
                if let InGame(in_game_state) = &mut self.current_state {
                    in_game_state.swap_with_mouse(slot);
                } else {
                    data::global_panic!(gamestate action)
                }
            }
        }
    }

    /// Puts a screen on top. One that shows the inventory is only for play.
    pub fn open_screen(&mut self, id: &str) {
        let in_play = matches!(self.current_state, InGame(_));
        if screen(id).needs_instance() && !in_play {
            panic!("Screen Error: '{id}' uses the player's inventory, so it opens only in play.");
        }
        self.screens_mut().push(id.to_string());
    }

    /// Goes back to the screen below, or to play. False if there is nowhere to go
    /// back to: on the main menu, or in play with no screen open.
    pub fn close_screen(&mut self) -> bool {
        let in_play = matches!(self.current_state, InGame(_));
        let screens = self.screens_mut();
        if !in_play && screens.len() == 1 {
            return false;
        }
        screens.pop().is_some()
    }

    /// Goes back, and in play with no screen open leaves the instance.
    pub fn escape(&mut self) {
        if !self.close_screen() && matches!(self.current_state, InGame(_)) {
            self.open_instance_manager();
        }
    }
}

pub(super) fn screen(id: &str) -> &UiScreenRegistryData {
    match assets::uiscreen::get(id) {
        Some(screen) => screen,
        None => data::global_panic!(asset uiscreen id),
    }
}
