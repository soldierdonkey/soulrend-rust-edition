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
mod turn;
pub use self::footing::*;
pub use self::parts::*;
pub use self::pose::*;
pub use self::turn::*;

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
    /// How far the body has turned to the way the creature faces.
    pub turn: Turn,
    /// Its points place it, or a pose that starts from them. They have no turn, so then
    /// only shoulders, knees, elbows and sprites show the one that is under way.
    pub is_down: bool,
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
            turn: Turn::new(Facing::Right),
            is_down: false,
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

    /// How far the body leans, clockwise: by its pose, as far as it has turned, and by its
    /// flinch.
    pub fn lean(&self, facing: Facing) -> f32 {
        self.held().lean * self.sides(facing).torso + self.flinch
    }

    /// The same for the head, which turns first.
    pub(crate) fn head_lean(&self, facing: Facing) -> f32 {
        self.held().lean * self.sides(facing).head + self.flinch
    }

    /// The angle of the weapon that this pair of arms holds, or would hold.
    pub(crate) fn weapon_angle(&self, pair: usize, facing: Facing) -> f32 {
        let pose = pose_of_pair(&self.held(), pair);
        turned(pose.weapon, self.sides(facing).weapon)
    }

    /// The way each group's part of the pose goes.
    fn sides(&self, facing: Facing) -> Sides {
        if self.is_down {
            Sides::all(facing)
        } else {
            self.turn.sides
        }
    }

    /// The way that says which arm is the front one. Halfway through a turn the two change
    /// places, so that the front hand keeps the weapon.
    pub(crate) fn arms_face(&self, facing: Facing) -> Facing {
        Facing::of(self.sides(facing).arms, facing)
    }

    /// How far out the shoulders are, as a share of their place in the files. Less than 0
    /// for one that fell in the first half of a turn: each is still on the other's side.
    pub(crate) fn shoulders_out(&self, facing: Facing) -> f32 {
        self.turn.sides.arms * self.arms_face(facing).sign()
    }

    /// From now on its points place it. In a turn, what is seen of it stays where it is.
    pub(crate) fn let_go(&mut self, facing: Facing) {
        if self.sides(facing) != Sides::all(facing) {
            self.pose.set(self.pose_as_down(facing, facing));
        }
        if self.arms_face(facing) != facing {
            for pair in &mut self.arm_pairs {
                pair.change_places();
            }
        }
        self.is_down = true;
    }

    /// Puts the front hand here, measured from its shoulder, whatever the pose says.
    pub(crate) fn put_front_hand(&mut self, place: Vec2, facing: Facing) {
        let (front, bend) = (self.arms_face(facing), -self.turn.sides.arms);
        let weapon = self.weapon_angle(0, facing);
        if let Some(pair) = self.arm_pairs.first_mut() {
            pair.front_and_back_mut(front).0.bend_to(place, bend);
            pair.turn_hands(weapon, front);
        }
    }

    /// Puts a weapon in the front hand of the first pair, and turns that hand with
    /// it at once: it can be drawn before the next update.
    pub fn hold_weapon(&mut self, weapon: Option<HeldWeapon>, facing: Facing) {
        let (angle, front) = (self.weapon_angle(0, facing), self.arms_face(facing));
        if let Some(pair) = self.arm_pairs.first_mut() {
            pair.weapon = weapon;
            pair.turn_hands(angle, front);
        }
    }

    /// Steps the legs, and puts the arms and other limbs where the pose has them.
    /// It doesn't step the pose. `velocity` is along the ground, and 0 in the air.
    pub fn update(&mut self, velocity: f32, hitbox_height: f32, facing: Facing, dt: f32) {
        let pose = self.held();
        let (sides, bends) = (self.sides(facing), self.turn.sides);
        let (feet, knees) = (sides.torso, bends.torso);
        self.leg_set
            .update(velocity, hitbox_height, (feet, knees), &pose, dt);
        let front = self.arms_face(facing);
        for (i, pair) in self.arm_pairs.iter_mut().enumerate() {
            let hands = pose_of_pair(&pose, i).hands;
            pair.hold(&hands, front, sides.arms, -bends.arms);
        }
        self.turn_hands(facing);
        let down = Vec2::from_angle(self.lean(facing));
        for limb in &mut self.other_limbs {
            let end = down.rotate(vec2(0.0, limb.length()));
            limb.bend_to(end, -bends.torso);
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
        let Sides { torso, arms, .. } = self.turn.sides;
        let bends = iter::repeat_n(torso, self.leg_set.legs.len())
            .chain(iter::repeat_n(-arms, 2 * self.arm_pairs.len()))
            .chain(iter::repeat(-torso));
        let arms = self
            .arm_pairs
            .iter_mut()
            .flat_map(|pair| [&mut pair.arms.0, &mut pair.arms.1]);
        let legs = self.leg_set.legs.iter_mut();
        let limbs = legs.chain(arms).chain(&mut self.other_limbs);
        for ((limb, bend), end) in limbs.zip(bends).zip(ends) {
            limb.bend_to(*end, bend);
        }
        self.turn_hands(facing);
    }

    /// Turns every hand with the weapon that it holds.
    fn turn_hands(&mut self, facing: Facing) {
        let front = self.arms_face(facing);
        for i in 0..self.arm_pairs.len() {
            let weapon = self.weapon_angle(i, facing);
            self.arm_pairs[i].turn_hands(weapon, front);
        }
    }

    /// Its pose with the lean and the weapon that it shows, for a body that is down and
    /// faces `facing`. `own` is the way that this one faces.
    fn pose_as_down(&self, own: Facing, facing: Facing) -> Pose {
        let now = self.pose.now;
        let sides = self.sides(own);
        Pose {
            lean: now.lean * sides.torso * facing.sign(),
            weapon: turned(now.weapon, sides.weapon) * facing.sign(),
            ..now
        }
    }

    /// Puts the lean, the hips, the turn, and every hand and foot `t` of the way here from
    /// where `previous`, the same body one tick ago, has them. The facings are those of
    /// the two.
    pub fn move_back(&mut self, previous: &KinematicsData, facings: (Facing, Facing), t: f32) {
        let (before, facing) = facings;
        let fronts = (previous.arms_face(before), self.arms_face(facing));
        if previous.is_down || self.is_down {
            // Its turn counts for only one of the two poses, or for neither.
            let start = previous.pose_as_down(before, facing);
            self.pose.now = start.mix(&self.pose_as_down(facing, facing), t);
            self.is_down = true;
        } else {
            self.pose.now = previous.pose.now.mix(&self.pose.now, t);
        }
        if previous.turn.sides != self.turn.sides {
            self.turn.sides = previous.turn.sides.mix(self.turn.sides, t);
        }
        if previous.flinch != self.flinch {
            self.flinch = previous.flinch + (self.flinch - previous.flinch) * t;
        }
        if previous.behind != self.behind {
            self.behind = previous.behind + (self.behind - previous.behind) * t;
        }
        let Sides { torso, arms, .. } = self.turn.sides;
        let legs = self.leg_set.legs.iter_mut().zip(&previous.leg_set.legs);
        for (leg, before) in legs {
            leg.move_back(before, torso, t);
        }
        let front = self.arms_face(facing);
        let pairs = self.arm_pairs.iter_mut().zip(&previous.arm_pairs);
        for (pair, before) in pairs {
            // The front arm goes on from where the front one was, whichever it is.
            let (front_before, back_before) = before.front_and_back(fronts.0);
            if front != fronts.1 {
                pair.change_places();
            }
            let (front_arm, back_arm) = pair.front_and_back_mut(front);
            front_arm.move_back(front_before, -arms, t);
            back_arm.move_back(back_before, -arms, t);
        }
        self.turn_hands(facing);
        for (limb, before) in self.other_limbs.iter_mut().zip(&previous.other_limbs) {
            limb.move_back(before, -torso, t);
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
    /// feet as `pose` has them. `sides` are how far the pose's feet have turned, and how
    /// far the knees have, as in `Sides`.
    pub fn update(
        &mut self,
        velocity: f32,
        hitbox_height: f32,
        sides: (f32, f32),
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
        let (feet, knees) = sides;
        let feet_of = |facing| (facing, front_and_back(&self.legs, facing));
        let [left, right] = [Facing::Left, Facing::Right].map(feet_of);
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
            let place_in = |(facing, (front, back)): (Facing, _)| {
                let held = match Some(i) {
                    i if i == front => pose.feet.front,
                    i if i == back => pose.feet.back,
                    _ => End::FREE,
                };
                held.place(offset, facing.sign())
            };
            // The hips keep their places, so in a turn the foot that was in front goes to
            // where the pose has the back one.
            let mut place = if feet == 1.0 {
                place_in(right)
            } else if feet == -1.0 {
                place_in(left)
            } else {
                place_in(left).lerp(place_in(right), (1.0 + feet) / 2.0)
            };
            if let Some((footing, first)) = footing {
                place += footing.place(first == Some(i), leg_set);
            }
            // From the hip, which goes down while the foot stays.
            let end = rest + place - vec2(0.0, pose.hips);
            leg.bend_to(end, knees);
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

    /// Puts the hands where a pose has them. `facing` says which arm is in front, `side`
    /// how far the pose has turned, and `bend` how far the elbows are to the right.
    fn hold(&mut self, hands: &Ends, facing: Facing, side: f32, bend: f32) {
        let (front, back) = self.front_and_back_mut(facing);
        for (arm, held) in [(front, hands.front), (back, hands.back)] {
            let hanging = vec2(0.0, arm.length());
            arm.bend_to(held.place(hanging, side), bend);
        }
    }

    /// Each arm looks as the other did.
    fn change_places(&mut self) {
        let first = self.arms.0.clone();
        self.arms.0.look_like(&self.arms.1);
        self.arms.1.look_like(&first);
    }

    /// Turns the hand that holds a weapon to its `angle`, and any other upright.
    fn turn_hands(&mut self, angle: f32, facing: Facing) {
        let weapon = match self.weapon {
            Some(_) => angle,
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

    /// Puts the hand or foot at `end`, measured from the shoulder or hip. `bend` is how far
    /// the knee or elbow goes to the right, from 1 to -1, which is to the left. Between
    /// the two it points towards the viewer, so less of both segments shows
    /// (docs/spec/kinematics.md#the-turn).
    pub(crate) fn bend_to(&mut self, end: Vec2, bend: f32) {
        let whole = if bend < 0.0 { Bend::Left } else { Bend::Right };
        self.pose(end, whole);
        if bend.abs() == 1.0 {
            return;
        }
        let straight = (-end.x).atan2(end.y);
        for segment in [&mut self.upper, &mut self.lower] {
            let (across, along) = (segment.angle - straight).sin_cos();
            let across = across * bend.abs();
            segment.angle = straight + across.atan2(along);
            segment.shows = across.hypot(along);
        }
        self.balance();
    }

    /// Takes the pose of another limb, and keeps its own parts.
    fn look_like(&mut self, other: &Limb) {
        for (own, other) in [
            (&mut self.upper, &other.upper),
            (&mut self.lower, &other.lower),
        ] {
            own.angle = other.angle;
            own.shows = other.shows;
        }
        self.connection.angle = other.connection.angle;
        self.bend.angle = other.bend.angle;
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
        self.upper.shows = 1.0;
        self.lower.shows = 1.0;
        self.balance();
    }

    fn balance(&mut self) {
        let midpoint = (self.upper.angle + self.lower.angle) / 2.0;
        self.connection.balance(midpoint);
        self.bend.balance(midpoint);
    }

    /// Where the hand or foot is, measured from the shoulder or hip.
    pub(crate) fn end(&self) -> Vec2 {
        self.lower.end(self.upper.end(Vec2::ZERO))
    }

    /// Averages the ends and bends the limb again. Averaged angles would spin a
    /// limb whose angles jumped by 2π, and straighten one that swaps its bend.
    fn move_back(&mut self, previous: &Limb, bend: f32, t: f32) {
        // A limb that is still keeps its exact angles.
        let looks = |limb: &Limb| [&limb.upper, &limb.lower].map(|part| (part.angle, part.shows));
        if looks(previous) != looks(self) {
            self.bend_to(previous.end().lerp(self.end(), t), bend);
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
    pub shows: f32, // How much of its length is seen, up to 1. Less only in a turn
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
            shows: 1.0,
        }
    }

    pub fn blueprint(&self) -> &SegmentRegistryData {
        let key = &self.registry_data;
        assets::segment::get(key).unwrap_or_else(|| data::global_panic!(data segment key))
    }

    /// Where it ends when it starts at `start`, in blocks.
    pub fn end(&self, start: Vec2) -> Vec2 {
        let (sin, cos) = self.angle.sin_cos();
        start + self.length() * self.shows * vec2(-sin, cos)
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

    /// The way a group of parts looks that has turned this far, and `facing` halfway.
    pub fn of(side: f32, facing: Self) -> Self {
        if side == 0.0 {
            facing
        } else if side < 0.0 {
            Facing::Left
        } else {
            Facing::Right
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
