use serde::{Deserialize, Serialize};

use crate::items::ArmorSlot;

#[derive(Debug, Deserialize, Clone)]
pub struct UiScreenRegistryData {
    pub window: WindowType,
    pub widgets: WidgetList,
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
    Center, // Do not use for widgets!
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

#[derive(Debug, Deserialize, Clone)]
pub struct WidgetElement {
    pub position: Centering,
    pub size: (f32, f32),
    pub kind: WidgetKind,
}

#[derive(Debug, Deserialize, Clone)]
pub enum WidgetKind {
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
    Group {
        widgets: WidgetList,
        background_type: WindowType,
    },
}

/// All possible actions a UI button can execute
#[derive(Debug, Deserialize, Clone)]
pub enum UiAction {
    CloseCurrentMenu,
    EnterInstanceManager,
    SwitchItemWithMouse(SlotBinding),
    OpenMenu(String),
    Tooltip(SlotBinding),
}

/// Identifiers mapping UI slots straight to actual live player equipment states
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Hash)]
pub enum SlotBinding {
    Armor(ArmorSlot),
    Hotbar(usize),
    Inventory(usize),
    Mouse,
}
