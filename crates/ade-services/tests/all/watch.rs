use std::fs;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::{Lack, Program};
use ade_services::{Condition, Docker, News, Pace, Watch};

use crate::pretend::{Says, Tool};
use crate::support::{SOON, Shop, at};

const QUICK: Pace = Pace {
    together: Duration::from_millis(50),
    without_events: Duration::from_millis(200),
    until_docker_runs: Duration::from_millis(100),
};

fn watched(shop: &Shop, docker: Docker, pace: Pace) -> (Watch, Receiver<News>) {
    let (tells, told) = channel();
    let finds = move || Some(docker.clone());
    let watch = Watch::over(shop.place(), pace, finds, move |news| {
        let _ = tells.send(news);
    });
    (watch, told)
}

fn condition(news: &News) -> Option<Condition> {
    match news {
        News::Seen(seen) => seen.services.first().map(|it| it.condition.clone()),
        News::Lacks { .. } => None,
    }
}

fn asks(shop: &Shop, what: &str) -> usize {
    let calls = shop.pretend.calls();
    calls.iter().filter(|call| call.args[0] == what).count()
}

fn with_the_file(shop: &Shop, listed: &str) -> Tool {
    let reads = format!("cat '{}'", shop.root.join(listed).display());
    shop.naming("db\n", "").on(&["ps"], Says::does(&reads))
}

#[test]
fn a_change_is_read_once_however_many_events_tell_of_it() {
    let shop = Shop::open();
    let (list, go) = (shop.root.join("list"), shop.root.join("go"));
    let up = shop.keeps("db", "running", "Up 1 second").line();
    let down = shop.keeps("db", "exited", "Exited (3) 1 second ago").line();
    fs::write(&list, up).unwrap();
    let events = format!(
        "while [ ! -e '{}' ]; do sleep 0.05; done\n\
         for number in 1 2 3 4 5 6 7 8; do echo \"{{}}\"; done\nsleep 600",
        go.display()
    );
    let docker = at(with_the_file(&shop, "list").on(&["events"], Says::does(&events)));
    let pace = Pace {
        together: Duration::from_millis(500),
        ..QUICK
    };
    let (watch, told) = watched(&shop, docker, pace);
    let first = told.recv_timeout(SOON).unwrap();
    assert_eq!(condition(&first), Some(Condition::Running));
    fs::write(&list, down).unwrap();
    fs::write(&go, "").unwrap();
    let second = told.recv_timeout(SOON).unwrap();
    assert_eq!(condition(&second), Some(Condition::Failed(3)));
    assert!(told.recv_timeout(Duration::from_secs(1)).is_err());
    assert_eq!(asks(&shop, "ps"), 2);

    watch.look_again();
    assert!(told.recv_timeout(SOON).is_ok());
    drop(watch);
    assert!(told.recv_timeout(SOON).is_err(), "the watch is over");
    let after = shop.pretend.calls().len();
    thread::sleep(Duration::from_millis(600));
    assert_eq!(shop.pretend.calls().len(), after, "hidden, it asks nothing");
}

#[test]
fn a_docker_that_comes_alive_is_seen_without_a_press() {
    let shop = Shop::open();
    let list = shop.root.join("list");
    let off =
        "Cannot connect to the Docker daemon at unix:///x.sock. Is the docker daemon running?";
    let does = format!(
        "[ -e '{0}' ] || {{ echo \"{off}\" >&2; exit 1; }}\ncat '{0}'",
        list.display()
    );
    let docker = at(shop
        .naming("db\n", "")
        .on(&["ps"], Says::does(&does))
        .on(&["context", "show"], Says::printed("desktop-linux"))
        .on(&["events"], Says::hangs()));
    let docker = docker.with_the_app(&shop.root);
    let (_watch, told) = watched(&shop, docker, QUICK);
    let first = told.recv_timeout(SOON).unwrap();
    let off = News::Lacks {
        lack: Lack::NotRunning,
        opens_its_app: true,
    };
    assert_eq!(first, off);
    fs::write(&list, shop.keeps("db", "running", "Up 1 second").line()).unwrap();
    let begun = Instant::now();
    loop {
        let news = told.recv_timeout(SOON).unwrap();
        if condition(&news) == Some(Condition::Running) {
            break;
        }
        assert!(begun.elapsed() < SOON);
    }
}

#[test]
fn without_events_it_looks_now_and_then() {
    let shop = Shop::open();
    fs::write(shop.root.join("list"), "").unwrap();
    let docker = at(with_the_file(&shop, "list").on(&["events"], Says::failed(1, "no")));
    let (_watch, told) = watched(&shop, docker, QUICK);
    let begun = Instant::now();
    for _ in 0..4 {
        assert!(matches!(told.recv_timeout(SOON), Ok(News::Seen(_))));
    }
    assert!(begun.elapsed() >= QUICK.without_events * 3);
}

#[test]
fn a_mac_without_docker_says_so() {
    let shop = Shop::open();
    let (tells, told) = channel();
    let _watch = Watch::over(
        shop.place(),
        QUICK,
        || None,
        move |news| {
            let _ = tells.send(news);
        },
    );
    let gone = News::Lacks {
        lack: Lack::NoProgram,
        opens_its_app: false,
    };
    assert_eq!(told.recv_timeout(SOON).unwrap(), gone);
    let nowhere = Docker::at(Program::at("/nowhere/docker"));
    assert_eq!(nowhere.look(&shop.place()), Err(Lack::NoProgram));
}
