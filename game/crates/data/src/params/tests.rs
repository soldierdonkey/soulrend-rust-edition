use std::env;

use super::*;

/// The test file without its comments.
fn text() -> String {
    let text = include_str!("../../test_values/params.ron");
    let lines = text.lines().filter(|line| !line.contains("//"));
    lines.map(|line| format!("{line}\n")).collect()
}

/// The error for the test file with one piece of text in place of another.
fn error_with(from: &str, to: &str) -> String {
    let text = text();
    assert!(text.contains(from), "{from} isn't in the file");
    Params::parse(text.replacen(from, to, 1).as_bytes()).unwrap_err()
}

#[test]
fn the_embedded_file_is_sound() {
    assert_eq!(Params::embedded().err(), None);
}

/// Each name in the file, one at a time: every field, and every group of them.
#[test]
fn a_misspelt_field_is_named() {
    let text = text();
    let mut names = 0;
    for (colon, _) in text.match_indices(':') {
        let name = text[..colon].split_whitespace().last().unwrap();
        let start = colon - name.len();
        let misspelt = format!("{}{name}_{}", &text[..start], &text[colon..]);
        let error = Params::parse(misspelt.as_bytes()).unwrap_err();
        assert!(error.contains(&format!("`{name}_`")), "{name}: {error}");
        names += 1;
    }
    assert!(names > 30, "{names}");
}

/// Each line that is one field, one at a time.
#[test]
fn a_missing_field_is_named() {
    let text = text();
    let mut fields = 0;
    for line in text.lines().filter(|line| line.ends_with(',')) {
        let Some((name, _)) = line.split_once(':') else {
            continue;
        };
        // By its place, since two groups can have fields of one name.
        let start = line.as_ptr() as usize - text.as_ptr() as usize;
        let without = format!("{}{}", &text[..start], &text[start + line.len()..]);
        let error = Params::parse(without.as_bytes()).unwrap_err();
        let name = format!("`{}`", name.trim());
        assert!(error.contains(&name), "{name}: {error}");
        fields += 1;
    }
    assert!(fields > 25, "{fields}");
}

#[test]
fn a_value_that_cant_work_is_named() {
    for (from, to, expected) in [
        ("gravity: 71.0", "gravity: inf", "`movement.gravity`"),
        ("friction: 50.0", "friction: NaN", "`movement.friction`"),
        (
            "walk_speed: 9.0",
            "walk_speed: 1e99",
            "`movement.walk_speed`",
        ),
        ("duck_walk: 0.4", "duck_walk: inf", "`movement.duck_walk`"),
        ("(8.0, 17.0)", "(4.0, NaN)", "`player.start`"),
        ("frequency: 0.0636", "frequency: inf", "`terrain.frequency`"),
        (" jump_speed: -28.0", " jump_speed: 28.0", "not 28"),
        (
            " jump_speed: -28.0",
            " jump_speed: 0.0",
            "`movement.jump_speed`",
        ),
        (
            "ledge_jump_speed: -28.0",
            "ledge_jump_speed: 0.0",
            "`movement.ledge_jump_speed`",
        ),
        (
            "ledge_jump_away: 9.0",
            "ledge_jump_away: -1.0",
            "`movement.ledge_jump_away`",
        ),
        ("hold_push: 6.0", "hold_push: NaN", "`movement.hold_push`"),
        (
            "shake_lean: 0.05",
            "shake_lean: inf",
            "`movement.shake_lean`",
        ),
        ("skin: 0.02", "skin: 0.5", "`movement.skin`"),
        ("skin: 0.02", "skin: -0.01", "`movement.skin`"),
        ("leave: 0.8", "leave: 0.0", "`balance.leave`"),
        ("leave: 0.8", "leave: 1.01", "`balance.leave`"),
        ("leave: 0.8", "leave: NaN", "`balance.leave`"),
        ("wall_speed: 5.0", "wall_speed: inf", "`balance.wall_speed`"),
        ("flinch: 0.03", "flinch: NaN", "`balance.flinch`"),
        ("friction: 120.0", "friction: inf", "`fall.friction`"),
        ("topple: 60.0", "topple: NaN", "`fall.topple`"),
        ("crawl_speed: 4.0", "crawl_speed: NaN", "`fall.crawl_speed`"),
        ("drag: 0.4", "drag: 1.1", "`fall.drag`"),
        ("drag: 0.4", "drag: -0.1", "`fall.drag`"),
        ("(200, 100)", "(0, 50)", "`terrain.size`"),
        ("(200, 100)", "(100, 0)", "`terrain.size`"),
        ("octaves: 4", "octaves: 0", "`terrain.octaves`"),
        ("octaves: 4", "octaves: 33", "`terrain.octaves`"),
        ("size: 32.0", "size: 0.0", "`text.size`"),
        (
            "line_height: 40.0",
            "line_height: 0.0",
            "`text.line_height`",
        ),
        ("max_width: 960.0", "max_width: -1.0", "`tooltip.max_width`"),
        ("size: 64.0", "size: 0.0", "`prompts.size`"),
        (
            "stamina_regen: 40.0",
            "stamina_regen: inf",
            "stamina_regen`",
        ),
        ("gap: 12.0", "gap: NaN", "`bars.gap`"),
    ] {
        let error = error_with(from, to);
        assert!(error.contains(expected), "{to}: {error}");
        assert!(error.contains(" must be "), "{to}: {error}");
    }
}

/// Trying them is what the file is for.
#[test]
fn an_odd_value_is_let_be() {
    let text = text().replace("gravity: 71.0", "gravity: -1.0");
    let text = text.replace("walk_speed: 9.0", "walk_speed: 0.0");
    let params = Params::parse(text.as_bytes()).unwrap();
    assert_eq!(params.movement.gravity, -1.0);
}

#[test]
fn a_folders_file_replaces_the_games_own() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("test_values");
    assert_eq!(Params::from_dir(&folder), Ok(Params::for_tests()));
}

/// It never falls back to the game's own values: a run would look like an answer
/// about the ones that were meant.
#[test]
fn a_folder_without_the_file_is_an_error_with_its_path() {
    let folder = env::temp_dir().join("soulrend-no-such-folder");
    let error = Params::from_dir(&folder).unwrap_err();
    let path = folder.join("params.ron");
    let start = format!("Params Error: Could not read '{}': ", path.display());
    assert!(error.starts_with(&start), "{error}");
}

#[test]
fn a_field_given_twice_is_named() {
    let error = error_with("gravity: 71.0,", "gravity: 71.0, gravity: 20.0,");
    assert!(error.contains("`gravity`"), "{error}");
}
