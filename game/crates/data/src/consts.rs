//! Sizes shared by the simulation, the renderer and the menus. They move to a
//! data file with the other tunables (docs/todo/data-params-file.md).

/// The fixed canvas the game draws on, scaled to fit the window.
pub const LOGICAL_WIDTH: f32 = 1920.0;
pub const LOGICAL_HEIGHT: f32 = 1080.0;
/// Canvas pixels per block. The simulation's unit is the block.
pub const TILE_SIZE: f32 = 128.0;
/// Canvas pixels of an inventory slot.
pub const ITEM_SIZE: f32 = 120.0;
/// Rich text size, in canvas pixels.
pub const FONT_SIZE: f32 = 64.0;
