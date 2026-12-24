use data::assets;

use super::*;

/// What a run writes, a line each.
fn lines(ticks: u32) -> Vec<String> {
    assets::init();
    let mut out = Vec::new();
    simulate(&mut Instance::new(), &Actions::new(), ticks, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    text.lines().map(str::to_string).collect()
}

#[test]
fn a_run_writes_one_line_with_the_tick_it_ends_at() {
    for ticks in [0, 1, 60] {
        let lines = lines(ticks);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains(&format!("tick:{ticks},")), "{lines:?}");
    }
}

/// As when the program that reads the output has closed it.
#[test]
fn output_that_cant_be_written_is_an_error() {
    struct Closed;
    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    assets::init();
    let result = simulate(&mut Instance::new(), &Actions::new(), 1, &mut Closed);
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::BrokenPipe);
}
