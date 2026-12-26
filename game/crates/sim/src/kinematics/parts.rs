use data::assets;
use data::items::WeaponType;
use data::kinematics::{HeadRegistryData, TorsoRegistryData};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};

use super::{Facing, Joint, Limb, Segment, pose_of_pair};
use crate::creature::Creature;

/// One thing that is drawn for a creature.
#[derive(Debug, Clone, Copy)]
pub enum Drawn<'a> {
    Part(Part<'a>),
    Weapon(WeaponInHand<'a>),
}

/// The line from its grip to its tip starts at `grip` and points along `angle`,
/// as a segment does.
#[derive(Debug, Clone, Copy)]
pub struct WeaponInHand<'a> {
    pub weapon: &'a WeaponType,
    pub grip: Vec2, // From the hitbox's top-left corner, in blocks
    pub angle: f32,
    pub facing: Facing,
}

/// One part of a body: a box, turned about its centre. Places are from
/// the hitbox's top-left corner, in blocks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part<'a> {
    pub which: BodyPart,
    pub sprite: &'a str,
    pub centre: Vec2,
    pub size: Vec2,
    pub angle: f32, // In radians, clockwise on screen
}

/// Names a part of a body, whichever way it faces and whatever it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyPart {
    Torso,
    Head,
    /// The limb's place in `KinematicsData::limbs`: the legs, each pair of arms,
    /// then the others.
    Limb(usize, LimbPart),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LimbPart {
    Upper,
    Lower,
    Bend,
    Connection,
}

/// Every part, from back to front (docs/spec/kinematics.md#drawing).
pub(crate) fn parts(creature: &Creature) -> Vec<Drawn<'_>> {
    let hitbox = creature.movement.size;
    let kinematics = &creature.kinematics;
    let trunk = Trunk::of(creature);
    let carriage = Carriage::of(creature, trunk.pivot);
    let mut parts = vec![Drawn::Part(Part {
        which: BodyPart::Torso,
        sprite: &trunk.torso.sprite,
        centre: carriage.carry(trunk.centre),
        size: trunk.size,
        angle: carriage.lean,
    })];

    if let Some((head, centre)) = trunk.head {
        parts.push(Drawn::Part(Part {
            which: BodyPart::Head,
            sprite: &head.sprite,
            centre: carriage.carry(centre),
            size: vec2(head.width, head.height),
            angle: carriage.lean,
        }));
    }

    let legs = &kinematics.leg_set.legs;
    for (i, leg) in legs.iter().enumerate() {
        // A hip only goes down: the lean is about the middle of the hips.
        parts.extend(limb_parts(i, leg, joins_at(leg, hitbox) + carriage.drop));
    }
    let from_torso = |i, limb| limb_parts(i, limb, carriage.carry(joins_at(limb, hitbox)));
    for (i, pair) in kinematics.arm_pairs.iter().enumerate() {
        let (front, back) = pair.front_and_back(creature.facing);
        let first = legs.len() + 2 * i;
        let (front_at, back_at) = if pair.front_is_first(creature.facing) {
            (first, first + 1)
        } else {
            (first + 1, first)
        };
        parts.extend(from_torso(back_at, back));
        if let Some(weapon) = pair.weapon_type() {
            let pose = pose_of_pair(&kinematics.held(), i);
            // Under the front arm, so that the hand closes over the grip.
            parts.push(Drawn::Weapon(WeaponInHand {
                weapon,
                grip: carriage.carry(joins_at(front, hitbox)) + front.end(),
                angle: pose.weapon * creature.facing.sign(),
                facing: creature.facing,
            }));
        }
        parts.extend(from_torso(front_at, front));
    }
    let first = legs.len() + 2 * kinematics.arm_pairs.len();
    for (i, limb) in kinematics.other_limbs.iter().enumerate() {
        parts.extend(from_torso(first + i, limb));
    }
    parts
}

/// The torso and the head of a body with no pose, from its files. Places are from the
/// hitbox's top-left corner, in blocks.
pub(crate) struct Trunk {
    pub torso: &'static TorsoRegistryData,
    pub centre: Vec2, // Of the torso
    pub size: Vec2,
    /// With its centre, if the body has one.
    pub head: Option<(&'static HeadRegistryData, Vec2)>,
    /// What a pose turns it about: the middle of the hips, or of the torso's bottom edge
    /// if there are no legs.
    pub pivot: Vec2,
}

impl Trunk {
    pub fn of(creature: &Creature) -> Self {
        let hitbox = creature.movement.size;
        let key = &creature.movement.kinematics_id;
        let body = assets::kinematics::get(key)
            .unwrap_or_else(|| data::global_panic!(data kinematics key));
        let key = &body.torso;
        let torso = assets::torso::get(key).unwrap_or_else(|| data::global_panic!(data torso key));
        let centre = torso_centre(torso, hitbox);
        let size = vec2(torso.width, torso.height) * hitbox;
        let head = body.head.as_ref().map(|key| {
            let head = assets::head::get(key).unwrap_or_else(|| data::global_panic!(data head key));
            (head, centre - vec2(0.0, (size.y + head.height) / 2.0))
        });
        let legs = &creature.kinematics.leg_set.legs;
        let hips: Vec2 = legs.iter().map(|leg| joins_at(leg, hitbox)).sum();
        let pivot = if legs.is_empty() {
            centre + vec2(0.0, size.y / 2.0)
        } else {
            hips / legs.len() as f32
        };
        Self {
            torso,
            centre,
            size,
            head,
            pivot,
        }
    }
}

/// How a pose moves all that isn't a leg: about the middle of the hips, and down
/// with them.
pub(crate) struct Carriage {
    pivot: Vec2,
    pub lean: f32, // As the creature faces, not as if it faced right
    pub drop: Vec2,
}

impl Carriage {
    pub fn of(creature: &Creature, pivot: Vec2) -> Self {
        let kinematics = &creature.kinematics;
        Self {
            pivot,
            lean: kinematics.lean(creature.facing),
            drop: vec2(0.0, kinematics.held().hips),
        }
    }

    pub fn carry(&self, point: Vec2) -> Vec2 {
        // Exactly where it is without a pose, with no rounding.
        if self.lean == 0.0 && self.drop.y == 0.0 {
            return point;
        }
        let turned = Vec2::from_angle(self.lean).rotate(point - self.pivot);
        turned + self.pivot + self.drop
    }
}

/// A limb's hip or shoulder, with no pose.
pub(crate) fn joins_at(limb: &Limb, hitbox: Vec2) -> Vec2 {
    Vec2::from(limb.blueprint().connection_point) * hitbox
}

/// From the hitbox's top-left corner, in blocks.
fn torso_centre(torso: &TorsoRegistryData, hitbox: Vec2) -> Vec2 {
    vec2(0.5, 0.5 - torso.vertical_offset) * hitbox
}

/// The segments, then the joints over them. `i` is its place in
/// `KinematicsData::limbs`, and `start` its hip or shoulder.
fn limb_parts(i: usize, limb: &Limb, start: Vec2) -> [Drawn<'_>; 4] {
    let which = |part| BodyPart::Limb(i, part);
    let middle = limb.upper.end(start);
    let end = limb.lower.end(middle);
    [
        segment_part(which(LimbPart::Upper), &limb.upper, start, middle),
        segment_part(which(LimbPart::Lower), &limb.lower, middle, end),
        joint_part(which(LimbPart::Bend), &limb.bend, middle),
        joint_part(which(LimbPart::Connection), &limb.connection, end),
    ]
    .map(Drawn::Part)
}

fn segment_part(which: BodyPart, segment: &Segment, from: Vec2, to: Vec2) -> Part<'_> {
    let part = segment.blueprint();
    Part {
        which,
        sprite: &part.sprite,
        centre: from.midpoint(to),
        size: vec2(part.width, part.length),
        angle: segment.angle,
    }
}

fn joint_part(which: BodyPart, joint: &Joint, centre: Vec2) -> Part<'_> {
    let part = joint.blueprint();
    Part {
        which,
        sprite: &part.sprite,
        centre,
        size: vec2(part.width, part.length),
        angle: joint.angle,
    }
}

/// Which of these limbs is the front one and which is the back one, by where
/// they join the body. With one limb there is only a front one, and with more
/// than two the others are neither.
pub(crate) fn front_and_back<'a>(
    limbs: impl IntoIterator<Item = &'a Limb>,
    facing: Facing,
) -> (Option<usize>, Option<usize>) {
    let mut forward: Vec<(usize, f32)> = limbs
        .into_iter()
        .map(|limb| limb.blueprint().connection_point.0 * facing.sign())
        .enumerate()
        .collect();
    // Stable, so limbs that join at one place keep their order.
    forward.sort_by(|a, b| a.1.total_cmp(&b.1));
    let front = forward.pop().map(|(i, _)| i);
    (front, forward.first().map(|(i, _)| *i))
}

#[cfg(test)]
mod tests;
