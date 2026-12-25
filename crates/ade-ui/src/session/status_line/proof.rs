use std::sync::Arc;

use ade_core::{Proof, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Role, SharedString, TestSupportExt, div};

use super::super::SessionView;
use super::super::sheet::Sheet;
use crate::evidence::{parts, sign};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::motion::entering;
use crate::tokens::{Type, press, size, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;

impl SessionView {
    fn proof_told(&self, session: &TaskSession, proof: &Proof, cx: &Context<Self>) -> AnyElement {
        let project = session.project_id;
        let known = project.map(|id| self.cockpit.read(cx).approved_checks(id));
        let has_checks = known.is_some_and(|checks| !checks.is_empty());
        let add = project.filter(|_| !has_checks).map(|project| {
            Button::new(ids::PROOF_ADD_CHECKS)
                .label(say::proof::add_checks())
                .word(cx.theme().foreground, cx)
                .ml(-press::PAD)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.open_project(project, cx));
                }))
        });
        let told = v_flex()
            .id(ids::proof_told(session.id))
            .w_full()
            .pt(space::S2)
            .gap(space::S3)
            .children(parts(proof, cx))
            .children(add.map(|add| h_flex().child(add)))
            .test_support();
        entering(told, ids::proof_told(session.id), cx)
    }

    pub(super) fn proof_line(
        &self,
        session: &TaskSession,
        sheet: Sheet,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let proof = Arc::clone(self.cockpit.read(cx).proof_of(session)?);
        let evidence = proof.evidence()?;
        let id = session.id;
        let is_open = self.life.proof_open == Some(id);
        let chevron = inline_icon(match is_open {
            true => IconName::ChevronDown,
            false => IconName::ChevronRight,
        });
        let tone = sign(evidence.tone, cx);
        let lane = h_flex().h(size::ROW).child(tone).into_any_element();
        let (beside, inline) = sheet.placed(lane);
        let line = h_flex()
            .id(ids::proof_line(id))
            .w_full()
            .min_h(size::ROW)
            .gap(space::S2)
            .type_body()
            .text_color(cx.theme().foreground)
            .cursor_pointer()
            .role(Role::Button)
            .aria_label(say::proof::spoken(evidence.line.clone()))
            .aria_expanded(is_open)
            .keyboard_stop(cx)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.life.proof_open = (this.life.proof_open != Some(id)).then_some(id);
                cx.notify();
            }))
            .children(inline)
            .child(div().min_w_0().child(SharedString::from(evidence.line)))
            .child(chevron.text_color(fill::idle(cx)))
            .test_support();
        let line = entering(line, ids::proof_line(id), cx);
        let told = is_open.then(|| self.proof_told(session, &proof, cx));
        let body = v_flex().w_full().child(line).children(told);
        Some(sheet.row(beside, body).into_any_element())
    }
}
