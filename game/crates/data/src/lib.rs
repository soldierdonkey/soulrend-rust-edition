//! Embedded assets, the serde types they parse into, and the registries that
//! hold them. It needs no window: textures and the font are made in `render`.

pub mod assets;
pub mod check;
pub mod consts;
pub mod debug;
pub mod items;
pub mod key;
pub mod kinematics;
pub mod levenshtein;
pub mod moves;
pub mod palette;
pub mod params;
pub mod poses;
pub mod tiles;
pub mod ui;
