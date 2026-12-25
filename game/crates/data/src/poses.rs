use std::f32::consts::FRAC_PI_2;

use serde::Deserialize;

/// The angle of a weapon in a pose that leaves out `weapon`, and with no pose.
pub const WEAPON_AHEAD: f32 = -FRAC_PI_2;

/// How a creature holds its body, written for one facing right
/// (docs/spec/kinematics.md#poses). A part that is left out does what it does
/// without a pose.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PoseRegistryData {
    pub hips: f32,                      // How far they are lowered, in blocks
    pub lean: f32,                      // In radians, clockwise: more than 0 is forward
    pub front_hand: Option<(f32, f32)>, // Blocks forward and up from its shoulder
    pub back_hand: Option<(f32, f32)>,
    pub weapon: Option<f32>,            // In radians, as a segment's angle
    pub front_foot: Option<(f32, f32)>, // Blocks forward and up from where it rests
    pub back_foot: Option<(f32, f32)>,
}

#[cfg(test)]
mod tests;
