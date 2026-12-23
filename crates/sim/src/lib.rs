//! The game world and its rules: scenes and tiles, movement and collision,
//! the player and its inventory. No macroquad, so it runs with no window.
//! Positions are in blocks; y grows downward.

pub mod creature;
pub mod environment;
pub mod helper;
pub mod item;
pub mod kinematics;
pub mod movement;
pub mod player;
pub mod rect;
pub mod scene;
pub mod terrain;
pub mod tile;
pub mod world;
