use data::params::Params;

use super::*;

/// Left of the hotbar, which starts at 480 and ends 12 from the bottom.
#[test]
fn the_bars_are_one_over_the_other_beside_the_hotbar() {
    let params = Params::embedded().unwrap().bars;
    let [hp, stamina] = places(&params);
    assert_eq!((hp.w, hp.h), (stamina.w, stamina.h));
    assert!(hp.y + hp.h + 2.0 * EDGE <= stamina.y);
    assert!(hp.x >= EDGE && hp.x + hp.w + EDGE < 480.0);
    assert_eq!(stamina.y + stamina.h, 1068.0);
}

#[test]
fn a_bar_is_as_full_as_what_is_left() {
    let cases = [
        (100.0, 100.0, 1.0),
        (25.0, 100.0, 0.25),
        (0.0, 100.0, 0.0),
        // More than the most, and a most of 0, which the params allow.
        (150.0, 100.0, 1.0),
        (0.0, 0.0, 0.0),
    ];
    for (left, most, expected) in cases {
        assert_eq!(share(left, most), expected, "{left} of {most}");
    }
}

#[test]
fn a_flash_fades_and_ends() {
    assert_eq!([0, 9, 17].map(|ticks| light(ticks, 18) > 0.0), [true; 3]);
    assert!(light(0, 18) > light(9, 18));
    assert_eq!([light(18, 18), light(400, 18), light(0, 0)], [0.0; 3]);
}
