//! The game world and its rules: scenes and tiles, movement and collision,
//! the player and its inventory, other creatures, and fights. Nothing here draws, so it needs no window.
//! Positions are in blocks; y grows downward.

pub mod balance;
pub mod climb;
pub mod combat;
pub mod creature;
pub mod digest;
pub mod dummy;
pub mod environment;
pub mod fall;
pub mod helper;
pub mod instance;
pub mod item;
pub mod kinematics;
pub mod movement;
pub mod player;
pub mod rect;
pub mod scene;
pub mod step;
pub mod terrain;
pub mod test_scenes;
pub mod tile;
pub mod world;

pub use step::step;
