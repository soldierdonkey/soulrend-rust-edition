//! The hotbar of play. Its slots are in a screen's file that nothing opens.

#[cfg(test)]
mod tests;

use data::params::Params;
use glam::Vec2;
use render::canvas::Canvas;
use sim::player::Inventory;

use crate::menu::interact::Interaction;
use crate::menu::layout::layout;
use crate::menu::screen::screen;
use crate::menu::widget::draw_widgets;

const HOTBAR: &str = "soulrend:hotbar";

/// Draws the hotbar slots, with the picked one marked. The mouse does nothing to
/// them.
pub fn draw_hotbar(canvas: &mut Canvas, inventory: &Inventory, params: &Params) {
    let mouse = Vec2::ZERO;
    let placed = layout(screen(HOTBAR), mouse);
    let nothing = Interaction::default();
    draw_widgets(canvas, &placed, &nothing, Some(inventory), mouse, params);
}
