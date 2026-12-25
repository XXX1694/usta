use std::ops::Range;
use std::path::Path;

use serde_json::{Value, json};

use crate::ask::{Mistake, Weight};
use crate::book::Page;
use crate::error::LspError;
use crate::offer::{Rewritten, rewritten};
use crate::place::Lines;
use crate::pool::{Answer, Servers};
use crate::uri;

const ABILITY: &str = "codeActionProvider";
const FIXES: &str = "quickfix";

#[derive(Clone, Debug, PartialEq)]
pub struct Remedy {
    pub title: String,
    pub is_a_fix: bool,
    is_preferred: bool,
    raw: Value,
}

fn range(lines: &Lines<'_>, place: &Range<usize>) -> Value {
    json!({
        "start": lines.position(place.start).told(),
        "end": lines.position(place.end).told(),
    })
}

fn weight(weight: Weight) -> u8 {
    match weight {
        Weight::Error => 1,
        Weight::Warning => 2,
        Weight::Note => 3,
        Weight::Hint => 4,
    }
}

fn told(mistake: &Mistake, lines: &Lines<'_>) -> Value {
    let mut told = json!({
        "range": range(lines, &mistake.place),
        "severity": weight(mistake.weight),
        "message": mistake.words,
    });
    if let Some(source) = &mistake.source {
        told["source"] = json!(source);
    }
    if let Some(code) = &mistake.code {
        told["code"] = code
            .parse::<i64>()
            .map_or_else(|_| json!(code), |code| json!(code));
    }
    told
}

impl Remedy {
    pub fn again(raw: Value) -> Option<Self> {
        let title = raw.get("title")?.as_str()?.to_owned();
        let kind = raw.get("kind").and_then(Value::as_str).unwrap_or_default();
        Some(Self {
            title,
            is_a_fix: kind.starts_with(FIXES),
            is_preferred: raw.get("isPreferred").and_then(Value::as_bool) == Some(true),
            raw,
        })
    }

    pub fn raw(&self) -> &Value {
        &self.raw
    }

    pub fn edits(&self) -> Option<Result<Vec<Rewritten>, LspError>> {
        let edits = self.raw.get("edit").filter(|edit| !edit.is_null())?;
        Some(rewritten(edits))
    }

    fn command(&self) -> Option<Value> {
        let command = self.raw.get("command")?;
        let (name, given) = match command.as_str() {
            Some(name) => (name, self.raw.get("arguments")),
            None => (command.get("command")?.as_str()?, command.get("arguments")),
        };
        Some(json!({ "command": name, "arguments": given.cloned().unwrap_or(json!([])) }))
    }

    pub fn has_a_command(&self) -> bool {
        self.command().is_some()
    }
}

pub(crate) fn remedies(answer: Value) -> Vec<Remedy> {
    let Value::Array(all) = answer else {
        return Vec::new();
    };
    let able = all.into_iter().filter(|raw| raw.get("disabled").is_none());
    let mut all: Vec<Remedy> = able.filter_map(Remedy::again).collect();
    all.sort_by_key(|remedy| (!remedy.is_a_fix, !remedy.is_preferred));
    all
}

impl Servers {
    pub fn remedies(
        &self,
        path: &Path,
        place: Range<usize>,
        mistakes: Vec<Mistake>,
    ) -> Answer<Vec<Remedy>> {
        let of = path.to_owned();
        let params = move |page: &Page| {
            let lines = Lines::of(&page.text);
            let mistakes: Value = mistakes.iter().map(|it| told(it, &lines)).collect();
            json!({
                "textDocument": { "uri": uri::of(&of) },
                "range": range(&lines, &place),
                "context": { "diagnostics": mistakes, "triggerKind": 1 },
            })
        };
        let asked = (ABILITY, "textDocument/codeAction");
        self.asks(path, asked, params, |answer, _| remedies(answer))
    }

    pub fn makes_whole(&self, path: &Path, remedy: &Remedy) -> Answer<Option<Remedy>> {
        let raw = remedy.raw.clone();
        let asked = (ABILITY, "codeAction/resolve");
        self.asks(path, asked, move |_| raw, |answer, _| Remedy::again(answer))
    }

    pub fn runs(&self, path: &Path, remedy: &Remedy) -> Result<Answer<()>, LspError> {
        let command = remedy.command().ok_or(LspError::Odd)?;
        let asked = ("executeCommandProvider", "workspace/executeCommand");
        Ok(self.asks(path, asked, move |_| command, |_, _| ()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixes_come_first_and_what_cannot_be_done_is_left_out() {
        let all = remedies(json!([
            { "title": "Extract", "kind": "refactor.extract" },
            { "title": "Not here", "kind": "quickfix", "disabled": { "reason": "no" } },
            { "title": "Remove", "kind": "quickfix" },
            { "title": "Import", "kind": "quickfix", "isPreferred": true },
            { "title": "Old", "command": "old.run", "arguments": [1] },
        ]));
        let titles: Vec<&str> = all.iter().map(|it| it.title.as_str()).collect();
        assert_eq!(titles, ["Import", "Remove", "Extract", "Old"]);
        let old = json!({ "command": "old.run", "arguments": [1] });
        assert_eq!(all[3].command(), Some(old));
        assert!(all[0].edits().is_none() && !all[0].has_a_command());
        assert!(remedies(Value::Null).is_empty());
    }

    #[test]
    fn a_command_may_stand_inside_and_an_edit_beside_it() {
        let raw = json!({
            "title": "Both",
            "edit": { "changes": { "file:///a.rs": [
                { "range": range(&Lines::of("ab"), &(0..1)), "newText": "x" },
            ] } },
            "command": { "title": "t", "command": "after", "arguments": [] },
        });
        let both = Remedy::again(raw).unwrap();
        assert_eq!(both.edits().unwrap().unwrap().len(), 1);
        assert!(both.has_a_command());
    }
}
