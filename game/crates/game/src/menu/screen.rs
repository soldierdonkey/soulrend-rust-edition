use data::assets;
use data::debug::debug_frame;
use data::ui::UiAction;
use glam::Vec2;
use render::canvas::Canvas;

use crate::menu::interact::interact;
use crate::menu::layout::layout;
use crate::runtime::{Inputs, Runtime};
use crate::state::GameState::InGame;

impl Runtime {
    pub fn render_screen(
        &mut self,
        canvas: &mut Canvas,
        screen_id: String,
        inputs: &Inputs,
    ) -> Vec<UiAction> {
        let screen = match assets::uiscreen::get(&screen_id) {
            Some(screen_data) => screen_data,
            None => {
                panic!(
                    "Error! UiScreen Type: {} is not in the UIScreen Registry!",
                    screen_id
                );
            }
        };
        let inventory = match &self.current_state {
            InGame(in_game_state) => Some(&in_game_state.instance.player.inventory),
            _ => None,
        };
        let placed = layout(screen, inputs.mouse_position);
        let interaction = interact(&placed, inputs, inventory);
        self.draw_widgets(canvas, &placed, &interaction);
        let click_action = interaction.actions;
        self.process_ui_action(canvas, &click_action, inputs.mouse_position);
        click_action
    }
    pub fn process_ui_action(&mut self, canvas: &mut Canvas, input: &[UiAction], mouse: Vec2) {
        input.iter().for_each(|action| match action {
            UiAction::EnterInstanceManager => {
                self.open_instance_manager();
            }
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
            UiAction::Tooltip(binding) => {
                if let InGame(in_game_state) = &self.current_state {
                    if let Some(item) = in_game_state.instance.player.inventory.read_slot(binding) {
                        if assets::items::get(&item.id).is_none() {
                            data::global_panic!(data items &item.id)
                        }

                        self.draw_tooltip(canvas, item, mouse);
                    }
                    // There is no item, no worries
                } else {
                    data::global_panic!(gamestate input)
                }
            }
            UiAction::CloseCurrentMenu => {
                if let InGame(in_game_state) = &mut self.current_state {
                    in_game_state.open_screen = None;
                }
                // Nothing is open over a menu, no worries
            }
            // No screen has this action yet.
            UiAction::OpenMenu(_) => {
                data::global_panic!(uiaction action);
            }
        });
    }
}
