use data::assets;
use data::items::HeldWeapon;
use glam::Vec2;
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

// Each part keeps the key of its registry entry in `registry_data`, and looks its
// sizes up there. No part has a position: it follows from the angles, the
// connection points and the registry data.
//
// An angle is in radians, clockwise on screen, and 0 is hanging straight down. It
// is measured from the world, not from the part above
// (docs/spec/kinematics.md#angles).

/// The body's own key is in `Movement::kinematics_id`.
#[derive(Debug, Clone, Deserialize)]
pub struct KinematicsData {
    pub leg_set: LegSet,
    pub arm_pairs: Vec<ArmPair>,
    pub other_limbs: Vec<Limb>,
}

impl KinematicsData {
    /// A body at rest: every part hangs straight down.
    pub fn new(kinematics_id: &str) -> Self {
        let body = assets::kinematics::get(kinematics_id)
            .unwrap_or_else(|| data::global_panic!(data kinematics kinematics_id));
        Self {
            leg_set: LegSet::new(&body.leg_set),
            arm_pairs: body.arm_pairs.iter().map(|key| ArmPair::new(key)).collect(),
            other_limbs: body.other_limbs.iter().map(|key| Limb::new(key)).collect(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct LegSet {
    pub registry_data: String, //LegSetRegistryData
    pub legs: Vec<Limb>,
    pub current_leg: usize,
    pub time_until_next_leg: f32, // In seconds
}

impl LegSet {
    pub fn new(key: &str) -> Self {
        let leg_set =
            assets::legset::get(key).unwrap_or_else(|| data::global_panic!(data legset key));
        Self {
            registry_data: key.to_string(),
            legs: leg_set.legs.iter().map(|key| Limb::new(key)).collect(),
            current_leg: 0,
            time_until_next_leg: leg_set.walk_speed,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArmPair {
    pub arms: (Limb, Limb),
    pub weapon: Option<HeldWeapon>, // Held by this creature, not part of its body's files
}

impl ArmPair {
    pub fn new(key: &str) -> Self {
        let arm_pair =
            assets::armpair::get(key).unwrap_or_else(|| data::global_panic!(data armpair key));
        Self {
            arms: (Limb::new(&arm_pair.arms.0), Limb::new(&arm_pair.arms.1)),
            weapon: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Limb {
    pub registry_data: String, //LimbRegistryData
    pub upper: Segment,        // closest to body,
    pub lower: Segment,        // forearm/shin
    pub connection: Joint,     //hand/foot
    pub bend: Joint,           //elbow/knee
                               // Joints drawn OVER segments!
}

impl Limb {
    pub fn new(key: &str) -> Self {
        let limb = assets::limb::get(key).unwrap_or_else(|| data::global_panic!(data limb key));
        Self {
            registry_data: key.to_string(),
            upper: Segment::new(&limb.upper),
            lower: Segment::new(&limb.lower),
            connection: Joint::new(&limb.connection),
            bend: Joint::new(&limb.bend),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Segment {
    pub registry_data: String, //SegmentRegistryData
    pub angle: f32,
}

impl Segment {
    pub fn new(key: &str) -> Self {
        // Only a check, so a wrong key stops here and not at the first draw.
        if assets::segment::get(key).is_none() {
            data::global_panic!(data segment key);
        }
        Self {
            registry_data: key.to_string(),
            angle: 0.0,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Joint {
    pub registry_data: String, //JointRegistryData
    pub angle: f32,
}

impl Joint {
    pub fn new(key: &str) -> Self {
        // Only a check, as in `Segment::new`.
        if assets::joint::get(key).is_none() {
            data::global_panic!(data joint key);
        }
        Self {
            registry_data: key.to_string(),
            angle: 0.0,
        }
    }
}

/// Which side of a limb its knee or elbow goes, seen as the limb hangs straight
/// down. The side turns with the limb (docs/spec/kinematics.md#bending-a-limb).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bend {
    Left,
    Right,
}

/// The angles of a limb's upper and lower segments, in that order, that put its
/// end at `target`. `from` is the hip or shoulder. A target out of reach gets the
/// nearest point the limb can reach. Both lengths must be more than 0.
pub fn solve_limb(
    from: Vec2,
    target: Vec2,
    upper_length: f32,
    lower_length: f32,
    bend: Bend,
) -> (f32, f32) {
    let to_target = target - from;
    let straight = (-to_target.x).atan2(to_target.y);
    // Folded up, the limb still reaches the difference of its lengths. EPSILON
    // keeps a target at `from` from dividing by 0 when the lengths are equal.
    let reach = to_target
        .length()
        .max((upper_length - lower_length).abs())
        .min(upper_length + lower_length)
        .max(f32::EPSILON);
    let at_start = corner(upper_length, lower_length, reach);
    let at_end = corner(lower_length, upper_length, reach);
    match bend {
        Bend::Left => (straight + at_start, straight - at_end),
        Bend::Right => (straight - at_start, straight + at_end),
    }
}

/// The angle between sides `near` and `reach` of a triangle whose third side is
/// `far` (the law of cosines).
fn corner(near: f32, far: f32, reach: f32) -> f32 {
    let cos = ((near - far) * (near + far) / reach + reach) / (2.0 * near);
    cos.clamp(-1.0, 1.0).acos()
}

#[cfg(test)]
mod tests;
