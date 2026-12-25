mod decided;
mod file;
mod line;
mod lines;
mod list;
mod strip;
mod told;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{ProjectId, SessionId};
use ade_project::knowledge::{Memory, Note, Owner};
use ade_words as say;
use gpui_kit::{AnyElement, Context, KeyDownEvent, Task, Window};

pub use line::{Act, Fold, Line, Opens, Removal, Section};
pub use lines::{Unfolded, lines};

use self::file::FilePage;
use super::kit::Mode;
use super::{ProjectTab, ProjectView};
use crate::closed::Part;
use crate::cockpit::{KeptDecision, Looked, ProjectSetup};
use crate::dialogs::{Question, Weight, ask_out_of_the_blue};
use crate::focus::Walk;
use crate::new_session;
use crate::page::Leaf;

const RULES: &str = "CLAUDE.md";
const AUDIT: &str = "/doctor prompt-audit";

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
    file: Option<FilePage>,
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
            file: None,
            problem: None,
            from: None,
        }
    }

    fn told(&self) -> Vec<Line> {
        let unfolded = Unfolded {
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

pub(super) fn is_open() -> bool {
    Part::Knowledge.is_open()
}

pub(super) fn tab_name() -> &'static str {
    match is_open() {
        true => say::knowledge::title(),
        false => say::project::agents_and_skills(),
    }
}

impl ProjectView {
    pub(super) fn shows_knowledge(&self) -> bool {
        is_open() && self.tab == ProjectTab::Kit && matches!(self.forms.kit.mode, Mode::List)
    }

    pub(super) fn follow_knowledge(&mut self, cx: &mut Context<Self>) {
        self.follow_the_decision(cx);
        if self.tab != ProjectTab::Kit || !is_open() {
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
        if self.tab != ProjectTab::Kit || !is_open() {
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

    fn follow_the_decision(&mut self, cx: &mut Context<Self>) {
        if !is_open() || !self.cockpit.read(cx).asks_for_a_decision() {
            return;
        }
        let Some(project) = self.shown(cx) else {
            return;
        };
        let asked = self
            .cockpit
            .update(cx, |cockpit, _| cockpit.take_the_decision());
        if let Some(forms) = self.forms_of(project) {
            forms.knowledge.folds.insert(Fold::Decisions);
            forms.knowledge.decision = asked;
            forms.knowledge.file = None;
            forms.kit.show(Mode::List);
        }
        self.show(ProjectTab::Kit, cx);
    }

    pub(super) fn lay_knowledge(&mut self, window: &Window, cx: &Context<Self>) {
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
        let fields = &mut self.forms.knowledge;
        fields.decided = decided;
        fields.lines = fields.told();
        let order = fields.lines.iter().map(Line::key).collect();
        let held = fields.walk.is_focused(window);
        fields.walk.lay(order, None, held);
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
            Act::AskClaude => {
                if let Some(project) = project {
                    new_session::open_with_a_task(&self.cockpit, project, AUDIT, window, cx);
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
            (Some(Removal::Kit(kind, name)), Some(project)) => {
                self.confirm_kit_removal(project, kind, name, window, cx);
            }
            _ => {}
        }
    }

    pub fn confirm_forgetting(
        &mut self,
        file: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(looked) = self.forms.knowledge.looked.clone() else {
            return;
        };
        let Some(note) = looked.memory.notes.iter().find(|note| note.file == file) else {
            return;
        };
        let question = Question {
            title: say::knowledge::delete_note(&note.name).into(),
            note: said_before_forgetting(&looked.memory, note).into(),
            answer: say::knowledge::delete(),
            weight: Weight::Destructive,
        };
        let folder = looked.memory.folder.clone();
        let view = cx.weak_entity();
        ask_out_of_the_blue(question, window, cx, move |_, cx| {
            let (folder, file) = (folder.clone(), file.clone());
            view.update(cx, |this, cx| this.forget_note(folder, file, cx))
                .ok();
        });
    }

    fn forget_note(&mut self, folder: PathBuf, file: PathBuf, cx: &mut Context<Self>) {
        let gone = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.forget_note(folder, file, cx));
        cx.spawn(async move |this, cx| {
            let gone = gone.await;
            this.update(cx, |this, cx| {
                this.forms.knowledge.problem = gone.err();
                this.look_at_knowledge(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn knowledge_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let Some(here) = self.forms.knowledge.walk.here() else {
            return;
        };
        let is_open = self
            .forms
            .knowledge
            .line(here)
            .and_then(|line| line.is_open);
        match (event.keystroke.key.as_str(), is_open) {
            ("enter" | "space", _) | ("right", Some(false)) | ("left", Some(true)) => {
                self.act_on(here, window, cx);
            }
            ("backspace" | "delete", _) => self.remove_at(here, window, cx),
            (key, _) => {
                if !self.forms.knowledge.walk.step(key) {
                    return;
                }
            }
        }
        cx.stop_propagation();
        cx.notify();
    }
}

fn said_before_forgetting(memory: &Memory, note: &Note) -> String {
    let mut said = note.begins.join("\n");
    said.push_str("\n\n");
    said.push_str(say::knowledge::goes_to_the_trash());
    let others = memory.pointing_to(note);
    if !others.is_empty() {
        let names = others.join(", ");
        said.push('\n');
        said.push_str(&say::knowledge::others_point_to_it(others.len(), names));
    }
    said
}

pub(super) fn knowledge_tab(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> AnyElement {
    match &view.forms.knowledge.file {
        Some(page) => file::page_of(page, leaf, cx),
        None => list::list(view, project, setup, leaf, cx),
    }
}
