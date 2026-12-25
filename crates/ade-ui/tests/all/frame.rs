use ade_ui::cockpit::{Fit, Lead, Want, Widths, fit};
use gpui_kit::px;

fn widths(window: f32) -> Widths {
    Widths {
        window: px(window),
        sidebar: px(264.),
        panel: px(440.),
    }
}

fn want(lead: Lead) -> Want {
    Want {
        sidebar: true,
        panel: true,
        beside: false,
        lead,
    }
}

#[test]
fn a_wide_window_shows_both_columns() {
    assert_eq!(
        fit(want(Lead::Panel), widths(1440.)),
        Fit {
            sidebar: true,
            panel: true,
            beside: false,
        }
    );
}

#[test]
fn a_narrow_window_folds_the_sidebar_for_the_panel() {
    assert_eq!(
        fit(want(Lead::Panel), widths(1040.)),
        Fit {
            sidebar: false,
            panel: true,
            beside: false,
        }
    );
}

#[test]
fn the_column_opened_last_stays_when_both_do_not_fit() {
    assert_eq!(
        fit(want(Lead::Sidebar), widths(1040.)),
        Fit {
            sidebar: true,
            panel: false,
            beside: false,
        }
    );
}

#[test]
fn the_fold_starts_where_the_session_column_drops_under_its_minimum() {
    let edge = 264. + 440. + 440.;
    assert!(fit(want(Lead::Panel), widths(edge)).sidebar);
    assert!(!fit(want(Lead::Panel), widths(edge - 1.)).sidebar);
}

#[test]
fn a_column_nobody_asked_for_stays_hidden() {
    let only_sidebar = Want {
        sidebar: true,
        panel: false,
        beside: false,
        lead: Lead::Panel,
    };
    assert_eq!(
        fit(only_sidebar, widths(880.)),
        Fit {
            sidebar: true,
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
        (fit.sidebar, fit.panel, fit.beside)
    };
    assert_eq!(kept(Lead::Beside, 1624.), (true, true, true));
    assert_eq!(kept(Lead::Beside, 1440.), (true, false, true));
    assert_eq!(kept(Lead::Panel, 1440.), (false, true, true));
    assert_eq!(kept(Lead::Beside, 1000.), (false, false, true));
    assert_eq!(kept(Lead::Beside, 880.), (false, false, true));
    assert_eq!(kept(Lead::Beside, 879.), (false, false, false));
}

#[test]
fn a_column_asked_for_takes_the_place_of_the_second_session() {
    let kept = |lead| {
        let both = Want {
            beside: true,
            ..want(lead)
        };
        let fit = fit(both, widths(1000.));
        (fit.sidebar, fit.panel, fit.beside)
    };
    assert_eq!(kept(Lead::Panel), (false, true, false));
    assert_eq!(kept(Lead::Sidebar), (true, false, false));
}
