use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, LID_GUARDS, LidGuard, LidHold, QueueRules};
use ade_ui::{ids, prefs};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};

use crate::support::stored::stand_at_a_host;
use crate::support::{cockpit, feed, frame, open, project, session};

fn is_on(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| prefs::current(cx).lid_closed)
}

#[gpui_kit::test]
fn the_switch_stands_in_settings_off_and_names_every_guard_the_host_keeps(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(4000.)));
    let settings = cockpit(&shell, cx);
    settings.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    assert!(!is_on(cx), "nobody switched it on");
    let told = cx.update(|window, _| {
        let name = window.try_find(ids::setting_name("Work with the lid closed"))?;
        name.description().map(str::to_owned)
    });
    let told = told.expect("the words of the switch");
    for guard in LID_GUARDS {
        let gives_back = match guard {
            LidGuard::Power => "on battery",
            LidGuard::Heat => "when the Mac is hot",
        };
        assert!(told.contains(gives_back), "{guard:?}: {told}");
    }
    assert_eq!(
        told,
        "While an agent works, macOS does not sleep when the lid closes. The lid puts the Mac to \
         sleep as before: on battery, when the Mac is hot, when the agents rest."
    );

    cx.update(|window, cx| window.click(ids::SETTINGS_LID_CLOSED, cx));
    frame(cx);
    assert!(is_on(cx));
    cx.update(|window, cx| window.click(ids::SETTINGS_LID_CLOSED, cx));
    frame(cx);
    assert!(!is_on(cx));
}

#[gpui_kit::test]
fn home_says_what_the_lid_does_now_where_it_says_that_the_mac_stays_awake(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    stand.opens(cx);
    let harbor = project("harbor");
    let working = session(&harbor, "Face ID", AgentStatus::Working).with_tasks(Vec::new());
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(working)),
    ];
    feed(&stand.shell, cx, known);
    let all = [
        LidHold::Rests,
        LidHold::Holds,
        LidHold::HeldBack(LidGuard::Power),
        LidHold::HeldBack(LidGuard::Heat),
        LidHold::Refused,
    ];
    for lid in all {
        let says_so = match lid {
            LidHold::Rests => "This Mac stays awake while they work.",
            LidHold::Holds => {
                "This Mac stays awake while they work, with the lid closed too. It is switched \
                 off in Settings, under System."
            }
            LidHold::HeldBack(LidGuard::Power) => {
                "This Mac stays awake while they work. On battery it sleeps when the lid closes."
            }
            LidHold::HeldBack(LidGuard::Heat) => {
                "This Mac stays awake while they work. It is hot, so it sleeps when the lid \
                 closes."
            }
            LidHold::Refused => {
                "This Mac stays awake while they work. macOS did not let Usta keep it awake \
                 with the lid closed."
            }
        };
        let rules = QueueRules {
            lid,
            ..QueueRules::default()
        };
        feed(
            &stand.shell,
            cx,
            vec![BusEvent::QueueState(Arc::new(rules))],
        );
        frame(cx);
        let told = cx.update(|window, _| {
            let heading = window.try_find(ids::home_section("working"))?;
            heading.description().map(str::to_owned)
        });
        assert_eq!(told.as_deref(), Some(says_so), "{lid:?}");
    }
}
