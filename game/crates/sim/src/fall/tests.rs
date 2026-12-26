use std::sync::LazyLock;

use data::assets;
use data::items::HeldWeapon;
use data::params::Params;

use super::*;
use crate::kinematics::{Drawn, Limb};

const DT: f32 = 1.0 / 60.0;

static PARAMS: LazyLock<Params> = LazyLock::new(|| {
    assets::init();
    Params::for_tests()
});

/// A map by its rows from the top, `#` a solid tile and anything else air.
fn map_of(rows: &[impl AsRef<str>]) -> SceneMap {
    LazyLock::force(&PARAMS);
    let width = rows[0].as_ref().len() as u32;
    let mut map = SceneMap::new(width, rows.len() as u32);
    for (tiles, row) in map.tiles.iter_mut().zip(rows) {
        for (tile, character) in tiles.iter_mut().zip(row.as_ref().chars()) {
            if character == '#' {
                tile.update("test:grass".to_string());
            }
        }
    }
    map
}

/// Standing still, with its hitbox's top-left corner at `at`.
fn standing(at: Vec2, facing: Facing, is_armed: bool) -> Creature {
    let mut creature = Creature::new("Faller", at, &PARAMS);
    creature.facing = facing;
    creature.hold(is_armed.then(|| HeldWeapon::OneHand("test:iron_axe".to_string())));
    creature.stand();
    creature.movement.is_grounded = true;
    creature
}

/// Whether a box one block wide and this high, with its corner at `at`, is out of tiles,
/// but for `SLACK`.
fn has_room(map: &SceneMap, at: Vec2, height: f32) -> bool {
    let size = vec2(1.0, height) - 2.0 * SLACK;
    map.is_clear(Rect::new(at.x + SLACK, at.y + SLACK, size.x, size.y))
}

/// Puts it in a pose at once.
fn pose(creature: &mut Creature, key: &str) {
    creature.kinematics.pose.start(Some(key), 0);
    let height = creature.movement.size.y;
    creature
        .kinematics
        .update(0.0, height, creature.facing, 0.0);
}

struct Random(u32);

impl Random {
    fn between(&mut self, from: f32, to: f32) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        from + (to - from) * (self.0 as f32 / u32::MAX as f32)
    }

    /// From `from` up to `end`, without it.
    fn whole(&mut self, from: usize, end: usize) -> usize {
        (self.between(from as f32, end as f32) as usize).min(end - 1)
    }

    fn chance(&mut self, of: f32) -> bool {
        self.between(0.0, 1.0) < of
    }

    fn one_of<T: Clone>(&mut self, all: &[T]) -> T {
        all[self.whole(0, all.len())].clone()
    }

    /// Steps in the ground, ledges and roofs one block thick, and tunnels one block high.
    fn terrain(&mut self) -> SceneMap {
        let (width, height) = (26, 16);
        let mut rows = vec![vec!['.'; width]; height];
        let mut ground = self.whole(8, 13);
        for x in 0..width {
            if self.chance(0.5) {
                let up_or_down = self.one_of(&[-2, -1, -1, 1, 1, 2]);
                ground = ground
                    .saturating_add_signed(up_or_down)
                    .clamp(5, height - 2);
            }
            for row in &mut rows[ground..] {
                row[x] = '#';
            }
        }
        for _ in 0..self.whole(0, 15) {
            let (x, y) = (self.whole(0, width), self.whole(4, height - 2));
            let end = (x + self.whole(1, 7)).min(width);
            rows[y][x..end].fill('#');
        }
        for _ in 0..self.whole(0, 7) {
            let (x, y) = (self.whole(1, width - 1), self.whole(6, height - 1));
            let end = (x + self.whole(2, 8)).min(width - 1);
            rows[y][x..end].fill('.');
        }
        for row in &mut rows {
            row[0] = '#';
            row[width - 1] = '#';
        }
        rows[height - 1].fill('#');
        let rows: Vec<String> = rows.iter().map(|row| row.iter().collect()).collect();
        map_of(&rows)
    }

    /// A creature somewhere in it, on the ground or in the air, in any pose, on the
    /// point of being knocked down.
    fn creature(&mut self, map: &SceneMap) -> Creature {
        let at = loop {
            let mut at = vec2(self.between(1.0, 24.0), self.between(1.0, 13.0));
            if self.chance(0.4) {
                at.x = at.x.floor();
            }
            if self.chance(0.6) {
                at.y = at.y.floor();
                if has_room(map, at + vec2(0.0, 2.0), 1.0) {
                    continue;
                }
            }
            if has_room(map, at, 2.0) {
                break at;
            }
        };
        let facing = self.one_of(&[Facing::Left, Facing::Right]);
        let is_armed = self.chance(0.7);
        let mut creature = standing(at, facing, is_armed);
        let key = self.one_of(&[
            "soulrend:axe/ready",
            "soulrend:axe/raised",
            "soulrend:axe/drawn_back",
            "soulrend:axe/loosed",
            "soulrend:axe/falling",
            "soulrend:axe/struck",
            "soulrend:axe/sunk",
            "soulrend:axe/shove",
            "soulrend:stumble",
            "soulrend:duck",
        ]);
        creature.kinematics.flinch = self.between(-0.4, 0.4);
        pose(&mut creature, key);
        creature.movement.velocity.y = self.between(-11.0, 25.0) * self.one_of(&[0.0, 0.0, 1.0]);
        creature
    }

    /// By how fast it pushes: mostly as an axe's does, and sometimes as hard as any can.
    fn hit(&mut self) -> (BodyPart, f32) {
        let part = self.one_of(&[
            BodyPart::Head,
            BodyPart::Torso,
            BodyPart::Limb(0, LimbPart::Upper),
            BodyPart::Limb(1, LimbPart::Connection),
            BodyPart::Limb(2, LimbPart::Lower),
            BodyPart::Limb(3, LimbPart::Bend),
        ]);
        let most = self.one_of(&[4.0, 4.0, 11.0, MOST]);
        let push = self.between(0.3, 1.0) * most * self.one_of(&[1.0, -1.0]);
        (part, push)
    }
}

/// A limp body on its own: what a creature does with one is tested with the creature.
struct Body {
    shape: Shape,
    limp: Limp,
    map: SceneMap,
}

impl Body {
    /// Knocked down where the creature is, as it is posed, by one hit.
    fn of(creature: &Creature, map: SceneMap, hit: (BodyPart, f32)) -> Self {
        let shape = Shape::of(creature);
        let at = creature.movement.position;
        let velocity = creature.movement.velocity + vec2(hit.1, 0.0);
        let mut limp = Limp::new(creature, &shape, &map, velocity, at);
        limp.hit(&shape, 0.0, &[hit]);
        Self { shape, limp, map }
    }

    fn step(&mut self) {
        let gravity = PARAMS.movement.gravity;
        self.limp
            .step(&self.shape, &self.map, gravity, DT, &PARAMS.fall);
    }

    /// Until a step changes nothing more.
    fn rest(&mut self) {
        for _ in 0..600 {
            let before = self.limp.clone();
            self.step();
            if self.limp == before {
                assert!(self.limp.lies(&PARAMS.fall));
                return;
            }
        }
        panic!("it never comes to rest");
    }

    /// How far the deepest of its points is in a tile, by the shorter way out.
    fn depth(&self) -> f32 {
        let mut deepest = 0.0_f32;
        for (point, half) in self.limp.points.iter().zip(&self.shape.sizes) {
            assert!(point.at.is_finite() && point.velocity.is_finite());
            let bounds = square(point.at, *half);
            for tile in self.map.solid_tiles_near(bounds, true, 0.0) {
                let x = (bounds.right() - tile.left()).min(tile.right() - bounds.left());
                let y = (bounds.bottom() - tile.top()).min(tile.bottom() - bounds.top());
                deepest = deepest.max(x.min(y));
            }
        }
        deepest
    }

    /// How far its trunk leans, clockwise.
    fn lean(&self) -> f32 {
        self.shape.frame(&self.limp.places()).1
    }

    /// The furthest that any length is off, and any point of the trunk from its shape.
    fn off_its_lengths(&self) -> f32 {
        let places = self.limp.places();
        let mut fitted = places.clone();
        self.shape.straighten(&mut fitted);
        let trunk = places.iter().zip(&fitted).map(|(at, to)| at.distance(*to));
        let limbs = self.shape.limbs.iter().flat_map(|limb| {
            let from = places[limb.root] + limb.offset;
            let [bend, end] = [places[limb.bend], places[limb.end]];
            [
                from.distance(bend) - limb.upper,
                bend.distance(end) - limb.lower,
            ]
        });
        let weapons = self.shape.weapons.iter();
        let weapons =
            weapons.map(|held| places[held.hand].distance(places[held.tip]) - held.length);
        let all = trunk.chain(limbs).chain(weapons);
        all.map(f32::abs).fold(0.0, f32::max)
    }
}

const BOTH: [Facing; 2] = [Facing::Left, Facing::Right];
/// About as fast as an axe's hit pushes the player's body.
const AXE: f32 = 4.0;

/// As deep as it is wide, with air all around.
fn flat() -> SceneMap {
    let mut rows = vec![".".repeat(20); 8];
    rows.push("#".repeat(20));
    map_of(&rows)
}

/// In steps, holes, tunnels and ledges, from any pose, at up to a block in a tick, and
/// hit again on the way.
#[test]
fn random_falls_never_end_a_tick_in_a_tile_and_come_to_rest() {
    let longest = PARAMS.fall.settle;
    let mut stretched = 0;
    for seed in 1..=200 {
        let mut random = Random(seed * 7919);
        let map = random.terrain();
        let creature = random.creature(&map);
        let mut body = Body::of(&creature, map, random.hit());
        assert!(body.depth() <= SLACK, "{seed}: {}", body.depth());
        let mut hits = random.whole(0, 3);
        let mut ticks = 0;
        loop {
            let before = body.limp.clone();
            body.step();
            assert!(body.depth() <= SLACK, "{seed}: {}", body.depth());
            // It lies after this long on the ground, and is still after twice as long.
            let limp = &body.limp;
            let is_late = limp.is_grounded && limp.touched >= longest;
            assert!(!is_late || limp.lies(&PARAMS.fall), "{seed}");
            assert!(limp.touched <= 2 * longest, "{seed}");
            if hits > 0 && random.chance(0.03) {
                hits -= 1;
                let hit = random.hit();
                body.limp.hit(&body.shape, hit.1, &[hit]);
            } else if body.limp == before {
                break;
            }
            ticks += 1;
            assert!(ticks < 1000, "{seed}: it never comes to rest");
        }
        assert!(body.limp.lies(&PARAMS.fall), "{seed}");
        if body.off_its_lengths() > 0.15 {
            stretched += 1;
        }
    }
    // A tile can hold an elbow or a weapon away from the body, but hardly ever does.
    assert!(stretched < 5, "{stretched}");
}

/// The lowest place of the body, but for its weapon, and how high its hips lie over it.
fn lowest_and_hips(body: &Body) -> (f32, f32) {
    let (hips, _) = body.shape.frame(&body.limp.places());
    let lowest = body.limp.lowest(&body.shape);
    (lowest, lowest - hips.y)
}

/// From a standing body, each way, facing the push and with the back to it.
#[test]
fn a_body_rests_on_flat_ground() {
    for facing in BOTH {
        for push in [AXE, -AXE, 0.0] {
            for is_armed in [true, false] {
                let creature = standing(vec2(9.0, 6.0), facing, is_armed);
                let mut body = Body::of(&creature, flat(), (BodyPart::Head, push));
                body.rest();
                let (lowest, hips) = lowest_and_hips(&body);
                assert!((lowest - 8.0).abs() < 0.02, "{facing:?} {push}: {lowest}");
                // They were 0.8 above it.
                assert!(hips < 0.6, "{facing:?} {push}: {hips}");
            }
        }
    }
}

/// Over the edge of a step one block high, down it and up against it.
#[test]
fn a_body_rests_on_a_step() {
    let mut rows = vec![".".repeat(20); 8];
    rows.push(format!("{}{}", "#".repeat(10), ".".repeat(10)));
    rows.push("#".repeat(20));
    for facing in BOTH {
        for (x, push, expected) in [(9.3, AXE, 9.0), (10.0, -AXE, 9.0), (6.0, AXE, 8.0)] {
            let y = if x < 10.0 { 6.0 } else { 7.0 };
            let creature = standing(vec2(x, y), facing, true);
            let mut body = Body::of(&creature, map_of(&rows), (BodyPart::Head, push));
            body.rest();
            let (lowest, _) = lowest_and_hips(&body);
            let found = (lowest - expected).abs();
            assert!(found < 0.02, "{facing:?} {x}: {lowest}");
        }
    }
}

/// Off the ground at 10, to the floor 4 blocks further down.
#[test]
fn a_body_pushed_over_a_ledge_rests_below_it() {
    let mut rows = vec![".".repeat(24); 8];
    rows.extend(vec![format!("{}{}", "#".repeat(10), ".".repeat(14)); 4]);
    rows.push("#".repeat(24));
    for facing in BOTH {
        let mut creature = standing(vec2(8.6, 6.0), facing, false);
        creature.movement.velocity.x = 3.0;
        let mut body = Body::of(&creature, map_of(&rows), (BodyPart::Torso, AXE));
        body.rest();
        let (lowest, hips) = lowest_and_hips(&body);
        assert!((lowest - 12.0).abs() < 0.02, "{facing:?}: {lowest}");
        assert!(hips < 0.6, "{facing:?}: {hips}");
    }
}

/// In every tick, with a hit from each side.
#[test]
fn lengths_hold_and_joints_bend_one_way() {
    for facing in BOTH {
        for push in [AXE, -AXE] {
            let creature = standing(vec2(9.0, 6.0), facing, true);
            let mut body = Body::of(&creature, flat(), (BodyPart::Head, push));
            for tick in 0..90 {
                body.step();
                let off = body.off_its_lengths();
                assert!(off < 0.1, "{facing:?} {push} {tick}: {off}");
                let places = body.limp.places();
                for (i, limb) in body.shape.limbs.iter().enumerate() {
                    let from = places[limb.root] + limb.offset;
                    let way = places[limb.end] - from;
                    // Clockwise from the limb is more than 0, which is left as it hangs.
                    let side = way.normalize().perp_dot(places[limb.bend] - from);
                    let is_leg = i < 2;
                    let forward = -side * facing.sign();
                    let bends = if is_leg { forward } else { -forward };
                    assert!(bends > -0.05, "{facing:?} {push} {tick} {i}: {bends}");
                }
            }
        }
    }
}

/// With nothing to push it, it goes the way it leans, or backwards.
#[test]
fn a_body_falls_the_way_it_is_pushed_and_ends_lying() {
    for facing in BOTH {
        for is_armed in [true, false] {
            for (push, flinch, expected) in [
                (AXE, 0.0, 1.0),
                (-AXE, 0.0, -1.0),
                (0.0, 0.2, 1.0),
                (0.0, -0.2, -1.0),
                (0.0, 0.0, -facing.sign()),
            ] {
                let mut creature = standing(vec2(9.0, 6.0), facing, false);
                if is_armed {
                    creature = standing(vec2(9.0, 6.0), facing, true);
                    // Its stance leans a little by itself.
                    creature.kinematics.pose.set(Pose::NONE);
                }
                creature.kinematics.flinch = flinch;
                let mut body = Body::of(&creature, flat(), (BodyPart::Torso, push));
                body.rest();
                let lean = body.lean() * expected;
                assert!(
                    (1.0..2.4).contains(&lean),
                    "{facing:?} {push} {flinch}: {lean}"
                );
            }
        }
    }
}

/// Against a step one block high, whose edge the torso leans on.
#[test]
fn a_body_that_is_held_up_goes_over_the_other_way() {
    let mut rows = vec![".".repeat(20); 7];
    rows.push(format!("{}{}", ".".repeat(11), "#".repeat(9)));
    rows.push("#".repeat(20));
    for facing in BOTH {
        let mut creature = standing(vec2(10.0, 6.0), facing, true);
        creature.kinematics.flinch = 0.4;
        let mut body = Body::of(&creature, map_of(&rows), (BodyPart::Torso, 2.3));
        body.rest();
        assert_eq!(body.limp.topples, Facing::Left);
        assert!(body.lean() < -UPRIGHT, "{facing:?}: {}", body.lean());
    }
}

/// It is ahead of the hips, and a hit on the head turns the trunk over. In the air, so
/// that nothing else does.
#[test]
fn the_part_that_is_hit_goes_first() {
    for facing in BOTH {
        for push in [AXE, -AXE] {
            for part in [BodyPart::Head, BodyPart::Limb(0, LimbPart::Connection)] {
                let creature = standing(vec2(9.0, 0.0), facing, false);
                let mut body = Body::of(&creature, flat(), (part, push));
                let point = body.shape.points_of(part)[0];
                let before = body.limp.places();
                (0..5).for_each(|_| body.step());
                let gone = |point: usize| (body.limp.places()[point] - before[point]).x;
                let ahead = (gone(point) - gone(0)) * push.signum();
                assert!(ahead > 0.05, "{facing:?} {push} {part:?}: {ahead}");
                let lean = body.lean() * push.signum();
                assert_eq!(lean > 0.05, part == BodyPart::Head, "{lean}");
            }
        }
    }
}

/// An axe swung into a wall, and a body that leans into one.
#[test]
fn a_body_in_a_wall_starts_clear_of_it() {
    let mut rows = vec![format!("{}#{}", ".".repeat(10), ".".repeat(9)); 8];
    rows.push("#".repeat(20));
    for key in ["soulrend:axe/struck", "soulrend:axe/falling"] {
        let mut creature = standing(vec2(9.0, 6.0), Facing::Right, true);
        creature.kinematics.flinch = 0.5;
        pose(&mut creature, key);
        let map = map_of(&rows);
        let is_clear = |part: Vec2| map.is_clear(Rect::new(part.x, part.y, 0.0, 0.0));
        let in_the_wall = creature.parts().into_iter().filter(|drawn| match drawn {
            Drawn::Part(part) => !is_clear(creature.movement.position + part.centre),
            Drawn::Weapon(_) => false,
        });
        assert!(in_the_wall.count() > 0, "{key}");

        let mut body = Body::of(&creature, map, (BodyPart::Torso, -AXE));
        assert!(body.depth() <= SLACK, "{key}: {}", body.depth());
        let before = body.limp.places()[0];
        for _ in 0..60 {
            body.step();
            assert!(body.depth() <= SLACK, "{key}");
        }
        // It isn't shot away from the wall.
        let gone = body.limp.places()[0].distance(before);
        assert!(gone < 2.0, "{key}: {gone}");
    }
}

/// Each joint and the weapon, on the map, by what drawing and hits read.
#[test]
fn the_drawn_body_is_where_its_points_are() {
    for facing in BOTH {
        for push in [AXE, -AXE] {
            let mut creature = standing(vec2(9.0, 6.0), facing, true);
            let mut body = Body::of(&creature, flat(), (BodyPart::Head, push));
            for tick in 0..60 {
                body.step();
                let laid = body.limp.laid(&body.shape);
                creature.movement.position = laid.position;
                creature.kinematics.lay(laid.pose, &laid.ends, facing);
                // As a pose it is the same body, so nothing jumps as it gets up.
                let mut posed = creature.clone();
                let height = creature.movement.size.y;
                posed.kinematics.update(0.0, height, facing, 0.0);

                let places = body.limp.places();
                let near = body.off_its_lengths() * 2.0 + 0.001;
                for creature in [&creature, &posed] {
                    for drawn in creature.parts() {
                        let (at, point) = match drawn {
                            Drawn::Part(part) => match part.which {
                                BodyPart::Limb(i, LimbPart::Connection) => {
                                    (part.centre, body.shape.limbs[i].end)
                                }
                                BodyPart::Head => (part.centre, body.shape.head.unwrap()),
                                _ => continue,
                            },
                            Drawn::Weapon(held) => {
                                let way = vec2(0.0, held.weapon.length);
                                let tip = held.grip + Vec2::from_angle(held.angle).rotate(way);
                                (tip, body.shape.weapons[0].tip)
                            }
                        };
                        let off = (creature.movement.position + at).distance(places[point]);
                        assert!(off < near, "{facing:?} {push} {tick} {point}: {off}");
                    }
                }
            }
        }
    }
}

/// In the air, with its axe hanging lower than its feet.
#[test]
fn the_hitbox_stands_on_the_body_and_not_on_its_weapon() {
    let mut creature = standing(vec2(9.0, 2.0), Facing::Right, true);
    creature.kinematics.pose.set(Pose {
        weapon: 0.0,
        ..Pose::NONE
    });
    let height = creature.movement.size.y;
    creature
        .kinematics
        .update(0.0, height, creature.facing, 0.0);
    let body = Body::of(&creature, flat(), (BodyPart::Torso, 0.0));
    let tip = body.shape.weapons[0].tip;
    assert!(body.limp.points[tip].at.y > 4.1);
    let laid = body.limp.laid(&body.shape);
    let was = creature.movement.position;
    assert!(laid.position.abs_diff_eq(was, 1e-4), "{}", laid.position);
}

/// So one that hangs from it doesn't wait for the ground for ever.
#[test]
fn a_weapon_on_the_ground_counts_as_the_body() {
    let mut rows = vec![".".repeat(20); 9];
    rows[6].replace_range(12..13, "#");
    let creature = standing(vec2(9.0, 3.0), Facing::Right, true);
    let mut body = Body::of(&creature, map_of(&rows), (BodyPart::Torso, 0.0));
    body.step();
    assert!(!body.limp.is_grounded);
    let tip = body.shape.weapons[0].tip;
    body.limp.points[tip].at = vec2(12.5, 5.95);
    body.step();
    assert!(body.limp.is_grounded);
}

/// These round to another sum in another order.
#[test]
fn hits_in_any_order_do_the_same() {
    let creature = standing(vec2(9.0, 6.0), Facing::Right, true);
    let [a, b, c] = [0.1, 3.3, 30.7].map(|push| (BodyPart::Torso, push));
    let ends = [
        [a, b, c],
        [a, c, b],
        [b, a, c],
        [b, c, a],
        [c, a, b],
        [c, b, a],
    ]
    .map(|hits| {
        let mut body = Body::of(&creature, flat(), (BodyPart::Head, 0.7));
        body.limp.hit(&body.shape, 1.0, &hits);
        (0..20).for_each(|_| body.step());
        body.limp
    });
    assert!(ends.iter().all(|end| *end == ends[0]));
}

/// By one with no push too, which leaves every speed at 0.
#[test]
fn a_hit_wakes_a_body_that_lies() {
    for push in [AXE, 0.0] {
        let creature = standing(vec2(9.0, 6.0), Facing::Right, true);
        let mut body = Body::of(&creature, flat(), (BodyPart::Head, AXE));
        body.rest();
        body.limp.hit(&body.shape, push, &[(BodyPart::Torso, push)]);
        assert!(!body.limp.lies(&PARAMS.fall));
        body.rest();
    }
}

/// Bodies that no file has yet, and values that the params allow.
#[test]
fn an_odd_body_falls_too() {
    let whole = standing(vec2(9.0, 6.0), Facing::Right, true);
    let mut without_legs = whole.clone();
    without_legs.kinematics.leg_set.legs.clear();
    let mut without_arms = whole.clone();
    without_arms.kinematics.arm_pairs.clear();
    let mut with_a_tail = whole.clone();
    let tail = Limb::new("soulrend:test/arm_left");
    with_a_tail.kinematics.other_limbs.push(tail);
    for creature in [&without_legs, &without_arms, &with_a_tail] {
        let mut body = Body::of(creature, flat(), (BodyPart::Head, AXE));
        body.rest();
        assert!(body.depth() <= SLACK);
        // A part that it hasn't got.
        let nothing = BodyPart::Limb(9, LimbPart::Upper);
        body.limp.hit(&body.shape, 0.0, &[(nothing, AXE)]);
        body.rest();
    }
    for (gravity, push) in [(-5.0, AXE), (0.0, 0.0), (1e30, 1e30), (22.0, f32::INFINITY)] {
        let mut body = Body::of(&whole, flat(), (BodyPart::Head, push.min(1e30)));
        body.limp.hit(&body.shape, push, &[(BodyPart::Head, push)]);
        for _ in 0..100 {
            body.limp
                .step(&body.shape, &body.map, gravity, DT, &PARAMS.fall);
            assert!(body.depth() <= SLACK, "{gravity} {push}");
        }
    }
}
