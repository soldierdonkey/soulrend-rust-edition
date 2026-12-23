use data::assets;
use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use data::ui::{SlotBinding, UiAction, WindowType};
use glam::{Vec2, vec2};
use macroquad::prelude::{DrawTextureParams, draw_texture_ex};
use render::color::WHITE;
use render::sprites;
use render::threepatch::draw_3_patch_window;

use crate::menu::layout::{window_position, window_rect};
use crate::runtime::{Inputs, Runtime};
use crate::state::GameState::{self, InGame};

impl Runtime {
    pub fn render_screen(&mut self, screen_id: String, inputs: &Inputs) -> Vec<UiAction> {
        let screen = match assets::uiscreen::get(&screen_id) {
            Some(screen_data) => screen_data,
            None => {
                panic!(
                    "Error! UiScreen Type: {} is not in the UIScreen Registry!",
                    screen_id
                );
            }
        };
        let window_center: Vec2 = match &screen.window {
            WindowType::Ui(window) => {
                // 1. Draw the data-driven window skin via 3-Patch Rotation
                // Use screen_pos as the dynamic anchor override
                draw_3_patch_window(&window.sprite, window_rect(window, inputs.mouse_position));

                // Calculate center using screen_pos instead of screen.window.x/y
                window_position(window, inputs.mouse_position)
                    + vec2(window.w / 2.0, window.h / 2.0)
            }
            WindowType::Background(background) => {
                match sprites::get(background) {
                    Some(texture) => {
                        draw_texture_ex(
                            texture,
                            0.0,
                            0.0,
                            WHITE.into(),
                            DrawTextureParams {
                                dest_size: Some(vec2(LOGICAL_WIDTH, LOGICAL_HEIGHT)),
                                ..Default::default()
                            },
                        );
                    }
                    None => {
                        panic!(
                            "Sprite with ID '{}' not found in Sprite Registry!",
                            background
                        );
                    }
                }
                vec2(LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0)
            }
            WindowType::None => vec2(LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0),
        };
        let click_action = self.iter_widgets(window_center, &screen.widgets, inputs);
        self.process_ui_action(&click_action, inputs.mouse_position);
        click_action
    }
    pub fn process_ui_action(&mut self, input: &[UiAction], mouse: Vec2) {
        input.iter().for_each(|action| match action {
            UiAction::EnterInstanceManager => {
                self.current_state = GameState::InstanceManager;
            }
            UiAction::SwitchItemWithMouse(slot) => {
                println!("Item Switch Request Caught with binding: {:?}", slot);
                if let InGame(in_game_state) = &mut self.current_state {
                    println!("Item Switch Begun with binding: {:?}", slot);
                    in_game_state
                        .player
                        .inventory
                        .swap_slots_safe((slot, &SlotBinding::Mouse));
                } else {
                    data::global_panic!(gamestate action)
                }
            }
            UiAction::Tooltip(binding) => {
                if let InGame(in_game_state) = &self.current_state {
                    if let Some(item) = in_game_state.player.inventory.read_slot(binding) {
                        if assets::items::get(&item.id).is_none() {
                            data::global_panic!(data items &item.id)
                        }

                        self.draw_tooltip(item, mouse);
                    }
                    // There is no item, no worries
                } else {
                    data::global_panic!(gamestate input)
                }
            }
            _ => {
                data::global_panic!(uiaction action);
            }
        });
    }
}
