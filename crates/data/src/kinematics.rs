use serde::Deserialize;

use crate::items::HeldWeapon;

//===========================================================================================================
//
//  #####    #####   ####    ##   ####  ######  #####    ##    ##        ####      ###    ######    ###
//  ##  ##   ##     ##       ##  ##       ##    ##  ##    ##  ##         ##  ##   ## ##     ##     ## ##
//  #####    #####  ##  ###  ##   ###     ##    #####      ####          ##  ##  ##   ##    ##    ##   ##
//  ##  ##   ##     ##   ##  ##     ##    ##    ##  ##      ##           ##  ##  #######    ##    #######
//  ##   ##  #####   ####    ##  ####     ##    ##   ##     ##           ####    ##   ##    ##    ##   ##
//
//===========================================================================================================

#[derive(Debug, Clone, Deserialize)]
pub struct KinematicsRegistryData {
    pub width: f32,
    pub height: f32,
    pub torso: String,            //TorsoRegistryData
    pub leg_set: String,          //LegSetRegistryData,
    pub arm_pairs: Vec<String>,   //ArmPairRegistryData,
    pub other_limbs: Vec<String>, //LimbRegistryData
}

#[derive(Debug, Clone, Deserialize)]
pub struct TorsoRegistryData {
    pub width: f32,           // Fraction of total bounding box
    pub height: f32,          // Fraction of total bounding box
    pub vertical_offset: f32, // Fraction of total bounding box: 0.5 means centered around very top, -0.5 means centered around very bottom
    pub sprite: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LegSetRegistryData {
    pub legs: Vec<String>,  //LimbRegistryData
    pub walk_speed: f32,    // how many seconds per one leg switch.
    pub friction: Vec<f32>, // normalized friction of leg, used for leg-drag walk animations.
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArmPairRegistryData {
    pub arms: (String, String), //(LimbRegistryData, LimbRegistryData),
    pub weapon: HeldWeapon,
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
    pub length: f32,
    pub width: f32,
    pub weight: f32,
    pub sprite: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JointRegistryData {
    pub length: f32,
    pub width: f32,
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
