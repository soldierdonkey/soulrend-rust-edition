use std::f32::consts::PI;
use std::iter;

use data::assets;
use data::items::{HeldWeapon, ItemType, WeaponType};
use data::kinematics::{
    JointBalance, JointRegistryData, LegSetRegistryData, LimbRegistryData, SegmentRegistryData,
};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};

use crate::helper::approach::approach;

mod footing;
mod parts;
mod pose;
pub use self::footing::*;
pub use self::parts::*;
pub use self::pose::*;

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
// pose, the connection points and the registry data (`Creature::parts`).
//
// An angle is in radians, clockwise on screen, and 0 is hanging straight down. It
// is measured from the world, not from the part above
// (docs/spec/kinematics.md#angles).

/// The body's own key is in `Movement::kinematics_id`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct KinematicsData {
    pub leg_set: LegSet,
    pub arm_pairs: Vec<ArmPair>,
    pub other_limbs: Vec<Limb>,
    pub pose: PoseBlend,
    /// How far a push leans the body, on top of any pose: in radians, and more than 0
    /// to the right, whichever way it faces.
    pub flinch: f32,
    /// How far the body is still below its place after a step up, or above it after one
    /// down, in blocks. The hitbox is there already, and so are the feet.
    pub behind: f32,
}

impl KinematicsData {
    /// Every part hangs straight down until the first update.
    pub fn new(kinematics_id: &str) -> Self {
        let body = assets::kinematics::get(kinematics_id)
            .unwrap_or_else(|| data::global_panic!(data kinematics kinematics_id));
        Self {
            leg_set: LegSet::new(&body.leg_set),
            arm_pairs: body.arm_pairs.iter().map(|key| ArmPair::new(key)).collect(),
            other_limbs: body.other_limbs.iter().map(|key| Limb::new(key)).collect(),
            pose: PoseBlend::new(),
            flinch: 0.0,
            behind: 0.0,
        }
    }

    /// Every limb: the legs, then each pair of arms, then the others.
    pub fn limbs(&self) -> impl Iterator<Item = &Limb> {
        let arms = self
            .arm_pairs
            .iter()
            .flat_map(|pair| [&pair.arms.0, &pair.arms.1]);
        self.leg_set
            .legs
            .iter()
            .chain(arms)
            .chain(&self.other_limbs)
    }

    /// How the body holds itself now, as if it faced right. Whatever needs the hips or
    /// an end reads it here. What needs the lean reads `lean`.
    pub fn held(&self) -> Pose {
        if self.behind == 0.0 {
            return self.pose.now;
        }
        let hips = self.pose.now.hips;
        Pose {
            // One that is lower already, as in a duck, goes no lower than after a whole step.
            hips: (hips + self.behind).min(hips.max(1.0)),
            ..self.pose.now
        }
    }

    /// One tick in which the hitbox went up this many blocks of steps, or down for less than
    /// 0. The body follows by at most `most` blocks.
    pub fn follow_steps(&mut self, climbed: f32, most: f32) {
        self.behind = approach(self.behind + climbed, 0.0, most);
    }

    /// How far the body leans, clockwise: by its pose and by its flinch.
    pub fn lean(&self, facing: Facing) -> f32 {
        self.held().lean * facing.sign() + self.flinch
    }

    /// Puts a weapon in the front hand of the first pair, and turns that hand with
    /// it at once: it can be drawn before the next update.
    pub fn hold_weapon(&mut self, weapon: Option<HeldWeapon>, facing: Facing) {
        let pose = pose_of_pair(&self.held(), 0);
        if let Some(pair) = self.arm_pairs.first_mut() {
            pair.weapon = weapon;
            pair.turn_hands(&pose, facing);
        }
    }

    /// Steps the legs, and puts the arms and other limbs where the pose has them.
    /// It doesn't step the pose. `velocity` is along the ground, and 0 in the air.
    pub fn update(&mut self, velocity: f32, hitbox_height: f32, facing: Facing, dt: f32) {
        let pose = self.held();
        self.leg_set
            .update(velocity, hitbox_height, facing, &pose, dt);
        for (i, pair) in self.arm_pairs.iter_mut().enumerate() {
            pair.hold(&pose_of_pair(&pose, i), facing);
        }
        let down = Vec2::from_angle(self.lean(facing));
        for limb in &mut self.other_limbs {
            let end = down.rotate(vec2(0.0, limb.length()));
            limb.pose(end, facing.elbow());
        }
    }

    /// Puts a limp body where its points are, with nothing left of a walk, a flinch or a
    /// blend. `ends` has each limb's hand or foot, in the order of `limbs`, from its hip
    /// or shoulder.
    pub fn lay(&mut self, pose: Pose, ends: &[Vec2], facing: Facing) {
        self.pose.set(pose);
        self.flinch = 0.0;
        self.behind = 0.0;
        self.leg_set.rest();
        let arms = self
            .arm_pairs
            .iter_mut()
            .flat_map(|pair| [&mut pair.arms.0, &mut pair.arms.1]);
        let legs = self
            .leg_set
            .legs
            .iter_mut()
            .zip(iter::repeat(facing.knee()));
        let others = arms.chain(&mut self.other_limbs);
        let limbs = legs.chain(others.zip(iter::repeat(facing.elbow())));
        for ((limb, bend), end) in limbs.zip(ends) {
            limb.pose(*end, bend);
        }
        for (i, pair) in self.arm_pairs.iter_mut().enumerate() {
            pair.turn_hands(&pose_of_pair(&pose, i), facing);
        }
    }

    /// Puts the lean, the hips, and every hand and foot `t` of the way here from
    /// where `previous`, the same body one tick ago, has them.
    pub fn move_back(&mut self, previous: &KinematicsData, facing: Facing, t: f32) {
        self.pose.now = previous.pose.now.mix(&self.pose.now, t);
        if previous.flinch != self.flinch {
            self.flinch = previous.flinch + (self.flinch - previous.flinch) * t;
        }
        if previous.behind != self.behind {
            self.behind = previous.behind + (self.behind - previous.behind) * t;
        }
        let legs = self.leg_set.legs.iter_mut().zip(&previous.leg_set.legs);
        for (leg, before) in legs {
            leg.move_back(before, facing.knee(), t);
        }
        let pose = self.held();
        let pairs = self.arm_pairs.iter_mut().zip(&previous.arm_pairs);
        for (i, (pair, before)) in pairs.enumerate() {
            pair.arms.0.move_back(&before.arms.0, facing.elbow(), t);
            pair.arms.1.move_back(&before.arms.1, facing.elbow(), t);
            pair.turn_hands(&pose_of_pair(&pose, i), facing);
        }
        for (limb, before) in self.other_limbs.iter_mut().zip(&previous.other_limbs) {
            limb.move_back(before, facing.elbow(), t);
        }
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct LegSet {
    pub registry_data: String, //LegSetRegistryData
    pub legs: Vec<Limb>,
    pub current_leg: usize,       // The leg that landed last
    pub time_until_next_leg: f32, // In seconds
    pub pace: f32, // The walk the feet follow, in blocks per second, positive to the right
    pub footing: Option<Footing>, // The steps that catch a push, on top of the walk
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
            pace: 0.0,
            footing: None,
        }
    }

    /// Steps out to stand below the hips once a push has carried the body `distance`
    /// blocks, positive to the right. It takes `ticks` ticks for the first foot and as
    /// many for the others.
    pub fn catch(&mut self, distance: f32, ticks: u32) {
        let towards = if distance < 0.0 {
            Facing::Left
        } else {
            Facing::Right
        };
        match &mut self.footing {
            Some(footing) => footing.go(distance, towards, ticks),
            None => self.footing = Some(Footing::new(distance, towards, ticks)),
        }
    }

    /// Steps home, if the feet are out to catch a push.
    pub fn stop_catching(&mut self, ticks: u32) {
        if let Some(footing) = &mut self.footing
            && footing.to != 0.0
        {
            footing.go(0.0, footing.towards, ticks);
        }
    }

    /// Nothing is left of the walk or of a catching step.
    fn rest(&mut self) {
        self.current_leg = 0;
        self.time_until_next_leg = self.blueprint().walk_speed;
        self.pace = 0.0;
        self.footing = None;
    }

    /// One tick of those steps, before `update`. `left` is how far the push still
    /// carries the body.
    pub fn follow_push(&mut self, left: f32) {
        if let Some(footing) = &mut self.footing {
            footing.follow(left);
            if footing.is_over() {
                self.footing = None;
            }
        }
    }

    pub fn blueprint(&self) -> &'static LegSetRegistryData {
        let key = &self.registry_data;
        assets::legset::get(key).unwrap_or_else(|| data::global_panic!(data legset key))
    }

    /// One step of the walk (docs/spec/kinematics.md#the-walk), with the hips and
    /// feet as `pose` has them.
    pub fn update(
        &mut self,
        velocity: f32,
        hitbox_height: f32,
        facing: Facing,
        pose: &Pose,
        dt: f32,
    ) {
        let count = self.legs.len();
        if count == 0 {
            return;
        }
        let leg_set = self.blueprint();
        let walk_speed = leg_set.walk_speed;

        self.pace = approach(self.pace, velocity, leg_set.pace_change * dt);
        // Both, because a turn can pass through a pace of exactly 0.
        if self.pace == 0.0 && velocity == 0.0 {
            self.current_leg = 0;
            self.time_until_next_leg = walk_speed;
        } else {
            self.time_until_next_leg -= dt;
            while self.time_until_next_leg <= 0.0 {
                self.time_until_next_leg += walk_speed;
                self.current_leg = (self.current_leg + 1) % count;
            }
        }

        let cycle = count as f32 * walk_speed;
        let since_landing = walk_speed - self.time_until_next_leg;
        let (front, back) = front_and_back(&self.legs, facing);
        let footing = self.footing.map(|footing| {
            let (first, _) = front_and_back(&self.legs, footing.towards);
            (footing, first)
        });
        for (i, leg) in self.legs.iter_mut().enumerate() {
            let landings_ago = (self.current_leg + count - i) % count;
            let age = since_landing + landings_ago as f32 * walk_speed;
            // A leg with no friction listed grips.
            let friction = leg_set.friction.get(i).copied().unwrap_or(1.0);
            let rest = vec2(0.0, leg.standing_drop(hitbox_height));
            let offset = foot_offset(self.pace, friction, age, cycle, leg_set);
            let held = match Some(i) {
                i if i == front => pose.feet.front,
                i if i == back => pose.feet.back,
                _ => End::FREE,
            };
            let mut place = held.place(offset, facing);
            if let Some((footing, first)) = footing {
                place += footing.place(first == Some(i), leg_set);
            }
            // From the hip, which goes down while the foot stays.
            let end = rest + place - vec2(0.0, pose.hips);
            leg.pose(end, facing.knee());
        }
    }
}

/// Where a foot is from where it rests, `age` seconds after it last landed.
/// `cycle` is the time from one of its landings to the next.
fn foot_offset(
    pace: f32,
    friction: f32,
    age: f32,
    cycle: f32,
    leg_set: &LegSetRegistryData,
) -> Vec2 {
    // How fast the ground carries the foot back past the body.
    let back = pace.abs() * friction;
    // At a `back` of 0 the division is infinite, and `min` drops it.
    let contact = (cycle / 2.0).min(leg_set.stride / back);
    let half = back * contact / 2.0;
    let place = if age < contact {
        vec2(half - back * age, 0.0)
    } else {
        let s = (age - contact) / (cycle - contact);
        let height = leg_set.step_height * (2.0 * half / leg_set.stride);
        swing(-half, half, height, s)
    };
    vec2(place.x * pace.signum(), place.y)
}

/// Where a foot is that goes from one place on the ground to another, `s` of the way
/// from 0 to 1. `height` is how high it lifts.
fn swing(from: f32, to: f32, height: f32, s: f32) -> Vec2 {
    vec2(
        from + (to - from) * s * s * (3.0 - 2.0 * s),
        -height * (PI * s).sin(),
    )
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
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

    /// Puts the hands where `pose` has them.
    fn hold(&mut self, pose: &Pose, facing: Facing) {
        let (front, back) = self.front_and_back_mut(facing);
        for (arm, held) in [(front, pose.hands.front), (back, pose.hands.back)] {
            let hanging = vec2(0.0, arm.length());
            arm.pose(held.place(hanging, facing), facing.elbow());
        }
        self.turn_hands(pose, facing);
    }

    /// Turns the hand that holds a weapon with it, and any other upright.
    fn turn_hands(&mut self, pose: &Pose, facing: Facing) {
        let weapon = match self.weapon {
            Some(_) => pose.weapon * facing.sign(),
            None => 0.0,
        };
        let (front, back) = self.front_and_back_mut(facing);
        front.connection.control(weapon);
        back.connection.control(0.0);
    }

    /// The weapon in the front hand.
    pub fn weapon_type(&self) -> Option<&WeaponType> {
        let key = self.weapon.as_ref()?.in_front();
        let item = assets::items::get(key).unwrap_or_else(|| data::global_panic!(data items key));
        match &item.item_type {
            ItemType::Weapon(weapon) => Some(weapon),
            _ => panic!("Item Error: '{key}' is held as a weapon, and isn't one."),
        }
    }

    pub(crate) fn front_is_first(&self, facing: Facing) -> bool {
        let (front, _) = front_and_back([&self.arms.0, &self.arms.1], facing);
        front == Some(0)
    }

    pub fn front_and_back(&self, facing: Facing) -> (&Limb, &Limb) {
        if self.front_is_first(facing) {
            (&self.arms.0, &self.arms.1)
        } else {
            (&self.arms.1, &self.arms.0)
        }
    }

    fn front_and_back_mut(&mut self, facing: Facing) -> (&mut Limb, &mut Limb) {
        if self.front_is_first(facing) {
            (&mut self.arms.0, &mut self.arms.1)
        } else {
            (&mut self.arms.1, &mut self.arms.0)
        }
    }
}

/// A pose places the hands and the weapon of the first pair. Any others hang.
fn pose_of_pair(pose: &Pose, pair: usize) -> Pose {
    if pair == 0 { *pose } else { Pose::NONE }
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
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

    pub fn blueprint(&self) -> &LimbRegistryData {
        let key = &self.registry_data;
        assets::limb::get(key).unwrap_or_else(|| data::global_panic!(data limb key))
    }

    /// Of its segments and joints together.
    pub fn weight(&self) -> f32 {
        let segments = [&self.upper, &self.lower].map(|segment| segment.blueprint().weight);
        let joints = [&self.connection, &self.bend].map(|joint| joint.blueprint().weight);
        segments.iter().chain(&joints).sum()
    }

    /// Puts the hand or foot at `end`, measured from the shoulder or hip.
    pub fn pose(&mut self, end: Vec2, bend: Bend) {
        let (upper, lower) = solve_limb(
            Vec2::ZERO,
            end,
            self.upper.length(),
            self.lower.length(),
            bend,
        );
        self.upper.angle = upper;
        self.lower.angle = lower;
        let midpoint = (upper + lower) / 2.0;
        self.connection.balance(midpoint);
        self.bend.balance(midpoint);
    }

    /// Where the hand or foot is, measured from the shoulder or hip.
    pub(crate) fn end(&self) -> Vec2 {
        self.lower.end(self.upper.end(Vec2::ZERO))
    }

    /// Averages the ends and bends the limb again. Averaged angles would spin a
    /// limb whose angles jumped by 2π, and straighten one that swaps its bend.
    fn move_back(&mut self, previous: &Limb, bend: Bend, t: f32) {
        let (before, now) = (previous.end(), self.end());
        // A limb that is still keeps its exact angles.
        if before != now {
            self.pose(before.lerp(now, t), bend);
        }
    }

    /// How far it reaches when it is straight.
    pub(crate) fn length(&self) -> f32 {
        self.upper.length() + self.lower.length()
    }

    /// How far below its hip a leg ends when it stands with its sole on the
    /// bottom of the hitbox. The limb ends at the middle of the foot.
    pub(crate) fn standing_drop(&self, hitbox_height: f32) -> f32 {
        (1.0 - self.blueprint().connection_point.1) * hitbox_height - self.connection.length() / 2.0
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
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

    pub fn blueprint(&self) -> &SegmentRegistryData {
        let key = &self.registry_data;
        assets::segment::get(key).unwrap_or_else(|| data::global_panic!(data segment key))
    }

    /// Where it ends when it starts at `start`, in blocks.
    pub fn end(&self, start: Vec2) -> Vec2 {
        let (sin, cos) = self.angle.sin_cos();
        start + self.length() * vec2(-sin, cos)
    }

    pub(crate) fn length(&self) -> f32 {
        self.blueprint().length
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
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

    pub fn blueprint(&self) -> &JointRegistryData {
        let key = &self.registry_data;
        assets::joint::get(key).unwrap_or_else(|| data::global_panic!(data joint key))
    }

    pub(crate) fn length(&self) -> f32 {
        self.blueprint().length
    }

    /// `midpoint` is the angle halfway between the limb's segments.
    fn balance(&mut self, midpoint: f32) {
        match self.blueprint().balance {
            JointBalance::Flat => self.angle = 0.0,
            JointBalance::Midpoint => self.angle = midpoint,
            JointBalance::Controlled => {}
        }
    }

    /// Only for a hand that a weapon can turn.
    fn control(&mut self, angle: f32) {
        if matches!(self.blueprint().balance, JointBalance::Controlled) {
            self.angle = angle;
        }
    }
}

/// Which way a creature faces. Knees bend forward and elbows back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Facing {
    Left,
    Right,
}

impl Facing {
    /// Which way forward is on the x axis: 1 to the right and -1 to the left.
    pub fn sign(self) -> f32 {
        match self {
            Facing::Left => -1.0,
            Facing::Right => 1.0,
        }
    }

    pub fn other(self) -> Self {
        match self {
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
        }
    }

    pub fn knee(self) -> Bend {
        match self {
            Facing::Left => Bend::Left,
            Facing::Right => Bend::Right,
        }
    }

    pub fn elbow(self) -> Bend {
        match self {
            Facing::Left => Bend::Right,
            Facing::Right => Bend::Left,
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
