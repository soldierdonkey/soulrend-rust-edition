//! Sizes that more than one crate uses and that aren't free to change: other
//! files are made to fit them. What can be tuned is in `params`.

/// The fixed canvas the game draws on, scaled to fit the window. The coordinates
/// in every screen's file are for this size (docs/decisions.md, Canvas).
pub const LOGICAL_WIDTH: f32 = 1920.0;
pub const LOGICAL_HEIGHT: f32 = 1080.0;
/// Canvas pixels per block. The simulation's unit is the block. Textures have 32
/// pixels to a block, so it is a multiple of 32, and the sizes of bodies are
/// chosen to be whole canvas pixels at it. With the canvas it sets how much of
/// the map is in view, which the test scenes are made for.
pub const TILE_SIZE: f32 = 128.0;
