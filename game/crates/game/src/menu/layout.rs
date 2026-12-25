//! The first step of a screen's frame: where everything on it goes. It needs no
//! graphics device.

#[cfg(test)]
mod tests;

use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use data::ui::{
    Centering, SlotBinding, UiAction, UiScreenRegistryData, WidgetKind, WidgetList, WindowType,
    grid_slot_size,
};
use glam::{Vec2, vec2};
use sim::rect::Rect;

/// One thing to draw, at its place on the canvas.
#[derive(Debug)]
pub struct Placed<'a> {
    pub rect: Rect,
    pub content: Content<'a>,
}

/// Groups and grids aren't here: only what is in them, and what is behind it.
#[derive(Debug)]
pub enum Content<'a> {
    /// The three-patch skin behind a screen or a group.
    Window(&'a str),
    /// The sprite behind a screen or a group.
    Background(&'a str),
    Label {
        text: &'a str,
        text_color: [u8; 4],
        font_size: f32,
    },
    TextButton {
        text: &'a str,
        action: &'a UiAction,
        slice: Option<&'a str>,
        text_color: [u8; 4],
        font_size: f32,
    },
    SpriteButton {
        action: &'a UiAction,
        sprite: &'a str,
    },
    Slot {
        binding: &'a SlotBinding,
        sprite: Option<&'a str>,
        /// Drawn over the skin if this is the picked hotbar slot.
        picked: Option<&'a str>,
        disabled: bool,
    },
}

/// Everything on the screen in drawing order, so the last is on top.
pub fn layout(screen: &UiScreenRegistryData, mouse: Vec2) -> Vec<Placed<'_>> {
    let mut placed = Vec::new();
    let mut center = canvas_center();
    if let Some(window) = place_window(&screen.window, mouse) {
        center = middle(window.rect);
        placed.push(window);
    }
    place_widgets(&screen.widgets, center, mouse, &mut placed);
    placed
}

fn canvas_center() -> Vec2 {
    vec2(LOGICAL_WIDTH, LOGICAL_HEIGHT) / 2.0
}

fn middle(rect: Rect) -> Vec2 {
    vec2(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0)
}

/// A window is placed on the canvas, a group's too.
fn place_window(window: &WindowType, mouse: Vec2) -> Option<Placed<'_>> {
    match window {
        WindowType::Ui(window) => Some(Placed {
            rect: place(
                &window.centering,
                vec2(window.w, window.h),
                canvas_center(),
                mouse,
            ),
            content: Content::Window(&window.sprite),
        }),
        WindowType::Background(sprite) => Some(Placed {
            rect: Rect::new(0.0, 0.0, LOGICAL_WIDTH, LOGICAL_HEIGHT),
            content: Content::Background(sprite),
        }),
        WindowType::None => None,
    }
}

/// `center` is the middle of what the widgets are in.
fn place_widgets<'a>(
    widgets: &'a WidgetList,
    center: Vec2,
    mouse: Vec2,
    placed: &mut Vec<Placed<'a>>,
) {
    for widget in &widgets.list {
        let rect = place(&widget.position, widget.size.into(), center, mouse);
        let content = match &widget.kind {
            WidgetKind::Label {
                text,
                text_color,
                font_size,
            } => Content::Label {
                text,
                text_color: *text_color,
                font_size: *font_size,
            },
            WidgetKind::TextButton {
                text,
                action,
                slice,
                text_color,
                font_size,
            } => Content::TextButton {
                text,
                action,
                slice: slice.as_deref(),
                text_color: *text_color,
                font_size: *font_size,
            },
            WidgetKind::SpriteButton { action, sprite } => Content::SpriteButton { action, sprite },
            WidgetKind::InventorySlot {
                binding,
                sprite,
                disabled,
            } => Content::Slot {
                binding,
                sprite: sprite.as_deref(),
                picked: None,
                disabled: disabled.unwrap_or(false),
            },
            WidgetKind::SlotGrid {
                slots,
                columns,
                gap,
                sprite,
                picked,
            } => {
                let (w, h) = grid_slot_size(widget.size, slots.len(), *columns, *gap);
                let columns = columns.get() as usize;
                placed.extend(slots.iter().enumerate().map(|(index, binding)| {
                    let (column, row) = (index % columns, index / columns);
                    let x = rect.x + column as f32 * (w + gap);
                    let y = rect.y + row as f32 * (h + gap);
                    Placed {
                        rect: Rect::new(x, y, w, h),
                        content: Content::Slot {
                            binding,
                            sprite: sprite.as_deref(),
                            picked: picked.as_deref(),
                            disabled: false,
                        },
                    }
                }));
                continue;
            }
            WidgetKind::Group {
                widgets,
                background_type,
            } => {
                placed.extend(place_window(background_type, mouse));
                place_widgets(widgets, middle(rect), mouse, placed);
                continue;
            }
        };
        placed.push(Placed { rect, content });
    }
}

/// `center` is the middle of what this is in.
fn place(centering: &Centering, size: Vec2, center: Vec2, mouse: Vec2) -> Rect {
    let corner = match centering {
        Centering::Center => center - size / 2.0,
        Centering::Coordinates(x, y) => vec2(*x, *y) - size / 2.0 + center,
        Centering::Mouse => mouse - size / 2.0,
    };
    Rect::new(corner.x, corner.y, size.x, size.y)
}
