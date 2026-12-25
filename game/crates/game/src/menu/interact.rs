//! The second step of a screen's frame: what the mouse is on, and what a click
//! does. It needs no graphics device.

#[cfg(test)]
mod tests;

use data::ui::UiAction;
use glam::Vec2;
use sim::player::Inventory;

use crate::menu::layout::{Content, Placed};
use crate::runtime::Inputs;

/// What the mouse does to a screen in one frame.
#[derive(Debug, Default, PartialEq)]
pub struct Interaction {
    /// Where the widget under the mouse is in the layout.
    pub hovered: Option<usize>,
    /// The left button is held, so what is hovered looks pressed.
    pub pressed: bool,
    pub actions: Vec<UiAction>,
}

/// `inventory` is what the slots show, if there is one.
pub fn interact(placed: &[Placed], inputs: &Inputs, inventory: Option<&Inventory>) -> Interaction {
    let hovered = topmost(placed, inputs.mouse_position);
    let mut actions = Vec::new();
    if let Some(index) = hovered {
        let content = &placed[index].content;
        if let Content::Slot { binding, .. } = content
            && inventory.is_some_and(|inventory| inventory.read_slot(binding).is_some())
        {
            actions.push(UiAction::Tooltip((*binding).clone()));
        }
        if inputs.mouse_released {
            actions.extend(click(content));
        }
    }
    Interaction {
        hovered,
        pressed: hovered.is_some() && inputs.mouse_down,
        actions,
    }
}

/// The widget that the mouse is on when it is at `point`: the last one drawn
/// there, of those that a click does something to.
fn topmost(placed: &[Placed], point: Vec2) -> Option<usize> {
    placed
        .iter()
        .rposition(|Placed { rect, content }| rect.contains(point) && click(content).is_some())
}

/// What a click on this does. A disabled slot, such as the item that the mouse
/// holds, does nothing, and doesn't cover what is under it.
fn click(content: &Content) -> Option<UiAction> {
    match *content {
        Content::TextButton { action, .. } | Content::SpriteButton { action, .. } => {
            Some(action.clone())
        }
        Content::Slot {
            binding,
            disabled: false,
            ..
        } => Some(UiAction::SwitchItemWithMouse(binding.clone())),
        Content::Slot { disabled: true, .. } | Content::Window(_) | Content::Background(_) => None,
    }
}
