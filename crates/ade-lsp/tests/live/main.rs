#![allow(clippy::unwrap_used, clippy::expect_used)]

mod cases;
mod desk;

use ade_lsp::{Lead, Standing};

use cases::{Case, DART, GO, RUST, SWIFT, TYPESCRIPT, TYPESCRIPT_5};
use desk::Desk;

fn walks(case: &Case) {
    let desk = Desk::new(case);
    let begun = desk.opens(case.main);
    println!("LIVE {} ready after {:?}", case.name, begun);

    let call = case.main.rfind("total").unwrap();
    let found = desk.until("the definition", || {
        let asked = desk.servers.leads(&desk.main, call, Lead::Definition);
        let found = asked.wait().ok()?;
        found.first().map(|target| target.path.clone())
    });
    assert_eq!(found, desk.other, "{}: the definition", case.name);
    println!("LIVE {} finds the definition", case.name);

    let wrong = case.main.replace("total(1)", "total(1, 2)");
    desk.types(&wrong);
    let words = desk.mistakes(|mistakes| !mistakes.is_empty());
    println!("LIVE {} tells of a mistake: {words:?}", case.name);
    let place = wrong.find("total(1, 2)").unwrap();
    let place = place..place + "total(1, 2)".len();
    let remedies = desk.servers.remedies(&desk.main, place, Vec::new()).wait();
    let count = remedies.map(|all| all.len());
    println!("LIVE {} has remedies: {count:?}", case.name);
    desk.types(case.main);
    desk.mistakes(<[String]>::is_empty);
    println!("LIVE {} takes the mistake back", case.name);

    let offered = desk.servers.offers(&desk.main, call + 3).wait().unwrap();
    let is_offered = offered
        .all
        .iter()
        .any(|offer| offer.label.contains("total"));
    assert!(is_offered, "{}: {} offers", case.name, offered.all.len());
    println!("LIVE {} offers {} words", case.name, offered.all.len());

    let renamed = desk
        .servers
        .renames(&desk.main, call, "whole")
        .wait()
        .unwrap();
    let mut paths: Vec<_> = renamed.iter().map(|one| one.path.clone()).collect();
    paths.sort();
    let mut both = vec![desk.main.clone(), desk.other.clone()];
    both.sort();
    assert_eq!(paths, both, "{}: a rename", case.name);
    println!("LIVE {} renames in both files", case.name);

    let formed = desk.servers.forms(&desk.main, 4, true).wait();
    println!("LIVE {} forms: {}", case.name, formed.is_ok());

    let of_two = case.other.replace(case.one, case.two);
    assert_ne!(of_two, case.other);
    std::fs::write(&desk.other, of_two).unwrap();
    let words = desk.mistakes(|mistakes| !mistakes.is_empty());
    println!("LIVE {} hears of the disk: {words:?}", case.name);
    std::fs::write(&desk.other, case.other).unwrap();
    desk.mistakes(<[String]>::is_empty);

    desk.servers.asks_again(desk.key.clone());
    desk.stands(|it| *it == Standing::Starting);
    desk.stands(|it| *it == Standing::Ready);
    println!("LIVE {} starts anew when asked", case.name);
    let begun = std::time::Instant::now();
    desk.servers.ends();
    println!("LIVE {} ends within {:?}", case.name, begun.elapsed());
}

#[test]
#[ignore = "needs rust-analyzer"]
fn rust_analyzer() {
    walks(&RUST);
}

#[test]
#[ignore = "needs gopls"]
fn gopls() {
    walks(&GO);
}

#[test]
#[ignore = "needs typescript-language-server"]
fn typescript_before_7() {
    walks(&TYPESCRIPT_5);
}

#[test]
#[ignore = "needs tsc of 7"]
fn typescript_of_7() {
    walks(&TYPESCRIPT);
}

#[test]
#[ignore = "needs dart"]
fn dart() {
    walks(&DART);
}

#[test]
#[ignore = "needs sourcekit-lsp"]
fn sourcekit() {
    walks(&SWIFT);
}
