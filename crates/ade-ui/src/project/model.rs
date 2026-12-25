use ade_project::{choose_model, model_in};
use ade_words as say;
use gpui_kit::Context;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::prelude::*;

use super::ProjectView;
use super::kit::Mode;
use crate::ids;
use crate::tokens::press;
use crate::words::Words as _;

const MODELS: [(&str, &str); 3] = [("haiku", "Haiku"), ("sonnet", "Sonnet"), ("opus", "Opus")];

pub(super) fn model_word(model: &str) -> String {
    let known = MODELS.iter().find(|(id, _)| *id == model);
    known.map_or_else(|| model.to_owned(), |(_, word)| (*word).to_owned())
}

pub(super) fn model_choice(extra: &[String], cx: &Context<ProjectView>) -> impl IntoElement {
    let view = cx.weak_entity();
    let chosen = model_in(extra);
    let label = chosen
        .as_deref()
        .map_or(say::project::sessions().to_owned(), model_word);
    Button::new(ids::KIT_MODEL)
        .label(label)
        .word(cx.theme().foreground, cx)
        .ml(-press::PAD)
        .opens(cx)
        .dropdown_menu(move |menu, _, _| {
            let offered = MODELS.iter().map(|(id, word)| (Some(*id), *word));
            let all = [(None, say::project::sessions())]
                .into_iter()
                .chain(offered);
            all.fold(menu, |menu, (id, word)| {
                let view = view.clone();
                let is_chosen = chosen.as_deref() == id;
                menu.item(
                    PopupMenuItem::new(word)
                        .checked(is_chosen)
                        .on_click(move |_, _, cx| {
                            view.update(cx, |this, cx| this.choose_kit_model(id, cx))
                                .ok();
                        }),
                )
            })
        })
}

impl ProjectView {
    pub fn choose_kit_model(&mut self, model: Option<&str>, cx: &mut Context<Self>) {
        if let Mode::Edit { extra, .. } = &mut self.forms.kit.mode {
            choose_model(extra, model);
            cx.notify();
        }
    }
}
