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
    kind: Strike(damage: 20, own_push: 80), startup: 20, active: 4, recovery: 22,
    walk: (0.4, 0, 1), push: 170, reach: (0.8, 0.4, 0),
    poses: [(tick: 11, pose: "a:up"), (tick: 24, pose: "a:down")],
)"#;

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
        },
        startup: 20,
        active: 4,
        recovery: 22,
        walk: (0.4, 0.0, 1.0),
        push: 170.0,
        reach: (0.8, 0.4, 0.0),
        poses: vec![key_pose(11, "a:up"), key_pose(24, "a:down")],
    };
    assert_eq!(parse(CHOP), Ok(chop));
    let parry = parse(&CHOP.replace("Strike(damage: 20, own_push: 80)", "Parry")).unwrap();
    assert_eq!(parry.kind, MoveKind::Parry);
}

#[test]
fn what_a_move_doesnt_have_is_an_error() {
    for (from, to, named) in [
        ("startup", "start", "start"),
        ("pose:", "key:", "key"),
        ("Strike", "Dodge", "Dodge"),
        ("damage: 20, ", "", "damage"),
        (", own_push: 80", "", "own_push"),
        // It is a field of the move, not of its kind.
        ("damage: 20", "damage: 20, push: 1", "push"),
        ("active: 4,", "", "active"),
        (" push: 170,", "", "push"),
        ("reach: (0.8, 0.4, 0),", "", "reach"),
    ] {
        let error = parse(&CHOP.replace(from, to)).unwrap_err();
        assert!(error.contains(&format!("`{named}`")), "{error}");
    }
    for strikes_own in ["damage: 20", "own_push: 80"] {
        let parry = CHOP.replace(
            "Strike(damage: 20, own_push: 80)",
            &format!("Parry({strikes_own})"),
        );
        assert!(parse(&parry).is_err(), "a parry has no `{strikes_own}`");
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
fn the_axes_moves_are_registered() {
    assets::init();
    let axe = assets::items::get("test:iron_axe").unwrap();
    let ItemType::Weapon(axe) = &axe.item_type else {
        panic!("the axe isn't a weapon");
    };
    let moveset = assets::movesets::get(axe.moveset.as_ref().unwrap()).unwrap();
    let strike = assets::moves::get(&moveset.strikes[0]).unwrap();
    assert!(matches!(strike.kind, MoveKind::Strike { .. }));
    assert!(!strike.poses.is_empty());
    for key_pose in &strike.poses {
        assert!(assets::pose::get(&key_pose.pose).is_some(), "{key_pose:?}");
    }
}
