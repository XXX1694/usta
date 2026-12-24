use crate::{Told, Tongue, said_in};

fn matched<'a>(pattern: &'static str, text: &'a str) -> Option<Vec<(&'static str, &'a str)>> {
    let mut parts = Vec::new();
    let (mut pattern, mut rest) = (pattern, text);
    while let Some((before, after)) = pattern.split_once('{') {
        let (name, after) = after.split_once('}')?;
        rest = rest.strip_prefix(before)?;
        let next = after.split('{').next().unwrap_or_default();
        let ends = match next.is_empty() {
            true => rest.len(),
            false => rest.find(next)?,
        };
        let (part, left) = rest.split_at(ends);
        if part.is_empty() {
            return None;
        }
        parts.push((name, part));
        (pattern, rest) = (after, left);
    }
    (pattern == rest).then_some(parts)
}

impl Told {
    pub fn in_english(&self) -> String {
        said_in(Tongue::English, || self.say())
    }

    pub fn recalled(text: &str) -> Option<Self> {
        Self::ENGLISH.iter().find_map(|(key, pattern)| {
            let parts = matched(pattern, text)?;
            let part = |wanted: &str| {
                let mut known = parts.iter();
                known.find_map(|(name, part)| (*name == wanted).then(|| (*part).to_owned()))
            };
            Self::of(key, part).filter(|told| told.in_english() == text)
        })
    }

    pub fn exactly(text: &str) -> Option<Self> {
        let (key, _) = Self::ENGLISH.iter().find(|(_, known)| *known == text)?;
        Self::of(key, |_| None)
    }
}
