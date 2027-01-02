mod audit;
mod decided;
mod file;
mod file_page;
mod forget;
mod line;
mod lines;
mod list;
mod rule;
mod servers;
mod strip;
mod told;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{ProjectId, SessionId};
use ade_project::knowledge::Owner;
use gpui_kit::{AnyElement, Context, KeyDownEvent, Point, Task, Window};

pub use line::{Act, Fold, Line, Opens, Removal, Section};
pub use lines::{Unfolded, lines};
pub use servers::Weighing;

use self::file::{Draft, FilePage};
use super::kit::Mode;
use super::{ProjectTab, ProjectView};
use crate::cockpit::{KeptDecision, Looked, ProjectSetup};
use crate::connections::weigh_in;
use crate::focus::Walk;
use crate::new_session;
use crate::page::Leaf;

const RULES: &str = "CLAUDE.md";

pub(super) struct Fields {
    folds: HashSet<Fold>,
    clash: Option<String>,
    all_clashes: bool,
    decision: Option<PathBuf>,
    decided: Vec<(Arc<KeptDecision>, bool)>,
    looked: Option<Arc<Looked>>,
    looking: Option<Task<()>>,
    lines: Vec<Line>,
    walk: Walk<u64>,
    seeks: Vec<u64>,
    file: Option<FilePage>,
    drafts: HashMap<PathBuf, Draft>,
    problem: Option<String>,
    from: Option<From>,
}

#[derive(Clone)]
struct From {
    setup: Option<Arc<ProjectSetup>>,
    session: Option<SessionId>,
}

impl From {
    fn is_the_same_as(&self, other: &Self) -> bool {
        let is_one = match (&self.setup, &other.setup) {
            (Some(one), Some(other)) => Arc::ptr_eq(one, other),
            (None, None) => true,
            _ => false,
        };
        is_one && self.session == other.session
    }
}

impl Fields {
    pub(super) fn new(cx: &Context<ProjectView>) -> Self {
        Self {
            folds: HashSet::new(),
            clash: None,
            all_clashes: false,
            decision: None,
            decided: Vec::new(),
            looked: None,
            looking: None,
            lines: Vec::new(),
            walk: Walk::new(cx),
            seeks: Vec::new(),
            file: None,
            drafts: HashMap::new(),
            problem: None,
            from: None,
        }
    }

    fn told(&self, weighing: &Weighing) -> Vec<Line> {
        let unfolded = Unfolded {
            weighing,
            folds: &self.folds,
            clash: self.clash.as_deref(),
            all_clashes: self.all_clashes,
            decision: self.decision.as_deref(),
            decided: &self.decided,
        };
        let looked = self.looked.as_deref();
        looked.map_or_else(Vec::new, |looked| lines(looked, &unfolded))
    }

    pub(super) fn asks(&self) -> bool {
        self.file.as_ref().is_some_and(FilePage::can_be_written)
    }

    fn line(&self, key: u64) -> Option<&Line> {
        self.lines.iter().find(|line| line.key() == key)
    }
}

impl ProjectView {
    pub(super) fn shows_knowledge(&self) -> bool {
        self.tab == ProjectTab::Kit && matches!(self.forms.kit.mode, Mode::List)
    }

    pub(super) fn follow_knowledge(&mut self, cx: &mut Context<Self>) {
        if self.tab != ProjectTab::Kit {
            return;
        }
        let Some(from) = self.knowledge_from(cx) else {
            return;
        };
        let known = self.forms.knowledge.from.as_ref();
        if !known.is_some_and(|known| known.is_the_same_as(&from)) {
            self.look_at_knowledge(cx);
        }
    }

    fn knowledge_from(&self, cx: &Context<Self>) -> Option<From> {
        let project = self.shown(cx)?;
        let cockpit = self.cockpit.read(cx);
        Some(From {
            setup: cockpit.setup(project).cloned(),
            session: cockpit.last_session_in(project),
        })
    }

    pub fn look_at_knowledge(&mut self, cx: &mut Context<Self>) {
        if self.tab != ProjectTab::Kit {
            return;
        }
        let Some(project) = self.shown(cx) else {
            return;
        };
        let looking = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.look_at_knowledge(project, cx));
        let Some(looking) = looking else {
            return;
        };
        let task = cx.spawn(async move |this, cx| {
            let looked = Arc::new(looking.await);
            this.update(cx, |this, cx| {
                if let Some(forms) = this.forms_of(project) {
                    forms.knowledge.looked = Some(looked);
                    forms.knowledge.looking = None;
                    cx.notify();
                }
            })
            .ok();
        });
        let from = self.knowledge_from(cx);
        if let Some(forms) = self.forms_of(project) {
            forms.knowledge.looking = Some(task);
            forms.knowledge.from = from;
        }
    }

    pub(super) fn follow_the_decision(&mut self, cx: &mut Context<Self>) {
        if !self.cockpit.read(cx).asks_for_a_decision() {
            return;
        }
        let asked = self
            .cockpit
            .update(cx, |cockpit, _| cockpit.take_the_decision());
        self.leave_the_page(cx);
        let forms = &mut self.forms;
        forms.knowledge.folds.insert(Fold::Decisions);
        let sought = asked.as_deref().map(decided::whole_of);
        forms.knowledge.seeks = sought.map_or_else(Vec::new, Vec::from);
        forms.knowledge.decision = asked;
        forms.kit.show(Mode::List);
        self.tab = ProjectTab::Kit;
        self.look_at_knowledge(cx);
    }

    pub(super) fn lay_knowledge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.shows_knowledge() {
            return;
        }
        let decided = self.shown(cx).map_or_else(Vec::new, |project| {
            let cockpit = self.cockpit.read(cx);
            let of_the_project = cockpit.decisions_of(project);
            let with_place = |kept: &Arc<KeptDecision>| {
                let made_in = kept.decision.made_in.as_ref();
                let place = made_in.and_then(|made_in| cockpit.place_of(made_in));
                (Arc::clone(kept), place.is_some())
            };
            of_the_project.map(with_place).collect()
        });
        let weighing = self.shown(cx).map(|project| {
            let connections = self.cockpit.read(cx).connections().read(cx);
            Weighing::of(connections, project)
        });
        let fields = &mut self.forms.knowledge;
        if let Some(page) = &mut fields.file {
            page.fits(window, cx);
        }
        fields.decided = decided;
        fields.lines = fields.told(&weighing.unwrap_or_default());
        let stops = fields.lines.iter().filter(|line| !line.is_long);
        let order = stops.map(Line::key).collect();
        let held = fields.walk.is_focused(window);
        fields.walk.lay(order, None, held);
        let Some(key) = fields.seeks.last().copied() else {
            return;
        };
        if fields.line(key).is_some() {
            fields.seeks.pop();
            fields.walk.go(key);
            window.focus(fields.walk.focus(), cx);
            window.defer(cx, |window, _| window.refresh());
        }
    }

    pub fn knowledge_lines(&self) -> &[Line] {
        &self.forms.knowledge.lines
    }

    pub fn unfold_knowledge(&mut self, fold: Fold, cx: &mut Context<Self>) {
        let folds = &mut self.forms.knowledge.folds;
        if !folds.remove(&fold) {
            folds.insert(fold);
        }
        cx.notify();
    }

    fn act_on(&mut self, key: u64, window: &mut Window, cx: &mut Context<Self>) {
        self.forms.knowledge.walk.stand(key);
        let Some(act) = self.forms.knowledge.line(key).map(|line| line.act.clone()) else {
            return;
        };
        let project = self.shown(cx);
        let fields = &mut self.forms.knowledge;
        match act {
            Act::Nothing => {}
            Act::Fold(fold) => self.unfold_knowledge(fold, cx),
            Act::Clash(mark) => {
                let is_same = fields.clash.as_ref() == Some(&mark);
                fields.clash = (!is_same).then_some(mark);
            }
            Act::AllClashes => fields.all_clashes = true,
            Act::Quiet(mark) => self.hide_clash(mark, cx),
            Act::Open(opens) => self.open_knowledge(opens, window, cx),
            Act::Decision(file) => {
                let is_same = fields.decision.as_ref() == Some(&file);
                fields.decision = (!is_same).then_some(file);
            }
            Act::Place(made_in, words) => self.cockpit.update(cx, |cockpit, cx| {
                cockpit.go_where_it_was_decided(&made_in, words, cx);
            }),
            Act::AddRule(rule) => self.add_a_rule(rule, window, cx),
            Act::Weigh => {
                let places = fields.looked.as_ref().map(|looked| looked.places.clone());
                if let Some((project, places)) = project.zip(places) {
                    weigh_in(&self.cockpit, project, places, cx);
                }
            }
            Act::AskClaude => {
                if let Some(project) = project {
                    new_session::open_with_a_task(&self.cockpit, project, audit::ASKS, window, cx);
                }
            }
            Act::Kit(kind, name) => {
                if let Some(project) = project {
                    self.edit_kit_item(project, kind, name, window, cx);
                }
            }
        }
        cx.notify();
    }

    fn add_a_rule(&mut self, rule: String, window: &mut Window, cx: &mut Context<Self>) {
        let looked = self.forms.knowledge.looked.as_ref();
        let Some(root) = looked.map(|looked| looked.places.root.clone()) else {
            return;
        };
        let opens = Opens {
            name: RULES.to_owned(),
            file: Some(root.join(RULES)),
            text: None,
            owner: Owner::Project,
            line: 1,
            adds: Some(rule),
        };
        self.open_knowledge(opens, window, cx);
    }

    fn hide_clash(&mut self, mark: String, cx: &mut Context<Self>) {
        let Some(project) = self.shown(cx) else {
            return;
        };
        let kept = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.keep_clash_quiet(project, mark, cx)
        });
        cx.spawn(async move |this, cx| {
            kept.await;
            this.update(cx, |this, cx| this.look_at_knowledge(cx)).ok();
        })
        .detach();
    }

    fn remove_at(&mut self, key: u64, window: &mut Window, cx: &mut Context<Self>) {
        let removal = self
            .forms
            .knowledge
            .line(key)
            .and_then(|line| line.removal.clone());
        match (removal, self.shown(cx)) {
            (Some(Removal::Note(file)), _) => self.confirm_forgetting(file, window, cx),
            (Some(Removal::Rule(file)), Some(project)) => {
                self.confirm_deleting_a_rule(project, file, window, cx);
            }
            (Some(Removal::Kit(kind, name)), Some(project)) => {
                self.confirm_kit_removal(project, kind, name, window, cx);
            }
            _ => {}
        }
    }

    fn knowledge_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let Some(here) = self.forms.knowledge.walk.here() else {
            return;
        };
        let line = self.forms.knowledge.line(here);
        let is_open = line.and_then(|line| line.is_open);
        let is_a_word = line.is_some_and(|line| line.is_a_word);
        let key = match (event.keystroke.key.as_str(), is_a_word) {
            ("right", true) => "down",
            ("left", true) => "up",
            (key, _) => key,
        };
        match (key, is_open) {
            ("right", Some(false)) | ("left", Some(true)) => {
                self.act_on(here, window, cx);
            }
            ("backspace" | "delete", _) => self.remove_at(here, window, cx),
            (key, _) => {
                if !self.forms.knowledge.walk.step(key) {
                    return;
                }
                let fields = &self.forms.knowledge;
                let is_first = fields.lines.first().map(Line::key) == fields.walk.here();
                if is_first {
                    self.scroll.set_offset(Point::default());
                }
            }
        }
        cx.stop_propagation();
        cx.notify();
    }
}

pub(super) fn knowledge_tab(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> AnyElement {
    match &view.forms.knowledge.file {
        Some(page) => {
            let places = view.forms.knowledge.looked.as_ref();
            let places = places.map(|looked| &looked.places);
            file_page::page_of(page, places, leaf, cx)
        }
        None => list::list(view, project, setup, leaf, cx),
    }
}
