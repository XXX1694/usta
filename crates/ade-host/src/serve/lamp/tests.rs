use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::Instant;

use ade_core::EventBus;

use super::*;
use crate::clerk::Clerk;
use crate::windows::Windows;

type PutsOut<'a> = Box<dyn Fn(bool) + 'a>;

const PATIENCE: Duration = Duration::from_secs(60);
const LAMP: &str =
    "#!/bin/sh\necho lit >> '@ROOT@/lit'\ncat > /dev/null\necho out >> '@ROOT@/out'\n";

fn a_host(bus: &EventBus) -> Arc<Host> {
    Arc::new(Host {
        seats: Arc::default(),
        clerk: Clerk::sits_down(bus.clone(), None, None),
        tools: Arc::default(),
        known: Arc::new(Windows::on(bus.clone())),
        windows: watch::Sender::new(0),
        wants_to_stop: watch::Sender::new(None),
        everyone: watch::Sender::new(None),
        fell: None,
        guests: None,
    })
}

fn a_lamp(root: &Path) -> Lamp {
    let program = root.join("lamp");
    let script = LAMP.replace("@ROOT@", &root.display().to_string());
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    Lamp {
        program,
        args: Vec::new(),
        again_after: Duration::from_millis(20),
    }
}

fn lines_of(root: &Path, name: &str) -> usize {
    let written = fs::read_to_string(root.join(name)).unwrap_or_default();
    written.lines().count()
}

async fn until(what: &str, mut is_so: impl FnMut() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < PATIENCE, "{what} did not come");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sign_put_out_three_times_leaves_no_bridge_in_the_host() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let bus = EventBus::default();
    let host = a_host(&bus);
    let somebody_works = Roll {
        works: 1,
        ..Roll::default()
    };
    let (roll, rolls) = watch::channel(somebody_works.clone());
    let wanted = watch::Sender::new(true);
    let lit = keeps(Arc::clone(&host), a_lamp(&root), rolls, wanted.subscribe());
    let puts_out: [(&str, PutsOut<'_>); 3] = [
        (
            "a window comes",
            Box::new(|is_out| {
                host.windows.send_replace(usize::from(is_out));
            }),
        ),
        (
            "the switch goes off",
            Box::new(|is_out| {
                wanted.send_replace(!is_out);
            }),
        ),
        (
            "nobody is left",
            Box::new(|is_out| {
                roll.send_replace(match is_out {
                    true => Roll::default(),
                    false => somebody_works.clone(),
                });
            }),
        ),
    ];
    for (turn, (why, puts_out)) in puts_out.iter().enumerate() {
        let times = turn + 1;
        until("the sign", || lines_of(&root, "lit") == times).await;
        until("the bridge of the sign", || host.known.bridges() == 1).await;
        puts_out(true);
        until("the end of the sign", || lines_of(&root, "out") == times).await;
        assert_eq!(host.known.bridges(), 0, "a bridge is left after {why}");
        assert_eq!(host.known.remembered(), 0, "after {why}");
        puts_out(false);
    }
    drop(lit);
}
