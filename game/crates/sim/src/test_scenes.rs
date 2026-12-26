//! Small maps that each ask one question about movement or a fight. The tests, headless
//! runs and the window share them (docs/spec/debug-tools.md#test-scenes).

#[cfg(test)]
mod tests;

use glam::{Vec2, vec2};

use crate::dummy::DummyStart;
use crate::kinematics::Facing;
use crate::scene::{Scene, SceneMap};

#[derive(Debug, PartialEq)]
pub struct TestScene {
    pub name: &'static str,
    /// What a run in it shows.
    pub question: &'static str,
    /// Where the player starts: its hitbox's top-left corner, in blocks.
    pub start: Vec2,
    pub dummy: Option<DummyStart>,
    /// Everyone in it has just let go of their balance, and lies there with no speed.
    pub starts_down: bool,
    /// One string for each row of tiles, from the top. `tile_key` says what
    /// each character is.
    rows: &'static [&'static str],
}

/// The player is 1 x 2 blocks, so it stands on row 8 at y = 6. Its jump rises
/// 2.66 blocks and carries a walk 6.9 blocks, which these are sized from.
pub static TEST_SCENES: [TestScene; 12] = [
    TestScene {
        name: "flat",
        question: "Does a body stay put, and how high and far does it jump?",
        start: vec2(4.0, 6.0),
        dummy: None,
        starts_down: false,
        rows: &LEVEL_GROUND,
    },
    TestScene {
        name: "wall",
        question: "Does a wall stop a walk?",
        start: vec2(8.0, 6.0),
        dummy: None,
        starts_down: false,
        rows: &[
            "............#.......",
            "............#.......",
            "............#.......",
            "............#.......",
            "............#.......",
            "............#.......",
            "............#.......",
            "............#.......",
            "####################",
            "####################",
        ],
    },
    TestScene {
        name: "step",
        question: "Does a step one block high stop a walk, and does a jump get onto it?",
        start: vec2(6.0, 6.0),
        dummy: None,
        starts_down: false,
        rows: &[
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
            "....................",
            "..........##########",
            "####################",
            "####################",
        ],
    },
    TestScene {
        name: "gap",
        question: "Does a jump clear a gap that a walk falls into?",
        start: vec2(4.0, 6.0),
        dummy: None,
        starts_down: false,
        rows: &[
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "######.....#############",
            "######.....#############",
        ],
    },
    TestScene {
        name: "ceiling",
        question: "Does a low roof cut a jump short?",
        start: vec2(9.0, 6.0),
        dummy: None,
        starts_down: false,
        rows: &[
            "....................",
            "....................",
            "....................",
            "....................",
            "......########......",
            "....................",
            "....................",
            "....................",
            "####################",
            "####################",
        ],
    },
    TestScene {
        name: "corner",
        question: "Does pushing a wall slow a fall, or count as ground?",
        start: vec2(5.0, 1.0),
        dummy: None,
        starts_down: false,
        rows: &[
            "#####...............",
            "#####...............",
            "#####...............",
            "#####...............",
            "#####...............",
            "#####...............",
            "#####...............",
            "#####...............",
            "####################",
            "####################",
        ],
    },
    TestScene {
        name: "edge",
        question: "What happens at the map's end?",
        start: vec2(16.0, 6.0),
        dummy: None,
        starts_down: false,
        rows: &LEVEL_GROUND,
    },
    TestScene {
        name: "dummy",
        question: "Does a swing hit a dummy, and does a walk pass through it?",
        start: vec2(6.0, 6.0),
        // 3 blocks from the player, with 9 blocks of ground behind it.
        dummy: Some(DummyStart {
            start: vec2(10.0, 6.0),
            facing: Facing::Left,
            weapon: None,
            swings_every: None,
        }),
        starts_down: false,
        rows: &LEVEL_GROUND,
    },
    TestScene {
        name: "brink",
        question: "Does a hit push a dummy off a ledge, and into a wall?",
        start: vec2(5.0, 6.0),
        // 3 blocks from the player, and its back to the edge.
        dummy: Some(DummyStart {
            start: vec2(9.0, 6.0),
            facing: Facing::Left,
            weapon: None,
            swings_every: None,
        }),
        starts_down: false,
        // The pit is two blocks deep, so that a jump gets out of it.
        rows: &[
            "............#.......",
            "............#.......",
            "............#.......",
            "............#.......",
            "............#.......",
            "............#.......",
            "............#.......",
            "............#.......",
            "##########..########",
            "##########..########",
            "####################",
            "####################",
        ],
    },
    TestScene {
        name: "duel",
        question: "What does a dummy that swings back do to the player?",
        start: vec2(96.0, 6.0),
        // 3 blocks from the player.
        dummy: Some(DummyStart {
            start: vec2(100.0, 6.0),
            facing: Facing::Left,
            weapon: Some("test:iron_axe"),
            swings_every: Some(SWING_EVERY),
        }),
        starts_down: false,
        rows: &LONG_GROUND,
    },
    TestScene {
        name: "pen",
        question: "What does a hit or a parry do with a wall or a ledge close behind?",
        // The wall is just behind the player.
        start: vec2(1.2, 6.0),
        // In reach of the player, and about halfway between the wall and the ledge.
        dummy: Some(DummyStart {
            start: vec2(3.3, 6.0),
            facing: Facing::Left,
            weapon: Some("test:iron_axe"),
            swings_every: Some(SWING_EVERY),
        }),
        starts_down: false,
        // The pit is the one in `brink`.
        rows: &[
            "#.......############",
            "#.......############",
            "#.......############",
            "#.......############",
            "#.......############",
            "#.......############",
            "#.......############",
            "#.......############",
            "######..############",
            "######..############",
            "####################",
            "####################",
        ],
    },
    TestScene {
        name: "crawl",
        question: "Does a fallen creature crawl out of a gap one block high?",
        start: vec2(8.5, 6.0),
        // Nearer to the right end, and the player to the left one.
        dummy: Some(DummyStart {
            start: vec2(13.0, 6.0),
            facing: Facing::Left,
            weapon: None,
            swings_every: None,
        }),
        // No hit of an axe takes a body into such a gap, so both start in there.
        starts_down: true,
        rows: &[
            "#......................#",
            "#......................#",
            "#......................#",
            "#......................#",
            "#......................#",
            "#......................#",
            "#.....##########.......#",
            "#......................#",
            "########################",
            "########################",
        ],
    },
];

/// How long from one swing of the dummy in `duel` and in `pen` to the next, in ticks.
const SWING_EVERY: u64 = 120;

const LEVEL_GROUND: [&str; 10] = [
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "####################",
    "####################",
];

/// 160 wide, with a wall at each end. Each miss takes the dummy in `duel` a step forward,
/// so it needs room for minutes of them.
const LONG_GROUND: [&str; 10] = [
    BETWEEN_WALLS,
    BETWEEN_WALLS,
    BETWEEN_WALLS,
    BETWEEN_WALLS,
    BETWEEN_WALLS,
    BETWEEN_WALLS,
    BETWEEN_WALLS,
    BETWEEN_WALLS,
    LONG_ROW,
    LONG_ROW,
];

const BETWEEN_WALLS: &str = concat!(
    "#...................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "....................",
    "...................#",
);

const LONG_ROW: &str = concat!(
    "####################",
    "####################",
    "####################",
    "####################",
    "####################",
    "####################",
    "####################",
    "####################",
);

/// `None` if there is no scene of that name. Needs no assets.
pub fn get(name: &str) -> Option<&'static TestScene> {
    TEST_SCENES.iter().find(|scene| scene.name == name)
}

/// All of them, with commas between, for messages.
pub fn names() -> String {
    TEST_SCENES.each_ref().map(|scene| scene.name).join(", ")
}

impl TestScene {
    /// `data::assets::init` comes first.
    pub fn map(&self) -> SceneMap {
        let width = self.rows[0].len();
        let mut map = SceneMap::new(width as u32, self.rows.len() as u32);
        for (tiles, row) in map.tiles.iter_mut().zip(self.rows) {
            for (tile, character) in tiles.iter_mut().zip(row.chars()) {
                tile.update(tile_key(character).to_string());
            }
        }
        map
    }

    /// `data::assets::init` comes first.
    pub fn scene(&self) -> Scene {
        Scene {
            scene_id: self.name.to_string(),
            name: self.name.to_string(),
            description: self.question.to_string(),
            starts: Vec::new(),
            tiles: self.map(),
        }
    }
}

fn tile_key(character: char) -> &'static str {
    match character {
        '#' => "test:grass",
        '.' => "utility:air",
        _ => panic!("Scene Error: No tile for '{character}'"),
    }
}
