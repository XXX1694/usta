use std::collections::HashMap;

use serde_json::Value;

#[derive(Clone, Debug, Default)]
pub(crate) struct Able {
    told: Value,
    later: HashMap<String, String>,
}

fn method_of(ability: &str) -> &'static str {
    match ability {
        "definitionProvider" => "textDocument/definition",
        "referencesProvider" => "textDocument/references",
        "hoverProvider" => "textDocument/hover",
        "documentSymbolProvider" => "textDocument/documentSymbol",
        "workspaceSymbolProvider" => "workspace/symbol",
        "diagnosticProvider" => "textDocument/diagnostic",
        "completionProvider" => "textDocument/completion",
        "renameProvider" => "textDocument/rename",
        "documentFormattingProvider" => "textDocument/formatting",
        "codeActionProvider" => "textDocument/codeAction",
        "executeCommandProvider" => "workspace/executeCommand",
        _ => "",
    }
}

impl Able {
    pub(crate) fn told(answer: &Value) -> Self {
        Self {
            told: answer.get("capabilities").cloned().unwrap_or_default(),
            later: HashMap::new(),
        }
    }

    pub(crate) fn can(&self, ability: &str) -> bool {
        let told = self.told.get(ability);
        let from_the_start =
            told.is_some_and(|told| !matches!(told, Value::Null | Value::Bool(false)));
        let method = method_of(ability);
        from_the_start || self.later.values().any(|known| known == method)
    }

    pub(crate) fn takes_only_whole_texts(&self) -> bool {
        const WHOLE: u64 = 1;
        let sync = self.told.get("textDocumentSync");
        let kind = sync.and_then(|sync| sync.get("change").or(Some(sync)));
        kind.and_then(Value::as_u64) == Some(WHOLE)
    }

    pub(crate) fn learns(&mut self, params: &Value) {
        let all = params.get("registrations").and_then(Value::as_array);
        for one in all.into_iter().flatten() {
            let word = |name: &str| one.get(name)?.as_str().map(str::to_owned);
            if let (Some(id), Some(method)) = (word("id"), word("method")) {
                self.later.insert(id, method);
            }
        }
    }

    pub(crate) fn unlearns(&mut self, params: &Value) {
        let all = params.get("unregisterations").and_then(Value::as_array);
        for one in all.into_iter().flatten() {
            if let Some(id) = one.get("id").and_then(Value::as_str) {
                self.later.remove(id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_server_says_what_it_can_at_once_or_later() {
        let mut able = Able::told(&json!({ "capabilities": {
            "definitionProvider": true,
            "hoverProvider": { "workDoneProgress": true },
            "referencesProvider": false,
            "textDocumentSync": { "openClose": true, "change": 2 },
        }}));
        assert!(able.can("definitionProvider") && able.can("hoverProvider"));
        assert!(!able.can("referencesProvider") && !able.can("renameProvider"));
        assert!(!able.takes_only_whole_texts());
        let later = json!({ "id": "1", "method": "textDocument/references" });
        able.learns(&json!({ "registrations": [later] }));
        assert!(able.can("referencesProvider") && !able.can("renameProvider"));
        able.unlearns(&json!({ "unregisterations": [later] }));
        assert!(!able.can("referencesProvider"));
        let whole = Able::told(&json!({ "capabilities": { "textDocumentSync": 1 } }));
        assert!(whole.takes_only_whole_texts());
    }
}
