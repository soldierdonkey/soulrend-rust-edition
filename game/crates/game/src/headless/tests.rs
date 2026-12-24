use data::assets;
use sim::player::Actions;

use super::*;

/// A tick with nothing asked for.
fn stand(instance: &mut Instance) {
    sim::step(instance, &Actions::new(), &Params::for_tests());
}

/// What a run writes, a line each. `every` is 0 for none.
fn lines(ticks: u64, every: u32) -> Vec<String> {
    assets::init();
    let mut out = Vec::new();
    let every = NonZeroU32::new(every);
    simulate(
        &mut Instance::new(&Params::for_tests()),
        ticks,
        every,
        &mut out,
        stand,
    )
    .unwrap();
    let text = String::from_utf8(out).unwrap();
    text.lines().map(str::to_string).collect()
}

#[test]
fn a_run_writes_each_nth_tick_and_always_the_last() {
    // (ticks, every, the ticks written)
    let cases: [(u64, u32, &[u64]); 8] = [
        (0, 0, &[0]),
        (60, 0, &[60]),
        (0, 1, &[0]),
        (3, 1, &[0, 1, 2, 3]),
        (60, 25, &[0, 25, 50, 60]),
        (60, 30, &[0, 30, 60]),
        (5, 5, &[0, 5]),
        (5, 100, &[0, 5]),
    ];
    for (ticks, every, expected) in cases {
        let lines = lines(ticks, every);
        assert_eq!(lines.len(), expected.len(), "{ticks} by {every}");
        for (line, tick) in lines.iter().zip(expected) {
            assert!(line.contains(&format!("tick:{tick},")), "{line}");
        }
    }
}

#[test]
fn writing_more_ticks_doesnt_change_the_last() {
    assert_eq!(lines(20, 1).last(), lines(20, 0).last());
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
    let result = simulate(
        &mut Instance::new(&Params::for_tests()),
        1,
        None,
        &mut Closed,
        stand,
    );
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::BrokenPipe);
}

#[test]
fn a_panic_is_caught_as_its_message() {
    let name = "axe";
    assert_eq!(catch(|| 5), Ok(5));
    assert_eq!(catch::<()>(|| panic!("no")), Err("no".to_string()));
    assert_eq!(
        catch::<()>(|| panic!("no {name}")),
        Err("no axe".to_string())
    );
}

/// It is found before `quietly` is reached.
#[test]
fn no_graphics_driver_is_a_message() {
    let no_adapter = || Err(GpuError::NoAdapter("None here.".to_string()));
    let message = Drawing::open(no_adapter).err().unwrap();
    assert!(message.contains("No graphics adapter found"), "{message}");
    assert!(message.contains("None here."), "{message}");
}
