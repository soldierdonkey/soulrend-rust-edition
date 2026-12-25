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
        let hovered = interaction.hovered == Some(index);
        let pressed = hovered && interaction.pressed;
        match content {
            Content::Window(sprite) => draw_3_patch_window(canvas, sprite, rect),
            Content::Background(sprite) => match sprites::get(sprite) {
                Some(texture) => canvas.sprite(texture, rect, SpriteParams::default()),
                None => panic!("Sprite with ID '{sprite}' not found in Sprite Registry!"),
            },
            Content::Label {
                text,
                text_color,
                font_size,
            } => draw_text(canvas, text, rect.x, rect, *font_size, *text_color),
            Content::TextButton {
                text,
                slice,
                text_color,
                font_size,
                ..
            } => {
                if let Some(slice) = slice {
                    draw_3_patch_window(canvas, &skin(slice, hovered, pressed), rect);
                }
                let width = measure_line_of_text(text, *font_size).width;
                let x = rect.x + rect.w / 2.0 - width / 2.0;
                draw_text(canvas, text, x, rect, *font_size, *text_color);
            }
            Content::SpriteButton { sprite, .. } => {
                if let Some(texture) = sprites::get(&skin(sprite, hovered, pressed)) {
                    canvas.sprite(texture, rect, SpriteParams::default());
                }
            }
            Content::Slot {
                binding,
                sprite,
                picked,
                ..
            } => {
                // A slot has no pressed look.
                if let Some(sprite) = sprite {
                    draw_3_patch_window(canvas, &skin(sprite, hovered, false), rect);
                }
                if let Some(picked) = picked
                    && is_picked(inventory, binding)
                {
                    draw_3_patch_window(canvas, picked, rect);
                }
                if let Some(item) = item_in(inventory, binding) {
                    draw_item(canvas, item, rect);
                }
            }
        }
    }
    // Over everything else.
    if let Some(index) = interaction.hovered
        && let Content::Slot { binding, .. } = &placed[index].content
        && let Some(item) = item_in(inventory, binding)
    {
        draw_tooltip(canvas, item, mouse, params);
    }
}

/// Draws text from `x`, halfway up `rect`.
fn draw_text(
    canvas: &mut Canvas,
    text: &str,
    x: f32,
    rect: Rect,
    font_size: f32,
    [r, g, b, a]: [u8; 4],
) {
    let height = measure_line_of_text(text, font_size).height;
    let y = rect.y + rect.h / 2.0 + height / 2.0;
    let color = Color::from_rgba(r, g, b, a);
    draw_line_of_text(canvas, text, x, y, font_size, color);
}

fn item_in<'a>(inventory: Option<&'a Inventory>, slot: &SlotBinding) -> Option<&'a Item> {
    let inventory = inventory.unwrap_or_else(|| data::global_panic!(gamestate slot));
    inventory.read_slot(slot).as_ref()
}

fn is_picked(inventory: Option<&Inventory>, slot: &SlotBinding) -> bool {
    let picked = inventory.map(|inventory| inventory.hotbar_selected);
    matches!(slot, SlotBinding::Hotbar(index) if Some(*index) == picked)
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
