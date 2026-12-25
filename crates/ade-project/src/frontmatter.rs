const FENCE: &str = "---";
const NEEDS_QUOTES: &str = ":#'\"[]{}>|*&!%@,`";
const KEYWORDS: [&str; 10] = [
    "yes", "no", "true", "false", "null", "on", "off", "y", "n", "~",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Document {
    pub name: String,
    pub description: String,
    pub extra: Vec<String>,
    pub body: String,
}

const MODEL: &str = "model";

pub fn model_in(extra: &[String]) -> Option<String> {
    let line = extra.iter().find(|line| key_of(line) == Some(MODEL))?;
    let model = scalar(&[line.as_str()]);
    (!model.is_empty()).then_some(model)
}

pub fn choose_model(extra: &mut Vec<String>, model: Option<&str>) {
    let chosen = model.map(|model| format!("{MODEL}: {}", quoted(model)));
    match (
        extra.iter().position(|line| key_of(line) == Some(MODEL)),
        chosen,
    ) {
        (Some(at), Some(line)) => extra[at] = line,
        (Some(at), None) => drop(extra.remove(at)),
        (None, Some(line)) => extra.push(line),
        (None, None) => {}
    }
}

impl Document {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        body: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            extra: Vec::new(),
            body: body.into(),
        }
    }

    pub fn parse(text: &str, fallback_name: &str) -> Self {
        let text = text.trim_start_matches('\u{feff}');
        let mut document = Document {
            name: fallback_name.to_owned(),
            ..Document::default()
        };
        let Some((front, body)) = split(text) else {
            document.body = text.trim().to_owned();
            return document;
        };
        document.body = body.trim().to_owned();
        let mut entries: Vec<(String, Vec<&str>)> = Vec::new();
        for line in front.lines() {
            match (key_of(line), entries.last_mut()) {
                (Some(key), _) => entries.push((key.to_owned(), vec![line])),
                (None, Some((_, lines))) => lines.push(line),
                (None, None) => {}
            }
        }
        for (key, lines) in entries {
            match key.as_str() {
                "name" => {
                    let name = scalar(&lines);
                    if !name.is_empty() {
                        document.name = name;
                    }
                }
                "description" => document.description = scalar(&lines),
                _ => document.extra.extend(lines.into_iter().map(str::to_owned)),
            }
        }
        document
    }

    pub fn to_text(&self) -> String {
        let mut text = format!(
            "{FENCE}\nname: {}\ndescription: {}\n",
            quoted(&self.name),
            quoted(&self.description)
        );
        for line in &self.extra {
            text.push_str(line);
            text.push('\n');
        }
        text.push_str(FENCE);
        text.push_str("\n\n");
        text.push_str(self.body.trim());
        text.push('\n');
        text
    }
}

pub(crate) fn split(text: &str) -> Option<(&str, &str)> {
    let rest = text.strip_prefix(FENCE)?;
    let rest = rest
        .strip_prefix("\r\n")
        .or_else(|| rest.strip_prefix('\n'))?;
    let mut at = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == FENCE {
            return Some((&rest[..at], &rest[at + line.len()..]));
        }
        at += line.len();
    }
    None
}

fn key_of(line: &str) -> Option<&str> {
    let (key, _) = line.split_once(':')?;
    let named = !key.is_empty()
        && key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');
    named.then_some(key)
}

pub(crate) fn value_in(head: &str, key: &str) -> Option<String> {
    let lines = lines_of(head, key)?;
    Some(scalar(&lines))
}

pub(crate) fn list_in(head: &str, key: &str) -> Vec<String> {
    let Some(lines) = lines_of(head, key) else {
        return Vec::new();
    };
    let listed: Vec<String> = lines[1..]
        .iter()
        .filter_map(|line| line.trim().strip_prefix("- "))
        .map(|item| unquoted(item.trim()))
        .collect();
    if !listed.is_empty() {
        return listed;
    }
    let value = scalar(&lines);
    let inside = value
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(&value);
    apart(inside)
        .into_iter()
        .map(|item| unquoted(item.trim()))
        .filter(|item| !item.is_empty())
        .collect()
}

fn lines_of<'a>(head: &'a str, key: &str) -> Option<Vec<&'a str>> {
    let mut lines = head.lines().skip_while(|line| key_of(line) != Some(key));
    let first = lines.next()?;
    let rest = lines.take_while(|line| key_of(line).is_none());
    Some(std::iter::once(first).chain(rest).collect())
}

fn apart(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut from = 0;
    let mut depth = 0_usize;
    for (at, letter) in text.char_indices() {
        match letter {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(&text[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[from..]);
    parts
}

fn scalar(lines: &[&str]) -> String {
    let Some((first, rest)) = lines.split_first() else {
        return String::new();
    };
    let value = first.split_once(':').map_or("", |(_, value)| value).trim();
    let continued = rest
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let block = value.starts_with('>') || value.starts_with('|');
    if block || value.is_empty() {
        return continued;
    }
    let mut text = unquoted(value);
    if !continued.is_empty() {
        text.push(' ');
        text.push_str(&continued);
    }
    text
}

fn unquoted(value: &str) -> String {
    let inner = |quote: char| {
        value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
            .filter(|_| value.len() >= 2)
    };
    if let Some(inner) = inner('"') {
        let mut text = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(next) = chars.next() {
            match next {
                '\\' => match chars.next() {
                    Some('n') | Some('t') => text.push(' '),
                    Some(other) => text.push(other),
                    None => {}
                },
                other => text.push(other),
            }
        }
        text
    } else if let Some(inner) = inner('\'') {
        inner.replace("''", "'")
    } else {
        value.to_owned()
    }
}

pub(crate) fn quoted(value: &str) -> String {
    let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let reserved =
        KEYWORDS.contains(&value.to_ascii_lowercase().as_str()) || value.parse::<f64>().is_ok();
    let plain = !value.is_empty()
        && !reserved
        && !value.starts_with(['-', '?', ' '])
        && !value.contains(|next: char| NEEDS_QUOTES.contains(next));
    if plain {
        value
    } else {
        format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
    }
}
