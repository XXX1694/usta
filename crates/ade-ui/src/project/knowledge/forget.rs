use std::path::PathBuf;

use ade_project::knowledge::{Memory, Note};
use ade_words as say;
use gpui_kit::{Context, Window};

use super::ProjectView;
use crate::dialogs::{Question, Weight, ask_out_of_the_blue};

impl ProjectView {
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
