use ade_services::Act;
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use crate::pretend::Says;
use crate::services_acts::{is_there, label, line, nothing, yard};
use crate::support::{frame, wait_until};

#[gpui_kit::test]
fn a_taken_port_is_said_under_the_service_and_nothing_starts(cx: &mut TestAppContext) {
    let elsewhere = |_: &std::path::Path| {
        let other = std::path::Path::new("/nowhere/ledger");
        line(other, "store", "running", "ledger", 5433)
    };
    let (yard, cx) = yard(cx, elsewhere, &[]);
    yard.acts(Act::Start("db".to_owned()), cx);
    yard.rests("the file to be read", cx);
    cx.update(|window, cx| window.click(ids::SERVICES_ALLOW, cx));
    wait_until(cx, "the port to be looked at", |cx| {
        frame(cx);
        is_there(ids::SERVICE_TROUBLE, cx)
    });
    let told = label(ids::SERVICE_TROUBLE, cx);
    assert_eq!(told, "Port 5433 is used by store of ledger.");
    assert_eq!(label(ids::service("db"), cx), "db, not started");
    assert!(yard.orders().is_empty());
}

#[gpui_kit::test]
fn a_port_that_a_program_of_the_mac_holds_names_it_and_nothing_starts(cx: &mut TestAppContext) {
    let (yard, cx) = yard(cx, nothing, &[]);
    yard.lsof(Says::printed("p4312\ncOld\\x20Node\nn127.0.0.1:5433\n"));
    yard.acts(Act::Start("db".to_owned()), cx);
    yard.rests("the file to be read", cx);
    cx.update(|window, cx| window.click(ids::SERVICES_ALLOW, cx));
    wait_until(cx, "the port to be looked at", |cx| {
        frame(cx);
        is_there(ids::SERVICE_TROUBLE, cx)
    });
    let told = label(ids::SERVICE_TROUBLE, cx);
    assert_eq!(told, "Port 5433 is used by Old Node, PID 4312.");
    assert!(yard.orders().is_empty());
}
