//! Drawing with wgpu: textures and the font, the scene, the player,
//! three-patch windows and rich text. It reads `sim` and never changes it.

pub mod canvas;
pub mod color;
pub mod font;
pub mod gpu;
pub mod hex_to_color;
mod letters;
pub mod overlay;
pub mod painter;
pub mod pixels;
pub mod player;
pub mod rich_text;
pub mod scene;
pub mod sprites;
pub mod text;
pub mod threepatch;
pub mod window_surface;
