use super::*;
use crate::creature::Creature;

fn all_limbs(kinematics: &KinematicsData) -> Vec<&Limb> {
    let arms = kinematics
        .arm_pairs
        .iter()
        .flat_map(|pair| [&pair.arms.0, &pair.arms.1]);
    kinematics
        .leg_set
        .legs
        .iter()
        .chain(arms)
        .chain(&kinematics.other_limbs)
        .collect()
}

fn limb_keys(limbs: &[Limb]) -> Vec<&String> {
    limbs.iter().map(|limb| &limb.registry_data).collect()
}

#[test]
fn a_new_creature_has_the_limbs_its_body_names() {
    assets::init();
    let creature = Creature::new();
    let kinematics = &creature.kinematics;
    let body = assets::kinematics::get(&creature.movement.kinematics_id).unwrap();

    assert_eq!(kinematics.leg_set.registry_data, body.leg_set);
    let leg_set = assets::legset::get(&body.leg_set).unwrap();
    assert_eq!(
        limb_keys(&kinematics.leg_set.legs),
        leg_set.legs.iter().collect::<Vec<_>>()
    );

    assert_eq!(kinematics.arm_pairs.len(), body.arm_pairs.len());
    for (pair, key) in kinematics.arm_pairs.iter().zip(&body.arm_pairs) {
        let arms = &assets::armpair::get(key).unwrap().arms;
        assert_eq!(pair.arms.0.registry_data, arms.0);
        assert_eq!(pair.arms.1.registry_data, arms.1);
        assert!(pair.weapon.is_none());
    }

    assert_eq!(
        limb_keys(&kinematics.other_limbs),
        body.other_limbs.iter().collect::<Vec<_>>()
    );

    // The player's `upper` and `lower` share a key, so this can't tell them apart.
    for limb in all_limbs(kinematics) {
        let blueprint = assets::limb::get(&limb.registry_data).unwrap();
        assert_eq!(limb.upper.registry_data, blueprint.upper);
        assert_eq!(limb.lower.registry_data, blueprint.lower);
        assert_eq!(limb.connection.registry_data, blueprint.connection);
        assert_eq!(limb.bend.registry_data, blueprint.bend);
    }
}

#[test]
fn a_new_creature_is_at_rest() {
    assets::init();
    let kinematics = Creature::new().kinematics;
    for limb in all_limbs(&kinematics) {
        let angles = [
            limb.upper.angle,
            limb.lower.angle,
            limb.connection.angle,
            limb.bend.angle,
        ];
        assert_eq!(angles, [0.0; 4], "{}", limb.registry_data);
    }
    let leg_set = &kinematics.leg_set;
    let walk_speed = assets::legset::get(&leg_set.registry_data)
        .unwrap()
        .walk_speed;
    assert_eq!(leg_set.current_leg, 0);
    assert_eq!(leg_set.time_until_next_leg, walk_speed);
}

#[test]
#[should_panic(expected = "Could not find limb blueprint 'soulrend:missing'")]
fn a_limb_that_isnt_registered_panics() {
    assets::init();
    Limb::new("soulrend:missing");
}

#[test]
#[should_panic(expected = "Could not find segment blueprint 'soulrend:missing'")]
fn a_segment_that_isnt_registered_panics() {
    assets::init();
    Segment::new("soulrend:missing");
}
