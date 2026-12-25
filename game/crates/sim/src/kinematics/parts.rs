use data::assets;
use data::kinematics::TorsoRegistryData;
use glam::{Vec2, vec2};

use super::{Facing, Joint, Limb, Segment};
use crate::creature::Creature;

/// One drawn part of a body: a box, turned about its centre. Places are from
/// the hitbox's top-left corner, in blocks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part<'a> {
    pub sprite: &'a str,
    pub centre: Vec2,
    pub size: Vec2,
    pub angle: f32, // In radians, clockwise on screen
}

/// Every part, from back to front (docs/spec/kinematics.md#drawing).
pub(crate) fn parts(creature: &Creature) -> Vec<Part<'_>> {
    let hitbox = creature.movement.size;
    let kinematics = &creature.kinematics;
    let key = &creature.movement.kinematics_id;
    let body =
        assets::kinematics::get(key).unwrap_or_else(|| data::global_panic!(data kinematics key));

    let key = &body.torso;
    let torso = assets::torso::get(key).unwrap_or_else(|| data::global_panic!(data torso key));
    let centre = torso_centre(torso, hitbox);
    let size = vec2(torso.width, torso.height) * hitbox;
    let mut parts = vec![Part {
        sprite: &torso.sprite,
        centre,
        size,
        angle: 0.0,
    }];

    if let Some(key) = &body.head {
        let head = assets::head::get(key).unwrap_or_else(|| data::global_panic!(data head key));
        parts.push(Part {
            sprite: &head.sprite,
            centre: centre - vec2(0.0, (size.y + head.height) / 2.0),
            size: vec2(head.width, head.height),
            angle: 0.0,
        });
    }

    for leg in &kinematics.leg_set.legs {
        parts.extend(limb_parts(leg, hitbox));
    }
    for pair in &kinematics.arm_pairs {
        let arms = [&pair.arms.0, &pair.arms.1];
        let (front, back) = match front_and_back(arms, creature.facing) {
            (Some(0), _) => (arms[0], arms[1]),
            _ => (arms[1], arms[0]),
        };
        parts.extend(limb_parts(back, hitbox));
        parts.extend(limb_parts(front, hitbox));
    }
    for limb in &kinematics.other_limbs {
        parts.extend(limb_parts(limb, hitbox));
    }
    parts
}

/// From the hitbox's top-left corner, in blocks.
fn torso_centre(torso: &TorsoRegistryData, hitbox: Vec2) -> Vec2 {
    vec2(0.5, 0.5 - torso.vertical_offset) * hitbox
}

/// The segments, then the joints over them.
fn limb_parts(limb: &Limb, hitbox: Vec2) -> [Part<'_>; 4] {
    let start = Vec2::from(limb.blueprint().connection_point) * hitbox;
    let middle = limb.upper.end(start);
    let end = limb.lower.end(middle);
    [
        segment_part(&limb.upper, start, middle),
        segment_part(&limb.lower, middle, end),
        joint_part(&limb.bend, middle),
        joint_part(&limb.connection, end),
    ]
}

fn segment_part(segment: &Segment, from: Vec2, to: Vec2) -> Part<'_> {
    let part = segment.blueprint();
    Part {
        sprite: &part.sprite,
        centre: from.midpoint(to),
        size: vec2(part.width, part.length),
        angle: segment.angle,
    }
}

fn joint_part(joint: &Joint, centre: Vec2) -> Part<'_> {
    let part = joint.blueprint();
    Part {
        sprite: &part.sprite,
        centre,
        size: vec2(part.width, part.length),
        angle: joint.angle,
    }
}

/// Which of these limbs is the front one and which is the back one, by where
/// they join the body. With one limb there is only a front one, and with more
/// than two the others are neither.
pub(super) fn front_and_back<'a>(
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
