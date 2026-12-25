use data::assets;
use data::items::{HeldWeapon, WeaponType};
use data::moves::MovesetRegistryData;
use data::params::Params;
use glam::Vec2;
use serde::Deserialize;

use crate::combat::{CurrentMove, EdgePlace, asked_for};
use crate::helper::direction::Direction;
use crate::kinematics::{Drawn, Facing, KinematicsData, parts};
use crate::movement::{Movement, Walk};
use crate::player::Actions;
use crate::scene::SceneMap;

/// What every creature has. What only the player has is in `Player`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Creature {
    pub name: String,
    /// What it is asked for this tick.
    pub actions: Actions,
    pub hp: f32,
    pub max_hp: f32,
    pub movement: Movement,
    pub world: usize,
    pub scene: usize,
    pub kinematics: KinematicsData,
    pub facing: Facing,
    pub current_move: Option<CurrentMove>,
}

impl Creature {
    /// With the player's body and its full `hp`. `start` is its hitbox's top-left
    /// corner, in blocks.
    pub fn new(name: &str, start: Vec2, params: &Params) -> Self {
        let friction = params.movement.friction;
        let movement = Movement::new(start.x, start.y, "soulrend:test", friction);
        let kinematics = KinematicsData::new(&movement.kinematics_id);
        let max_hp = params.player.attributes.max_hp;
        Self {
            name: name.to_string(),
            actions: Actions::new(),
            hp: max_hp,
            max_hp,
            movement,
            world: 0,
            scene: 0,
            kinematics,
            facing: Facing::Right,
            current_move: None,
        }
    }

    /// Poses it standing, with the weapon in its hand. A new creature's limbs hang
    /// straight down until its first step, and it can be drawn before that.
    pub fn stand(&mut self) {
        let pose = self.rest_pose();
        self.kinematics.pose.aim(pose, 0);
        self.kinematics
            .update(0.0, self.movement.size.y, self.facing, 0.0);
    }

    /// Puts a weapon in its front hand, or empties it. A body with no arms holds
    /// nothing.
    pub fn hold(&mut self, weapon: Option<HeldWeapon>) {
        self.kinematics.hold_weapon(weapon, self.facing);
    }

    /// One step, by its `actions`: starts a move or goes on with one, moves the
    /// creature, turns it the way it is asked to go, takes it on towards its pose,
    /// puts its limbs there, and notes where a strike has its weapon.
    pub fn update(&mut self, scene_map: &SceneMap, dt: f32, params: &Params) {
        self.next_move();
        let walk = match &self.current_move {
            Some(current) => Walk::InMove(current.schedule().walk(current.tick)),
            None => Walk::Free(match duck_of(&self.movement, &self.actions) {
                Some(_) => params.movement.duck_walk,
                None => 1.0,
            }),
        };
        self.movement
            .update(&self.actions, scene_map, dt, &params.movement, walk, 0.0);
        match &self.current_move {
            Some(current) => {
                if let Some((pose, ticks)) = current.schedule().next_pose(current.tick) {
                    self.kinematics.pose.start(Some(pose), ticks);
                }
            }
            None => {
                self.turn();
                // Asked again, since the step can leave the ground or land.
                let pose = self.rest_pose();
                self.kinematics.pose.aim(pose, params.poses.blend);
            }
        }
        self.kinematics.pose.step();
        // In the air there is no ground to walk along.
        let velocity = if self.movement.is_grounded {
            self.movement.velocity.x
        } else {
            0.0
        };
        self.kinematics
            .update(velocity, self.movement.size.y, self.facing, dt);
        self.sweep();
    }

    /// Notes where its weapon's edge is, in a tick in which a strike needs it.
    fn sweep(&mut self) {
        let current = self.current_move.as_ref();
        if !current.is_some_and(|current| current.schedule().sweeps(current.tick)) {
            return;
        }
        let edge = self.edge();
        if let Some(current) = &mut self.current_move {
            current.swept.extend(edge);
        }
    }

    /// Where the edge of the weapon in its hand is on the map.
    fn edge(&self) -> Option<EdgePlace> {
        self.parts().into_iter().find_map(|drawn| match drawn {
            Drawn::Weapon(held) => {
                let (start, end) = held.weapon.edge;
                let length = held.weapon.length;
                Some(EdgePlace {
                    grip: self.movement.position + held.grip,
                    angle: held.angle,
                    stretch: (start * length, end * length),
                })
            }
            Drawn::Part(_) => None,
        })
    }

    /// Takes `hp`, but never below `least`. One that is lower already stays as it is.
    pub(crate) fn lose_hp(&mut self, damage: f32, least: f32) {
        self.hp = (self.hp - damage).max(least.min(self.hp));
    }

    /// Whether it is in a move that has ticks left. Such a move can't be cancelled.
    pub fn is_in_a_move(&self) -> bool {
        let current = self.current_move.as_ref();
        current.is_some_and(|current| !current.is_over())
    }

    /// The start of a tick: the next tick of the move it is in, or the first of
    /// the one it is asked for.
    fn next_move(&mut self) {
        if self.is_in_a_move() {
            if let Some(current) = &mut self.current_move {
                current.tick += 1;
            }
            return;
        }
        self.current_move = self.new_move();
        if self.current_move.is_some() {
            // The last time until it ends.
            self.turn();
        }
    }

    /// The first tick of the move that its `actions` ask for, if the weapon in its
    /// hand has one.
    fn new_move(&self) -> Option<CurrentMove> {
        let (weapon, moveset) = self.weapon_and_moveset()?;
        let key = asked_for(moveset, &self.actions)?;
        Some(CurrentMove::new(key, weapon.weight_index))
    }

    /// The weapon in its hand, if that has a moveset.
    fn weapon_and_moveset(&self) -> Option<(&WeaponType, &'static MovesetRegistryData)> {
        let weapon = self.kinematics.arm_pairs.first()?.weapon_type()?;
        let key = weapon.moveset.as_ref()?;
        let moveset =
            assets::movesets::get(key).unwrap_or_else(|| data::global_panic!(data movesets key));
        Some((weapon, moveset))
    }

    /// The pose for when it is in no move: the duck, or the stance of the weapon in
    /// its hand. `None` lets the arms hang.
    fn rest_pose(&self) -> Option<&'static str> {
        duck_of(&self.movement, &self.actions).or_else(|| {
            let (_, moveset) = self.weapon_and_moveset()?;
            moveset.stance.as_deref()
        })
    }

    /// Faces the way it is asked to go.
    fn turn(&mut self) {
        match self.actions.direction {
            Direction::Left => self.facing = Facing::Left,
            Direction::Right => self.facing = Facing::Right,
            _ => {}
        }
    }

    /// Whether both are in one world and scene: only then does one matter to the
    /// other.
    pub fn shares_scene(&self, other: &Creature) -> bool {
        (self.world, self.scene) == (other.world, other.scene)
    }

    /// Every part of its body and its weapon where they are now, from back to
    /// front. Drawing and hits read it (docs/spec/kinematics.md#drawing).
    pub fn parts(&self) -> Vec<Drawn<'_>> {
        parts(self)
    }

    /// How it looks `t` of the way, from 0 to 1, from `previous` to `current`,
    /// one tick later. Only for drawing
    /// (docs/spec/kinematics.md#between-two-ticks).
    pub fn between(previous: &Creature, current: &Creature, t: f32) -> Creature {
        let mut shown = current.clone();
        shown.movement.position = previous
            .movement
            .position
            .lerp(current.movement.position, t);
        shown
            .kinematics
            .move_back(&previous.kinematics, current.facing, t);
        shown
    }
}

/// The pose to duck in, if the creature is asked to duck and can: it is on the
/// ground, and its body has one. The hitbox stays as it is
/// (docs/spec/kinematics.md#the-duck).
fn duck_of(movement: &Movement, actions: &Actions) -> Option<&'static str> {
    if !movement.is_grounded || actions.vertical != Direction::Down {
        return None;
    }
    let key = &movement.kinematics_id;
    let body =
        assets::kinematics::get(key).unwrap_or_else(|| data::global_panic!(data kinematics key));
    body.duck.as_deref()
}

#[cfg(test)]
mod tests;
