use std::path::PathBuf;
use std::rc::Rc;
use std::str::FromStr as _;
use std::sync::Arc;

use ade_lsp::place::Position as Wide;
use ade_lsp::{Lead, Servers, Target, uri};
use anyhow::Result;
use gpui_kit::component::input::{DefinitionProvider, HoverProvider, Lsp, Rope, RopeExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, Task, WeakEntity, Window};
use lsp_types::{
    Hover, HoverContents, LocationLink, MarkupContent, MarkupKind, Position, Range,
    ShowDocumentParams, Uri,
};

use super::remedies::Remedies;
use crate::cockpit::Cockpit;
use crate::editor::page::CodePage;
use crate::editor::spot::{At, Spot};

#[derive(Clone)]
pub(in crate::editor) struct Asker {
    pub(in crate::editor) servers: Arc<Servers>,
    pub(in crate::editor) path: PathBuf,
}

fn number(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn wire(position: Wide) -> Position {
    Position::new(number(position.line), number(position.wide))
}

fn link(target: &Target) -> Option<LocationLink> {
    let range = Range::new(wire(target.place.start), wire(target.place.end));
    Some(LocationLink {
        origin_selection_range: None,
        target_uri: Uri::from_str(&uri::of(&target.path)).ok()?,
        target_range: range,
        target_selection_range: range,
    })
}

pub(in crate::editor) fn spot_of(target: &Target) -> Spot {
    Spot {
        line: target.place.start.line + 1,
        at: At::Wide(
            target.place.start.wide..match target.place {
                ref place if place.start.line == place.end.line => place.end.wide,
                ref place => place.start.wide,
            },
        ),
    }
}

impl DefinitionProvider for Asker {
    fn definitions(
        &self,
        _: &Rope,
        offset: usize,
        _: &mut Window,
        cx: &mut App,
    ) -> Task<Result<Vec<LocationLink>>> {
        let found = self.servers.leads(&self.path, offset, Lead::Definition);
        cx.background_spawn(async move {
            let found = found.await.unwrap_or_default();
            Ok(found.iter().filter_map(link).collect())
        })
    }
}

impl HoverProvider for Asker {
    fn hover(
        &self,
        text: &Rope,
        offset: usize,
        _: &mut Window,
        cx: &mut App,
    ) -> Task<Result<Option<Hover>>> {
        let told = self.servers.tells_of(&self.path, offset);
        let text = text.clone();
        cx.background_spawn(async move {
            let told = told.await.ok().flatten();
            Ok(told.map(|told| Hover {
                contents: HoverContents::Markup(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: told.words,
                }),
                range: told.place.map(|place| {
                    let at = |offset: usize| text.offset_to_position(offset.min(text.len()));
                    Range::new(at(place.start), at(place.end))
                }),
            }))
        })
    }
}

fn shows(params: &ShowDocumentParams) -> Option<(PathBuf, Spot)> {
    let path = uri::path(params.uri.as_str())?;
    let range = params.selection?;
    let wide = |position: Position| Wide {
        line: position.line as usize,
        wide: position.character as usize,
    };
    let target = Target {
        path,
        place: wide(range.start)..wide(range.end),
    };
    Some((target.path.clone(), spot_of(&target)))
}

impl Asker {
    pub(in crate::editor) fn teaches(
        self,
        lsp: &mut Lsp,
        cockpit: WeakEntity<Cockpit>,
        page: WeakEntity<CodePage>,
    ) {
        lsp.code_action_providers = vec![Rc::new(Remedies {
            asker: self.clone(),
            page,
        })];
        let asker = Rc::new(self);
        lsp.hover_provider = Some(asker.clone());
        lsp.definition_provider = Some(asker);
        lsp.show_document = Some(Rc::new(move |params, _, cx| {
            let Some((path, spot)) = shows(params) else {
                return false;
            };
            cockpit
                .update(cx, |cockpit, cx| cockpit.open_at(path, Some(spot), cx))
                .is_ok()
        }));
    }
}
