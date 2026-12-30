use ade_ui::cockpit::{Fit, Lead, Want, Widths, fit};
use gpui_kit::px;

fn widths(window: f32) -> Widths {
    Widths {
        window: px(window),
        panel: px(440.),
    }
}

fn want(lead: Lead) -> Want {
    Want {
        panel: true,
        beside: false,
        lead,
    }
}

#[test]
fn a_wide_window_shows_the_chat_and_the_panel() {
    assert_eq!(
        fit(want(Lead::Panel), widths(1440.)),
        Fit {
            panel: true,
            beside: false,
        }
    );
}

#[test]
fn the_panel_stays_beside_the_chat_down_to_the_least_window() {
    for window in [1040., 880.] {
        assert_eq!(
            fit(want(Lead::Panel), widths(window)),
            Fit {
                panel: true,
                beside: false,
            },
            "nothing stands at the left of the chat any more: at {window}"
        );
    }
}

#[test]
fn a_column_nobody_asked_for_stays_hidden() {
    let only_the_chat = Want {
        panel: false,
        beside: false,
        lead: Lead::Panel,
    };
    assert_eq!(
        fit(only_the_chat, widths(880.)),
        Fit {
            panel: false,
            beside: false,
        }
    );
}

#[test]
fn two_sessions_give_way_last() {
    let kept = |lead, window: f32| {
        let both = Want {
            beside: true,
            ..want(lead)
        };
        let widths = Widths {
            panel: px(480.),
            ..widths(window)
        };
        let fit = fit(both, widths);
        (fit.panel, fit.beside)
    };
    assert_eq!(kept(Lead::Beside, 1440.), (true, true));
    assert_eq!(
        kept(Lead::Beside, 1200.),
        (true, true),
        "the panel at its least"
    );
    assert_eq!(kept(Lead::Beside, 1199.), (false, true));
    assert_eq!(kept(Lead::Beside, 880.), (false, true));
    assert_eq!(kept(Lead::Beside, 879.), (false, false));
    assert_eq!(kept(Lead::Panel, 1440.), (true, true));
}

#[test]
fn the_panel_asked_for_takes_the_place_of_the_second_session() {
    let kept = |lead| {
        let both = Want {
            beside: true,
            ..want(lead)
        };
        let fit = fit(both, widths(1000.));
        (fit.panel, fit.beside)
    };
    assert_eq!(kept(Lead::Panel), (true, false));
    assert_eq!(kept(Lead::Beside), (false, true));
}
