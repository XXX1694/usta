use gpui_kit::component::input::{
    EditorState, RangeDecoration, RangeDecorationCollection, RangeDecorationStyle, Rope,
};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, EntityId, Task};

use crate::editor::page::CodePage;
use crate::fill;

const MOST: usize = 10_000;

pub(super) struct Lit {
    of: EntityId,
    pattern: String,
    text: Rope,
    places: RangeDecorationCollection,
    seeking: Option<Task<()>>,
}

impl Lit {
    pub(super) fn goes_out(self, cx: &mut Context<CodePage>) {
        self.places.dispose(cx);
    }
}

impl CodePage {
    pub(super) fn lights_what_vim_found(
        &mut self,
        field: &Entity<EditorState>,
        cx: &mut Context<Self>,
    ) {
        let Some(pilot) = &mut self.pilot else {
            return;
        };
        let sought = pilot.vim.found().cloned();
        let (of, text) = (field.entity_id(), field.read(cx).text().clone());
        let is_known = |lit: &Lit| {
            let pattern = sought.as_ref().map(|sought| sought.as_str());
            lit.of == of && pattern == Some(lit.pattern.as_str())
        };
        if !pilot.lit.as_ref().is_some_and(is_known)
            && let Some(old) = pilot.lit.take()
        {
            old.goes_out(cx);
        }
        if pilot.lit.as_ref().is_some_and(|lit| lit.text == text) {
            return;
        }
        let Some(sought) = sought else {
            return;
        };
        let lit = pilot.lit.get_or_insert_with(|| Lit {
            of,
            pattern: sought.as_str().to_owned(),
            text: Rope::default(),
            places: field.update(cx, |field, cx| {
                field.create_range_decorations_collection(Vec::new(), cx)
            }),
            seeking: None,
        });
        lit.text = text.clone();
        lit.seeking = Some(cx.spawn(async move |page, cx| {
            let places = cx.background_spawn(async move {
                let text = text.to_string();
                let found = sought.find_iter(&text).map(|found| found.range());
                let found = found.filter(|place| !place.is_empty()).take(MOST);
                found.collect::<Vec<_>>()
            });
            let places = places.await;
            page.update(cx, |page, cx| {
                let ink = fill::found(cx);
                let lights = places.into_iter().map(|place| {
                    RangeDecoration::new(place)
                        .with_style(RangeDecorationStyle::Fill)
                        .with_color(ink)
                });
                if let Some(lit) = page.pilot.as_mut().and_then(|pilot| pilot.lit.as_mut()) {
                    lit.places.set(lights.collect(), cx);
                }
            })
            .ok();
        }));
    }
}
