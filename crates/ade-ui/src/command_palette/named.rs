use std::rc::Rc;

use ade_lsp::{LspError, Standing, Symbol};
use ade_words as say;
use gpui_kit::{App, Context, Task};

use super::Palette;
use super::asked::Sign;
use super::found::{nothing_row, nowhere_row, symbol_row};
use super::rank::Sought;
use super::rows::Row;
use crate::editor::page::known::{self, Speaker};
use crate::tokens::motion;

const MOST: usize = 200;

#[derive(Default)]
pub(super) struct Named {
    here: Option<Vec<Symbol>>,
    found: Vec<Symbol>,
    words: String,
    is_asked: bool,
    has_failed: bool,
    asking: Option<Task<()>>,
}

fn lack(speaker: Option<&Speaker>) -> Option<String> {
    let Some(speaker) = speaker else {
        return Some(say::commands::open_a_file_first().to_owned());
    };
    match (&speaker.servers, &speaker.standing) {
        (Some(_), Some(Standing::Missing { program, .. })) => {
            Some(say::commands::no_symbols_without(program))
        }
        (Some(_), Some(Standing::Fallen { .. })) | (None, _) | (_, None) => {
            Some(say::commands::no_symbols().to_owned())
        }
        _ => None,
    }
}

impl Named {
    pub(super) fn is_behind(&self) -> bool {
        self.is_asked
    }

    pub(super) fn rows(&self, sign: Sign, sought: &Sought, cx: &App) -> Vec<Rc<Row>> {
        let speaker = known::speaker(cx);
        if let Some(lack) = lack(speaker.as_ref()) {
            return vec![Rc::new(nowhere_row(lack))];
        }
        let is_here = sign == Sign::Here;
        let row = |symbol: &Symbol, sought: &Sought| {
            Rc::new(symbol_row(symbol, is_here, sought.lit(&symbol.name)))
        };
        let is_met = |symbol: &Symbol, sought: &Sought| {
            sought.hit([&symbol.name.clone().into()], []).is_some()
        };
        let met = |sought: &Sought| -> Vec<Rc<Row>> {
            let all = self.here.iter().flatten();
            let named = all.filter(|symbol| is_met(symbol, sought));
            named.map(|symbol| row(symbol, sought)).collect()
        };
        let mut rows = match is_here {
            true => met(sought),
            false => {
                let found = self.found.iter();
                let (first, others): (Vec<_>, Vec<_>) =
                    found.partition(|symbol| is_met(symbol, sought));
                let all = first.into_iter().chain(others);
                all.map(|symbol| row(symbol, sought)).collect()
            }
        };
        if rows.is_empty() && is_here {
            rows = met(&sought.on_the_other_keyboard());
        }
        rows.truncate(MOST);
        let is_told = !self.is_asked && (is_here || !self.words.is_empty());
        if rows.is_empty() && is_told {
            rows.push(Rc::new(match self.has_failed {
                true => nowhere_row(say::commands::no_symbols().to_owned()),
                false => nothing_row(&self.words),
            }));
        }
        rows
    }

    pub(super) fn note(&self, cx: &App) -> Option<&'static str> {
        let speaker = known::speaker(cx)?;
        let is_reading = matches!(
            speaker.standing,
            Some(Standing::Starting | Standing::Reading)
        );
        is_reading.then(say::code::reads_the_project)
    }
}

impl Palette {
    pub(super) fn names(&mut self, cx: &mut Context<Self>) {
        let Some(finder) = &mut self.finder else {
            return;
        };
        let sign = finder.asked.sign;
        let words = finder.asked.words.clone();
        finder.named.words.clone_from(&words);
        let has_an_answer = match sign {
            Sign::Here => finder.named.here.is_some() || finder.named.is_asked,
            _ => words.is_empty(),
        };
        let speaker = known::speaker(cx);
        let servers = speaker.as_ref().and_then(|speaker| speaker.servers.clone());
        let (Some(speaker), Some(servers), false) = (speaker, servers, has_an_answer) else {
            if sign == Sign::Symbols {
                finder.named.found.clear();
                finder.named.asking = None;
                finder.named.is_asked = false;
            }
            return self.seek(cx);
        };
        finder.named.is_asked = true;
        let is_here = sign == Sign::Here;
        finder.named.asking = Some(cx.spawn(async move |this, cx| {
            let told = if is_here {
                servers.symbols(&speaker.path).await
            } else {
                cx.background_executor().timer(motion::FAST).await;
                servers.symbols_named(&speaker.path, &words).await
            };
            this.update(cx, |this, cx| this.has_named(is_here, told, cx))
                .ok();
        }));
        self.seek(cx);
    }

    fn has_named(
        &mut self,
        is_here: bool,
        told: Result<Vec<Symbol>, LspError>,
        cx: &mut Context<Self>,
    ) {
        if let Some(finder) = &mut self.finder {
            finder.named.is_asked = false;
            finder.named.has_failed = told.is_err();
            let told = told.unwrap_or_default();
            match is_here {
                true => finder.named.here = Some(told),
                false => finder.named.found = told,
            }
        }
        self.seek(cx);
        self.goes_if_it_was_told(cx);
    }
}
