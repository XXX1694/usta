use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, LID_GUARDS, LidGuard, LidHold, QueueRules};
use ade_ui::{ids, prefs, toasts};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};

use crate::support::pointer::bounds;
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
    let warned = cx.update(|window, _| {
        let name = window.try_find(ids::setting_name("Work with the lid closed"))?;
        name.description().map(str::to_owned)
    });
    assert_eq!(warned.as_deref(), Some("In a bag: may stay awake"));
    cx.update(|window, cx| window.click(ids::SETTINGS_LID_MORE, cx));
    frame(cx);
    let told = cx.update(|window, _| {
        let all = window.try_find(ids::SETTINGS_LID_TOLD)?;
        all.label().map(str::to_owned)
    });
    let told = told.expect("the words behind More");
    for guard in LID_GUARDS {
        let gives_back = match guard {
            LidGuard::Display => "with another display",
            LidGuard::Power => "on battery",
            LidGuard::Heat => "when the Mac is hot",
        };
        assert!(told.contains(gives_back), "{guard:?}: {told}");
    }
    assert!(
        told.starts_with(
            "While an agent works, Usta asks macOS not to sleep when the lid closes. Within a \
             minute it leaves the lid to macOS again: with another display, on battery, when the \
             Mac is hot, when the agents rest."
        ),
        "{told}"
    );
    assert!(
        told.contains("the agents rest. Leave the closed Mac on a hard surface, not in a bag.")
    );
    cx.update(|window, cx| window.press("escape", cx));
    frame(cx);

    cx.update(|window, cx| window.click(ids::SETTINGS_LID_CLOSED, cx));
    frame(cx);
    assert!(is_on(cx));
    cx.update(|window, cx| window.click(ids::SETTINGS_LID_CLOSED, cx));
    frame(cx);
    assert!(!is_on(cx));
}

#[gpui_kit::test]
fn the_words_behind_more_scroll_in_a_small_window(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(880.), px(4000.)));
    let settings = cockpit(&shell, cx);
    settings.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    cx.update(|window, cx| window.click(ids::SETTINGS_LID_MORE, cx));
    frame(cx);
    let tall = bounds(cx, ids::SETTINGS_LID_TOLD).expect("the words behind More");
    let goes_on = |cx: &mut VisualTestContext| bounds(cx, ids::SETTINGS_LID_GOES_ON).is_some();
    assert!(!goes_on(cx), "all of it is in sight");
    cx.simulate_resize(size(px(880.), px(500.)));
    frame(cx);
    let short = bounds(cx, ids::SETTINGS_LID_TOLD).expect("they stay open");
    assert!(short.size.height < tall.size.height, "{short:?} {tall:?}");
    assert!(short.size.height < px(250.), "{short:?}");
    frame(cx);
    assert!(goes_on(cx), "a line says that the words go on");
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
        LidHold::HeldBack(LidGuard::Display),
        LidHold::HeldBack(LidGuard::Power),
        LidHold::HeldBack(LidGuard::Heat),
        LidHold::Unread(LidGuard::Power),
        LidHold::Refused,
        LidHold::NotGivenBack,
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
            LidHold::HeldBack(LidGuard::Display) => {
                "This Mac stays awake while they work. With another display connected macOS \
                 decides about the lid itself."
            }
            LidHold::Unread(_) => {
                "This Mac stays awake while they work. Usta could not read its power, heat or \
                 displays, so it leaves the lid to macOS."
            }
            LidHold::Refused => {
                "This Mac stays awake while they work. macOS did not let Usta keep it awake \
                 with the lid closed."
            }
            LidHold::NotGivenBack => {
                "macOS did not take the lid back from Usta: closed, this Mac may stay awake. Put \
                 it to sleep from the Apple menu and wake it, or restart it."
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

fn told_by_the_window(cx: &mut VisualTestContext) -> Vec<(String, String)> {
    let shown = cx.update(|_, cx| toasts::shown(cx));
    let said = |toast: &toasts::Toast| {
        let title = toast.heading().map(|title| title.to_string());
        (title.unwrap_or_default(), toast.message().to_string())
    };
    shown.iter().map(said).collect()
}

#[gpui_kit::test]
fn a_lid_that_macos_refuses_or_does_not_take_back_is_said_also_when_nobody_works(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let hears = |lid: LidHold, cx: &mut VisualTestContext| {
        let rules = QueueRules {
            lid,
            ..QueueRules::default()
        };
        feed(&shell, cx, vec![BusEvent::QueueState(Arc::new(rules))]);
        frame(cx);
        told_by_the_window(cx)
    };
    let quiet = [
        LidHold::Holds,
        LidHold::HeldBack(LidGuard::Power),
        LidHold::Unread(LidGuard::Heat),
        LidHold::Rests,
    ];
    for lid in quiet {
        assert_eq!(hears(lid, cx), [], "{lid:?}");
    }
    let name = "Work with the lid closed".to_owned();
    let not_given_back = "macOS did not take the lid back from Usta: closed, this Mac may stay \
                          awake. Put it to sleep from the Apple menu and wake it, or restart it.";
    let told = hears(LidHold::NotGivenBack, cx);
    assert_eq!(told, [(name.clone(), not_given_back.to_owned())]);
    assert_eq!(hears(LidHold::NotGivenBack, cx).len(), 1, "said once");
    let refused = "This Mac stays awake while they work. macOS did not let Usta keep it awake \
                   with the lid closed.";
    let told = hears(LidHold::Refused, cx);
    assert!(told.contains(&(name, refused.to_owned())), "{told:?}");
}
