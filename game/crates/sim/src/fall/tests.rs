use std::sync::LazyLock;

use data::assets;
use data::items::HeldWeapon;
use data::params::Params;

use super::*;
use crate::balance::{Balance, BalanceState, Stability};
use crate::helper::direction::Direction;
use crate::kinematics::{Drawn, Limb};

const DT: f32 = 1.0 / 60.0;

static PARAMS: LazyLock<Params> = LazyLock::new(|| {
    assets::init();
    Params::for_tests()
});

/// How many tiles across and down each character of a map's rows is, so that a gap as wide
/// as the body or half as high as it is one character.
const TILES: usize = 2;

/// A map by its rows from the top, `#` solid tiles and anything else air.
fn map_of(rows: &[impl AsRef<str>]) -> SceneMap {
    map_by(rows, TILES)
}

/// The same, with each character this many tiles across and down.
fn map_by(rows: &[impl AsRef<str>], tiles: usize) -> SceneMap {
    LazyLock::force(&PARAMS);
    let width = rows[0].as_ref().len() * tiles;
    let mut map = SceneMap::new(width as u32, (rows.len() * tiles) as u32);
    for (y, row_of_tiles) in map.tiles.iter_mut().enumerate() {
        let row = rows[y / tiles].as_ref().as_bytes();
        for (x, tile) in row_of_tiles.iter_mut().enumerate() {
            let character = row[x / tiles] as char;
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
    creature.face(facing);
    creature.hold(is_armed.then(|| HeldWeapon::OneHand("test:iron_axe".to_string())));
    creature.stand();
    creature.movement.is_grounded = true;
    creature
}

/// Whether a box as wide as the body and this high, with its corner at `at`, is out of
/// tiles, but for `SLACK`.
fn has_room(map: &SceneMap, at: Vec2, height: f32) -> bool {
    let size = vec2(2.0, height) - 2.0 * SLACK;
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

    /// Steps in the ground, ledges and roofs, and tunnels, all of one or two blocks.
    fn terrain(&mut self) -> SceneMap {
        let tiles = self.one_of(&[1, 2]);
        let (width, height) = (52 / tiles, 32 / tiles);
        let mut rows = vec![vec!['.'; width]; height];
        let mut ground = self.whole(16, 26) / tiles;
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
        for _ in 0..self.whole(0, 30 / tiles) {
            let (x, y) = (self.whole(0, width), self.whole(4, height - 2));
            let end = (x + self.whole(1, 7)).min(width);
            rows[y][x..end].fill('#');
        }
        for _ in 0..self.whole(0, 14 / tiles) {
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
        map_by(&rows, tiles)
    }

    /// In rock, two blocks high around (20, 14), with ground at 16. It goes down drops and has
    /// holes and shafts on its way, and each end is closed, open above or at the map's end.
    fn tunnel(&mut self) -> Vec<String> {
        let (width, height) = (20, 14);
        let mut rows = vec![vec!['#'; width]; height];
        for steps in [-1, 1] {
            let (mut x, mut y) = (10_usize, 7);
            for _ in 0..self.whole(2, 12) {
                rows[y][x] = '.';
                if self.chance(0.12) {
                    let down = self.whole(1, 4).min(height - 2 - y);
                    (1..=down).for_each(|below| rows[y + below][x] = '.');
                    y += self.one_of(&[0, down]);
                }
                if self.chance(0.05) {
                    (0..y).for_each(|above| rows[above][x] = '.');
                }
                let Some(next) = x.checked_add_signed(steps).filter(|x| *x < width) else {
                    break;
                };
                x = next;
            }
        }
        rows.iter().map(|row| row.iter().collect()).collect()
    }

    /// A creature somewhere in it, on the ground or in the air, in any pose, on the
    /// point of being knocked down.
    fn creature(&mut self, map: &SceneMap) -> Creature {
        let at = loop {
            let mut at = vec2(self.between(2.0, 48.0), self.between(2.0, 26.0));
            if self.chance(0.4) {
                at.x = at.x.floor();
            }
            if self.chance(0.6) {
                at.y = at.y.floor();
                if has_room(map, at + vec2(0.0, 4.0), 1.0) {
                    continue;
                }
            }
            if has_room(map, at, 4.0) {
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
        creature.movement.velocity.y = self.between(-22.0, 50.0) * self.one_of(&[0.0, 0.0, 1.0]);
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
        let most = self.one_of(&[8.0, 8.0, 22.0, MOST]);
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
            .step(&self.shape, &self.map, gravity, DT, &PARAMS.fall, None);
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
const AXE: f32 = 8.0;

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
            let speeds = body.limp.points.iter().map(|point| point.velocity.length());
            assert!(speeds.fold(0.0, f32::max) <= MOST + 0.001, "{seed}");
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
        if body.off_its_lengths() > 0.3 {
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
                let creature = standing(vec2(18.0, 12.0), facing, is_armed);
                let mut body = Body::of(&creature, flat(), (BodyPart::Head, push));
                body.rest();
                let (lowest, hips) = lowest_and_hips(&body);
                assert!((lowest - 16.0).abs() < 0.04, "{facing:?} {push}: {lowest}");
                // They were 1.6 above it.
                assert!(hips < 1.2, "{facing:?} {push}: {hips}");
            }
        }
    }
}

/// Over the edge of a step two blocks high, down it and up against it.
#[test]
fn a_body_rests_on_a_step() {
    let mut rows = vec![".".repeat(20); 8];
    rows.push(format!("{}{}", "#".repeat(10), ".".repeat(10)));
    rows.push("#".repeat(20));
    for facing in BOTH {
        for (x, push, expected) in [(18.6, AXE, 18.0), (20.0, -AXE, 18.0), (12.0, AXE, 16.0)] {
            let y = if x < 20.0 { 12.0 } else { 14.0 };
            let creature = standing(vec2(x, y), facing, true);
            let mut body = Body::of(&creature, map_of(&rows), (BodyPart::Head, push));
            body.rest();
            let (lowest, _) = lowest_and_hips(&body);
            let found = (lowest - expected).abs();
            assert!(found < 0.04, "{facing:?} {x}: {lowest}");
        }
    }
}

/// Off the ground at 20, to the floor 8 blocks further down.
#[test]
fn a_body_pushed_over_a_ledge_rests_below_it() {
    let mut rows = vec![".".repeat(24); 8];
    rows.extend(vec![format!("{}{}", "#".repeat(10), ".".repeat(14)); 4]);
    rows.push("#".repeat(24));
    for facing in BOTH {
        let mut creature = standing(vec2(17.2, 12.0), facing, false);
        creature.movement.velocity.x = 6.0;
        let mut body = Body::of(&creature, map_of(&rows), (BodyPart::Torso, AXE));
        body.rest();
        let (lowest, hips) = lowest_and_hips(&body);
        assert!((lowest - 24.0).abs() < 0.04, "{facing:?}: {lowest}");
        assert!(hips < 1.5, "{facing:?}: {hips}");
    }
}

/// In every tick, with a hit from each side.
#[test]
fn lengths_hold_and_joints_bend_one_way() {
    for facing in BOTH {
        for push in [AXE, -AXE] {
            let creature = standing(vec2(18.0, 12.0), facing, true);
            let mut body = Body::of(&creature, flat(), (BodyPart::Head, push));
            for tick in 0..90 {
                body.step();
                let off = body.off_its_lengths();
                assert!(off < 0.2, "{facing:?} {push} {tick}: {off}");
                let places = body.limp.places();
                for (i, limb) in body.shape.limbs.iter().enumerate() {
                    let from = places[limb.root] + limb.offset;
                    let way = places[limb.end] - from;
                    // Clockwise from the limb is more than 0, which is left as it hangs.
                    let side = way.normalize().perp_dot(places[limb.bend] - from);
                    let is_leg = i < 2;
                    let forward = -side * facing.sign();
                    let bends = if is_leg { forward } else { -forward };
                    assert!(bends > -0.1, "{facing:?} {push} {tick} {i}: {bends}");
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
                let mut creature = standing(vec2(18.0, 12.0), facing, false);
                if is_armed {
                    creature = standing(vec2(18.0, 12.0), facing, true);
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

/// Against a step two blocks high, whose edge the torso leans on.
#[test]
fn a_body_that_is_held_up_goes_over_the_other_way() {
    let mut rows = vec![".".repeat(20); 7];
    rows.push(format!("{}{}", ".".repeat(11), "#".repeat(9)));
    rows.push("#".repeat(20));
    for facing in BOTH {
        let mut creature = standing(vec2(20.0, 12.0), facing, true);
        creature.kinematics.flinch = 0.4;
        let mut body = Body::of(&creature, map_of(&rows), (BodyPart::Torso, 5.0));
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
                let creature = standing(vec2(18.0, 0.0), facing, false);
                let mut body = Body::of(&creature, flat(), (part, push));
                let point = body.shape.points_of(part)[0];
                let before = body.limp.places();
                (0..5).for_each(|_| body.step());
                let gone = |point: usize| (body.limp.places()[point] - before[point]).x;
                let ahead = (gone(point) - gone(0)) * push.signum();
                assert!(ahead > 0.1, "{facing:?} {push} {part:?}: {ahead}");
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
        let mut creature = standing(vec2(18.0, 12.0), Facing::Right, true);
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
        assert!(gone < 4.0, "{key}: {gone}");
    }
}

/// With the hips so low, as in getting up, that a knee's box around them is in the ground
/// by up to twice what a sweep forgives. Swept from there, the knee would come out below
/// ground that is one character thick.
#[test]
fn a_joint_starts_on_its_hips_side_of_the_ground() {
    let map = flat();
    let at = vec2(18.0, 12.0);
    for facing in BOTH {
        let mut creature = standing(at, facing, false);
        let shape = Shape::of(&creature);
        let knee = shape.sizes[shape.limbs[0].bend];
        for i in 0..=100 {
            let hips = 16.0 - knee + 4.0 * INSET * i as f32 / 200.0;
            creature.kinematics.pose.set(Pose {
                hips: hips - at.y - shape.hips.y,
                ..Pose::NONE
            });
            creature.kinematics.update(0.0, 4.0, facing, 0.0);
            let limp = Limp::new(&creature, &shape, &map, Vec2::ZERO, at);
            for (point, half) in limp.points.iter().zip(&shape.sizes) {
                let bottom = point.at.y + half;
                assert!(bottom <= 16.0 + SLACK, "{facing:?} {hips}: {bottom}");
            }
        }
    }
}

/// Each joint and the weapon, on the map, by what drawing and hits read. It leans from the
/// hit as it falls.
#[test]
fn the_drawn_body_is_where_its_points_are() {
    for facing in BOTH {
        for push in [AXE, -AXE] {
            let mut creature = standing(vec2(18.0, 12.0), facing, true);
            creature.kinematics.flinch = 0.3;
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
                // The hand is turned with the weapon.
                let hand = &creature.kinematics.arm_pairs[0].front_and_back(facing).0;
                let weapon = creature.kinematics.pose.now.weapon * facing.sign();
                assert_eq!(hand.connection.angle, weapon, "{facing:?} {push} {tick}");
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
    let mut creature = standing(vec2(18.0, 4.0), Facing::Right, true);
    creature.kinematics.pose.set(Pose {
        weapon: 0.0,
        ..Pose::NONE
    });
    let height = creature.movement.size.y;
    creature
        .kinematics
        .update(0.0, height, creature.facing, 0.0);
    let mut body = Body::of(&creature, flat(), (BodyPart::Torso, 0.0));
    let tip = body.shape.weapons[0].tip;
    // Lower than the feet, which are at 4, however long the axe is.
    body.limp.points[tip].at.y = 9.0;
    let laid = body.limp.laid(&body.shape);
    let was = creature.movement.position;
    assert!(laid.position.abs_diff_eq(was, 1e-4), "{}", laid.position);
}

/// So one that hangs from it doesn't wait for the ground for ever.
#[test]
fn a_weapon_on_the_ground_counts_as_the_body() {
    let mut rows = vec![".".repeat(20); 9];
    rows[6].replace_range(12..13, "#");
    let creature = standing(vec2(18.0, 6.0), Facing::Right, true);
    let mut body = Body::of(&creature, map_of(&rows), (BodyPart::Torso, 0.0));
    body.step();
    assert!(!body.limp.is_grounded);
    let tip = body.shape.weapons[0].tip;
    body.limp.points[tip].at = vec2(25.0, 11.9);
    body.step();
    assert!(body.limp.is_grounded);
}

/// These round to another sum in another order.
#[test]
fn hits_in_any_order_do_the_same() {
    let creature = standing(vec2(18.0, 12.0), Facing::Right, true);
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
        let creature = standing(vec2(18.0, 12.0), Facing::Right, true);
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
    let whole = standing(vec2(18.0, 12.0), Facing::Right, true);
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
                .step(&body.shape, &body.map, gravity, DT, &PARAMS.fall, None);
            assert!(body.depth() <= SLACK, "{gravity} {push}");
        }
    }
}

// From here on, a creature goes through its whole fall.

/// Hits it as a tick does, by how fast it is pushed. A creature that stumbles falls from
/// any hit.
fn knock_down(creature: &mut Creature, map: &SceneMap, hit: (BodyPart, f32)) {
    if !creature.balance.is_down() {
        creature.balance.state = BalanceState::Stumbling { left: 1 };
    }
    let (part, push) = hit;
    let push = push * Stability::of(creature, 1.0).weight;
    creature.settle(&[(part, push)], &[], 0, false, map, &PARAMS);
}

fn tick(creature: &mut Creature, map: &SceneMap) {
    creature.update(map, DT, &PARAMS);
    creature.settle(&[], &[], 0, false, map, &PARAMS);
}

/// How many ticks it takes until it can act. `None` if it is still down after 600.
fn ticks_down(creature: &mut Creature, map: &SceneMap) -> Option<u32> {
    (0..600).find(|_| {
        let is_up = creature.can_act();
        if !is_up {
            tick(creature, map);
        }
        is_up
    })
}

/// Every point of its limp body is, but for `INSET`.
fn is_out_of_tiles(creature: &Creature, map: &SceneMap) -> bool {
    let shape = Shape::of(creature);
    let points = limp_of(creature).points.iter().zip(&shape.sizes);
    points
        .map(|(point, half)| square(point.at, half - SLACK))
        .all(|bounds| map.is_clear(bounds))
}

/// In the same places as the falls above. One that has no room lies there at the end, and
/// each of the others stands where there is some.
#[test]
fn every_creature_gets_up_where_it_has_room() {
    let mut without_room = 0;
    // The last one is hit in a wall, on its way out of it as it gets up.
    for seed in (1..=40).chain([507]) {
        let mut random = Random(seed * 104_729);
        let map = random.terrain();
        let mut creature = random.creature(&map);
        knock_down(&mut creature, &map, random.hit());
        for _ in 0..random.whole(0, 3) {
            (0..random.whole(1, 60)).for_each(|_| tick(&mut creature, &map));
            knock_down(&mut creature, &map, random.hit());
            // In the air one that was up again waits for the ground to fall.
            if creature.balance.is_down() {
                assert!(is_out_of_tiles(&creature, &map), "{seed}");
            }
        }
        if ticks_down(&mut creature, &map).is_none() {
            without_room += 1;
            assert_eq!(creature.balance.state, BalanceState::Falling { left: 0 });
            let shape = Shape::of(&creature);
            let limp = limp_of(&creature);
            assert_eq!(limp.place_to_stand(&shape, &map, SKIN), None, "{seed}");
            continue;
        }
        assert_eq!(creature.balance, Balance::default(), "{seed}");
        assert_eq!(creature.fallen, None);
        assert!(has_room(&map, creature.movement.position, 4.0), "{seed}");
        if creature.movement.is_grounded {
            let was = creature.movement.position;
            tick(&mut creature, &map);
            assert!(creature.movement.is_grounded, "{seed}");
            assert_eq!(creature.movement.position, was, "{seed}");
        }
    }
    assert!(without_room < 8, "{without_room}");
}

fn limp_of(creature: &Creature) -> &Limp {
    match &creature.fallen {
        Some(Fallen::Limp(limp)) => limp,
        other => panic!("it isn't limp: {other:?}"),
    }
}

/// The time on the ground until it lies has an end, and a body on flat ground is seldom off
/// it for more than 10 ticks. How that compares with an axe is in the comment on `wait` in
/// the params file.
#[test]
fn a_fall_on_flat_ground_is_over_in_time() {
    let fall = &PARAMS.fall;
    let most = fall.settle + fall.wait + fall.get_up + 10;
    let mut random = Random(5);
    let map = flat();
    for _ in 0..30 {
        let mut creature = random.creature(&map);
        creature.movement.position = vec2(random.between(14.0, 24.0), 12.0);
        creature.movement.velocity = vec2(random.between(-14.0, 14.0), 0.0);
        let hit = (BodyPart::Head, AXE * random.one_of(&[1.0, -1.0]));
        knock_down(&mut creature, &map, hit);
        let ticks = ticks_down(&mut creature, &map).unwrap();
        assert!(ticks >= fall.wait + fall.get_up);
        assert!(ticks <= most, "{ticks}");
        assert_eq!(creature.movement.position.y, 12.0);
    }
}

/// No part of the body, from the tick of the hit until it stands again, goes further in a
/// tick than a fall can take it.
#[test]
fn nothing_jumps_from_the_hit_until_it_stands() {
    let places = |creature: &Creature| -> Vec<Vec2> {
        let mut parts: Vec<(String, Vec2)> = Vec::new();
        for drawn in creature.parts() {
            match drawn {
                Drawn::Part(part) => parts.push((format!("{:?}", part.which), part.centre)),
                Drawn::Weapon(held) => parts.push(("weapon".to_string(), held.grip)),
            }
        }
        parts.sort_by(|a, b| a.0.cmp(&b.0));
        let corner = creature.movement.position;
        parts.into_iter().map(|(_, at)| corner + at).collect()
    };
    for facing in BOTH {
        for push in [AXE, -AXE] {
            let map = flat();
            let mut creature = standing(vec2(18.0, 12.0), facing, true);
            knock_down(&mut creature, &map, (BodyPart::Head, push));
            for number in 0..90 {
                let before = places(&creature);
                tick(&mut creature, &map);
                let gone = before.iter().zip(places(&creature));
                let furthest = gone.map(|(a, b)| a.distance(b)).fold(0.0, f32::max);
                assert!(furthest < 0.6, "{facing:?} {push} {number}: {furthest}");
            }
            assert!(creature.can_act());
        }
    }
}

/// By their weights, without the weapon's. The dump and the overlay show both.
#[test]
fn a_limp_creature_has_the_speed_and_the_ground_of_its_points() {
    let map = flat();
    let mut creature = standing(vec2(18.0, 8.0), Facing::Right, true);
    creature.movement.is_grounded = true;
    knock_down(&mut creature, &map, (BodyPart::Head, AXE));
    let mut grounds = Vec::new();
    while limp_of(&creature).calm == 0 {
        tick(&mut creature, &map);
        let shape = Shape::of(&creature);
        let limp = limp_of(&creature);
        let [mut sum, mut weight] = [Vec2::ZERO, Vec2::ZERO];
        for (i, point) in limp.points.iter().enumerate() {
            if shape.is_of_the_body(i) {
                sum += point.velocity * shape.weights[i];
                weight += shape.weights[i];
            }
        }
        let movement = &creature.movement;
        assert!(movement.velocity.abs_diff_eq(sum / weight, 1e-3));
        assert_eq!(movement.is_grounded, limp.is_grounded);
        grounds.push(movement.is_grounded);
        assert!(grounds.len() < 300, "it never rests");
    }
    assert!(grounds.contains(&false) && grounds.contains(&true));
}

/// Until it would get up, if it has the room.
fn until_it_has_lain(creature: &mut Creature, map: &SceneMap) {
    for _ in 0..300 {
        if creature.balance.state == (BalanceState::Falling { left: 0 }) {
            return;
        }
        tick(creature, map);
    }
    panic!("it never lies: {:?}", creature.balance);
}

/// A body that was knocked down on flat ground and lies there, on another map.
fn lying_in(rows: &[impl AsRef<str>], x: f32, facing: Facing) -> (Creature, SceneMap) {
    let mut creature = standing(vec2(18.0, 12.0), facing, false);
    let map = flat();
    knock_down(&mut creature, &map, (BodyPart::Head, 0.0));
    until_it_has_lain(&mut creature, &map);
    let shape = Shape::of(&creature);
    let Some(Fallen::Limp(limp)) = &mut creature.fallen else {
        panic!("it isn't limp");
    };
    let by = x - shape.frame(&limp.places()).0.x;
    limp.points.iter_mut().for_each(|point| point.at.x += by);
    creature.movement.position.x += by;
    (creature, map_of(rows))
}

/// As in the params for tests.
const SKIN: f32 = 0.02;

/// Where a body on the ground at 16 with its hips at `x` would stand.
fn place(rows: &[&str], x: f32, facing: Facing) -> Option<Place> {
    let (creature, map) = lying_in(rows, x, facing);
    limp_of(&creature).place_to_stand(&Shape::of(&creature), &map, SKIN)
}

#[test]
fn the_nearest_place_with_room_counts() {
    let assert_place = |rows: &[&str], x, expected: Option<f32>| {
        for facing in BOTH {
            let found = place(rows, x, facing);
            assert_eq!(found.is_some(), expected.is_some(), "{rows:?} {x}");
            if let (Some(found), Some(expected)) = (found, expected) {
                assert!(found.is_grounded);
                let at = vec2(expected, 12.0);
                assert!(found.at.abs_diff_eq(at, 1e-4), "{rows:?} {x}: {}", found.at);
            }
        }
    };
    let open = "....................";
    let floor = "####################";
    let with = |row| [open, open, open, open, open, open, row, open, floor];
    // Where it lies, or flush with what is at the height of its head.
    assert_place(&with(open), 18.6, Some(17.6));
    let on_the_right = with("..........#.........");
    assert_place(&on_the_right, 18.6, Some(17.6));
    assert_place(&on_the_right, 19.6, Some(18.0));
    let on_the_left = with("........#...........");
    assert_place(&on_the_left, 18.4, Some(18.0));
    // A hole as wide as it is. Its hips have to be in there, or close beside it.
    let hole = with("########.###########");
    assert_place(&hole, 16.2, Some(16.0));
    assert_place(&hole, 18.0 + BESIDE - 0.02, Some(16.0));
    assert_place(&hole, 16.0 - BESIDE + 0.02, Some(16.0));
    assert_place(&hole, 18.0 + BESIDE + 0.02, None);
    assert_place(&hole, 16.0 - BESIDE - 0.02, None);
    assert_place(&with(floor), 18.4, None);
    // Its ground is up to two blocks below it.
    for (above, is_grounded) in [(1.8, true), (2.2, false)] {
        let (mut creature, map) = lying_in(&with(open), 18.6, Facing::Right);
        let shape = Shape::of(&creature);
        let Some(Fallen::Limp(limp)) = &mut creature.fallen else {
            panic!("it isn't limp");
        };
        limp.points.iter_mut().for_each(|point| point.at.y -= above);
        let found = limp.place_to_stand(&shape, &map, SKIN).unwrap();
        assert_eq!(found.is_grounded, is_grounded, "{above}");
        assert_eq!(found.at.y == 12.0, is_grounded, "{above}");
    }
    // A step up at 20.
    let step = with(open);
    let step = [&step[..7], &["..........##########", floor]].concat();
    assert_place(&step, 18.8, Some(17.8));
    assert_place(&step, 19.8, Some(18.0));
}

/// Upside down, as one that hangs from a ledge by its feet: its head is less than two blocks
/// over the ground, and its hips can be more than a hitbox over it.
#[test]
fn a_place_on_the_ground_goes_before_one_in_the_air() {
    let map = flat();
    for facing in BOTH {
        let creature = standing(vec2(18.0, 2.0), facing, false);
        let shape = Shape::of(&creature);
        // The hips over the ground, and whether a hitbox on it still has them in it.
        for (over, is_grounded) in [(4.2, false), (3.8, true)] {
            let mut limp = Limp::new(&creature, &shape, &map, Vec2::ZERO, vec2(18.0, 2.0));
            let hips = shape.frame(&limp.places()).0;
            let to = vec2(hips.x, 16.0 - over);
            for point in &mut limp.points {
                point.at = to - (point.at - hips);
            }
            let above = 16.0 - limp.lowest(&shape);
            assert!((0.0..REACH).contains(&above), "{above}");
            let found = limp.place_to_stand(&shape, &map, SKIN).unwrap();
            assert_eq!(found.is_grounded, is_grounded, "{over}");
            // In the air the nearest is where the hips are, and on the ground it is lower.
            let y = if is_grounded {
                12.0
            } else {
                to.y - shape.hips.y
            };
            assert!((found.at.y - y).abs() < 1e-4, "{over}: {}", found.at);
        }
    }
}

/// It stays down for as long as there is a roof over it and no key is held, and is hit there
/// as anywhere.
#[test]
fn a_creature_with_no_room_stays_down() {
    let mut rows = vec![".".repeat(20); 6];
    rows.push("#".repeat(20));
    rows.push(".".repeat(20));
    rows.push("#".repeat(20));
    for facing in BOTH {
        let (mut creature, map) = lying_in(&rows, 18.0, facing);
        // Its limbs can still sink a little once it lies.
        (0..60).for_each(|_| tick(&mut creature, &map));
        let start = creature.clone();
        assert_eq!(ticks_down(&mut creature, &map), None);
        assert!(creature == start);
        knock_down(&mut creature, &map, (BodyPart::Torso, AXE));
        let wait = PARAMS.fall.wait;
        assert_eq!(creature.balance.state, BalanceState::Falling { left: wait });
        assert_eq!(ticks_down(&mut creature, &map), None);
        assert!(creature != start);
        // Until the roof is gone.
        let ticks = ticks_down(&mut creature, &flat());
        assert_eq!(ticks, Some(PARAMS.fall.get_up));
    }
}

/// Beside a wall that its hitbox overlaps as it lies: it goes to the clear place in equal
/// steps. Hit on the way, its points start from in there, and not from in the wall.
#[test]
fn a_creature_gets_up_clear_of_a_wall_in_equal_steps() {
    let wall = "..........##########";
    let rows = [[wall; 8].as_slice(), &["####################"]].concat();
    let (mut creature, map) = lying_in(&rows, 19.8, Facing::Right);
    let from = creature.movement.position;
    let to = vec2(18.0, 12.0);
    assert!(from.x > 18.6);
    let ticks = PARAMS.fall.get_up;
    for number in 1..=ticks {
        tick(&mut creature, &map);
        let expected = from.lerp(to, number as f32 / ticks as f32);
        let at = creature.movement.position;
        assert!(at.abs_diff_eq(expected, 1e-3), "{number}: {at}");

        let mut hit = creature.clone();
        knock_down(&mut hit, &map, (BodyPart::Head, AXE));
        assert!(is_out_of_tiles(&hit, &map), "{number}");
    }
    assert_eq!(creature.movement.position, to);
    assert!(creature.can_act());
}

/// By its axe, whose tip is on a ledge two blocks thick: it lets go, and falls on its
/// feet.
#[test]
fn a_body_that_hangs_over_a_drop_lets_go() {
    let mut rows = vec![".".repeat(20); 4];
    rows.push(format!("{}##{}", ".".repeat(8), ".".repeat(10)));
    rows.extend(vec![".".repeat(20); 6]);
    rows.push("#".repeat(20));
    let map = map_of(&rows);
    let mut creature = standing(vec2(21.0, 9.0), Facing::Left, true);
    knock_down(&mut creature, &map, (BodyPart::Head, 0.0));
    let tip = Shape::of(&creature).weapons[0].tip;
    let Some(Fallen::Limp(limp)) = &mut creature.fallen else {
        panic!("it isn't limp");
    };
    // The weapon lies on the ledge, held there. However long it is, the hips come to hang
    // beside the ledge and below its top, where the body can't get up on it.
    let by = vec2(20.8 - limp.points[0].at.x, 7.9 - limp.points[tip].at.y);
    limp.points.iter_mut().for_each(|point| {
        point.at += by;
        point.velocity = Vec2::ZERO;
    });
    let shape = Shape::of(&creature);
    until_it_has_lain(&mut creature, &map);
    let lowest = limp_of(&creature).lowest(&shape);
    assert!(lowest < 16.0, "it doesn't hang: {lowest}");
    tick(&mut creature, &map);
    assert!(!creature.movement.is_grounded);
    let ticks = ticks_down(&mut creature, &map);
    assert_eq!(ticks, Some(PARAMS.fall.get_up - 1));
    (0..60).for_each(|_| tick(&mut creature, &map));
    assert!(creature.movement.is_grounded && creature.can_act());
    assert_eq!(creature.movement.position.y, 18.0);
}

/// From here on, without room where it lies.
fn towards(way: Option<Facing>) -> Direction {
    match way {
        Some(Facing::Left) => Direction::Left,
        Some(Facing::Right) => Direction::Right,
        None => Direction::None,
    }
}

/// Open from 0 to 10 and from 28 on, with a roof two blocks over the ground between.
const GAP: [&str; 9] = [
    OPEN,
    OPEN,
    OPEN,
    OPEN,
    OPEN,
    OPEN,
    ".....#########......",
    OPEN,
    "####################",
];
const OPEN: &str = "....................";

/// The way of the key that is held, feet first and head first. It faces that way, and gets up
/// at the end of the roof. Held on, the key does nothing until it is up, and then it walks.
#[test]
fn a_creature_crawls_out_of_a_low_gap() {
    for facing in BOTH {
        for (way, end) in [(Facing::Left, 8.0), (Facing::Right, 28.0)] {
            let (mut creature, map) = lying_in(&GAP, 19.0, facing);
            creature.actions.direction = towards(Some(way));
            let start = creature.movement.position.x;
            let mut ticks = 0.0;
            loop {
                let before = creature.movement.position.x;
                tick(&mut creature, &map);
                assert_eq!(creature.facing, way);
                if matches!(creature.balance.state, BalanceState::GettingUp { .. }) {
                    break;
                }
                let gone = (creature.movement.position.x - before) * way.sign();
                // As it turns, its knees and its arms, which change sides, hold it back.
                let least = if ticks == 0.0 { -0.25 } else { 0.0 };
                assert!(gone > least, "{facing:?} {way:?} {ticks}: {gone}");
                // The speed in the dump is the one it goes at, once its limbs follow.
                let shown = creature.movement.velocity.x * way.sign() * DT;
                assert!(
                    ticks < 30.0 || shown > 0.55 * gone,
                    "{ticks}: {shown} {gone}"
                );
                // Its knees are on the side that it faces now, once it has turned.
                let leg = &creature.kinematics.leg_set.legs[0];
                let knee = leg.upper.angle - leg.lower.angle;
                let has_turned = creature.kinematics.turn.tick == 0;
                assert!(!has_turned || knee * way.sign() <= 0.0, "{ticks}: {knee}");
                assert!(is_out_of_tiles(&creature, &map), "{ticks}");
                ticks += 1.0;
                assert!(ticks < 600.0, "{facing:?} {way:?}: it never gets out");
            }
            let speed = (creature.movement.position.x - start).abs() / (ticks * DT);
            let part = speed / PARAMS.fall.crawl_speed;
            assert!((0.6..1.0).contains(&part), "{facing:?} {way:?}: {part}");
            let ticks = ticks_down(&mut creature, &map);
            assert_eq!(ticks, Some(PARAMS.fall.get_up - 1));
            assert_eq!(creature.movement.position, vec2(end, 12.0));
            assert_eq!(creature.balance, Balance::default());
            tick(&mut creature, &map);
            assert!(creature.movement.velocity.x * way.sign() > 0.0);
        }
    }
}

/// Out of a gap that is closed at the left, first the wrong way and then back.
#[test]
fn a_creature_can_turn_as_it_crawls() {
    let mut rows = GAP;
    rows[7] = "#####...............";
    for facing in BOTH {
        let (mut creature, map) = lying_in(&rows, 15.0, facing);
        for (way, ticks) in [(Facing::Left, 200), (Facing::Right, 20), (Facing::Left, 20)] {
            creature.actions.direction = towards(Some(way));
            for _ in 0..ticks {
                tick(&mut creature, &map);
                assert_eq!(creature.facing, way);
                assert_eq!(creature.balance.state, BalanceState::Falling { left: 0 });
                assert!(is_out_of_tiles(&creature, &map));
            }
        }
        creature.actions.direction = Direction::Right;
        assert!(ticks_down(&mut creature, &map).is_some());
        assert_eq!(creature.movement.position, vec2(28.0, 12.0));
    }
}

/// It pushes against the end without shaking, and gets up once there is room.
#[test]
fn a_creature_that_is_closed_in_lies_still() {
    let mut rows = GAP;
    rows[7] = "#######......#######";
    for facing in BOTH {
        for way in BOTH {
            let (mut creature, map) = lying_in(&rows, 19.6, facing);
            creature.actions.direction = towards(Some(way));
            assert_eq!(ticks_down(&mut creature, &map), None);
            let before = creature.clone();
            for direction in [towards(Some(way)), Direction::None] {
                creature.actions.direction = direction;
                tick(&mut creature, &map);
                let points = limp_of(&creature).points.iter();
                let gone = points
                    .zip(&limp_of(&before).points)
                    .map(|(a, b)| a.at.distance(b.at));
                assert!(gone.fold(0.0, f32::max) < 1e-3, "{facing:?} {way:?}");
            }
            assert!(ticks_down(&mut creature, &flat()).is_some());
        }
    }
}

/// Off the end of a gap six blocks up. It falls, and gets up on the ground below with no
/// new wait: once it lies there, or on its way if a hand still touches the ledge. An arm can
/// also catch the edge. Then it hangs there and lets go as any other body, and that is the
/// only way to get up in the air.
#[test]
fn a_creature_that_crawls_over_an_edge_falls_and_gets_up_below() {
    let mut rows = GAP.to_vec();
    let ledge = "##############......";
    rows.splice(8.., [ledge, ledge, ledge, "####################"]);
    let mut below = 0;
    for facing in BOTH {
        for x in [23.0, 23.6, 24.2, 24.8] {
            let (mut creature, map) = lying_in(&rows, x, facing);
            creature.actions.direction = Direction::Right;
            let mut before = creature.clone();
            let mut ticks = 0;
            while matches!(creature.fallen, Some(Fallen::Limp(_))) {
                assert_eq!(creature.balance.state, BalanceState::Falling { left: 0 });
                before = creature.clone();
                tick(&mut creature, &map);
                // In the air there is nothing to crawl on.
                if let Some(Fallen::Limp(limp)) = &creature.fallen {
                    assert!(!limp.crawls || limp_of(&before).is_grounded, "{ticks}");
                }
                ticks += 1;
                assert!(ticks < 400, "{facing:?} {x}: it never gets up");
            }
            if creature.movement.is_grounded {
                ticks_down(&mut creature, &map).unwrap();
                assert_eq!(creature.movement.position.y, 18.0, "{facing:?} {x}");
                below += 1;
            } else {
                assert!(!limp_of(&before).crawls, "{facing:?} {x}");
            }
        }
    }
    assert!(below > 4, "{below}");
}

/// With a wall right behind it, where a head or an arm meets the wall before the hips are
/// under the hole.
#[test]
fn a_creature_gets_up_in_a_hole_in_the_roof() {
    let mut rows = GAP;
    rows[..7].fill("##############.#####");
    rows[7] = "...............#####";
    for facing in BOTH {
        let (mut creature, map) = lying_in(&rows, 20.0, facing);
        creature.actions.direction = Direction::Right;
        assert!(ticks_down(&mut creature, &map).is_some(), "{facing:?}");
        assert_eq!(creature.movement.position, vec2(28.0, 12.0));
    }
}

/// Four blocks over the ground, on the point of slipping off what holds it. A held key
/// doesn't start a crawl where there is room.
#[test]
fn a_creature_with_room_in_the_air_doesnt_crawl() {
    let (mut creature, map) = lying_in(&GAP, 34.0, Facing::Left);
    let Some(Fallen::Limp(limp)) = &mut creature.fallen else {
        panic!("it isn't limp");
    };
    for point in &mut limp.points {
        point.at.y -= 4.0;
        point.velocity.x = 6.0;
    }
    creature.actions.direction = Direction::Right;
    tick(&mut creature, &map);
    let ticks = PARAMS.fall.get_up - 1;
    assert_eq!(
        creature.balance.state,
        BalanceState::GettingUp { left: ticks }
    );
    assert!(!creature.movement.is_grounded);
    assert_eq!(creature.facing, Facing::Left);
}

/// It has to lie for as long as after any hit before it goes on, and faces as it did.
#[test]
fn a_hit_stops_a_crawl() {
    let (mut creature, map) = lying_in(&GAP, 19.0, Facing::Right);
    creature.actions.direction = Direction::Right;
    (0..30).for_each(|_| tick(&mut creature, &map));
    knock_down(&mut creature, &map, (BodyPart::Torso, AXE));
    creature.actions.direction = Direction::Left;
    let wait = PARAMS.fall.wait;
    assert_eq!(creature.balance.state, BalanceState::Falling { left: wait });
    assert!(!limp_of(&creature).lies(&PARAMS.fall));
    let mut ticks = 0;
    while creature.balance.state != (BalanceState::Falling { left: 0 }) {
        tick(&mut creature, &map);
        ticks += 1;
        assert_eq!(creature.facing, Facing::Right);
        assert!(ticks < 200, "it never lies");
    }
    assert!(ticks >= wait);
    tick(&mut creature, &map);
    assert_eq!(creature.facing, Facing::Left);
    assert!(ticks_down(&mut creature, &map).is_some());
    assert_eq!(creature.movement.position, vec2(8.0, 12.0));
}

#[test]
fn the_way_out_is_the_nearer_one() {
    let way_out = |rows: &[&str], x, facing| {
        let (creature, map) = lying_in(rows, x, facing);
        limp_of(&creature).way_out(&Shape::of(&creature), &map)
    };
    let assert_way = |rows: &[&str], x, expected| {
        for facing in BOTH {
            let found = way_out(rows, x, facing);
            assert_eq!(found, expected, "{rows:?} {x} {facing:?}");
        }
    };
    let (left, right) = (Some(Facing::Left), Some(Facing::Right));
    assert_way(&GAP, 17.0, left);
    assert_way(&GAP, 21.0, right);
    // As many columns either way, with the roof a tile shorter at the left.
    for facing in BOTH {
        let (creature, mut map) = lying_in(&GAP, 19.5, facing);
        for row in &mut map.tiles[12..14] {
            row[10].update("utility:air".to_string());
        }
        let way = limp_of(&creature).way_out(&Shape::of(&creature), &map);
        assert_eq!(way, Some(facing));
    }
    let with = |row, ground: &[&'static str]| {
        let mut rows = GAP.to_vec();
        rows[7] = row;
        rows.splice(8.., ground.iter().copied());
        rows
    };
    let floor = "####################";
    assert_way(&with("#######.............", &[floor]), 17.0, right);
    assert_way(&with(".............#######", &[floor]), 21.0, left);
    assert_way(&with("#######......#######", &[floor]), 17.0, None);
    // Down a step or a drop, but not up one.
    let hole = "###########.########";
    assert_way(&with(OPEN, &[hole, floor]), 19.0, right);
    assert_way(&with(OPEN, &[hole, hole, hole, floor]), 19.0, right);
    // To the map's end, and off it through a hole in the ground.
    let mut rows = with("....................", &[floor]);
    rows[6] = "...#################";
    assert_way(&rows, 31.0, left);
    rows[6] = floor;
    assert_way(&rows, 31.0, None);
    assert_way(&with("#######.............", &[hole]), 19.0, None);
}

/// Down two steps, by how high a body is. One of four blocks has room at the first, and one
/// of six only at the second, which is four blocks deep.
#[test]
fn a_way_out_goes_down_each_drop() {
    let map = map_of(&[
        "####################",
        "......##############",
        "###......###########",
        "######.#############",
        "######......########",
        "####################",
    ]);
    let columns = |height| columns_to_room(&map, vec2(3.5, 3.5), vec2(2.0, height), Facing::Right);
    assert_eq!(columns(2.0), Some(0));
    assert_eq!(columns(4.0), Some(3));
    assert_eq!(columns(6.0), Some(9));
    assert_eq!(columns(8.0), None);
}

/// Beside a gap that a body can lie in, one that is half as high goes nowhere.
#[test]
fn no_way_out_goes_through_a_gap_that_is_too_low() {
    let mut map = map_of(&GAP);
    let (creature, _) = lying_in(&GAP, 19.0, Facing::Left);
    let way_out = |map: &SceneMap| limp_of(&creature).way_out(&Shape::of(&creature), map);
    assert_eq!(way_out(&map), Some(Facing::Left));
    map.tiles[14][14].update("test:grass".to_string());
    assert_eq!(way_out(&map), Some(Facing::Right));
}

/// In a tunnel with holes, drops and shafts, in rock. Whoever lies in it without room gets
/// up if there is a way out of it, and lies still if not. No point is in a tile on the way.
#[test]
fn every_creature_crawls_to_where_it_has_room() {
    let (mut out, mut closed_in) = (0, 0);
    for seed in 1..=60 {
        let mut random = Random(seed * 15_485_863);
        let facing = random.one_of(&BOTH);
        let x = random.between(16.0, 24.0);
        let rows = random.tunnel();
        let (mut creature, map) = lying_in(&rows, x, facing);
        let shape = Shape::of(&creature);
        let limp = limp_of(&creature);
        let mut points = limp.points.iter().zip(&shape.sizes);
        let fits = points.all(|(point, half)| map.is_clear(square(point.at, *half)));
        if !fits || limp.place_to_stand(&shape, &map, SKIN).is_some() {
            continue;
        }
        let mut ticks = 0;
        while creature.balance.is_down() {
            let before = creature.clone();
            creature.actions.direction = towards(creature.way_out(&map));
            tick(&mut creature, &map);
            if creature == before {
                assert_eq!(creature.way_out(&map), None, "{seed}");
                break;
            }
            if let Some(Fallen::Limp(_)) = creature.fallen {
                assert!(is_out_of_tiles(&creature, &map), "{seed}");
            }
            ticks += 1;
            assert!(ticks < 900, "{seed}: it never gets out");
        }
        if creature.balance.is_down() {
            closed_in += 1;
        } else {
            out += 1;
            assert!(has_room(&map, creature.movement.position, 4.0), "{seed}");
        }
    }
    assert!(out > 20 && closed_in > 5, "{out} {closed_in}");
}
