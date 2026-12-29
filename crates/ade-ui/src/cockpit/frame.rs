use std::ops::Range;

use ade_core::SessionId;
use gpui_kit::{Context, Pixels};

use crate::tokens::strip;

use super::side::Lent;
use super::{CenterView, Cockpit, PanelTab, Review};
use crate::theme::layout;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lead {
    #[default]
    Panel,
    Beside,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Panel,
    Beside,
}

impl Lead {
    fn gives_way(self) -> [Part; 2] {
        match self {
            Self::Panel => [Part::Beside, Part::Panel],
            Self::Beside => [Part::Panel, Part::Beside],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Want {
    pub panel: bool,
    pub beside: bool,
    pub lead: Lead,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fit {
    pub panel: bool,
    pub beside: bool,
}

impl Fit {
    fn chats(self) -> Pixels {
        let least = layout::CENTER_MIN.px();
        match self.beside {
            true => least + least,
            false => least,
        }
    }

    fn takes(self, widths: Widths) -> Pixels {
        let mut taken = self.chats();
        if self.panel {
            taken += match self.beside {
                true => widths.panel.min(layout::panel_range().start),
                false => widths.panel,
            };
        }
        taken
    }

    fn without(mut self, part: Part) -> Self {
        match part {
            Part::Panel => self.panel = false,
            Part::Beside => self.beside = false,
        }
        self
    }

    fn has_one_beside_the_chat(self) -> bool {
        !self.beside
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Widths {
    pub window: Pixels,
    pub panel: Pixels,
}

impl Default for Widths {
    fn default() -> Self {
        Self {
            window: layout::WINDOW_WIDTH,
            panel: layout::PANEL_WIDTH,
        }
    }
}

pub fn fit(want: Want, widths: Widths) -> Fit {
    let mut fit = Fit {
        panel: want.panel,
        beside: want.beside,
    };
    for part in want.lead.gives_way() {
        if fit.has_one_beside_the_chat() || widths.window >= fit.takes(widths) {
            break;
        }
        fit = fit.without(part);
    }
    fit
}

#[derive(Debug, Default)]
pub(super) struct Frame {
    widths: Widths,
    narrower: Option<Pixels>,
    projects_open: bool,
    pub(super) lead: Lead,
    pub(super) panel_waits: bool,
    pub(super) lent: Option<Lent>,
    pub(super) has_no_terminal: bool,
    pub(super) panel_is_apart: bool,
    pub(super) panel_stays_with: Option<SessionId>,
    pub(super) chat_is_aside: bool,
    pub(super) hidden_before_the_code: Option<bool>,
    pub(super) panel_is_the_persons: bool,
    pub(super) overview: Option<bool>,
}

impl Cockpit {
    fn want(&self) -> Want {
        let in_session = self.view == CenterView::Session && self.selected_session().is_some();
        let reads = self.commit_read().is_some();
        Want {
            panel: (in_session || self.may_have_the_chat_aside() || self.has_the_project_beside())
                && !self.panel_collapsed
                && !self.frame.panel_is_apart
                && !self.panel_is_whole()
                && !self.has_an_empty_panel(),
            beside: in_session && !reads && self.beside().is_some() && !self.panel_is_whole(),
            lead: self.frame.lead,
        }
    }

    pub(super) fn has_the_project_beside(&self) -> bool {
        let on_a_page = matches!(
            self.view,
            CenterView::Home | CenterView::Project(_) | CenterView::Code
        );
        self.panel_tab().is_of_the_project() && (on_a_page || self.commit_read().is_some())
    }

    fn has_an_empty_panel(&self) -> bool {
        let stands_by_itself = !self.frame.panel_is_the_persons && self.frame.lent.is_none();
        stands_by_itself && self.panel_tab() == PanelTab::Changes && self.has_no_changes_to_show()
    }

    fn has_no_changes_to_show(&self) -> bool {
        let Some(session) = self.session_of_the_panel() else {
            return false;
        };
        match self.git_of(session) {
            Some(git) => {
                let is_clean = git.review() == Review::Clean && git.under_way.is_none();
                let is_even = git.snapshot.ahead == 0 && git.snapshot.behind == 0;
                let was_made = !git.made.is_empty() && self.has_new_commits(session);
                let has_a_deed = was_made || self.pr_of(session.id).is_some();
                is_clean && is_even && !has_a_deed
            }
            None => session.diff.files == 0 && self.is_reading_git_of(session),
        }
    }

    pub fn fit(&self) -> Fit {
        fit(self.want(), self.frame.widths)
    }

    pub fn fit_widths(&self) -> Widths {
        self.frame.widths
    }

    pub(super) fn has_room_for_the_panel(&self) -> bool {
        let opened = Fit {
            panel: true,
            ..self.fit()
        };
        self.frame.widths.window >= opened.takes(self.frame.widths)
    }

    pub fn widest_panel(&self) -> Pixels {
        let Range { start, end } = layout::panel_range();
        let (fit, widths) = (self.fit(), self.frame.widths);
        (widths.window - fit.chats()).clamp(start, end)
    }

    pub fn panel_width(&self) -> Pixels {
        self.frame.widths.panel.min(self.widest_panel())
    }

    pub fn size_panel(&mut self, panel: Pixels, cx: &mut Context<Self>) {
        self.set_panel_width(panel, cx);
        cx.notify();
    }

    pub fn restore_frame(&mut self, panel: Pixels, panel_hidden: bool, cx: &mut Context<Self>) {
        self.panel_collapsed = panel_hidden;
        self.set_panel_width(panel, cx);
        cx.notify();
    }

    pub fn projects_open(&self) -> bool {
        self.frame.projects_open && !self.stands_alone()
    }

    pub fn toggle_projects(&mut self, cx: &mut Context<Self>) {
        self.frame.projects_open = !self.projects_open();
        cx.notify();
    }

    pub fn close_projects(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.frame.projects_open) {
            cx.notify();
        }
    }

    pub fn panel_shown(&self) -> bool {
        self.fit().panel || self.frame.panel_is_apart
    }

    pub fn panel_collapsed(&self) -> bool {
        self.panel_collapsed
    }

    pub fn toggle_panel(&mut self, cx: &mut Context<Self>) {
        let reads = self.commit_read().is_some();
        if self.view == CenterView::Home && !reads && !self.panel_in_view() {
            self.toggle_overview(cx);
            return;
        }
        if self.panel_in_view() {
            self.hide_panel(cx);
        } else {
            self.reveal_panel(cx);
        }
        cx.notify();
    }

    pub fn overview_wish(&self) -> Option<bool> {
        self.frame.overview
    }

    fn toggle_overview(&mut self, cx: &mut Context<Self>) {
        let fits = crate::home::overview_fits(self);
        let stands = self.frame.overview.unwrap_or(fits);
        self.frame.overview = (stands == fits).then_some(!stands);
        cx.notify();
    }

    pub(super) fn panel_in_view(&self) -> bool {
        self.panel_shown() || self.panel_is_whole()
    }

    pub(super) fn hide_panel(&mut self, cx: &mut Context<Self>) {
        if self.calls_the_panel(cx) {
            return;
        }
        self.panel_collapsed = true;
        self.terminal_maximized = false;
        self.panel_was_moved(cx);
    }

    pub(super) fn reveal_panel(&mut self, cx: &mut Context<Self>) {
        self.frame.panel_stays_with = None;
        if self.calls_the_panel(cx) {
            return;
        }
        self.panel_collapsed = false;
        self.frame.lead = Lead::Panel;
        self.panel_was_moved(cx);
    }

    fn panel_was_moved(&mut self, cx: &mut Context<Self>) {
        self.frame.panel_is_the_persons = true;
        self.frame.panel_waits &= self.panel_tab() == PanelTab::Terminal;
        self.frame.lent = None;
        self.terminals
            .update(cx, |terminals, cx| terminals.put_the_agents_away(cx));
    }

    pub fn set_window_width(&mut self, window: Pixels, cx: &mut Context<Self>) {
        self.set_widths(
            Widths {
                window,
                ..self.frame.widths
            },
            cx,
        );
    }

    pub fn set_panel_width(&mut self, panel: Pixels, cx: &mut Context<Self>) {
        let least = layout::panel_range().start;
        if (panel - self.frame.widths.panel).abs() >= layout::HAIRLINE {
            self.frame.narrower = (panel < least).then_some(panel);
        }
        self.set_widths(
            Widths {
                panel: panel.max(least),
                ..self.frame.widths
            },
            cx,
        );
    }

    pub fn wished_panel(&self) -> Pixels {
        self.frame.narrower.unwrap_or(self.frame.widths.panel)
    }

    pub(super) fn holds_the_words(&mut self, cx: &mut Context<Self>) {
        let (wished, least) = (self.wished_panel(), layout::panel_range().start);
        self.frame.narrower = (wished < least).then_some(wished);
        let panel = wished.max(least);
        self.set_widths(
            Widths {
                panel,
                ..self.frame.widths
            },
            cx,
        );
        cx.notify();
    }

    fn set_widths(&mut self, widths: Widths, cx: &mut Context<Self>) {
        if self.frame.widths == widths {
            return;
        }
        let (before, was) = (self.fit(), self.frame.widths.window);
        self.frame.widths = widths;
        let says_the_limits = |wide: Pixels| wide >= strip::LIMITS_FROM;
        if self.fit() != before || says_the_limits(was) != says_the_limits(widths.window) {
            cx.notify();
        }
    }
}
