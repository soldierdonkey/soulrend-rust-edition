//! The body of a creature that has lost its balance: a point at each joint, fixed
//! lengths between them, gravity, and solid tiles that stop the points
//! (docs/spec/combat.md#falls).

#[cfg(test)]
mod tests;

use std::iter;

use data::params::FallParams;
use glam::{Vec2, vec2};
use serde::Deserialize;

use crate::balance::MOST;
use crate::creature::Creature;
use crate::helper::Vec2Def;
use crate::helper::approach::approach;
use crate::helper::sum::sum_in_order;
use crate::kinematics::{
    Bend, BodyPart, Carriage, End, Ends, Facing, Joint, LimbPart, Pose, Segment, Trunk,
    front_and_back, joins_at, shoulder_at,
};
use crate::rect::Rect;
use crate::scene::SceneMap;

// These belong to the method and not to how a fall feels, which is `fall` in the params.

/// How many times a tick the lengths are put right.
const ROUNDS: usize = 8;
/// A point's box is this much smaller on the axis that it doesn't move along, as a
/// creature's is by `movement.skin`. So no point is ever further in a tile than this.
const INSET: f32 = 0.01;
/// That, and what is lost to rounding on a wide map.
const SLACK: f32 = 0.011;
/// Half the size of a point that isn't a joint.
const SMALL: f32 = 0.08;
/// The same, for the tip of a weapon.
const TIP: f32 = 0.1;
const TIP_WEIGHT: f32 = 1.0;
/// Nothing weighs less, so that a file's 0 divides nothing.
const LEAST_WEIGHT: f32 = 0.01;
/// The least part of its length that a limb folds to. Less, and it could come out bent
/// the wrong way.
const FOLDED: f32 = 0.35;
/// How much of its speed each point keeps in a tick.
const KEPT: f32 = 0.95;
/// What moves slower than this has come to rest, in blocks per second.
const STILL: f32 = 1.0;
/// For how many ticks in a row the torso has to be that slow.
const CALM: u32 = 3;
/// How far below a body its ground can be, in blocks.
const REACH: f32 = 2.0;
/// How far beside its hips the place in which it stands up can begin, in blocks. An arm or
/// its head can keep it from going the last bit into a narrow one.
const BESIDE: f32 = 0.6;
/// A torso that leans less than this, either way, isn't lying yet, in radians.
const LYING: f32 = 1.3;
/// One that has come to rest leaning less than this is sitting up. Between the two it can
/// lie on an arm.
const UPRIGHT: f32 = 0.9;
/// One that leans more than this is on its head.
const OVER: f32 = 2.3;

/// The body of a creature that isn't up.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub enum Fallen {
    Limp(Limp),
    /// On its way to a pose, with its hitbox on the way to `to`, its top-left corner.
    GettingUp {
        #[serde(with = "Vec2Def")]
        to: Vec2,
    },
}

/// A body that has let go of its pose. Its points are the state, and the hitbox and the
/// drawn body follow them.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Limp {
    /// In the order of its `Shape`.
    pub points: Vec<Point>,
    /// The way it goes over. If something holds it up there, it turns round.
    pub topples: Facing,
    /// It hasn't had its first step.
    pub is_new: bool,
    /// Something of it touched the ground in the last step. Its weapon counts too: a body
    /// can hang from one.
    pub is_grounded: bool,
    /// In how many steps something did, since the start or the last hit.
    pub touched: u32,
    /// For how many steps in a row the torso has hardly moved, on the ground.
    pub calm: u32,
    /// It crawled in the last step.
    pub crawls: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct Point {
    #[serde(with = "Vec2Def")]
    pub at: Vec2, // On the map, in blocks
    #[serde(with = "Vec2Def")]
    pub velocity: Vec2,
}

/// What the points of a body are and how they hang together, from its files and what it
/// holds. It isn't state: it is worked out again for each step.
///
/// The first points are the trunk, which keeps its shape: the middle of the hips, the
/// torso's outline, the head, and the shoulder of each limb that isn't a leg. Then come
/// the knee or elbow and the foot or hand of each limb, and then the tip of each weapon.
#[derive(Debug, Clone)]
pub struct Shape {
    facing: Facing,
    hitbox: Vec2,
    /// Of the trunk's points, from the middle of the hips, as the body stands.
    trunk: Vec<Vec2>,
    outline: usize, // How many points come after the hips for the torso
    head: Option<usize>,
    limbs: Vec<Bones>,
    /// The two arms of each pair, as places in `limbs`.
    pairs: Vec<(usize, usize)>,
    weapons: Vec<Held>,
    /// Half the size of each point, and its weight.
    sizes: Vec<f32>,
    weights: Vec<f32>,
    /// The middle of the hips in the hitbox, as the body stands.
    hips: Vec2,
    /// The places in `limbs` of the front and the back foot and hand that a pose has.
    feet: (Option<usize>, Option<usize>),
    hands: (Option<usize>, Option<usize>),
}

/// One limb. All but the lengths are places among the points.
#[derive(Debug, Clone, Copy)]
struct Bones {
    root: usize,
    /// From the root to the hip or shoulder, along the map's axes. A pose doesn't turn
    /// the hips with the torso either.
    offset: Vec2,
    /// Where the root is drawn, from the middle of the hips, as the body stands. In a turn
    /// that is nearer the middle than the point is.
    seen: Vec2,
    bend: usize,
    end: usize,
    upper: f32,
    lower: f32,
    side: Bend,
    /// How far below its hip a foot stands. 0 for a hand.
    rest: f32,
}

/// A weapon: from the hand to its tip.
#[derive(Debug, Clone, Copy)]
struct Held {
    hand: usize,
    tip: usize,
    length: f32,
}

/// Where a limp body has its hitbox, and how it is drawn there.
#[derive(Debug, Clone, PartialEq)]
pub struct Laid {
    /// The hitbox's top-left corner.
    pub position: Vec2,
    /// Of the body as a whole.
    pub velocity: Vec2,
    pub pose: Pose,
    /// Each limb's hand or foot, from its hip or shoulder.
    pub ends: Vec<Vec2>,
}

/// Where a creature can stand up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub at: Vec2, // The hitbox's top-left corner
    pub is_grounded: bool,
}

impl Shape {
    pub fn of(creature: &Creature) -> Self {
        let kinematics = &creature.kinematics;
        let (hitbox, facing) = (creature.movement.size, creature.facing);
        let from_files = Trunk::of(creature);
        let hips = from_files.pivot;
        let legs = &kinematics.leg_set.legs;
        let half = |segment: &Segment| segment.blueprint().weight / 2.0;
        let whole = |joint: &Joint| joint.blueprint().weight;

        let thighs = legs.iter().map(|leg| half(&leg.upper)).sum();
        let mut trunk = vec![(Vec2::ZERO, SMALL, thighs)];
        // The torso's corners and the middles of its sides, just inside its edges.
        let reach = (from_files.size / 2.0 - SMALL).max(Vec2::ZERO);
        let edges = (-1..=1).flat_map(|y| (-1..=1).map(move |x| (x, y)));
        let edges: Vec<_> = edges.filter(|edge| *edge != (0, 0)).collect();
        let outline = edges.len();
        for (x, y) in edges {
            let at = from_files.centre - hips + reach * vec2(x as f32, y as f32);
            trunk.push((at, SMALL, from_files.torso.weight / outline as f32));
        }
        let head = from_files.head.map(|(head, centre)| {
            let half = head.width.min(head.height) / 2.0;
            trunk.push((centre - hips, half, head.weight));
            trunk.len() - 1
        });
        let shoulders = trunk.len();
        for limb in kinematics.limbs().skip(legs.len()) {
            let at = joins_at(limb, hitbox) - hips;
            trunk.push((at, SMALL, half(&limb.upper)));
        }

        let mut sizes: Vec<f32> = trunk.iter().map(|(_, half, _)| *half).collect();
        let mut weights: Vec<f32> = trunk.iter().map(|(.., weight)| *weight).collect();
        let mut limbs = Vec::new();
        let arms = legs.len()..legs.len() + 2 * kinematics.arm_pairs.len();
        let out = kinematics.shoulders_out(facing);
        for (i, limb) in kinematics.limbs().enumerate() {
            let is_leg = i < legs.len();
            let bend = sizes.len();
            for joint in [&limb.bend, &limb.connection] {
                sizes.push(joint.blueprint().width / 2.0);
            }
            weights.push(whole(&limb.bend) + half(&limb.upper) + half(&limb.lower));
            weights.push(whole(&limb.connection) + half(&limb.lower));
            let (root, offset, side, rest) = if is_leg {
                let offset = joins_at(limb, hitbox) - hips;
                (0, offset, facing.knee(), limb.standing_drop(hitbox.y))
            } else {
                let shoulder = shoulders + i - legs.len();
                (shoulder, Vec2::ZERO, facing.elbow(), 0.0)
            };
            limbs.push(Bones {
                root,
                offset,
                seen: if arms.contains(&i) {
                    shoulder_at(limb, hitbox, out) - hips
                } else {
                    trunk[root].0
                },
                bend,
                end: bend + 1,
                upper: limb.upper.length(),
                lower: limb.lower.length(),
                side,
                rest,
            });
        }

        let mut weapons = Vec::new();
        let mut pairs = Vec::new();
        let mut hands = (None, None);
        for (i, pair) in kinematics.arm_pairs.iter().enumerate() {
            let first = legs.len() + 2 * i;
            pairs.push((first, first + 1));
            let (front, back) = if pair.front_is_first(facing) {
                (first, first + 1)
            } else {
                (first + 1, first)
            };
            // A pose places the hands of the first pair.
            if i == 0 {
                hands = (Some(front), Some(back));
            }
            if let Some(weapon) = pair.weapon_type() {
                weapons.push(Held {
                    hand: limbs[front].end,
                    tip: sizes.len(),
                    length: weapon.length,
                });
                sizes.push(TIP);
                weights.push(TIP_WEIGHT);
            }
        }
        for weight in &mut weights {
            *weight = weight.max(LEAST_WEIGHT);
        }
        Self {
            facing,
            hitbox,
            trunk: trunk.into_iter().map(|(at, ..)| at).collect(),
            outline,
            head,
            limbs,
            pairs,
            weapons,
            sizes,
            weights,
            hips,
            feet: front_and_back(legs, facing),
            hands,
        }
    }

    /// The points that a hit on a part pushes once more than the others.
    fn points_of(&self, part: BodyPart) -> Vec<usize> {
        match part {
            BodyPart::Torso => (1..=self.outline).collect(),
            BodyPart::Head => self.head.into_iter().collect(),
            BodyPart::Limb(i, part) => match (self.limbs.get(i), part) {
                (None, _) => Vec::new(),
                (Some(limb), LimbPart::Upper | LimbPart::Bend) => vec![limb.bend],
                (Some(limb), LimbPart::Lower) => vec![limb.bend, limb.end],
                (Some(limb), LimbPart::Connection) => vec![limb.end],
            },
        }
    }

    fn is_of_the_trunk(&self, point: usize) -> bool {
        point < self.trunk.len()
    }

    /// All but the tips of its weapons.
    fn is_of_the_body(&self, point: usize) -> bool {
        self.weapons.iter().all(|weapon| weapon.tip != point)
    }

    /// Where the middle of the hips is and how far the trunk leans, clockwise: the best
    /// fit to these points, by their weights.
    fn frame(&self, places: &[Vec2]) -> (Vec2, f32) {
        let trunk = || self.trunk.iter().zip(places).zip(&self.weights);
        let whole: f32 = trunk().map(|(_, weight)| weight).sum();
        let mut middle = Vec2::ZERO; // As the body stands
        let mut now = Vec2::ZERO;
        for ((standing, place), weight) in trunk() {
            middle += *standing * *weight / whole;
            now += *place * *weight / whole;
        }
        let (mut along, mut across) = (0.0, 0.0);
        for ((standing, place), weight) in trunk() {
            let (from, to) = (*standing - middle, *place - now);
            along += weight * from.dot(to);
            across += weight * from.perp_dot(to);
        }
        let lean = across.atan2(along);
        (now - Vec2::from_angle(lean).rotate(middle), lean)
    }

    /// Puts the trunk back in shape.
    fn straighten(&self, places: &mut [Vec2]) {
        let (hips, lean) = self.frame(places);
        let turn = Vec2::from_angle(lean);
        for (place, standing) in places.iter_mut().zip(&self.trunk) {
            *place = hips + turn.rotate(*standing);
        }
    }

    /// Moves two points along the line between them, each by its weight, until the
    /// second is `length` from where the first has it. With `at_least` only if it is
    /// nearer.
    fn link(&self, places: &mut [Vec2], link: Link) {
        let Link {
            from,
            offset,
            to,
            length,
            at_least,
        } = link;
        let mut way = places[to] - places[from] - offset;
        let mut distance = way.length();
        if distance < 1e-6 {
            // No way is as good as another. Down is where a limb hangs.
            (way, distance) = (vec2(0.0, 1e-6), 1e-6);
        }
        if at_least && distance >= length {
            return;
        }
        let [first, second] = [from, to].map(|point| 1.0 / self.weights[point]);
        let step = way * ((distance - length) / distance / (first + second));
        places[from] += step * first;
        places[to] -= step * second;
    }

    /// Puts a knee or elbow that is on the wrong side of its limb back on the line from
    /// the hip or shoulder to the foot or hand.
    fn unbend(&self, places: &mut [Vec2], limb: &Bones) {
        let from = places[limb.root] + limb.offset;
        let way = places[limb.end] - from;
        let Some(along) = way.try_normalize() else {
            return;
        };
        let side = match limb.side {
            Bend::Right => vec2(along.y, -along.x),
            Bend::Left => vec2(-along.y, along.x),
        };
        let beyond = (places[limb.bend] - from).dot(side);
        if beyond >= 0.0 {
            return;
        }
        let [root, bend, end] =
            [limb.root, limb.bend, limb.end].map(|point| 1.0 / self.weights[point]);
        // The line goes half as far as the mean of its two ends.
        let step = side * (-beyond / (bend + (root + end) / 4.0));
        places[limb.bend] += step * bend;
        places[limb.root] -= step * root / 2.0;
        places[limb.end] -= step * end / 2.0;
    }
}

/// One length to keep, between two places among the points.
struct Link {
    from: usize,
    offset: Vec2,
    to: usize,
    length: f32,
    at_least: bool,
}

impl Limp {
    /// As the creature is posed now, with each point at `velocity`. `clear` is the
    /// top-left corner of a place for its hitbox with no tile in it. A pose can have a
    /// hand or a weapon in a wall, so each point is swept to its place: the trunk's from
    /// in there, and each joint from the one before it.
    pub fn new(
        creature: &Creature,
        shape: &Shape,
        map: &SceneMap,
        velocity: Vec2,
        clear: Vec2,
    ) -> Self {
        let kinematics = &creature.kinematics;
        let carriage = Carriage::of(creature, shape.hips);
        let hips = creature.movement.position + shape.hips + carriage.drop;
        let turn = Vec2::from_angle(carriage.lean);
        // Well inside the hitbox, for a point of this size.
        let start = |half: f32| {
            let edge = Vec2::splat(half + 0.1);
            hips.max(clear + edge).min(clear + shape.hitbox - edge)
        };
        let mut points: Vec<Vec2> = Vec::with_capacity(shape.sizes.len());
        for (standing, half) in shape.trunk.iter().zip(&shape.sizes) {
            let place = hips + turn.rotate(*standing);
            points.push(sweep(map, start(*half), *half, place).0);
        }
        let hang = |points: &mut Vec<Vec2>, from: usize, to: Vec2| {
            let half = shape.sizes[points.len()];
            let from = points[from];
            // Well under `INSET`: a box further in a tile is swept out on its wrong side.
            let is_clear = map.is_clear(square(from, half - INSET / 2.0));
            let from = if is_clear { from } else { start(half) };
            points.push(sweep(map, from, half, to).0);
        };
        for (limb, bones) in kinematics.limbs().zip(&shape.limbs) {
            // Where the pose has it, and not where a wall let the root go.
            let from = hips + bones.offset + turn.rotate(bones.seen);
            hang(&mut points, bones.root, limb.upper.end(from));
            hang(&mut points, bones.bend, from + limb.end());
        }
        let weapon_angle = kinematics.held().weapon * shape.facing.sign();
        for weapon in &shape.weapons {
            let way = Vec2::from_angle(weapon_angle).rotate(vec2(0.0, weapon.length));
            let hand = points[weapon.hand];
            hang(&mut points, weapon.hand, hand + way);
        }

        let way = |side: f32| {
            if side < -0.01 {
                Some(Facing::Left)
            } else if side > 0.01 {
                Some(Facing::Right)
            } else {
                None
            }
        };
        Self {
            points: points
                .into_iter()
                .map(|at| Point { at, velocity })
                .collect(),
            topples: way(velocity.x)
                .or(way(carriage.lean))
                .unwrap_or(shape.facing.other()),
            is_new: true,
            is_grounded: false,
            touched: 0,
            calm: 0,
            crawls: false,
        }
    }

    /// The hits of one tick, each a part and a push to the right, in blocks per second:
    /// `all` pushes every point, and each hit the points of its part once more. The body
    /// has to come to rest again.
    pub fn hit(&mut self, shape: &Shape, all: f32, hits: &[(BodyPart, f32)]) {
        let mut pushes = vec![vec![all]; self.points.len()];
        for (part, push) in hits {
            for point in shape.points_of(*part) {
                pushes[point].push(*push);
            }
        }
        for (point, pushes) in self.points.iter_mut().zip(pushes) {
            let push = sum_in_order(pushes.into_iter().map(|push| push.clamp(-MOST, MOST)));
            point.velocity.x += push;
        }
        self.touched = 0;
        self.calm = 0;
        self.crawls = false;
    }

    /// Each arm of a pair takes the other's place, from the elbow down. So a body that turns
    /// round on the ground keeps its front hand where it is.
    pub fn swap_arms(&mut self, shape: &Shape) {
        for (first, second) in &shape.pairs {
            let [first, second] = [first, second].map(|limb| &shape.limbs[*limb]);
            self.points.swap(first.bend, second.bend);
            self.points.swap(first.end, second.end);
        }
    }

    /// Its torso has come to rest on the ground, or it has been on the ground for so
    /// long that it counts as at rest. One that crawls there has lain already.
    pub fn lies(&self, params: &FallParams) -> bool {
        self.is_grounded && (self.crawls || self.calm >= CALM || self.touched >= params.settle)
    }

    /// Whether a place in the air will do. One that crawls over an edge falls, and gets up
    /// below, unless something holds it there.
    pub fn lets_go(&self, params: &FallParams) -> bool {
        let speed = self.points[0].velocity.length();
        !self.crawls || speed <= params.crawl_speed.abs() / 4.0
    }

    /// One tick. `gravity` is in blocks per second, each second. With a `crawl` the trunk goes
    /// that way at a steady speed, and drags the limbs along.
    pub fn step(
        &mut self,
        shape: &Shape,
        map: &SceneMap,
        gravity: f32,
        dt: f32,
        params: &FallParams,
        crawl: Option<Facing>,
    ) {
        let is_still = self.points.iter().all(|point| point.velocity == Vec2::ZERO);
        if is_still && self.lies(params) && crawl.is_none() {
            return;
        }
        if let Some(way) = crawl {
            for point in &mut self.points[..shape.trunk.len()] {
                point.velocity.x = way.sign() * params.crawl_speed;
            }
        }
        if self.is_grounded {
            self.topple(shape, params.topple * dt);
        }

        let before: Vec<Vec2> = self.points.iter().map(|point| point.at).collect();
        // Where each point is after the last sweep, and where the lengths would have it.
        let mut places = before.clone();
        let falls = vec2(0.0, gravity * dt);
        let mut wanted: Vec<Vec2> = self
            .points
            .iter()
            .map(|point| point.at + within(point.velocity + falls) * dt)
            .collect();
        let mut on_ground = vec![false; places.len()];
        let mut go = |places: &mut [Vec2], wanted: &mut [Vec2]| {
            for (i, half) in shape.sizes.iter().enumerate() {
                let (place, landed) = sweep(map, places[i], *half, wanted[i]);
                places[i] = place;
                wanted[i] = place;
                on_ground[i] |= landed;
            }
        };
        go(&mut places, &mut wanted);
        for _ in 0..ROUNDS {
            for limb in &shape.limbs {
                for link in limb.links() {
                    shape.link(&mut wanted, link);
                }
                shape.unbend(&mut wanted, limb);
            }
            for weapon in &shape.weapons {
                let link = Link {
                    from: weapon.hand,
                    offset: Vec2::ZERO,
                    to: weapon.tip,
                    length: weapon.length,
                    at_least: false,
                };
                shape.link(&mut wanted, link);
            }
            shape.straighten(&mut wanted);
            go(&mut places, &mut wanted);
        }

        self.is_grounded = on_ground.contains(&true);
        let trunk_on_ground = (0..shape.trunk.len()).any(|i| on_ground[i]);
        let mut fastest = 0.0_f32;
        let mut fastest_of_trunk = 0.0_f32;
        for (i, point) in self.points.iter_mut().enumerate() {
            let is_of_the_trunk = shape.is_of_the_trunk(i);
            let mut velocity = (places[i] - before[i]) / dt;
            fastest = fastest.max(velocity.length());
            if is_of_the_trunk {
                fastest_of_trunk = fastest_of_trunk.max(velocity.length());
            }
            // One that a wall held away from its limb as the fall began isn't shot back.
            let change = (velocity - point.velocity).abs().max_element();
            if self.is_new && change > 2.0 {
                velocity = point.velocity;
            }
            // A trunk that crawls doesn't slide.
            let crawls = is_of_the_trunk && crawl.is_some();
            if on_ground[i] && !crawls {
                velocity.x = approach(velocity.x, 0.0, params.friction * dt);
            }
            let drags = if is_of_the_trunk {
                trunk_on_ground && !crawls
            } else {
                on_ground[i]
            };
            let kept = if drags { 1.0 - params.drag } else { 1.0 };
            point.at = places[i];
            point.velocity = within(velocity * KEPT * kept);
        }
        self.is_new = false;

        if self.is_grounded {
            self.touched += 1;
        }
        self.calm = if self.is_grounded && fastest_of_trunk < STILL {
            self.calm + 1
        } else {
            0
        };
        self.crawls = crawl.is_some();
        if self.crawls {
            // It settles anew once it stops, and once it has fallen over an edge.
            self.touched = 0;
            self.calm = 0;
        }
        // Something holds it up on this side, such as a step.
        let (_, lean) = shape.frame(&places);
        if self.calm >= CALM && lean.abs() < UPRIGHT {
            self.topples = self.topples.other();
            self.calm = 0;
        }
        let has_settled = self.touched >= params.settle.saturating_mul(2);
        if self.lies(params) && (fastest < STILL || has_settled) {
            for point in &mut self.points {
                point.velocity = Vec2::ZERO;
            }
        }
    }

    /// Turns a torso that isn't lying over, by a speed in radians per second, so that
    /// none comes to rest sitting up or on its head.
    fn topple(&mut self, shape: &Shape, speed: f32) {
        let (hips, lean) = shape.frame(&self.places());
        let way = if lean.abs() < LYING {
            self.topples.sign()
        } else if lean.abs() < OVER {
            return;
        } else {
            -lean.signum()
        };
        for point in &mut self.points[..shape.trunk.len()] {
            point.velocity += (point.at - hips).perp() * way * speed;
        }
    }

    /// The nearest place for its hitbox with no tile in it, and with the middle of the hips
    /// in it or just beside it, so that no wall is between the two. It is on the ground
    /// under the body. Where there is none, as for one that hangs from a ledge by an arm, it
    /// can be in the air. `None` if there is no room. `skin` is `movement.skin` in the
    /// params: ground that is under less of the hitbox doesn't hold it.
    pub fn place_to_stand(&self, shape: &Shape, map: &SceneMap, skin: f32) -> Option<Place> {
        let (hips, _) = shape.frame(&self.places());
        let size = shape.hitbox;
        let is_over_ground = |x: f32, y: f32, height: f32| {
            let under = Rect::new(x + skin, y, size.x - 2.0 * skin, height);
            !map.is_clear(under)
        };
        // The top row of the ground under a hitbox whose left side is at `x`.
        let rows = hips.y.ceil() as i32..=(self.lowest(shape) + REACH).floor() as i32;
        let ground_at = |x: f32| {
            let mut rows = rows.clone().map(|row| row as f32);
            rows.find(|row| is_over_ground(x, *row, 1.0))
        };
        let mut places = Vec::new(); // Each with whether it is in the air
        for x in near(hips.x, shape.hips.x, size.x) {
            let on_ground = ground_at(x).map(|row| (vec2(x, row - size.y), false));
            places.extend(on_ground);
            let heights = near(hips.y, shape.hips.y, size.y);
            places.extend(heights.map(|y| (vec2(x, y), true)));
        }
        let beside = vec2(BESIDE, 0.0);
        places
            .into_iter()
            .filter(|(at, _)| {
                hips.cmpge(*at - beside).all()
                    && hips.cmple(*at + size + beside).all()
                    && map.is_clear(narrowed(Rect::new(at.x, at.y, size.x, size.y)))
            })
            // One on the ground before any in the air.
            .map(|(at, is_in_the_air)| {
                let way = (at + shape.hips - hips).abs();
                let height = if is_in_the_air { way.y } else { 0.0 };
                (is_in_the_air, way.x + height, at)
            })
            .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .map(|(.., at)| Place {
                at,
                // One in the air can be flush with ground that is further down.
                is_grounded: is_over_ground(at.x, at.y + size.y, 0.001),
            })
    }

    /// The way to the nearest column of tiles, from that of its hips, in which its hitbox
    /// can stand. Of two as near, the way it faces. `None` if a tile or the map's end comes
    /// first on both sides.
    pub fn way_out(&self, shape: &Shape, map: &SceneMap) -> Option<Facing> {
        // A point is never in a tile.
        let hips = self.points[0].at;
        let (ahead, behind) = (shape.facing, shape.facing.other());
        let columns = |way| columns_to_room(map, hips, shape.hitbox, way);
        match (columns(ahead), columns(behind)) {
            (Some(near), Some(far)) if far < near => Some(behind),
            (Some(_), _) => Some(ahead),
            (None, Some(_)) => Some(behind),
            (None, None) => None,
        }
    }

    fn places(&self) -> Vec<Vec2> {
        self.points.iter().map(|point| point.at).collect()
    }

    /// The lowest place of the body, without its weapons.
    fn lowest(&self, shape: &Shape) -> f32 {
        let points = self.points.iter().zip(&shape.sizes).enumerate();
        points
            .filter(|(i, _)| shape.is_of_the_body(*i))
            .map(|(_, (point, half))| point.at.y + half)
            .fold(f32::NEG_INFINITY, f32::max)
    }

    /// The hitbox has the middle of the hips where a standing body does, and its bottom
    /// at the lowest place of this one.
    pub fn laid(&self, shape: &Shape) -> Laid {
        let places = self.places();
        let (hips, lean) = shape.frame(&places);
        let position = vec2(hips.x - shape.hips.x, self.lowest(shape) - shape.hitbox.y);
        let drop = hips.y - position.y - shape.hips.y;
        let turn = Vec2::from_angle(lean);
        let ends: Vec<Vec2> = shape
            .limbs
            .iter()
            .map(|limb| {
                let from = hips + turn.rotate(limb.seen) + limb.offset;
                places[limb.end] - from
            })
            .collect();
        let held = |limb: Option<usize>, drop: f32| {
            limb.map_or(End::FREE, |i| {
                let own = vec2(0.0, shape.limbs[i].rest - drop);
                End::at(ends[i] - own, shape.facing)
            })
        };
        let sign = shape.facing.sign();
        let weapon = shape.weapons.first().map(|weapon| {
            let way = places[weapon.tip] - places[weapon.hand];
            (-way.x).atan2(way.y) * sign
        });

        let mut velocity = Vec2::ZERO;
        let mut whole = 0.0;
        for (i, point) in self.points.iter().enumerate() {
            if shape.is_of_the_body(i) {
                velocity += point.velocity * shape.weights[i];
                whole += shape.weights[i];
            }
        }
        Laid {
            position,
            velocity: velocity / whole,
            pose: Pose {
                hips: drop,
                lean: lean * sign,
                hands: Ends {
                    front: held(shape.hands.0, 0.0),
                    back: held(shape.hands.1, 0.0),
                },
                weapon: weapon.unwrap_or(Pose::NONE.weapon),
                feet: Ends {
                    front: held(shape.feet.0, drop),
                    back: held(shape.feet.1, drop),
                },
            },
            ends,
        }
    }
}

impl Bones {
    /// Its two lengths, and the least that it folds to.
    fn links(&self) -> [Link; 3] {
        let link = |from, offset, to, length, at_least| Link {
            from,
            offset,
            to,
            length,
            at_least,
        };
        let folded = (self.upper + self.lower) * FOLDED;
        [
            link(self.root, self.offset, self.bend, self.upper, false),
            link(self.bend, Vec2::ZERO, self.end, self.lower, false),
            link(self.root, self.offset, self.end, folded, true),
        ]
    }
}

/// How many columns a body crawls from a place until a hitbox of this size can stand on the
/// ground. It goes down each drop on its way, and up no step. As it lies it is about as high
/// as its hitbox is wide, and goes through no gap lower than that.
fn columns_to_room(map: &SceneMap, from: Vec2, size: Vec2, way: Facing) -> Option<i32> {
    let height = size.x.ceil() as i32;
    let is_open = |x: i32, y: i32| map.is_clear(Rect::new(x as f32, y as f32, 1.0, 1.0));
    let mut row = from.y.floor() as i32;
    let start = from.x.floor() as i32;
    for columns in 0..map.width as i32 {
        let x = start + columns * way.sign() as i32;
        let rows = if columns == 0 {
            row..=row
        } else {
            row + 1 - height..=row
        };
        if !rows.clone().all(|y| is_open(x, y)) {
            return None;
        }
        while is_open(x, row + 1) {
            row += 1;
            // There are no tiles past the map's ends either.
            if row >= map.height as i32 {
                return None;
            }
        }
        // Flush with either side of the column.
        let has_room = [x as f32, x as f32 + 1.0 - size.x].map(|left| {
            let top = (row + 1) as f32 - size.y;
            map.is_clear(narrowed(Rect::new(left, top, size.x, size.y)))
        });
        if has_room.contains(&true) {
            return Some(columns);
        }
    }
    None
}

/// On one axis, where the low edge of a hitbox can be: with the hips where they are, or
/// flush with the edge of a tile near them. `own` is how far in it a standing body has its
/// hips.
fn near(hips: f32, own: f32, size: f32) -> impl Iterator<Item = f32> {
    let tiles = (hips - size).floor() as i32..=(hips + size).ceil() as i32;
    let flush = tiles.flat_map(move |tile| [tile as f32, tile as f32 - size]);
    iter::once(hips - own).chain(flush)
}

/// No faster than a block in a tick.
fn within(velocity: Vec2) -> Vec2 {
    velocity.clamp_length_max(MOST)
}

/// The box of a point, by half its size.
fn square(at: Vec2, half: f32) -> Rect {
    let half = half.max(0.0);
    Rect::new(at.x - half, at.y - half, half * 2.0, half * 2.0)
}

/// A box that can touch tiles, and be in one by as much as a point can.
fn narrowed(bounds: Rect) -> Rect {
    Rect::new(
        bounds.x + SLACK,
        bounds.y + SLACK,
        bounds.w - 2.0 * SLACK,
        bounds.h - 2.0 * SLACK,
    )
}

/// Moves a point's box from one place towards another, and stops it at the tiles in its
/// way. Gives where it is then, and whether it came down on one. If it was clear of them,
/// it still is, but for `INSET`.
fn sweep(map: &SceneMap, from: Vec2, half: f32, to: Vec2) -> (Vec2, bool) {
    let way = to - from;
    let (low, high) = (from.min(to) - half, from.max(to) + half);
    if map.is_clear(Rect::new(low.x, low.y, high.x - low.x, high.y - low.y)) {
        return (to, false);
    }
    // So short that a box can't get past the middle of a tile in one.
    let steps = (way.abs().max_element() / 0.5).ceil().max(1.0);
    let mut landed = false;
    let mut bounds = square(from, half);
    for _ in 0..steps as u32 {
        for checking_x in [true, false] {
            let before = bounds;
            let mut velocity = way / steps;
            if checking_x {
                bounds.x += velocity.x;
            } else {
                bounds.y += velocity.y;
            }
            let landed = Some(&mut landed);
            map.handle_collisions(
                &mut bounds,
                before,
                &mut velocity,
                checking_x,
                landed,
                INSET,
            );
        }
    }
    (vec2(bounds.x + half, bounds.y + half), landed)
}
