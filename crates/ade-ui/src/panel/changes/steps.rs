use ade_core::TaskSession;
use ade_core::forge::PrId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Context, FontWeight, WeakEntity, Window, transparent_black,
};

use super::answers::{Act, Shown};
use super::drafting::sends;
use super::next::{Foot, Next, Other};
use super::takes::what_goes_in;
use crate::choice::menu_of;
use crate::closed::Part;
use crate::cockpit::{Cockpit, GitAction, GitView};
use crate::forge::PrOther;
use crate::panel::Panel;
use crate::turning::Deed;
use crate::widgets::{Idle as _, inline_icon};
use crate::words::Words as _;
use crate::{fill, ids, publish};

pub(super) struct Steps<'a> {
    pub(super) panel: &'a Panel,
    pub(super) session: &'a TaskSession,
    pub(super) view: &'a GitView,
    pub(super) busy: bool,
}

#[derive(Clone)]
struct Doer {
    panel: WeakEntity<Panel>,
    session: ade_core::SessionId,
    branch: String,
    base: String,
    pr: Option<PrId>,
}

impl Other {
    fn label(self, base: &str, server: &str) -> String {
        match self {
            Other::Push => say::acts::push().to_owned(),
            Other::OpenPr => say::acts::open_pr().to_owned(),
            Other::Merge => say::next::merge_here(base),
            Other::AddServer => say::next::add_a_server().to_owned(),
            Other::Terminal => say::next::open_terminal().to_owned(),
            Other::AskToResolve => say::next::ask_to_resolve().to_owned(),
            Other::GiveUpMerge => say::code::give_up_dots().to_owned(),
            Other::DiscardAll => say::next::discard_all().to_owned(),
            Other::Pr(PrOther::OpenPage) => say::pr::open_page(server),
            Other::Pr(PrOther::RunAgain) => say::pr::run_again().to_owned(),
            Other::Pr(PrOther::MergeAnyway) => say::pr::merge_anyway().to_owned(),
            Other::Pr(PrOther::DeleteTheBranch) => say::pr::delete_the_branch().to_owned(),
            Other::Pr(PrOther::CloseTheIssue) => say::issue::close_dots().to_owned(),
            Other::Pr(PrOther::StopFixing) => say::pr::stop_fixing().to_owned(),
            Other::Pr(PrOther::AskToResolve) => say::next::ask_to_resolve().to_owned(),
        }
    }
}

impl Doer {
    fn server(&self) -> &'static str {
        self.pr.as_ref().map_or("", |pr| pr.repo.kind.name())
    }

    fn acts(&self, act: (Act, Deed), action: GitAction, cx: &mut App) {
        let (session, (act, deed)) = (self.session, act);
        let told = (act, deed, transparent_black());
        let does = move |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
            cockpit.git_act(session, action, cx)
        };
        let acts = |panel: &mut Panel, cx: &mut Context<Panel>| {
            panel.act_and_answer(session, told, does, cx);
        };
        self.panel.update(cx, acts).ok();
    }

    fn publishes(&self, action: GitAction, deed: Deed, window: &mut Window, cx: &mut App) {
        let own = self.clone();
        let pushes = move |action: GitAction, cx: &mut App| {
            own.acts((Act::Publish, deed), action, cx);
        };
        publish::confirm(&self.branch, action, window, cx, pushes);
    }

    fn opens_a_pr(&self, window: &mut Window, cx: &mut App) {
        if !Part::Links.is_open() {
            return self.publishes(GitAction::OpenPr, Deed::OPEN_PR, window, cx);
        }
        let (session, branch) = (self.session, self.branch.clone());
        let drafts = |panel: &mut Panel, cx: &mut Context<Panel>| {
            panel.draft_a_pr(session, branch, window, cx);
        };
        self.panel.update(cx, drafts).ok();
    }

    fn does(&self, other: Other, window: &mut Window, cx: &mut App) {
        match other {
            Other::Push => self.publishes(GitAction::Push, Deed::PUSH, window, cx),
            Other::OpenPr => self.opens_a_pr(window, cx),
            Other::AddServer => {
                let own = self.clone();
                let pushes = move |action: GitAction, cx: &mut App| {
                    own.acts((Act::Publish, Deed::PUSH), action, cx);
                };
                publish::ask_for_a_server(None, window, cx, pushes);
            }
            Other::Merge => {
                let question = say::panel::merge_a_branch(&self.branch, &self.base);
                let session = self.session;
                let asks = |panel: &mut Panel, cx: &mut Context<Panel>| {
                    panel.confirm_merge(session, question, window, cx);
                };
                self.panel.update(cx, asks).ok();
            }
            Other::AskToResolve => {
                let session = self.session;
                let asks = |panel: &mut Panel, cx: &mut Context<Panel>| {
                    panel.ask_to_resolve(session, window, cx);
                };
                self.panel.update(cx, asks).ok();
            }
            Other::GiveUpMerge => {
                let session = self.session;
                let gives_up = |panel: &mut Panel, cx: &mut Context<Panel>| {
                    panel.give_up_the_merge(session, window, cx);
                };
                self.panel.update(cx, gives_up).ok();
            }
            Other::DiscardAll => {
                let session = self.session;
                let asks = |panel: &mut Panel, cx: &mut Context<Panel>| {
                    panel.confirm_discard_all(session, window, cx);
                };
                self.panel.update(cx, asks).ok();
            }
            Other::Pr(other) => {
                let Some(pr) = self.pr.clone() else {
                    return;
                };
                let (session, step) = (self.session, other);
                let goes = |panel: &mut Panel, cx: &mut Context<Panel>| match step {
                    PrOther::OpenPage => cx.open_url(&pr.page()),
                    PrOther::AskToResolve => {
                        panel.ask_about_the_conflicts(session, &pr, window, cx);
                    }
                    PrOther::RunAgain => {
                        panel
                            .cockpit
                            .update(cx, |cockpit, cx| cockpit.run_the_checks_again(session, cx));
                    }
                    PrOther::MergeAnyway => panel.ask_to_merge(session, true, window, cx),
                    PrOther::DeleteTheBranch => {
                        panel.ask_to_delete_the_branch(session, window, cx);
                    }
                    PrOther::CloseTheIssue => panel.ask_to_close_the_issue(session, window, cx),
                    PrOther::StopFixing => panel
                        .cockpit
                        .update(cx, |cockpit, _| cockpit.stops_mending(session)),
                };
                self.panel.update(cx, goes).ok();
            }
            Other::Terminal => {
                let session = self.session;
                let shows = |panel: &mut Panel, cx: &mut Context<Panel>| {
                    let shows = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
                        cockpit.open_terminal_of(session, window, cx);
                    };
                    panel.cockpit.update(cx, shows);
                };
                self.panel.update(cx, shows).ok();
            }
        }
    }
}

impl Panel {
    pub(super) fn publish_the_branch(
        &mut self,
        session: ade_core::SessionId,
        action: GitAction,
        cx: &mut Context<Self>,
    ) {
        let told = (Act::Publish, Deed::OPEN_PR, transparent_black());
        let does = move |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
            cockpit.git_act(session, action, cx)
        };
        self.act_and_answer(session, told, does, cx);
    }
}

impl Steps<'_> {
    fn doer(&self, foot: &Foot, cx: &Context<Panel>) -> Doer {
        Doer {
            panel: cx.weak_entity(),
            session: self.session.id,
            branch: self.view.branch_label(),
            base: self.view.base.clone().unwrap_or_default(),
            pr: foot.pr.as_ref().map(|pr| pr.id.clone()),
        }
    }

    pub(super) fn others(&self, foot: &Foot, cx: &Context<Panel>) -> Option<AnyElement> {
        let doer = self.doer(foot, cx);
        let columns = self.panel.columns_on_offer(self.view, cx);
        match (foot.next, foot.others.as_slice(), columns) {
            (_, [], None) => None,
            (None, [only], _) if self.stands_alone(*only) => Some(self.word(*only, doer, cx)),
            (_, others, columns) => Some(self.dots(others.to_vec(), columns, doer, cx)),
        }
    }

    fn stands_alone(&self, only: Other) -> bool {
        match only {
            Other::Push => false,
            Other::Terminal => true,
            _ => self.view.files.is_empty(),
        }
    }

    fn word(&self, only: Other, doer: Doer, cx: &Context<Panel>) -> AnyElement {
        let ink = match self.busy {
            true => fill::off(cx),
            false => cx.theme().foreground,
        };
        Button::new(ids::CHANGES_OPEN_PR)
            .label(only.label(&doer.base, doer.server()))
            .word(ink, cx)
            .idle(cx, self.busy)
            .on_click(move |_, window, cx| doer.does(only, window, cx))
            .into_any_element()
    }

    fn dots(
        &self,
        others: Vec<Other>,
        columns: Option<bool>,
        doer: Doer,
        cx: &Context<Panel>,
    ) -> AnyElement {
        let sign = inline_icon(IconName::Ellipsis);
        let button = Button::new(ids::CHANGES_MORE)
            .ghost()
            .flex_none()
            .child(sign.text_color(cx.theme().muted_foreground))
            .tooltip(say::next::more())
            .accessibility_label(say::next::more())
            .idle(
                cx,
                self.busy || self.panel.is_answering(self.session.id, cx),
            );
        let build = move |menu: PopupMenu, _: &mut Window, _: &mut Context<PopupMenu>| {
            let menu = others.iter().fold(menu, |menu, other| {
                let (other, doer) = (*other, doer.clone());
                let item = PopupMenuItem::new(other.label(&doer.base, doer.server()));
                menu.item(item.on_click(move |_, window, cx| doer.does(other, window, cx)))
            });
            let Some(split) = columns else {
                return menu;
            };
            let panel = doer.panel.clone();
            let turns = PopupMenuItem::new(match split {
                true => say::panel::one_column(),
                false => say::panel::side_by_side(),
            });
            menu.item(turns.on_click(move |_, _, cx| {
                let turns = |panel: &mut Panel, cx: &mut Context<Panel>| {
                    panel.set_split(!split, cx);
                };
                panel.update(cx, turns).ok();
            }))
        };
        menu_of(ids::CHANGES_MORE, button, Anchor::BottomRight, build).into_any_element()
    }

    pub(super) fn next(&self, foot: &Foot, cx: &Context<Panel>) -> Option<Button> {
        let next = foot.next?;
        if let Some(form) = self
            .panel
            .shown_form(self.session.id)
            .filter(|_| matches!(next, Next::OpenPr | Next::Push))
        {
            let leads = self.panel.leads_with_a_step(cx);
            return Some(sends(self.panel, self.session.id, form, leads, cx));
        }
        match next {
            Next::Commit => return Some(self.commit(cx)),
            Next::SeeConflicts => return Some(self.see_conflicts(cx)),
            Next::FinishMerge => return Some(self.finish_the_merge(cx)),
            Next::BeginBranch => return Some(self.begin_branch(cx)),
            Next::Pr(step) => return Some(self.pr_step(step, foot, cx)),
            _ => {}
        }
        let (act, deed) = match next {
            Next::Get => (Act::Get, Deed::GET),
            Next::Push => (Act::Publish, Deed::PUSH),
            Next::OpenPr => (Act::Publish, Deed::OPEN_PR),
            _ => (Act::Merge, Deed::MERGE),
        };
        let id = match next {
            Next::Get => ids::CHANGES_GET,
            Next::Merge => ids::CHANGES_MERGE_SLOT,
            _ => ids::CHANGES_OPEN_PR,
        };
        let doer = self.doer(foot, cx);
        let theme = cx.theme();
        let leads = self.panel.leads_with_a_step(cx);
        let (button, ink) = match (self.busy, leads) {
            (true, _) => (Button::new(id).commit(true, cx), fill::off(cx)),
            (_, true) => (Button::new(id).commit(false, cx), theme.primary_foreground),
            _ => {
                let button = Button::new(id).offered(theme.foreground, cx);
                (button, theme.foreground)
            }
        };
        let ground = match (self.busy, leads) {
            (true, _) => transparent_black(),
            (_, true) => theme.primary,
            _ => fill::menu_row(cx),
        };
        let button =
            button
                .font_weight(FontWeight::MEDIUM)
                .on_click(move |_, window, cx| match next {
                    Next::Get => doer.acts((act, deed), GitAction::Get, cx),
                    Next::Push => doer.does(Other::Push, window, cx),
                    Next::OpenPr => doer.does(Other::OpenPr, window, cx),
                    _ => doer.does(Other::Merge, window, cx),
                });
        let shown = Shown {
            act,
            deed,
            button,
            ink,
            ground,
            rests: None,
        };
        Some(self.panel.answering(self.session.id, shown, cx))
    }

    fn see_conflicts(&self, cx: &Context<Panel>) -> Button {
        let session = self.session.id;
        Button::new(ids::CHANGES_CONFLICTS)
            .label(say::next::see_conflicts())
            .offered(cx.theme().foreground, cx)
            .on_click(cx.listener(move |this, _, _, cx| this.see_the_conflicts(session, cx)))
    }

    fn finish_the_merge(&self, cx: &Context<Panel>) -> Button {
        let session = self.session.id;
        let cockpit = self.panel.cockpit.read(cx);
        let is_changing = cockpit.someone_works_beside(self.session);
        let button = Button::new(ids::CHANGES_FINISH_MERGE).label(match is_changing {
            true => say::code::when_the_agent_stops(),
            false => say::code::finish_the_merge(),
        });
        let rests = self.busy || is_changing;
        let button = button.first(self.panel.leads_with_a_step(cx), rests, cx);
        button.on_click(cx.listener(move |this, _, _, cx| {
            this.act(session, GitAction::FinishTheMerge, cx);
        }))
    }

    fn begin_branch(&self, cx: &Context<Panel>) -> Button {
        let session = self.session.id;
        let button = Button::new(ids::CHANGES_BEGIN_BRANCH).label(say::next::make_a_branch());
        let button = button.first(self.panel.leads_with_a_step(cx), self.busy, cx);
        button.on_click(cx.listener(move |this, _, window, cx| {
            this.name_a_branch(session, window, cx);
        }))
    }

    fn commit(&self, cx: &Context<Panel>) -> Button {
        let session = self.session.id;
        let theme = cx.theme();
        let is_named = self.panel.commit_message(cx).is_some();
        let rests = self.busy || !self.view.has_a_commit() || !is_named;
        let leads = self.panel.leads_with_commit(cx);
        let button = Button::new(ids::CHANGES_COMMIT).tooltip(what_goes_in(self.view, is_named));
        let (button, ink) = match (rests, leads) {
            (true, _) => (button.commit(true, cx), fill::off(cx)),
            (false, true) => (button.commit(false, cx), theme.primary_foreground),
            (false, false) => (button.offered(theme.foreground, cx), theme.foreground),
        };
        let ground = match rests {
            true => transparent_black(),
            false => self.panel.ground_of_commit(cx),
        };
        let button = button
            .font_weight(FontWeight::MEDIUM)
            .on_click(cx.listener(move |this, _, _, cx| this.commit(session, cx)));
        let shown = Shown {
            act: Act::Commit,
            deed: Deed::COMMIT,
            button,
            ink,
            ground,
            rests: None,
        };
        self.panel.answering(session, shown, cx)
    }
}
