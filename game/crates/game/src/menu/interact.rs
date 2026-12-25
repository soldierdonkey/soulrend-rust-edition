//! The second step of a screen's frame: what the mouse is on, and what a click
//! does. It needs no graphics device.

#[cfg(test)]
mod tests;

use data::ui::UiAction;
use sim::player::Inventory;

use crate::menu::layout::{Content, Placed};
use crate::runtime::Inputs;

/// What the mouse does to a screen in one frame.
#[derive(Debug, Default, PartialEq)]
pub struct Interaction {
    /// Where each thing under the mouse is in the layout.
    pub hovered: Vec<usize>,
    /// The left button is held, so what is hovered looks pressed.
    pub pressed: bool,
    pub actions: Vec<UiAction>,
}

/// `inventory` is what the slots show, if there is one.
pub fn interact(placed: &[Placed], inputs: &Inputs, inventory: Option<&Inventory>) -> Interaction {
    let mut found = Interaction {
        pressed: inputs.mouse_down,
        ..Default::default()
    };
    for (index, Placed { rect, content }) in placed.iter().enumerate() {
        if !rect.contains(inputs.mouse_position) {
            continue;
        }
        match content {
            Content::Window(_) | Content::Background(_) => continue,
            Content::TextButton { action, .. } | Content::SpriteButton { action, .. } => {
                if inputs.mouse_released {
                    found.actions.push((*action).clone());
                }
            }
            Content::Slot { disabled: true, .. } => {}
            Content::Slot { binding, .. } => {
                if inventory.is_some_and(|inventory| inventory.read_slot(binding).is_some()) {
                    found.actions.push(UiAction::Tooltip((*binding).clone()));
                }
                if inputs.mouse_released {
                    let action = UiAction::SwitchItemWithMouse((*binding).clone());
                    found.actions.push(action);
                }
            }
        }
        found.hovered.push(index);
    }
    found
}
