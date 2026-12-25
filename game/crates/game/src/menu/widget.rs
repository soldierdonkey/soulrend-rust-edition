//! Drawing what is on a screen, at the places that `layout` gave it.

use data::assets;
use data::ui::SlotBinding;
use render::canvas::{Canvas, SpriteParams};
use render::color::Color;
use render::sprites;
use render::text::{draw_line_of_text, measure_line_of_text};
use render::threepatch::draw_3_patch_window;
use sim::rect::Rect;

use crate::menu::interact::Interaction;
use crate::menu::layout::{Content, Placed};
use crate::runtime::Runtime;
use crate::state::GameState::InGame;

impl Runtime {
    pub fn draw_widgets(&self, canvas: &mut Canvas, placed: &[Placed], interaction: &Interaction) {
        for (index, &Placed { rect, ref content }) in placed.iter().enumerate() {
            let hovered = interaction.hovered.contains(&index);
            let pressed = hovered && interaction.pressed;
            match content {
                Content::Window(sprite) => draw_3_patch_window(canvas, sprite, rect),
                Content::Background(sprite) => match sprites::get(sprite) {
                    Some(texture) => canvas.sprite(texture, rect, SpriteParams::default()),
                    None => panic!("Sprite with ID '{sprite}' not found in Sprite Registry!"),
                },
                Content::TextButton {
                    text,
                    slice,
                    text_color: [r, g, b, a],
                    font_size,
                    ..
                } => {
                    if let Some(slice) = slice {
                        draw_3_patch_window(canvas, &skin(slice, hovered, pressed), rect);
                    }
                    let size = measure_line_of_text(text, *font_size);
                    draw_line_of_text(
                        canvas,
                        text,
                        rect.x + rect.w / 2.0 - size.width / 2.0,
                        rect.y + rect.h / 2.0 + size.height / 2.0,
                        *font_size,
                        Color::from_rgba(*r, *g, *b, *a),
                    );
                }
                Content::SpriteButton { sprite, .. } => {
                    if let Some(texture) = sprites::get(&skin(sprite, hovered, pressed)) {
                        canvas.sprite(texture, rect, SpriteParams::default());
                    }
                }
                Content::Slot {
                    binding, sprite, ..
                } => {
                    // A slot has no pressed look.
                    if let Some(sprite) = sprite {
                        draw_3_patch_window(canvas, &skin(sprite, hovered, false), rect);
                    }
                    self.draw_item(canvas, binding, rect);
                }
            }
        }
    }

    fn draw_item(&self, canvas: &mut Canvas, slot: &SlotBinding, rect: Rect) {
        let InGame(in_game_state) = &self.current_state else {
            data::global_panic!(gamestate slot)
        };
        let Some(item) = in_game_state.instance.player.inventory.read_slot(slot) else {
            return;
        };
        let entry = assets::items::get(&item.id)
            .unwrap_or_else(|| data::global_panic!(data items &item.id));
        match sprites::get(&entry.sprite) {
            Some(texture) => canvas.sprite(texture, rect, SpriteParams::default()),
            None => sprites::missing(&entry.sprite),
        }
    }
}

/// The key of a widget's look.
fn skin(sprite: &str, hovered: bool, pressed: bool) -> String {
    let look = match (hovered, pressed) {
        (true, true) => "pressed",
        (true, false) => "hover",
        (false, _) => "normal",
    };
    format!("{sprite}/{look}")
}
