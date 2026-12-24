use super::*;

#[test]
fn equal_strings_are_at_distance_zero() {
    for text in ["", "a", "aa", "test:iron_axe", "§é"] {
        assert_eq!(levenshtein(text, text), 0, "{text}");
    }
}

#[test]
fn each_added_removed_or_changed_letter_counts_once() {
    let cases = [
        ("", "abc", 3),
        ("test:iron_ax", "test:iron_axe", 1),
        ("test:iron_axe", "test:gold_axe", 4),
        ("kitten", "sitting", 3),
        ("flaw", "lawn", 2),
        ("ab", "ba", 2),
    ];
    for (a, b, distance) in cases {
        assert_eq!(levenshtein(a, b), distance, "{a} to {b}");
        assert_eq!(levenshtein(b, a), distance, "{b} to {a}");
    }
}

#[test]
fn the_closest_keys_come_first() {
    let keys = [
        "test:grass",
        "test:iron_axe",
        "b:x",
        "test:iron_sword",
        "a:x",
    ];
    assert_eq!(
        closest(keys, "test:iron_ax", 2),
        ["test:iron_axe", "test:iron_sword"]
    );
    assert_eq!(closest(keys, "c:x", 2), ["a:x", "b:x"]);
    assert!(closest([], "a:x", 3).is_empty());
}
