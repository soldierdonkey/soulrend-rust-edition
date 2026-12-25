//! Drawing what is on a screen, at the places that `layout` gave it.

use data::assets;
use data::params::Params;
use data::ui::SlotBinding;
use glam::Vec2;
use render::canvas::{Canvas, SpriteParams};
use render::color::Color;
use render::sprites;
use render::text::{draw_line_of_text, measure_line_of_text};
use render::threepatch::draw_3_patch_window;
use sim::item::Item;
use sim::player::Inventory;
use sim::rect::Rect;

use crate::menu::interact::Interaction;
use crate::menu::layout::{Content, Placed};
use crate::tooltip::draw_tooltip;

/// The third step of a screen's frame. `inventory` is what the slots show: with
/// none, a screen with slots can't be drawn.
pub fn draw_widgets(
    canvas: &mut Canvas,
    placed: &[Placed],
    interaction: &Interaction,
    inventory: Option<&Inventory>,
    mouse: Vec2,
    params: &Params,
) {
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
                if let Some(item) = item_in(inventory, binding) {
                    draw_item(canvas, item, rect);
                }
            }
        }
    }
    // Over everything else.
    for &index in &interaction.hovered {
        if let Content::Slot {
            binding,
            disabled: false,
            ..
        } = &placed[index].content
            && let Some(item) = item_in(inventory, binding)
        {
            draw_tooltip(canvas, item, mouse, params);
        }
    }
}

fn item_in<'a>(inventory: Option<&'a Inventory>, slot: &SlotBinding) -> Option<&'a Item> {
    let inventory = inventory.unwrap_or_else(|| data::global_panic!(gamestate slot));
    inventory.read_slot(slot).as_ref()
}

fn draw_item(canvas: &mut Canvas, item: &Item, rect: Rect) {
    let entry =
        assets::items::get(&item.id).unwrap_or_else(|| data::global_panic!(data items &item.id));
    match sprites::get(&entry.sprite) {
        Some(texture) => canvas.sprite(texture, rect, SpriteParams::default()),
        None => sprites::missing(&entry.sprite),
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
