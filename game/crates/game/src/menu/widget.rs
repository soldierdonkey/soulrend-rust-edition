use data::assets;
use data::consts::{ITEM_SIZE, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use data::debug::debug_frame;
use data::ui::{UiAction, WidgetKind, WidgetList, WindowType};
use glam::{Vec2, vec2};
use render::canvas::{Canvas, SpriteParams};
use render::color::Color;
use render::sprites;
use render::text::{draw_line_of_text, measure_line_of_text};
use render::threepatch::draw_3_patch_window;
use sim::rect::Rect;

use crate::menu::layout::{centering_to_coordinates, window_rect};
use crate::runtime::{Inputs, Runtime};
use crate::state::GameState::InGame;

impl Runtime {
    pub fn iter_widgets(
        &mut self,
        canvas: &mut Canvas,
        window_center: Vec2,
        widget_list: &WidgetList,
        inputs: &Inputs,
    ) -> Vec<UiAction> {
        let mut click_action: Vec<UiAction> = vec![];
        let mouse = inputs.mouse_position;
        let mouse_pressed = inputs.mouse_down;
        let mouse_clicked = inputs.mouse_released;
        for widget in &widget_list.list {
            // True Centering (The widget's own center aligns with the window center offset)
            let global_pos = centering_to_coordinates(
                &widget.position,
                Vec2::new(widget.size.0, widget.size.1),
                window_center,
                mouse,
            );
            let widget_rect = Rect::new(global_pos.x, global_pos.y, widget.size.0, widget.size.1);
            let is_hovered = widget_rect.contains(mouse);
            match &widget.kind {
                WidgetKind::TextButton {
                    text,
                    action,
                    slice,
                    text_color,
                    font_size,
                } => {
                    // Determine appropriate state asset skin on the fly!
                    if let Some(sprite) = slice {
                        let sprite_key = if is_hovered && mouse_pressed {
                            format!("{}/pressed", sprite)
                        } else if is_hovered {
                            format!("{}/hover", sprite)
                        } else {
                            format!("{}/normal", sprite)
                        };
                        // Draw threepatch window
                        draw_3_patch_window(
                            canvas,
                            &sprite_key,
                            Rect::new(global_pos.x, global_pos.y, widget.size.0, widget.size.1),
                        );
                    }

                    // Render Text centered inside the button bounds
                    let col = Color::from_rgba(
                        text_color[0],
                        text_color[1],
                        text_color[2],
                        text_color[3],
                    );
                    // Basic vertical center alignment helper math
                    let text_size = measure_line_of_text(text, *font_size);
                    draw_line_of_text(
                        canvas,
                        text,
                        global_pos.x + widget.size.0 / 2.0 - text_size.width / 2.0,
                        global_pos.y + widget.size.1 / 2.0 + text_size.height / 2.0,
                        *font_size,
                        col,
                    );

                    if is_hovered && mouse_clicked {
                        click_action.push(action.clone());
                    }
                }
                WidgetKind::SpriteButton { action, sprite } => {
                    // Determine appropriate state asset skin on the fly!
                    let sprite_key = if is_hovered && mouse_pressed {
                        format!("{}/pressed", sprite)
                    } else if is_hovered {
                        format!("{}/hover", sprite)
                    } else {
                        format!("{}/normal", sprite)
                    };

                    // Render dynamic texture button frame
                    if let Some(btn_tex) = sprites::get(&sprite_key) {
                        canvas.sprite(
                            btn_tex,
                            Rect::new(global_pos.x, global_pos.y, widget.size.0, widget.size.1),
                            SpriteParams::default(),
                        );
                    }

                    if is_hovered && mouse_clicked {
                        click_action.push(action.clone());
                    }
                }
                WidgetKind::InventorySlot {
                    binding,
                    sprite,
                    disabled,
                } => {
                    // ===========================
                    //     Slot Drawing
                    // ===========================
                    if let Some(sprite) = sprite {
                        let slot_tex_key = if is_hovered {
                            format!("{}/hover", sprite)
                        } else {
                            format!("{}/normal", sprite)
                        };

                        // Draw threepatch window
                        draw_3_patch_window(
                            canvas,
                            &slot_tex_key,
                            Rect::new(global_pos.x, global_pos.y, ITEM_SIZE, ITEM_SIZE),
                        );
                    }
                    // ===========================
                    //        Item Processing
                    // ===========================
                    if let InGame(in_game_state) = &self.current_state {
                        if let Some(item) =
                            in_game_state.instance.player.inventory.read_slot(binding)
                        {
                            if let Some(item_entry) = assets::items::get(&item.id) {
                                if let Some(texture) = sprites::get(&item_entry.sprite) {
                                    // Draw Texture
                                    canvas.sprite(
                                        texture,
                                        Rect::new(
                                            global_pos.x,
                                            global_pos.y,
                                            widget.size.0,
                                            widget.size.1,
                                        ),
                                        SpriteParams::default(),
                                    );
                                } else {
                                    sprites::missing(&item_entry.sprite)
                                }
                                // ===========================
                                //        Tooltips!
                                // ===========================
                                if is_hovered && &Some(true) != disabled {
                                    click_action.push(UiAction::Tooltip(binding.clone()));
                                }
                            } else {
                                data::global_panic!(data items &item.id)
                            }
                        }
                        // There is no item, no worries
                    } else {
                        data::global_panic!(gamestate widget)
                    }
                    // ===========================
                    //     Click Behaviour
                    // ===========================
                    if &Some(true) != disabled && is_hovered && mouse_clicked {
                        if debug_frame() {
                            println!("Item Switch Request Registered with binding: {binding:?}");
                        }
                        click_action.push(UiAction::SwitchItemWithMouse(binding.clone()));
                    }
                }
                WidgetKind::Group {
                    widgets,
                    background_type,
                } => {
                    // Replace with pub fn or trait on WindowType
                    match background_type {
                        WindowType::Ui(window) => {
                            draw_3_patch_window(canvas, &window.sprite, window_rect(window, mouse));
                        }
                        WindowType::Background(background) => match sprites::get(background) {
                            Some(texture) => {
                                canvas.sprite(
                                    texture,
                                    Rect::new(0.0, 0.0, LOGICAL_WIDTH, LOGICAL_HEIGHT),
                                    SpriteParams::default(),
                                );
                            }
                            None => {
                                panic!(
                                    "Sprite with ID '{}' not found in Sprite Registry!",
                                    background
                                );
                            }
                        },
                        WindowType::None => {}
                    }
                    let new_actions: Vec<UiAction> = self.iter_widgets(
                        canvas,
                        vec2(
                            global_pos.x + widget.size.0 / 2.0,
                            global_pos.y + widget.size.1 / 2.0,
                        ),
                        widgets,
                        inputs,
                    );
                    click_action.extend(new_actions);
                }
            }
        }
        click_action
    }
}
