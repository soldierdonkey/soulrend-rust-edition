use super::*;
use crate::assets::{self, DataFormat};

fn parse(text: &str) -> Result<PoseRegistryData, String> {
    DataFormat::Ron.parse(text.as_bytes())
}

#[test]
fn every_field_of_a_pose_can_be_given_or_left_out() {
    let text = "(
        hips: 0.1, lean: 0.2, front_hand: (0.3, -0.4), back_hand: (0.5, 0.6), weapon: -0.7,
        front_foot: (0.8, 0), back_foot: (-0.9, 1),
    )";
    let whole = PoseRegistryData {
        hips: 0.1,
        lean: 0.2,
        front_hand: Some((0.3, -0.4)),
        back_hand: Some((0.5, 0.6)),
        weapon: Some(-0.7),
        front_foot: Some((0.8, 0.0)),
        back_foot: Some((-0.9, 1.0)),
    };
    assert_eq!(parse(text), Ok(whole));
    assert_eq!(parse("()"), Ok(PoseRegistryData::default()));
}

/// Every field can be left out, so a misspelt one would otherwise do nothing.
#[test]
fn a_misspelt_field_of_a_pose_is_an_error() {
    let error = parse("(hip: 0.1)").unwrap_err();
    assert!(error.contains("`hip`"), "{error}");
}

#[test]
fn the_poses_of_the_players_body_are_registered() {
    assets::init();
    let body = assets::kinematics::get("soulrend:test").unwrap();
    for key in [
        &body.duck,
        &body.stumble,
        &body.get_up,
        &body.hang,
        &body.climb,
    ] {
        let key = key.as_ref().unwrap();
        assert!(assets::pose::get(key).is_some(), "{key}");
    }
}
