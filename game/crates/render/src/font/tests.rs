use super::*;

/// Every number is worked out from the font: a letter is drawn on a grid of 8
/// squares per em, so at size 32 a square is 4 pixels.
fn measured(text: &str, font_size: f32) -> [f32; 3] {
    let size = get().measure_text(text, font_size);
    [size.width, size.height, size.offset_y]
}

#[test]
fn a_letter_is_measured_at_each_size_in_use() {
    // M is 7 squares high and takes 8 across. The last one is the gap.
    assert_eq!(measured("M", 32.0), [32.0, 28.0, 28.0]);
    assert_eq!(measured("M", 48.0), [48.0, 42.0, 42.0]);
    assert_eq!(measured("M", 64.0), [64.0, 56.0, 56.0]);
}

/// `height` runs from the lowest pixel of the letters to the highest, and
/// `offset_y` from the baseline to the highest.
#[test]
fn the_height_is_of_these_letters_only() {
    // A full stop is one square, on the baseline.
    assert_eq!(measured(".", 32.0), [8.0, 4.0, 4.0]);
    // g is 7 squares high, with 2 of them below the baseline.
    assert_eq!(measured("g", 32.0), [28.0, 28.0, 20.0]);
    assert_eq!(measured("Mg", 32.0), [60.0, 36.0, 28.0]);
    assert_eq!(measured("gM", 32.0), [60.0, 36.0, 28.0]);
    // An accent is above the capitals.
    assert_eq!(measured("É", 32.0), [28.0, 40.0, 40.0]);
}

/// A hyphen is one square high, 2 above the baseline. With a space, the height
/// starts from the baseline.
#[test]
fn a_space_is_a_point_on_the_baseline() {
    assert_eq!(measured(" ", 32.0), [16.0, 0.0, 0.0]);
    assert_eq!(measured("-", 32.0), [20.0, 4.0, 12.0]);
    assert_eq!(measured("- ", 32.0), [36.0, 12.0, 12.0]);
}

#[test]
fn a_line_is_as_wide_as_its_letters_together() {
    // 7, 4, 6, 6 and 6 squares of 6 pixels.
    assert_eq!(measured("Close", 48.0), [174.0, 42.0, 42.0]);
}

/// The space it takes is the size of the font's own empty letter.
#[test]
fn a_letter_the_font_lacks_is_a_space() {
    for letter in ["漢", "\t", "\n"] {
        assert_eq!(measured(letter, 32.0), measured(" ", 32.0), "{letter:?}");
    }
}

#[test]
fn no_text_measures_nothing() {
    assert_eq!(measured("", 32.0), [0.0; 3]);
}

#[test]
fn the_fraction_of_a_size_is_dropped() {
    assert_eq!(measured("Mg", 32.9), measured("Mg", 32.0));
}

/// The sizes the game uses. Others would have soft edges.
#[test]
fn letters_have_hard_edges_at_multiples_of_8() {
    for size in [32, 48, 64] {
        for letter in ' '..='~' {
            let (_, coverage) = get().rasterize(letter, size);
            assert!(
                coverage.iter().all(|pixel| [0, 255].contains(pixel)),
                "{letter} at {size}"
            );
        }
    }
}

#[test]
#[should_panic(expected = "Could not find font 'config/font.ttf'")]
fn a_missing_font_is_named() {
    load(None);
}

#[test]
#[should_panic(expected = "Could not decode font 'config/font.ttf'")]
fn a_broken_font_is_named() {
    load(Some(b"not a font"));
}
