use std::path::Path;

use ade_core::Program;
use ade_services::{Holder, Lsof};

use crate::pretend::Says;
use crate::support::{Kept, Shop, at};

#[test]
fn a_port_names_the_service_that_holds_it() {
    let shop = Shop::open();
    let other = |state, status| Kept {
        service: "db",
        state,
        status,
        ports: "127.0.0.1:5433->5432/tcp",
        project: "ledger",
        dir: Path::new("/nowhere/ledger"),
    };
    let own = Kept {
        ports: "127.0.0.1:8080->80/tcp",
        ..shop.keeps("web", "running", "Up 2 days")
    };
    let told = [other("running", "Up 1 minute").line(), own.line()].concat();
    let docker = at(shop
        .naming("web\ndb\n", "")
        .on(&["ps"], Says::printed(&told))
        .then(Says::printed(&other("exited", "Exited (0) now").line())));
    let seen = docker.look(&shop.place()).unwrap();
    let held = |project: &str, name: &str| {
        Some(Holder::Service {
            name: name.to_owned(),
            project: Some(project.to_owned()),
        })
    };
    assert_eq!(seen.holder(5433, "db"), held("ledger", "db"));
    assert_eq!(seen.holder(8080, "db"), held("harbor", "web"));
    assert_eq!(seen.holder(8080, "web"), None, "it holds its own port");
    assert_eq!(seen.holder(9999, "web"), None);
    let later = docker.look(&shop.place()).unwrap();
    assert_eq!(
        later.holder(5433, "db"),
        None,
        "who is stopped holds nothing"
    );
}

#[test]
fn a_port_names_the_program_that_holds_it() {
    let shop = Shop::open();
    let told = "p4312\ncOld\\x20Node\nf23\nn127.0.0.1:5433\nf24\nn[::1]:5433\n";
    let tool = shop
        .pretend
        .tool("lsof")
        .on(&["+c", "0", "-nP", "-iTCP:5433"], Says::printed(told))
        .on(&[], Says::failed(1, ""))
        .ready();
    let lsof = Lsof::at(Program::at(tool));
    let wanted = Holder::Program {
        name: "Old Node".to_owned(),
        process: 4312,
    };
    assert_eq!(lsof.holder(5433), Some(wanted));
    assert_eq!(lsof.holder(5434), None);
}

#[test]
fn the_real_lsof_finds_a_listener() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let Some(Holder::Program { process, .. }) = Lsof::locate().unwrap().holder(port) else {
        panic!("somebody listens on {port}");
    };
    assert_eq!(process, std::process::id());
}
