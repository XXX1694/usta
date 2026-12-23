use ade_bridge::readiness::{Account, ClaudeCode, Installed, Readiness};
use gpui_kit::component::button::Button;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::components::gallery_id;
use crate::home::welcome::path;
use crate::readiness::{mend, words};
use crate::tokens::{space, width};
use crate::words::Words as _;

pub fn steps(cx: &App) -> AnyElement {
    let missing = Readiness {
        claude: ClaudeCode::Missing,
        account: Account::Checking,
    };
    let signed_out = Readiness {
        claude: ClaudeCode::Found(Installed::default()),
        account: Account::SignedOut,
    };
    let install = words::claude(&missing);
    let sign_in = words::account(&signed_out);
    let block = |name: &'static str, told: &words::Told, readiness: &Readiness| {
        let act = told.step.map(|step| {
            Button::new(gallery_id("mend", name))
                .label(words::label(step, readiness))
                .commit(false, cx)
        });
        v_flex()
            .w(width::SAMPLE)
            .items_start()
            .gap(space::S3)
            .child(mend::explained(told, cx))
            .children(act)
            .children(mend::command(told, readiness, cx))
    };
    v_flex()
        .gap(space::S8)
        .children(path::samples(cx).into_iter().map(|path| div().child(path)))
        .child(block("install", &install, &missing))
        .child(block("sign-in", &sign_in, &signed_out))
        .into_any_element()
}
