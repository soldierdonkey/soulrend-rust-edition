//! Which part of a body a weapon meets first on its way through a tick
//! (docs/spec/combat.md#hits). It solves for the first touch and never samples, so
//! neither a thin part nor a fast swing can slip through.

#[cfg(test)]
mod tests;

use glam::Vec2;
use serde::Deserialize;

use crate::creature::Creature;
use crate::helper::Vec2Def;
use crate::kinematics::{BodyPart, Drawn, Part, short_way};

/// In radians. The ends of an edge go straight between two places this far apart. At
/// a block from the grip that is up to 0.0013 blocks inside the true arc.
const MOST_TURN: f32 = 0.1;
/// Of a tick. Parts met within this of each other are met at once, so that rounding
/// doesn't choose between a hand and the arm it is flush with.
const AT_ONCE: f32 = 0.001;
/// Of the edge's length. How far past its ends a box's corner still counts, for one
/// that rounding puts just outside.
const SLACK: f32 = 1e-4;

/// Where a weapon's edge, the stretch of it that hits, is on the map.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct EdgePlace {
    #[serde(with = "Vec2Def")]
    pub grip: Vec2, // In blocks
    pub angle: f32,          // As a segment's, already mirrored for the facing
    pub stretch: (f32, f32), // Where it begins and ends, in blocks from the grip
}

impl EdgePlace {
    /// The one nearer the grip first.
    pub fn ends(&self) -> [Vec2; 2] {
        let (sin, cos) = self.angle.sin_cos();
        let along = Vec2::new(-sin, cos);
        [self.stretch.0, self.stretch.1].map(|far| self.grip + along * far)
    }

    /// The places it goes through on its way to `to`, both included. The grip goes
    /// straight and the angle the short way round, as a body is drawn between two
    /// ticks. From each place to the next its ends go straight.
    pub fn way(&self, to: &Self) -> impl Iterator<Item = Self> {
        let (from, to) = (*self, *to);
        let turn = short_way(from.angle, to.angle);
        let pieces = (turn.abs() / MOST_TURN).ceil().max(1.0) as u32;
        let between = (1..pieces).map(move |i| {
            let t = i as f32 / pieces as f32;
            Self {
                grip: from.grip.lerp(to.grip, t),
                angle: from.angle + turn * t,
                ..to
            }
        });
        // The two themselves are exact, so that the next tick starts where this one ends.
        [from].into_iter().chain(between).chain([to])
    }
}

/// The part of `target` that the edge meets first on its way from one place to the
/// other. Of parts met at once it is the one drawn last. The weapon in the target's
/// hand isn't part of it.
pub fn first_part(from: &EdgePlace, to: &EdgePlace, target: &Creature) -> Option<BodyPart> {
    // From the target's corner, as its parts are. That also keeps the numbers small
    // anywhere on a map.
    let [from, to] = [from, to].map(|place| EdgePlace {
        grip: place.grip - target.movement.position,
        ..*place
    });
    let way: Vec<[Vec2; 2]> = from.way(&to).map(|place| place.ends()).collect();
    let met: Vec<(BodyPart, f32)> = target
        .parts()
        .into_iter()
        .filter_map(|drawn| match drawn {
            Drawn::Part(part) => Some((part.which, first_touch(&way, &part)?)),
            Drawn::Weapon(_) => None,
        })
        .collect();
    let first = met.iter().map(|&(_, at)| at).min_by(f32::total_cmp)?;
    let last_drawn = met.iter().rfind(|&&(_, at)| at <= first + AT_ONCE);
    last_drawn.map(|&(which, _)| which)
}

/// When the edge first touches the part, as a share of the whole way, from 0 to 1.
/// `way` is where its two ends are at each place.
fn first_touch(way: &[[Vec2; 2]], part: &Part) -> Option<f32> {
    // In the part's own axes, where it is an upright box about 0,0.
    let back = Vec2::from_angle(-part.angle);
    let turned = |ends: [Vec2; 2]| ends.map(|end| back.rotate(end - part.centre));
    let pieces = way.len() - 1;
    way.windows(2).enumerate().find_map(|(i, piece)| {
        let t = touch(turned(piece[0]), turned(piece[1]), part.size / 2.0)?;
        Some((i as f32 + t) / pieces as f32)
    })
}

/// The same for a line whose ends go straight, from `from` to `to`, and a box that
/// reaches `half` each way from 0,0. Two shapes that meet do so with a corner of one:
/// an end of the line, or a corner of the box.
fn touch(from: [Vec2; 2], to: [Vec2; 2], half: Vec2) -> Option<f32> {
    if entry(from[0], from[1], half).is_some() {
        return Some(0.0);
    }
    let ends = [0, 1].map(|end| entry(from[end], to[end], half));
    let corners = [
        Vec2::new(-half.x, -half.y),
        Vec2::new(half.x, -half.y),
        half,
        Vec2::new(-half.x, half.y),
    ]
    .map(|corner| pass(from, to, corner));
    let first = ends.into_iter().chain(corners).flatten();
    first.min_by(f32::total_cmp).or_else(|| {
        // Only if rounding lost it above.
        entry(to[0], to[1], half).map(|_| 1.0)
    })
}

/// How much of the way from one point to another, from 0 to 1, comes before the box.
fn entry(from: Vec2, to: Vec2, half: Vec2) -> Option<f32> {
    let way = to - from;
    let (mut enters, mut leaves) = (0.0_f32, 1.0_f32);
    for (from, way, half) in [(from.x, way.x, half.x), (from.y, way.y, half.y)] {
        if way == 0.0 {
            if from.abs() > half {
                return None;
            }
            continue;
        }
        let (a, b) = ((-half - from) / way, (half - from) / way);
        enters = enters.max(a.min(b));
        leaves = leaves.min(a.max(b));
    }
    (enters <= leaves).then_some(enters)
}

/// When a line whose ends go straight first passes over a point, from 0 to 1.
fn pass(from: [Vec2; 2], to: [Vec2; 2], point: Vec2) -> Option<f32> {
    // At `t` one end is at `from[0] + way * t`, and the other `line + change * t`
    // from it. The point is on the line where the cross product of the two is 0.
    let way = to[0] - from[0];
    let line = from[1] - from[0];
    let change = (to[1] - from[1]) - way;
    let gap = point - from[0];
    let a = -change.perp_dot(way);
    let b = change.perp_dot(gap) - line.perp_dot(way);
    let c = line.perp_dot(gap);
    // Neither root loses digits this way. One that isn't there is infinite or NaN,
    // and so in no range.
    let q = -0.5 * (b + (b * b - 4.0 * a * c).sqrt().copysign(b));
    let on_the_line = |t: &f32| {
        let line = line + change * *t;
        let along = (gap - way * *t).dot(line) / line.length_squared();
        (0.0..=1.0).contains(t) && (-SLACK..=1.0 + SLACK).contains(&along)
    };
    [q / a, c / q]
        .into_iter()
        .filter(on_the_line)
        .min_by(f32::total_cmp)
}
