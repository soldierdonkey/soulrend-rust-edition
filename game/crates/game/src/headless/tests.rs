use data::assets;
use sim::balance::BalanceState;
use sim::climb::{Climb, Hold};
use sim::combat::{CurrentMove, ParryResult};
use sim::kinematics::Facing;
use sim::kinematics::{BodyPart, LimbPart};
use sim::player::Actions;
use sim::test_scenes;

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

/// They stay to the end of the move, so a dump of every tenth tick has them too.
#[test]
fn a_dump_has_each_creatures_hp_and_what_its_strike_has_hit() {
    assets::init();
    let scene = test_scenes::get("dummy");
    let mut instance = Instance::starting_in(scene, &Params::for_tests());
    instance.player.creature.hp = 12.5;
    let mut swing = CurrentMove::new("soulrend:axe/overhead", 1.5);
    let end = swing.schedule().end();
    swing.tick = end;
    instance.player.creature.current_move = Some(swing.clone());
    let start = format!(r#"move:Some((key:"soulrend:axe/overhead",tick:{end},phase:Recovery"#);
    let line = dump(&instance).unwrap();
    assert!(
        line.contains(",is_grounded:false,hp:12.5,stamina:100.0,"),
        "{line}"
    );
    assert!(
        line.contains(",is_grounded:false,hp:100.0,stamina:100.0,"),
        "{line}"
    );
    assert!(line.contains(&format!("{start}))")), "{line}");

    let hit = |creature, part, tick| Hit {
        creature,
        part,
        tick,
    };
    swing.hits = vec![
        hit(1, BodyPart::Head, 33),
        hit(2, BodyPart::Limb(3, LimbPart::Connection), 34),
    ];
    instance.player.creature.current_move = Some(swing);
    let line = dump(&instance).unwrap();
    let hits = "hits:[(creature:1,part:Head,tick:33),(creature:2,part:Limb(3,Connection),tick:34)]";
    assert!(line.contains(&format!("{start},{hits}))")), "{line}");
}

/// The attacker's move says that it was parried, and the defender's what met it. Without
/// either there is nothing of them, as above.
#[test]
fn a_dump_has_what_a_parry_met_and_that_a_strike_was_parried() {
    assets::init();
    let scene = test_scenes::get("dummy");
    let mut instance = Instance::starting_in(scene, &Params::for_tests());
    let mut current = CurrentMove::new("soulrend:axe/overhead", 1.5);
    let start = r#"move:Some((key:"soulrend:axe/overhead",tick:1,phase:Startup"#;
    current.is_parried = true;
    instance.dummies[0].creature.current_move = Some(current.clone());
    let line = dump(&instance).unwrap();
    assert!(
        line.contains(&format!("{start},is_parried:true))")),
        "{line}"
    );

    current.is_parried = false;
    let met = |creature, tick, result| Met {
        creature,
        tick,
        result,
    };
    current.met = vec![
        met(1, 2, ParryResult::NotWorking),
        met(2, 5, ParryResult::FacesAway),
        met(3, 6, ParryResult::LineNotCovered),
        met(1, 7, ParryResult::Parried),
    ];
    instance.dummies[0].creature.current_move = Some(current);
    let line = dump(&instance).unwrap();
    let met = "met:[(creature:1,tick:2,result:NotWorking),(creature:2,tick:5,result:FacesAway),\
               (creature:3,tick:6,result:LineNotCovered),(creature:1,tick:7,result:Parried)]";
    assert!(line.contains(&format!("{start},{met}))")), "{line}");
}

/// Nothing of either in the dump of a creature at rest, such as the dummy here.
#[test]
fn a_dump_has_each_creatures_push_and_balance() {
    assets::init();
    let scene = test_scenes::get("dummy");
    let mut instance = Instance::starting_in(scene, &Params::for_tests());
    let at_rest = "velocity:(x:0.0,y:0.0),is_grounded:false,hp:100.0,stamina:100.0,facing:";
    assert_eq!(dump(&instance).unwrap().matches(at_rest).count(), 2);
    for (push, state, pushed, balance) in [
        (-0.25, BalanceState::Steady, "push:-0.25,", ""),
        (
            3.5,
            BalanceState::Perturbed,
            "push:3.5,",
            "balance:Perturbed,",
        ),
        (
            0.5,
            BalanceState::Stumbling { left: 33 },
            "push:0.5,",
            "balance:Stumbling(left:33),",
        ),
        (
            0.0,
            BalanceState::Falling { left: 16 },
            "",
            "balance:Falling(left:16),",
        ),
        (
            0.0,
            BalanceState::GettingUp { left: 9 },
            "",
            "balance:GettingUp(left:9),",
        ),
    ] {
        let player = &mut instance.player.creature;
        player.balance.push = push;
        player.balance.state = state;
        let line = dump(&instance).unwrap();
        let expected = format!(
            "(x:0.0,y:0.0),{pushed}is_grounded:false,hp:100.0,stamina:100.0,{balance}facing:"
        );
        assert!(line.contains(&expected), "{line}");
        assert_eq!(line.matches(at_rest).count(), 1, "{line}");
    }
}

/// Left out without one, as in every other dump here.
#[test]
fn a_dump_has_the_ledge_that_a_creature_holds() {
    assets::init();
    let mut instance = Instance::starting_in(None, &Params::for_tests());
    assert!(!dump(&instance).unwrap().contains("ledge"));
    let mut climb = Climb::new(30, 2.0);
    climb.tick = 9;
    for (climb, expected) in [(None, "Hanging"), (Some(climb), "Climbing(left:21)")] {
        instance.player.creature.hold = Some(Hold {
            edge: Vec2::ZERO,
            side: Facing::Right,
            climb,
            push: 0.0,
            shake: 0,
        });
        let line = dump(&instance).unwrap();
        assert!(
            line.contains(&format!(",ledge:Some({expected}),facing:")),
            "{line}"
        );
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
