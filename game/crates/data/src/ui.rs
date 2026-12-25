#[cfg(test)]
mod tests;

use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use crate::consts::{HOTBAR_SLOTS, INVENTORY_SLOTS};
use crate::items::ArmorSlot;
use crate::key::Key;

#[derive(Debug, Deserialize, Clone)]
pub struct UiScreenRegistryData {
    pub window: WindowType,
    pub widgets: WidgetList,
    /// What each key does here. Not Escape or E, which the game uses on every
    /// screen: `--check assets` finds them.
    #[serde(default)]
    pub keys: Vec<(Key, UiAction)>,
}
impl UiScreenRegistryData {
    /// Whether it works only in play: a widget or a key shows or uses the
    /// player's inventory.
    pub fn needs_instance(&self) -> bool {
        self.widgets.needs_instance() || self.keys.iter().any(|(_, action)| action.needs_instance())
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct ThreePatchRegistryData {
    pub border_size: f32,
    pub padding: f32,
}

#[derive(Debug, Deserialize, Clone)]
pub enum WindowType {
    Ui(UiSliceConfig),
    Background(String),
    None,
}
#[derive(Debug, Deserialize, Clone)]
pub enum Centering {
    /// In the middle of what it is in: a widget in its window or group, and a
    /// window on the canvas.
    Center,
    /// From that middle to its own.
    Coordinates(f32, f32),
    Mouse,
}

#[derive(Debug, Deserialize, Clone)]
pub struct UiSliceConfig {
    pub sprite: String,
    pub centering: Centering,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct WidgetList {
    pub list: Vec<WidgetElement>,
}
impl WidgetList {
    fn needs_instance(&self) -> bool {
        self.list.iter().any(|widget| match &widget.kind {
            WidgetKind::TextButton { action, .. } | WidgetKind::SpriteButton { action, .. } => {
                action.needs_instance()
            }
            WidgetKind::InventorySlot { .. } | WidgetKind::SlotGrid { .. } => true,
            WidgetKind::Label { .. } => false,
            WidgetKind::Group { widgets, .. } => widgets.needs_instance(),
        })
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct WidgetElement {
    pub position: Centering,
    pub size: (f32, f32),
    pub kind: WidgetKind,
}

#[derive(Debug, Deserialize, Clone)]
pub enum WidgetKind {
    /// Text from the left edge, halfway up. The mouse goes through it.
    Label {
        text: String,
        text_color: [u8; 4], // RGBA format
        font_size: f32,
    },
    TextButton {
        text: String,
        action: UiAction,
        slice: Option<String>,
        text_color: [u8; 4], // RGBA format
        font_size: f32,
    },
    SpriteButton {
        action: UiAction,
        sprite: String,
    },
    InventorySlot {
        binding: SlotBinding,
        sprite: Option<String>,
        disabled: Option<bool>,
    },
    /// Slots in rows, from the top left. The widget's `size` is of the whole
    /// grid, so it and `gap` say how large a slot is.
    SlotGrid {
        slots: Vec<SlotBinding>,
        columns: NonZeroU32,
        /// Between two slots, both ways.
        gap: f32,
        sprite: Option<String>,
        /// The three-patch drawn over the picked hotbar slot's skin, under its item.
        picked: Option<String>,
    },
    Group {
        widgets: WidgetList,
        background_type: WindowType,
    },
}

/// All possible actions a UI button can execute
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum UiAction {
    /// Goes back to the screen below. It does nothing on the main menu.
    CloseCurrentMenu,
    /// Starts play in a new instance.
    StartInstance,
    SwitchItemWithMouse(SlotBinding),
    /// Puts the screen with this key on top.
    OpenMenu(String),
}
impl UiAction {
    fn needs_instance(&self) -> bool {
        match self {
            Self::SwitchItemWithMouse(_) => true,
            Self::CloseCurrentMenu | Self::StartInstance | Self::OpenMenu(_) => false,
        }
    }
}

/// How large each slot of a `SlotGrid` is, in a grid of this size.
pub fn grid_slot_size(size: (f32, f32), slots: usize, columns: NonZeroU32, gap: f32) -> (f32, f32) {
    let rows = slots.div_ceil(columns.get() as usize).max(1);
    let each = |whole: f32, count: f32| (whole - gap * (count - 1.0)) / count;
    (
        each(size.0, columns.get() as f32),
        each(size.1, rows as f32),
    )
}

/// Identifiers mapping UI slots straight to actual live player equipment states
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Hash)]
pub enum SlotBinding {
    Armor(ArmorSlot),
    Hotbar(usize),
    Inventory(usize),
    Mouse,
}
impl SlotBinding {
    /// Whether the player has this slot: a number can be too large.
    pub fn exists(&self) -> bool {
        match self {
            Self::Hotbar(index) => *index < HOTBAR_SLOTS,
            Self::Inventory(index) => *index < INVENTORY_SLOTS,
            Self::Armor(_) | Self::Mouse => true,
        }
    }
}
