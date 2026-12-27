use serde::Deserialize;

//===========================================================================================================
//
//  #####    #####   ####    ##   ####  ######  #####    ##    ##        ####      ###    ######    ###
//  ##  ##   ##     ##       ##  ##       ##    ##  ##    ##  ##         ##  ##   ## ##     ##     ## ##
//  #####    #####  ##  ###  ##   ###     ##    #####      ####          ##  ##  ##   ##    ##    ##   ##
//  ##  ##   ##     ##   ##  ##     ##    ##    ##  ##      ##           ##  ##  #######    ##    #######
//  ##   ##  #####   ####    ##  ####     ##    ##   ##     ##           ####    ##   ##    ##    ##   ##
//
//===========================================================================================================

// Sizes and lengths are in blocks, except those marked as a fraction of the hitbox.

#[derive(Debug, Clone, Deserialize)]
pub struct KinematicsRegistryData {
    pub width: f32,               // Of the hitbox, in blocks
    pub height: f32,              // Of the hitbox, in blocks
    pub torso: String,            //TorsoRegistryData
    pub head: Option<String>,     //HeadRegistryData, left out for a creature with no head
    pub leg_set: String,          //LegSetRegistryData,
    pub arm_pairs: Vec<String>,   //ArmPairRegistryData,
    pub other_limbs: Vec<String>, //LimbRegistryData
    pub duck: Option<String>,     //PoseRegistryData, left out for a creature that can't duck
    pub stumble: Option<String>,  //PoseRegistryData, left out for one that keeps its stance
    pub get_up: Option<String>,   //PoseRegistryData, the same
    pub hang: Option<String>, //PoseRegistryData, left out for a creature that can't hold a ledge
    pub climb: Option<String>, //PoseRegistryData, left out for one that climbs as it hangs
}

#[derive(Debug, Clone, Deserialize)]
pub struct TorsoRegistryData {
    pub width: f32,           // Fraction of total bounding box
    pub height: f32,          // Fraction of total bounding box
    pub vertical_offset: f32, // Fraction of total bounding box: 0.5 means centered around very top, -0.5 means centered around very bottom
    pub weight: f32,
    pub sprite: String,
}

/// Sits on top of the torso: its bottom edge is the torso's top edge.
#[derive(Debug, Clone, Deserialize)]
pub struct HeadRegistryData {
    pub width: f32,  // In blocks
    pub height: f32, // In blocks
    pub weight: f32,
    pub sprite: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LegSetRegistryData {
    pub legs: Vec<String>,  //LimbRegistryData
    pub walk_speed: f32,    // how many seconds per one leg switch. More than 0.
    pub friction: Vec<f32>, // One per leg: 1 grips the ground, 0 slides along under the body.
    pub stride: f32,        // The most ground a foot covers in one step, in blocks. More than 0.
    pub step_height: f32,   // How high a foot lifts in a full stride, in blocks
    pub pace_change: f32,   // How fast the feet take up a new speed, in blocks/s². More than 0.
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArmPairRegistryData {
    pub arms: (String, String), //(LimbRegistryData, LimbRegistryData),
}

#[derive(Debug, Clone, Deserialize)]
pub struct LimbRegistryData {
    pub connection_point: (f32, f32), // connection as a fraction of total hitbox (0.5 0.5 is dead center)
    pub upper: String,                //SegmentRegistryData, // closest to body,
    pub lower: String,                //SegmentRegistryData, // forearm/shin
    pub connection: String,           //JointRegistryData, //hand/foot
    pub bend: String,                 //JointRegistryData //elbow/knee
                                      // Joints drawn OVER segments!
}

#[derive(Debug, Clone, Deserialize)]
pub struct SegmentRegistryData {
    pub length: f32, // In blocks
    pub width: f32,  // In blocks
    pub weight: f32,
    pub sprite: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JointRegistryData {
    pub length: f32, // In blocks
    pub width: f32,  // In blocks
    pub weight: f32,
    pub sprite: String,
    pub balance: JointBalance,
}

#[derive(Debug, Clone, Deserialize)]
pub enum JointBalance {
    Flat,       // Flat on the ground, just like a foot
    Midpoint,   // Midpoint angle between the segment above and the segment below.
    Controlled, // Ignore angle balancing, used for hands because those lock to held weapons.
}

#[cfg(test)]
mod tests;
