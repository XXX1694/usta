use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, GroupState, NoPicture, Project, QueueStep, QueuedTask, Size,
    TaskSession, TraceKind, TracePayload, VariantCheck, VariantChecks, VariantDraft, VariantGroup,
    VariantGroupId, VariantPicture, VariantsDraft, time,
};
use ade_ui::Shell;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use super::keys::bind;
use super::wakeups::{UNTIL_IT_STANDS, pass};
use super::{cockpit, feed, frame, open, project, session, trace};

pub const WIDTHS: [f32; 3] = [1440., 1000., 880.];

pub struct Tried {
    pub harbor: Project,
    pub group: VariantGroup,
    pub sessions: Vec<TaskSession>,
    tasks: Vec<QueuedTask>,
}

impl Tried {
    pub fn so_many(many: usize) -> Self {
        let harbor = project("harbor_app");
        let each = vec![VariantDraft::default(); many];
        let draft = VariantsDraft::new(harbor.id, "Uneven splits", each);
        let base = ("7c2e91a0d4".to_owned(), Some("main".to_owned()));
        let made = VariantGroup::of(VariantGroupId::new(), &draft, base, 0, time::now());
        let (mut group, tasks) = made;
        group.has_copies = true;
        let sessions = group.variants.iter().map(|variant| {
            session(&harbor, "Uneven splits", AgentStatus::Working).with_id(variant.session)
        });
        Self {
            sessions: sessions.collect(),
            harbor,
            group,
            tasks,
        }
    }

    pub fn goes(&mut self, steps: &[QueueStep]) -> &mut Self {
        for (at, step) in steps.iter().enumerate() {
            let variant = &mut self.group.variants[at];
            variant.course = variant.course.clone().goes(*step, time::now());
            variant.proof.ended = step.is_over().then_some(*step);
            self.sessions[at].agent_status = match step {
                QueueStep::Asked => AgentStatus::NeedsYou,
                step if step.is_over() => AgentStatus::Done,
                _ => AgentStatus::Working,
            };
        }
        self
    }

    pub fn is_judged(&mut self) -> &mut Self {
        for variant in &mut self.group.variants {
            variant.proof.checks = VariantChecks::Ran(vec![VariantCheck {
                name: "tests".to_owned(),
                passed: variant.no != 2,
                how: String::new(),
            }]);
            variant.proof.size = Some(Size {
                files: 8,
                added: 99,
                removed: 10,
            });
            variant.proof.picture = VariantPicture::Missing(NoPicture::NoDevCommand);
        }
        (self.group.state, self.group.is_judged) = (GroupState::Ready, true);
        self
    }

    pub fn told(&self) -> BusEvent {
        BusEvent::Variants(Arc::new(self.group.clone()))
    }

    pub fn events(&self) -> Vec<BusEvent> {
        let sessions = self.sessions.iter().cloned().map(Arc::new);
        let tasks = self.tasks.iter().cloned().map(Arc::new);
        let mut events = vec![BusEvent::Project(Arc::new(self.harbor.clone()))];
        events.extend(sessions.map(BusEvent::Session));
        events.extend(tasks.map(BusEvent::QueueTask));
        let asked = self.sessions.iter().map(|session| {
            let text = "Fix the split".to_owned();
            let prompt = trace(session, TraceKind::Prompt, &text);
            BusEvent::Trace(Arc::new(prompt.with_payload(TracePayload::Text { text })))
        });
        events.extend(asked);
        events.push(self.told());
        events
    }

    pub fn opens<'a>(
        &self,
        cx: &'a mut TestAppContext,
    ) -> (Entity<Shell>, &'a mut VisualTestContext) {
        let (shell, cx) = open(cx, None);
        bind(&shell, cx);
        feed(&shell, cx, self.events());
        cx.simulate_resize(size(px(WIDTHS[0]), px(900.)));
        pass(UNTIL_IT_STANDS, cx);
        (shell, cx)
    }

    pub fn compares(&self, shell: &Entity<Shell>, cx: &mut VisualTestContext) {
        cockpit(shell, cx).update(cx, |it, cx| it.open_variants(self.group.id, cx));
        frame(cx);
        frame(cx);
    }
}
