use data::assets;
use data::items::{HeldWeapon, WeaponType};
use data::kinematics::KinematicsRegistryData;
use data::moves::MovesetRegistryData;
use data::params::Params;
use glam::Vec2;
use serde::Deserialize;

use crate::balance::{Balance, BalanceState, Now, Stability, within};
use crate::climb::{Climb, Hold};
use crate::combat::{CurrentMove, EdgePlace, asked_for};
use crate::fall::{Fallen, Limp, Shape};
use crate::helper::direction::Direction;
use crate::helper::sum::sum_in_order;
use crate::kinematics::{
    BodyPart, Carriage, Drawn, End, Facing, KinematicsData, Trunk, Turn, parts, shoulder_at,
};
use crate::movement::{Movement, Walk};
use crate::player::Actions;
use crate::rect::Rect;
use crate::scene::SceneMap;

/// What every creature has. What only the player has is in `Player`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Creature {
    pub name: String,
    /// What it is asked for this tick.
    pub actions: Actions,
    pub hp: f32,
    pub max_hp: f32,
    /// What swings and parries take (docs/spec/combat.md#stamina).
    pub stamina: f32,
    pub max_stamina: f32,
    /// How many ticks it still takes until stamina comes back.
    pub stamina_pause: u32,
    /// It was asked for a move in its last tick, and had no stamina left for it.
    pub is_refused: bool,
    pub movement: Movement,
    pub world: usize,
    pub scene: usize,
    pub kinematics: KinematicsData,
    pub facing: Facing,
    pub current_move: Option<CurrentMove>,
    pub balance: Balance,
    /// Its body while it is down (docs/spec/combat.md#falls).
    pub fallen: Option<Fallen>,
    /// The ledge that it hangs from or climbs (docs/spec/movement.md#a-ledge).
    pub hold: Option<Hold>,
    /// A hit made it let go of a ledge. It catches none until `grab` is let go or it lands.
    pub thrown_off: bool,
}

impl Creature {
    /// With the player's body, and its full `hp` and stamina. `start` is its hitbox's top-left
    /// corner, in blocks.
    pub fn new(name: &str, start: Vec2, params: &Params) -> Self {
        let friction = params.movement.friction;
        let movement = Movement::new(start.x, start.y, "soulrend:test", friction);
        let kinematics = KinematicsData::new(&movement.kinematics_id);
        let max_hp = params.player.attributes.max_hp;
        let max_stamina = params.player.attributes.max_stamina;
        Self {
            name: name.to_string(),
            actions: Actions::new(),
            hp: max_hp,
            max_hp,
            stamina: max_stamina,
            max_stamina,
            stamina_pause: 0,
            is_refused: false,
            movement,
            world: 0,
            scene: 0,
            kinematics,
            facing: Facing::Right,
            current_move: None,
            balance: Balance::default(),
            fallen: None,
            hold: None,
            thrown_off: false,
        }
    }

    /// Poses it standing, with the weapon in its hand. A new creature's limbs hang
    /// straight down until its first step, and it can be drawn before that.
    pub fn stand(&mut self) {
        let pose = self.rest_pose();
        self.face(self.facing);
        self.kinematics.pose.aim(pose, 0);
        self.kinematics
            .update(0.0, self.movement.size.y, self.facing, 0.0);
    }

    /// Faces this way at once, with its whole body. Play turns it by `actions`, and its body
    /// follows (docs/spec/kinematics.md#the-turn).
    pub fn face(&mut self, facing: Facing) {
        self.facing = facing;
        self.kinematics.turn = Turn::new(facing);
    }

    /// Puts a weapon in its front hand, or empties it. A body with no arms holds
    /// nothing.
    pub fn hold(&mut self, weapon: Option<HeldWeapon>) {
        self.kinematics.hold_weapon(weapon, self.facing);
    }

    /// One step, by its `actions`: starts a move or goes on with one, moves the
    /// creature by its walk and by its push, turns it the way it is asked to go, takes
    /// it on towards its pose, puts its limbs there, and notes where a strike has its
    /// weapon. One that has lost its balance does nothing that it is asked for, and one
    /// that is down goes where its body does.
    pub fn update(&mut self, scene_map: &SceneMap, dt: f32, params: &Params) {
        self.is_refused = false;
        if self.balance.is_down() {
            self.stay_down(scene_map, dt, params);
            return;
        }
        let mut jumps_away = false;
        if let Some(hold) = self.hold.take()
            && (hold.climb.is_some() || self.actions.grab)
        {
            jumps_away = self.jumps_away(&hold);
            if !jumps_away {
                self.hold_on(hold, scene_map, dt, params);
                return;
            }
            let away = hold.side.other().sign() * params.movement.ledge_jump_away;
            self.movement.velocity = Vec2::new(away, params.movement.ledge_jump_speed);
        }
        let before = self.movement.hitbox();
        if self.balance.can_act() {
            self.next_move();
        } else {
            // Only now, so that what it hit in its last tick still showed.
            self.current_move = None;
        }
        self.go(scene_map, dt, params);
        if jumps_away {
            // The press is used up, and doesn't count again on landing.
            self.movement.press_left = 0;
        }
        if self.fallen.is_some() {
            // At once, so it neither strikes nor parries in this tick. The body takes its
            // first step in the next.
            self.current_move = None;
            return;
        }
        match &self.current_move {
            Some(current) => {
                if let Some((pose, ticks)) = current.schedule().next_pose(current.tick) {
                    self.kinematics.pose.start(Some(pose), ticks);
                }
            }
            None => {
                if self.balance.can_act() {
                    self.turn();
                }
                self.catch_ledge(scene_map, before, params);
                // Asked again, since the step can leave the ground or land.
                let pose = self.rest_pose();
                self.kinematics.pose.aim(pose, params.poses.blend);
            }
        }
        self.kinematics.turn.step(self.facing, params.poses.turn);
        self.kinematics.pose.step();
        let hand = self.reach_for_ledge();
        // In the air there is no ground to walk along.
        let mut velocity = 0.0;
        if self.movement.is_grounded {
            velocity = self.movement.velocity.x;
            if !self.balance.can_act() {
                // As many steps as it needs, where one step would have caught it.
                velocity += self.balance.push;
            }
        }
        self.kinematics
            .update(velocity, self.movement.size.y, self.facing, dt);
        self.keep_hand_on_ledge(hand);
        self.sweep();
    }

    /// Moves it by its walk and its push, and shows the push in its body.
    fn go(&mut self, scene_map: &SceneMap, dt: f32, params: &Params) {
        let walk = match &self.current_move {
            _ if !self.balance.can_act() => Walk::InMove(0.0),
            Some(current) => Walk::InMove(current.schedule().walk(current.tick)),
            None => Walk::Free(match duck_of(&self.movement, &self.actions) {
                Some(_) => params.movement.duck_walk,
                None => 1.0,
            }),
        };
        let push = self.balance.push;
        // Only for one that is pushed, since it looks up every part of the body.
        let body = (push != 0.0).then(|| Stability::of(self, params.movement.gravity));
        let on_ground = self.movement.is_grounded;
        let speed = body.map_or(0.0, |body| self.balance.slide(&body, on_ground, dt));
        let movement = &mut self.movement;
        let moved = movement.update(&self.actions, scene_map, dt, &params.movement, walk, speed);
        self.kinematics
            .follow_steps(moved.climbed, params.movement.step_rise * dt);
        let pushed_into_it = match moved.wall {
            Some(Direction::Right) => push > 0.0,
            Some(Direction::Left) => push < 0.0,
            _ => false,
        };
        if pushed_into_it {
            self.balance.stop_at_wall(push, params);
            if self.balance.is_down() {
                self.go_limp(scene_map, push);
                return;
            }
        }

        let push = self.balance.push;
        let most = body.map_or(0.0, |body| body.most_caught());
        self.kinematics.flinch = params.balance.flinch * push.clamp(-most, most);
        let legs = &mut self.kinematics.leg_set;
        if pushed_into_it || !self.movement.is_grounded {
            legs.stop_catching(params.balance.step);
        }
        legs.follow_push(body.map_or(0.0, |body| body.carries(push)));
    }

    /// Takes hold of a ledge that its hands pass in this tick, if it asks to and has them
    /// free. `before` is where its hitbox was.
    fn catch_ledge(&mut self, scene_map: &SceneMap, before: Rect, params: &Params) {
        self.thrown_off &= self.actions.grab && !self.movement.is_grounded;
        let is_free = self.actions.grab
            && !self.movement.is_grounded
            && !self.thrown_off
            && self.balance.is_at_rest()
            && body_of(&self.movement).hang.is_some();
        if !is_free {
            return;
        }
        let now = self.movement.hitbox();
        self.hold = Hold::find(scene_map, before, now, self.facing, &params.movement);
        if let Some(hold) = self.hold {
            let movement = &mut self.movement;
            movement.position.y = hold.hangs_at(movement.size, &params.movement).y;
            movement.velocity = Vec2::ZERO;
            movement.press_left = 0;
            movement.ledge_left = 0;
        }
    }

    /// Whether it leaves the ledge that it hangs from by a jump away from the wall: W
    /// pressed with that way held. A climb goes to its end by itself.
    fn jumps_away(&self, hold: &Hold) -> bool {
        hold.climb.is_none() && self.actions.jump && self.asked_way() == Some(hold.side.other())
    }

    /// One tick on a ledge: it hangs, or climbs once W is pressed and there is room. It
    /// does nothing else that it is asked for.
    fn hold_on(&mut self, mut hold: Hold, scene_map: &SceneMap, dt: f32, params: &Params) {
        self.current_move = None;
        if hold.climb.is_none() && self.actions.jump {
            let over = hold.room(scene_map, self.movement.hitbox(), &params.movement);
            hold.climb = over.map(|over| Climb::new(params.movement.climb, over));
            if let Some(climb) = hold.climb {
                let body = body_of(&self.movement);
                let pose = body.climb.as_deref().or(body.hang.as_deref());
                self.kinematics.pose.start(pose, climb.ticks_up());
            }
        }
        let is_shaken = hold.shake > 0;
        if hold.push != 0.0 {
            hold.push = Stability::of(self, params.movement.gravity).fade(hold.push, dt);
        }
        hold.shake = hold.shake.saturating_sub(1);
        let waits = is_shaken && hold.climb.is_some();
        if let Some(climb) = &mut hold.climb
            && !waits
        {
            climb.tick += 1;
            if climb.tick == climb.ticks_up() + 1 {
                // It lets go, and stands up on its way over.
                let ticks = climb.ticks - climb.ticks_up();
                let pose = self.rest_pose();
                self.kinematics.pose.start(pose, ticks);
            }
        }
        let movement = &mut self.movement;
        let most = params.movement.walk_speed * dt;
        let (size, x) = (movement.size, movement.position.x);
        movement.position = hold.place(size, x, most, &params.movement);
        let is_up = hold.climb.is_some_and(|climb| climb.is_over());
        if is_up {
            movement.is_grounded = true;
            movement.up_climbed = self.actions.vertical == Direction::Up;
        } else {
            self.hold = Some(hold);
        }

        let kinematics = &mut self.kinematics;
        kinematics.follow_steps(0.0, params.movement.step_rise * dt);
        kinematics.flinch = hold.lean(&params.movement);
        kinematics.leg_set.stop_catching(params.balance.step);
        kinematics.leg_set.follow_push(0.0);
        kinematics.turn.step(self.facing, params.poses.turn);
        if !waits {
            kinematics.pose.step();
        }
        let hand = self.reach_for_ledge();
        self.kinematics
            .update(0.0, self.movement.size.y, self.facing, dt);
        self.keep_hand_on_ledge(hand);
    }

    /// Keeps the front hand on the edge that it holds, wherever the body is. As the body
    /// goes over the ledge, the hand has let go. Gives where the hand is, from its
    /// shoulder.
    fn reach_for_ledge(&mut self) -> Option<Vec2> {
        let hold = self.hold?;
        if hold
            .climb
            .is_some_and(|climb| climb.tick > climb.ticks_up())
        {
            return None;
        }
        let carriage = Carriage::of(self, Trunk::of(self).pivot);
        let kinematics = &self.kinematics;
        let pair = kinematics.arm_pairs.first()?;
        let (arm, _) = pair.front_and_back(kinematics.arms_face(self.facing));
        let out = kinematics.shoulders_out(self.facing);
        let shoulder = carriage.carry(shoulder_at(arm, self.movement.size, out));
        // The hand lies on the corner.
        let on_it = hold.edge - Vec2::new(0.0, arm.connection.length() / 2.0);
        let reach = (on_it - self.movement.position - shoulder).clamp_length_max(arm.length());
        let hanging = Vec2::new(0.0, arm.length());
        let side = kinematics.turn.sides.arms;
        let pose = &mut self.kinematics.pose;
        let end = End::at(reach, self.facing);
        if hold.climb.is_none() && pose.ticks > 0 {
            // On its way there, as the rest of the body.
            let t = pose.tick as f32 / pose.ticks as f32;
            let from = pose.from.hands.front;
            pose.now.hands.front = from.mix(end, t);
            Some(from.place(hanging, side).lerp(reach, t))
        } else {
            pose.now.hands.front = end;
            Some(reach)
        }
    }

    /// The ledge doesn't turn with a body that is still turning to it, as its pose does.
    fn keep_hand_on_ledge(&mut self, hand: Option<Vec2>) {
        if let Some(hand) = hand
            && self.kinematics.turn.tick > 0
        {
            self.kinematics.put_front_hand(hand, self.facing);
        }
    }

    /// One step of a creature that is down: its body falls or lies, or it gets up.
    fn stay_down(&mut self, scene_map: &SceneMap, dt: f32, params: &Params) {
        // Only now, as in `update`.
        self.current_move = None;
        if self.fallen.is_none() {
            self.go_limp(scene_map, self.balance.push);
        }
        // The body has all of it.
        self.balance.push = 0.0;
        // A press from before the fall is dropped.
        self.movement.press_left = 0;
        self.movement.ledge_left = 0;

        let shape = Shape::of(self);
        let mut crawl = None;
        if let (BalanceState::Falling { left: 0 }, Some(Fallen::Limp(limp))) =
            (self.balance.state, &self.fallen)
            && limp.lies(&params.fall)
        {
            match limp.place_to_stand(&shape, scene_map, params.movement.skin) {
                Some(place) if place.is_grounded || limp.lets_go(&params.fall) => {
                    let ticks = params.fall.get_up;
                    self.balance.state = BalanceState::GettingUp { left: ticks };
                    self.fallen = Some(Fallen::GettingUp { to: place.at });
                    self.movement.velocity = Vec2::ZERO;
                    self.movement.is_grounded = place.is_grounded;
                    let pose = self.rest_pose();
                    self.kinematics.pose.start(pose, ticks);
                }
                _ => crawl = self.asked_way(),
            }
        }
        if let Some(way) = crawl
            && way != self.facing
        {
            // The hand that was in front stays in front, with its weapon.
            if let Some(Fallen::Limp(limp)) = &mut self.fallen {
                limp.swap_arms(&shape);
            }
            self.facing = way;
        }
        self.kinematics.turn.step(self.facing, params.poses.turn);
        let shape = Shape::of(self);

        match &mut self.fallen {
            Some(Fallen::Limp(limp)) => {
                limp.step(
                    &shape,
                    scene_map,
                    params.movement.gravity,
                    dt,
                    &params.fall,
                    crawl,
                );
                let laid = limp.laid(&shape);
                self.movement.position = laid.position;
                self.movement.velocity = laid.velocity;
                self.movement.is_grounded = limp.is_grounded;
                self.kinematics.lay(laid.pose, &laid.ends, self.facing);
            }
            Some(Fallen::GettingUp { to }) => {
                let position = &mut self.movement.position;
                *position = match self.balance.state {
                    BalanceState::GettingUp { left } if left > 1 => {
                        *position + (*to - *position) / left as f32
                    }
                    _ => *to,
                };
                self.kinematics.pose.step();
                self.kinematics
                    .update(0.0, self.movement.size.y, self.facing, dt);
            }
            None => {}
        }
    }

    /// Makes it fall from the low pose that it gets up to, with no speed. Its hitbox can
    /// be in a roof, as that of any fallen body, but the middle of it has to be clear.
    pub(crate) fn lie_down(&mut self, scene_map: &SceneMap, params: &Params) {
        let left = params.fall.wait;
        self.balance.state = BalanceState::Falling { left };
        let pose = self.rest_pose();
        self.face(self.facing);
        self.kinematics.pose.start(pose, 0);
        self.kinematics
            .update(0.0, self.movement.size.y, self.facing, 0.0);
        self.go_limp(scene_map, 0.0);
    }

    /// Lets go of its pose, as it is now, with its walk and this push.
    fn go_limp(&mut self, scene_map: &SceneMap, push: f32) {
        // While it gets up, only the place it is on its way to is sure to be clear.
        let clear = match self.fallen {
            Some(Fallen::GettingUp { to }) => to,
            _ => self.movement.position,
        };
        let velocity = self.movement.velocity + Vec2::new(push, 0.0);
        self.kinematics.let_go(self.facing);
        let limp = Limp::new(self, &Shape::of(self), scene_map, velocity, clear);
        self.fallen = Some(Fallen::Limp(limp));
    }

    /// The end of a tick: takes its pushes, those of `hits` and its `own`, and keeps its
    /// balance or loses it. Both are as a move's file gives them, and positive to the
    /// right. Each hit has the part that it met. `stumble` is how long a stumble lasts at
    /// least by the parries whose pushes are in `own`.
    pub(crate) fn settle(
        &mut self,
        hits: &[(BodyPart, f32)],
        own: &[f32],
        stumble: u32,
        out_of_hp: bool,
        scene_map: &SceneMap,
        params: &Params,
    ) {
        // One that it holds on through is over with that: it isn't in the air.
        let hits = if self.holds_on(hits, out_of_hp, params) {
            &[]
        } else {
            hits
        };
        let is_pushed = !hits.is_empty() || !own.is_empty();
        if !is_pushed && !out_of_hp && self.balance == Balance::default() {
            return;
        }
        let body = Stability::of(self, params.movement.gravity);
        let hits: Vec<(BodyPart, f32)> = hits
            .iter()
            .map(|(part, push)| (*part, push / body.weight))
            .collect();
        let pushes: Vec<f32> = hits.iter().map(|(_, push)| *push).collect();
        let own: Vec<f32> = own.iter().map(|push| push / body.weight).collect();
        let (reach, move_left) = match &self.current_move {
            Some(current) => {
                let schedule = current.schedule();
                let left = schedule.end().saturating_sub(current.tick);
                (schedule.reach(current.tick), left)
            }
            None => (1.0, 0),
        };
        let now = Now {
            body,
            is_grounded: self.movement.is_grounded,
            reach,
            move_left,
            stumble,
            is_lying: match &self.fallen {
                Some(Fallen::Limp(limp)) => limp.lies(&params.fall),
                _ => false,
            },
            out_of_hp,
            params,
        };
        let is_judged = self.balance.settle(&pushes, &own, &now);
        self.settle_fall(&hits, scene_map);

        let legs = &mut self.kinematics.leg_set;
        let ticks = params.balance.step;
        let catches = match self.balance.state {
            BalanceState::Perturbed => is_judged,
            // Only a step that is under way goes on, to the new place.
            BalanceState::Steady => is_judged && legs.footing.is_some(),
            BalanceState::Stumbling { .. } => {
                legs.stop_catching(ticks);
                false
            }
            BalanceState::Falling { .. } | BalanceState::GettingUp { .. } => false,
        };
        if catches {
            legs.catch(body.carries(self.balance.push), ticks);
        }
    }

    /// Whether it holds on to its ledge through the `hits` of a tick, which then only shake
    /// it. If they are too much with what is left of those before, or it has no `hp` left,
    /// it lets go, and flies as after any hit in the air.
    fn holds_on(&mut self, hits: &[(BodyPart, f32)], out_of_hp: bool, params: &Params) -> bool {
        if hits.is_empty() && !out_of_hp {
            return false;
        }
        let Some(mut hold) = self.hold.take() else {
            return false;
        };
        let weight = Stability::of(self, params.movement.gravity).weight;
        let before = hold.push;
        hold.push = within(before + sum_in_order(hits.iter().map(|(_, push)| push / weight)));
        if out_of_hp || hold.push.abs() >= params.movement.hold_push {
            self.thrown_off = true;
            self.balance.push = before;
            return false;
        }
        hold.shake = params.movement.shake;
        self.hold = Some(hold);
        true
    }

    /// What the state it is in now means for its body. `hits` are those of this tick, by
    /// its weight.
    fn settle_fall(&mut self, hits: &[(BodyPart, f32)], scene_map: &SceneMap) {
        if !self.balance.is_down() {
            self.fallen = None;
            self.kinematics.is_down = false;
        }
        if !matches!(self.balance.state, BalanceState::Falling { .. }) {
            return;
        }
        let was_limp = matches!(self.fallen, Some(Fallen::Limp(_)));
        if !was_limp {
            self.go_limp(scene_map, self.balance.push);
        }
        if hits.is_empty() {
            return;
        }
        // The points of one that has just let go have the push already.
        let all = if was_limp {
            sum_in_order(hits.iter().map(|(_, push)| *push))
        } else {
            0.0
        };
        let shape = Shape::of(self);
        if let Some(Fallen::Limp(limp)) = &mut self.fallen {
            limp.hit(&shape, all, hits);
        }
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

    /// Whether it does what it is asked for in the next tick.
    pub fn can_act(&self) -> bool {
        !self.is_in_a_move() && self.balance.can_act() && self.hold.is_none()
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
        let Some(current) = &self.current_move else {
            return;
        };
        if self.stamina <= 0.0 {
            self.is_refused = true;
            self.current_move = None;
            return;
        }
        // One that has too little starts all the same.
        self.stamina = (self.stamina - current.schedule().cost()).max(0.0);
        // The last time until it ends.
        self.turn();
    }

    /// The end of a tick: stamina comes back, but not during a move, nor for a while after
    /// it. `dt` is the tick's length.
    pub(crate) fn recover_stamina(&mut self, dt: f32, params: &Params) {
        let attributes = &params.player.attributes;
        if self.current_move.is_some() {
            self.stamina_pause = attributes.stamina_pause;
        } else if self.stamina_pause > 0 {
            self.stamina_pause -= 1;
        } else if self.stamina < self.max_stamina {
            let more = self.stamina + attributes.stamina_regen * dt;
            self.stamina = more.min(self.max_stamina);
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

    /// The pose for when it is in no move: that of a ledge it hangs from, that of the balance it has lost, the duck, or
    /// the stance of the weapon in its hand. `None` lets the arms hang.
    fn rest_pose(&self) -> Option<&'static str> {
        let body = body_of(&self.movement);
        let pose = match self.balance.state {
            _ if self.hold.is_some() => body.hang.as_deref(),
            BalanceState::Steady | BalanceState::Perturbed => {
                duck_of(&self.movement, &self.actions)
            }
            BalanceState::Stumbling { .. } => body.stumble.as_deref(),
            BalanceState::Falling { .. } | BalanceState::GettingUp { .. } => body.get_up.as_deref(),
        };
        pose.or_else(|| {
            let (_, moveset) = self.weapon_and_moveset()?;
            moveset.stance.as_deref()
        })
    }

    /// Faces the way it is asked to go. Its body follows.
    fn turn(&mut self) {
        self.facing = self.asked_way().unwrap_or(self.facing);
    }

    fn asked_way(&self) -> Option<Facing> {
        match self.actions.direction {
            Direction::Left => Some(Facing::Left),
            Direction::Right => Some(Facing::Right),
            _ => None,
        }
    }

    /// The way it has to crawl to the nearest room, if it has lain long enough to.
    pub(crate) fn way_out(&self, scene_map: &SceneMap) -> Option<Facing> {
        match (self.balance.state, &self.fallen) {
            (BalanceState::Falling { left: 0 }, Some(Fallen::Limp(limp))) => {
                limp.way_out(&Shape::of(self), scene_map)
            }
            _ => None,
        }
    }

    /// Whether both are in one world and scene: only then does one matter to the
    /// other.
    pub fn shares_scene(&self, other: &Creature) -> bool {
        (self.world, self.scene) == (other.world, other.scene)
    }

    /// On which side of its middle the other's middle is. `None` if they are level.
    pub fn side_of(&self, other: &Creature) -> Option<Facing> {
        let middle = |creature: &Creature| {
            let hitbox = creature.movement.hitbox();
            hitbox.x + hitbox.w / 2.0
        };
        let way = middle(other) - middle(self);
        if way == 0.0 {
            None
        } else if way < 0.0 {
            Some(Facing::Left)
        } else {
            Some(Facing::Right)
        }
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
            .move_back(&previous.kinematics, (previous.facing, current.facing), t);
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
    body_of(movement).duck.as_deref()
}

fn body_of(movement: &Movement) -> &'static KinematicsRegistryData {
    let key = &movement.kinematics_id;
    assets::kinematics::get(key).unwrap_or_else(|| data::global_panic!(data kinematics key))
}

#[cfg(test)]
mod tests;
