use std::collections::HashSet;

use crate::assets;

/// Every part and sprite the player's body names, down to the joints.
#[test]
fn every_key_the_players_body_names_is_registered() {
    assets::init();
    let sprites: HashSet<String> = assets::files_with_extension("png")
        .into_iter()
        .map(|(key, _)| key)
        .collect();
    let sprite = |key: &str| assert!(sprites.contains(key), "no sprite {key}");

    let body = assets::kinematics::get("soulrend:test").expect("the body");
    sprite(&assets::torso::get(&body.torso).expect(&body.torso).sprite);
    let head = body.head.as_ref().expect("the player has a head");
    sprite(&assets::head::get(head).expect(head).sprite);

    let leg_set = assets::legset::get(&body.leg_set).expect(&body.leg_set);
    assert_eq!(leg_set.legs.len(), 2);
    assert_eq!(leg_set.friction.len(), leg_set.legs.len());
    let mut limbs: Vec<&String> = leg_set.legs.iter().chain(&body.other_limbs).collect();
    assert_eq!(body.arm_pairs.len(), 1);
    for key in &body.arm_pairs {
        let arms = &assets::armpair::get(key).expect(key).arms;
        limbs.extend([&arms.0, &arms.1]);
    }

    for key in limbs {
        let limb = assets::limb::get(key).expect(key);
        for key in [&limb.upper, &limb.lower] {
            sprite(&assets::segment::get(key).expect(key).sprite);
        }
        for key in [&limb.connection, &limb.bend] {
            sprite(&assets::joint::get(key).expect(key).sprite);
        }
    }
}

/// Every leg set, since the walk divides by these numbers and counts down with them.
#[test]
fn every_leg_set_can_walk() {
    assets::init();
    for (key, leg_set) in assets::legset::iter() {
        assert_eq!(leg_set.friction.len(), leg_set.legs.len(), "{key}");
        for friction in &leg_set.friction {
            assert!((0.0..=1.0).contains(friction), "{key}: friction {friction}");
        }
        assert!(leg_set.walk_speed > 0.0, "{key}");
        assert!(leg_set.stride > 0.0, "{key}");
        assert!(leg_set.pace_change > 0.0, "{key}");
        assert!(leg_set.step_height >= 0.0, "{key}");
    }
}
