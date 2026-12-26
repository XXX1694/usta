use std::path::{Path, PathBuf};

use ade_core::ProjectId;
use ade_project::knowledge::{Owner, Source, is_a_rule_of};
use ade_words as say;
use gpui_kit::{Context, Window};

use super::super::kit::Mode;
use super::super::{ProjectTab, ProjectView};
use super::line::{Opens, Removal};
use crate::closed::Part;
use crate::cockpit::RuleFile;
use crate::dialogs::{Question, Weight, ask_out_of_the_blue};

pub(super) fn removal(source: &Source, root: &Path) -> Option<Removal> {
    let file = source.file.as_ref()?;
    let may_go = Part::Rules.is_open() && is_a_rule_of(root, file);
    may_go.then(|| Removal::Rule(file.clone()))
}

fn name_of(file: &Path) -> String {
    let name = file.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

impl ProjectView {
    pub(in crate::project) fn follow_the_rule(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.cockpit.read(cx).asks_for_a_rule() {
            return;
        }
        let asked = self
            .cockpit
            .update(cx, |cockpit, _| cockpit.take_the_rule());
        let Some(RuleFile { file, line }) = asked else {
            return;
        };
        self.tab = ProjectTab::Kit;
        self.forms.kit.show(Mode::List);
        self.look_at_knowledge(cx);
        let opens = Opens {
            name: name_of(&file),
            file: Some(file),
            text: None,
            owner: Owner::Project,
            line,
            adds: None,
        };
        self.open_knowledge(opens, window, cx);
    }

    pub(super) fn confirm_deleting_a_rule(
        &mut self,
        project: ProjectId,
        file: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let question = Question {
            title: say::rule::delete_the_rule(name_of(&file)).into(),
            note: say::rule::file_goes_to_the_trash().into(),
            answer: say::knowledge::delete(),
            weight: Weight::Destructive,
        };
        let view = cx.weak_entity();
        ask_out_of_the_blue(question, window, cx, move |_, cx| {
            let file = file.clone();
            view.update(cx, |this, cx| this.delete_a_rule(project, file, cx))
                .ok();
        });
    }

    fn delete_a_rule(&mut self, project: ProjectId, file: PathBuf, cx: &mut Context<Self>) {
        let gone = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.forgets_a_rule(project, file, cx));
        let Some(gone) = gone else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let gone = gone.await;
            this.update(cx, |this, cx| {
                this.forms.knowledge.problem = gone.err().map(say::rule::not_deleted);
                this.look_at_knowledge(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
