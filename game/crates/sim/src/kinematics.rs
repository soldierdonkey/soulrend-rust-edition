use data::items::HeldWeapon;
use serde::Deserialize;

//====================================================================================================================
//
//  ##  ##     ##   ####  ######    ###    ##     ##   ####  #####  ####          ####      ###    ######    ###
//  ##  ####   ##  ##       ##     ## ##   ####   ##  ##     ##     ##  ##        ##  ##   ## ##     ##     ## ##
//  ##  ##  ## ##   ###     ##    ##   ##  ##  ## ##  ##     #####  ##  ##        ##  ##  ##   ##    ##    ##   ##
//  ##  ##    ###     ##    ##    #######  ##    ###  ##     ##     ##  ##        ##  ##  #######    ##    #######
//  ##  ##     ##  ####     ##    ##   ##  ##     ##   ####  #####  ####          ####    ##   ##    ##    ##   ##
//
//====================================================================================================================

#[derive(Debug, Clone, Deserialize, Default)]
pub struct KinematicsData {
    pub leg_set: LegSet,
    pub arm_pairs: Vec<ArmPair>,
    pub other_limbs: Vec<Limb>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct LegSet {
    pub legs: Vec<Limb>,
    pub current_leg: usize,
    pub time_until_next_leg: f32,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ArmPair {
    pub arms: (Limb, Limb),
    pub weapon: Option<HeldWeapon>, // Held by this creature, not part of its body's files
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Limb {
    pub upper: Segment,    // closest to body,
    pub lower: Segment,    // forearm/shin
    pub connection: Joint, //hand/foot
    pub bend: Joint,       //elbow/knee
                           // Joints drawn OVER segments!
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Segment {
    pub registry_data: String,
    pub angle: f32, // no position, only angle. Position can be calculated from just angle, connection position, and registry data.
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Joint {
    pub registry_data: String,
    pub angle: f32, // no position, only angle. Position can be calculated from just angle, connection position, and registry data.
}
