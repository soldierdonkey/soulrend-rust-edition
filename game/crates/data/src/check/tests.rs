use super::*;

/// The report's lines for these files, in memory.
fn report(files: &[(&str, &str)]) -> Vec<String> {
    let files = files
        .iter()
        .map(|(path, text)| (Path::new(*path), text.as_bytes()));
    check(files).iter().map(AssetProblem::to_string).collect()
}

#[test]
fn a_file_that_does_not_parse_is_reported() {
    let lines = report(&[
        ("test/tiles/air.ron", r#"(name: "Air", tile_type: Empty)"#),
        ("test/tiles/bad.ron", r#"(name: "Bad")"#),
        ("test/window/bad/data.json", r#"{"border_size": 20}"#),
    ]);
    assert_eq!(lines.len(), 2, "{lines:#?}");
    assert!(lines[0].starts_with("test:bad (test/tiles/bad.ron): doesn't parse: "));
    assert!(lines[0].contains("tile_type"), "{}", lines[0]);
    assert!(lines[1].starts_with("test:bad (test/window/bad/data.json): doesn't parse: "));
    assert!(lines[1].contains("padding"), "{}", lines[1]);
}
