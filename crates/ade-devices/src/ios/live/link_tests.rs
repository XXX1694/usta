use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use super::canvas::Canvas;
use super::fault::Fault;
use super::link::{Helper, Wanted};
use super::way::{End, Event, Power, Running, Stage, Turns};
use crate::ios::clipboard::Clipboard;
use crate::live::{Act, Grip, Live, Pace, Phase, Place, Source, Touch};
use crate::program::Program;

const BOOTED: &str = r"printf '\005\0\0\0\003\0\0\0\0\0\0\0\0\0\0\0'; ";
const PATIENCE: Duration = Duration::from_secs(5);

struct Started {
    helper: Box<Helper>,
    events: Receiver<Event>,
    _live: Live,
}

fn start(script: &str) -> Result<Started, Fault> {
    let source = Source::best("A stand-in", Grip::default());
    let (live, feed) = Live::open("", source, |_, _| Ok(()));
    let (tell, events) = channel();
    let stage = Stage {
        feed,
        turns: Turns::default(),
        tell,
        run: 7,
    };
    let program = Program::at("/bin/sh").with(&["-c", script, "helper"]);
    let wanted = Wanted {
        program: &program,
        udid: "udid",
        clipboard: Clipboard::of(Program::at("/usr/bin/false"), "udid"),
        has_latin_keys: Arc::new(|| true),
        turns_over: false,
    };
    let helper = Box::new(Helper::start(wanted, Pace::Full, stage)?);
    Ok(Started {
        helper,
        events,
        _live: live,
    })
}

fn ended(why: &str) -> Event {
    Event::Ended {
        run: 7,
        end: End::Broke(why.to_owned()),
    }
}

#[test]
fn a_helper_is_heard_and_leaves_with_its_pipe() -> Result<(), Fault> {
    let started = start(&format!("{BOOTED} cat > /dev/null"))?;
    let on = Event::Power {
        run: 7,
        power: Power::On,
    };
    assert_eq!(started.events.recv_timeout(PATIENCE), Ok(on));
    let begun = Instant::now();
    started.helper.stop();
    assert!(begun.elapsed() < Duration::from_millis(1200));
    assert_eq!(
        started.events.recv_timeout(PATIENCE),
        Ok(ended("its helper stopped"))
    );
    Ok(())
}

#[test]
fn a_helper_that_will_not_leave_is_killed() -> Result<(), Fault> {
    let started = start("trap '' TERM HUP INT; while :; do sleep 0.2 < /dev/null; done")?;
    let begun = Instant::now();
    started.helper.stop();
    assert!(begun.elapsed() < Duration::from_secs(4));
    Ok(())
}

#[test]
fn a_helper_that_dies_or_talks_nonsense_is_a_broken_one() -> Result<(), Fault> {
    let started = start("exit 3")?;
    assert_eq!(
        started.events.recv_timeout(PATIENCE),
        Ok(ended("its helper stopped"))
    );
    let mut dead = started.helper;
    std::thread::sleep(Duration::from_millis(50));
    let touch = Touch::one(Phase::Down, Place::MIDDLE);
    assert!(dead.carry(Act::Touch(touch)).is_err());
    let started = start("echo 'method not found' >&2; echo 'note: run again' >&2; exit 101")?;
    assert_eq!(
        started.events.recv_timeout(PATIENCE),
        Ok(ended(
            "its helper stopped, its last words were: method not found"
        ))
    );
    let started = start("printf 'usage: helper [options]'")?;
    let nonsense = started.events.recv_timeout(PATIENCE);
    assert!(
        matches!(&nonsense, Ok(Event::Ended { end: End::Broke(why), .. }) if why.contains("no message")),
        "{nonsense:?}"
    );
    Ok(())
}

#[test]
fn what_does_not_fit_is_told_in_the_helpers_words() -> Result<(), Fault> {
    let started = start(r"printf '\006\0\0\0\004\0\0\0\0\0\0\0\0\0\0\0gone'; cat > /dev/null")?;
    assert_eq!(
        started.events.recv_timeout(PATIENCE),
        Ok(Event::Ended {
            run: 7,
            end: End::Unfit("gone".to_owned())
        })
    );
    started.helper.stop();
    Ok(())
}

#[test]
fn a_surface_that_never_comes_ends_the_helper() -> Result<(), Fault> {
    let _canvas = Canvas::blank((4, 4))?;
    let started = start(r"printf '\002\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0'; cat > /dev/null")?;
    let heard = started.events.recv_timeout(PATIENCE);
    assert!(
        matches!(&heard, Ok(Event::Ended { end: End::Broke(why), .. }) if why.contains("surface")),
        "{heard:?}"
    );
    started.helper.stop();
    Ok(())
}
