use super::*;
use crate::assets::{self, DataFormat};
use crate::items::ItemType;

fn parse(text: &str) -> Result<MoveRegistryData, String> {
    DataFormat::Ron.parse(text.as_bytes())
}

fn parse_moveset(text: &str) -> Result<MovesetRegistryData, String> {
    DataFormat::Ron.parse(text.as_bytes())
}

const CHOP: &str = r#"(
    kind: Strike(damage: 20, own_push: 80, line: High), cost: 17, startup: 20, active: 4, recovery: 22,
    walk: (0.4, 0, 1), push: 170, reach: (0.8, 0.4, 0),
    poses: [(tick: 11, pose: "a:up"), (tick: 24, pose: "a:down")],
)"#;
const STRIKE: &str = "Strike(damage: 20, own_push: 80, line: High)";
const PARRY: &str = "Parry(ticks: (21, 23), lines: [Mid, Low], stumble: 30)";

#[test]
fn a_move_has_a_kind_three_phases_and_key_poses() {
    let key_pose = |tick, pose: &str| KeyPose {
        tick,
        pose: pose.to_string(),
    };
    let chop = MoveRegistryData {
        kind: MoveKind::Strike {
            damage: 20.0,
            own_push: 80.0,
            line: Line::High,
        },
        cost: 17.0,
        startup: 20,
        active: 4,
        recovery: 22,
        walk: (0.4, 0.0, 1.0),
        push: 170.0,
        reach: (0.8, 0.4, 0.0),
        poses: vec![key_pose(11, "a:up"), key_pose(24, "a:down")],
    };
    assert_eq!(parse(CHOP), Ok(chop));
    let parry = parse(&CHOP.replace(STRIKE, PARRY)).unwrap();
    let block = MoveKind::Parry {
        ticks: (21, 23),
        lines: vec![Line::Mid, Line::Low],
        stumble: 30,
    };
    assert_eq!(parry.kind, block);
}

#[test]
fn what_a_move_doesnt_have_is_an_error() {
    for (from, to, named) in [
        ("startup", "start", "start"),
        ("pose:", "key:", "key"),
        ("Strike", "Dodge", "Dodge"),
        ("damage: 20, ", "", "damage"),
        (", own_push: 80", "", "own_push"),
        (", line: High", "", "line"),
        ("line: High", "line: Up", "Up"),
        // It is a field of the move, not of its kind.
        ("damage: 20", "damage: 20, push: 1", "push"),
        ("active: 4,", "", "active"),
        ("cost: 17,", "", "cost"),
        (" push: 170,", "", "push"),
        ("reach: (0.8, 0.4, 0),", "", "reach"),
    ] {
        let error = parse(&CHOP.replace(from, to)).unwrap_err();
        assert!(error.contains(&format!("`{named}`")), "{error}");
    }
    let parry = CHOP.replace(STRIKE, PARRY);
    for (from, to, named) in [
        ("ticks: (21, 23), ", "", "ticks"),
        (", lines: [Mid, Low]", "", "lines"),
        ("Low", "Lowest", "Lowest"),
        (", stumble: 30", "", "stumble"),
        // What only a strike has.
        ("ticks: ", "damage: 20, ticks: ", "damage"),
        ("ticks: ", "own_push: 80, ticks: ", "own_push"),
        ("ticks: ", "line: High, ticks: ", "line"),
    ] {
        let error = parse(&parry.replace(from, to)).unwrap_err();
        assert!(error.contains(&format!("`{named}`")), "{error}");
    }
    assert!(parse(&CHOP.replace(STRIKE, "Parry")).is_err());
    for not_ticks in ["-1", "0.5"] {
        let wrong = parry.replace("stumble: 30", &format!("stumble: {not_ticks}"));
        assert!(parse(&wrong).is_err(), "{not_ticks}");
    }
    for parrys_own in ["ticks: (21, 23)", "lines: [Mid]", "stumble: 30"] {
        let strike = CHOP.replace("line: High", &format!("line: High, {parrys_own}"));
        assert!(parse(&strike).is_err(), "a strike has no `{parrys_own}`");
    }
}

#[test]
fn a_moveset_can_leave_out_its_stance() {
    let text = r#"(strikes: ["a:chop"], parries: [], stance: "a:ready")"#;
    let whole = MovesetRegistryData {
        strikes: vec!["a:chop".to_string()],
        parries: Vec::new(),
        stance: Some("a:ready".to_string()),
    };
    assert_eq!(parse_moveset(text), Ok(whole.clone()));
    let without = MovesetRegistryData {
        stance: None,
        ..whole
    };
    let text = text.replace(r#", stance: "a:ready""#, "");
    assert_eq!(parse_moveset(&text), Ok(without));
    let error = parse_moveset(&text.replace("parries", "parry")).unwrap_err();
    assert!(error.contains("`parry`"), "{error}");
}

#[test]
fn each_phase_ends_after_the_ones_before_it() {
    let ends = |startup, active, recovery| {
        MoveRegistryData {
            startup,
            active,
            recovery,
            ..parse(CHOP).unwrap()
        }
        .last_ticks()
    };
    assert_eq!(ends(20, 4, 22), [20, 24, 46]);
    assert_eq!(ends(0, 1, 0), [0, 1, 1]);
    // A silly file doesn't stop the game.
    assert_eq!(ends(1, u32::MAX, 2), [1, u32::MAX, u32::MAX]);
}

/// From the item to the last pose, as play looks them up.
#[test]
fn the_moves_of_each_weapon_are_registered() {
    assets::init();
    for weapon in ["test:iron_axe", "test:iron_sword"] {
        moves_are_registered(weapon);
    }
}

fn moves_are_registered(weapon: &str) {
    let item = assets::items::get(weapon).unwrap();
    let ItemType::Weapon(weapon) = &item.item_type else {
        panic!("{weapon} isn't a weapon");
    };
    let moveset = assets::movesets::get(weapon.moveset.as_ref().unwrap()).unwrap();
    assert!(!moveset.strikes.is_empty());
    for (moves, are_strikes) in [(&moveset.strikes, true), (&moveset.parries, false)] {
        for key in moves {
            let data = assets::moves::get(key).unwrap();
            let is_strike = matches!(data.kind, MoveKind::Strike { .. });
            assert_eq!(is_strike, are_strikes, "{key}");
            assert!(!data.poses.is_empty());
            for key_pose in &data.poses {
                assert!(assets::pose::get(&key_pose.pose).is_some(), "{key_pose:?}");
            }
        }
    }
}
