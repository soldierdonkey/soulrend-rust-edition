//! Ledges: catching one, hanging from it and climbing onto it
//! (docs/spec/movement.md#a-ledge). What a creature does with its hold is in `Creature`.

#[cfg(test)]
mod tests;

use std::f32::consts::TAU;

use data::params::MovementParams;
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};

use crate::helper::Vec2Def;
use crate::helper::approach::approach;
use crate::kinematics::Facing;
use crate::rect::Rect;
use crate::scene::SceneMap;

/// The ledge that a creature holds.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Hold {
    /// The corner that the hand is on, in blocks.
    #[serde(with = "Vec2Def")]
    pub edge: Vec2,
    /// On which side of the creature the ledge is.
    pub side: Facing,
    /// `None` while it hangs.
    pub climb: Option<Climb>,
    /// What is left of the hits that it has held on through, in blocks per second,
    /// positive to the right.
    pub push: f32,
    /// For how many ticks the last of them still shakes it. A climb waits until then.
    pub shake: u32,
}

/// A climb under way. It goes to its end by itself.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Climb {
    /// How many of its `ticks` are done.
    pub tick: u32,
    pub ticks: u32,
    /// How far over the ledge it ends, in blocks.
    pub over: f32,
}

/// What a creature on a ledge does, as a state dump prints it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum HoldState {
    Hanging,
    /// `left` is how many ticks it still takes.
    Climbing {
        left: u32,
    },
}

/// So that a creature that has just let go, at the height of the ledge give or take a
/// rounding, doesn't catch it again.
const PASSED: f32 = 0.001;

/// How often a body that shakes swings to and fro.
const SWINGS: f32 = 1.5;

impl Hold {
    /// The ledge that a creature catches as its hitbox goes from `before` to `now` in a
    /// tick: the first whose top passes the height of its hands, within `grab_reach` of
    /// its `side`.
    pub fn find(
        map: &SceneMap,
        before: Rect,
        now: Rect,
        side: Facing,
        params: &MovementParams,
    ) -> Option<Self> {
        let from = before.top() + params.hang;
        let to = now.top() + params.hang;
        let height = i64::from(map.height);
        let on = |row| Self::on(map, row, now, side, params);
        if to > from {
            let first = (from + PASSED).floor() as i64;
            let last = to.floor() as i64;
            (first.saturating_add(1).max(0)..=last.min(height - 1)).find_map(on)
        } else {
            let first = to.ceil() as i64;
            let end = (from - PASSED).ceil() as i64;
            (first.max(0)..end.min(height)).rev().find_map(on)
        }
    }

    /// The ledge whose top is the top of this row, if there is one beside the body, and
    /// room for the body to hang from it.
    fn on(
        map: &SceneMap,
        row: i64,
        body: Rect,
        side: Facing,
        params: &MovementParams,
    ) -> Option<Self> {
        let top = row as f32;
        // The next column that way, and the face of it that the body would be beside.
        let (column, face, gap) = match side {
            Facing::Right => {
                let face = (body.right() - params.skin).ceil();
                (face, face, face - body.right())
            }
            Facing::Left => {
                let face = (body.left() + params.skin).floor();
                (face - 1.0, face, body.left() - face)
            }
        };
        if gap > params.grab_reach {
            return None;
        }
        let tile = |top| Rect::new(column, top, 1.0, 1.0);
        if map.is_clear(tile(top)) || !map.is_clear(tile(top - 1.0)) {
            return None;
        }
        let hold = Self {
            edge: vec2(face, top),
            side,
            climb: None,
            push: 0.0,
            shake: 0,
        };
        let size = vec2(body.w, body.h);
        let hangs = hold.hangs_at(size, params);
        let way = Rect {
            y: hangs.y,
            ..spanning(body.x, hangs.x, body)
        };
        map.is_clear(way.shrunk(params.skin)).then_some(hold)
    }

    /// The hitbox's top-left corner while it hangs: beside the ledge, with its top
    /// `hang` above it.
    pub fn hangs_at(&self, size: Vec2, params: &MovementParams) -> Vec2 {
        let x = match self.side {
            Facing::Right => self.edge.x - size.x,
            Facing::Left => self.edge.x,
        };
        vec2(x, self.edge.y - params.hang)
    }

    /// How far over the ledge a climb can take this body: its whole width, or a block
    /// where there is no more room, as beside the next step of a slope. `None` if it
    /// can't stand up there, or can't get there.
    pub fn room(&self, map: &SceneMap, body: Rect, params: &MovementParams) -> Option<f32> {
        let hangs = self.hangs_at(vec2(body.w, body.h), params);
        let top = self.edge.y - body.h;
        let up = Rect {
            y: top,
            h: hangs.y - top + body.h,
            ..spanning(body.x, hangs.x, body)
        };
        if !map.is_clear(up.shrunk(params.skin)) {
            return None;
        }
        [body.w, body.w.min(1.0)].into_iter().find(|over| {
            let ends = hangs.x + over * self.side.sign();
            let over = Rect {
                y: top,
                ..spanning(hangs.x, ends, body)
            };
            map.is_clear(over.shrunk(params.skin))
        })
    }

    /// How far its body leans in this tick, in radians, clockwise: first the way of the
    /// push, then to and fro, and it is at rest as the shake ends.
    pub fn lean(&self, params: &MovementParams) -> f32 {
        if self.shake == 0 {
            return 0.0;
        }
        let first = params.shake.saturating_sub(1).max(self.shake);
        let left = self.shake as f32 / first as f32;
        params.shake_lean * self.push * left * (SWINGS * TAU * (1.0 - left)).cos()
    }

    pub fn state(&self) -> HoldState {
        self.climb
            .map_or(HoldState::Hanging, |climb| HoldState::Climbing {
                left: climb.ticks.saturating_sub(climb.tick),
            })
    }

    /// Where the hitbox is after this tick. It was at `x` before, and goes to the ledge by
    /// at most `most` blocks if it isn't beside it yet.
    pub fn place(&self, size: Vec2, x: f32, most: f32, params: &MovementParams) -> Vec2 {
        let hangs = self.hangs_at(size, params);
        let beside = approach(x, hangs.x, most);
        let Some(climb) = self.climb else {
            return vec2(beside, hangs.y);
        };
        let top = self.edge.y - size.y;
        let up = climb.ticks_up();
        if climb.tick <= up {
            let left = 1.0 - smooth(climb.tick as f32 / up as f32);
            return vec2(beside, top + (hangs.y - top) * left);
        }
        let t = smooth((climb.tick - up) as f32 / (climb.ticks - up) as f32);
        vec2(hangs.x + climb.over * t * self.side.sign(), top)
    }
}

impl Climb {
    /// One that hasn't begun. It takes at least a tick.
    pub fn new(ticks: u32, over: f32) -> Self {
        let ticks = ticks.max(1);
        Self {
            tick: 0,
            ticks,
            over,
        }
    }

    /// How many of its ticks take the body up beside the ledge. In the others, at least
    /// one, it goes over it.
    pub fn ticks_up(&self) -> u32 {
        self.ticks - self.ticks.div_ceil(3)
    }

    pub fn is_over(&self) -> bool {
        self.tick >= self.ticks
    }
}

/// The body's box, widened to go from one x to the other.
fn spanning(from: f32, to: f32, body: Rect) -> Rect {
    Rect {
        x: from.min(to),
        w: body.w + (to - from).abs(),
        ..body
    }
}

/// From rest to rest, for a `t` from 0 to 1.
fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
