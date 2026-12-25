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

fn with_the_parts_of(text: &str, key: &str, pattern: &'static str) -> Option<Told> {
    let parts = matched(pattern, text)?;
    Told::of(key, |wanted| {
        let mut known = parts.iter();
        known.find_map(|(name, part)| (*name == wanted).then(|| (*part).to_owned()))
    })
}

impl Told {
    pub fn in_english(&self) -> String {
        said_in(Tongue::English, || self.say())
    }

    pub fn recalled(text: &str) -> Option<Self> {
        let mut known = Self::ENGLISH.iter();
        let told = known.find_map(|(key, pattern)| {
            with_the_parts_of(text, key, pattern).filter(|told| told.in_english() == text)
        });
        told.or_else(|| Self::once_said(text))
    }

    pub fn once_said(text: &str) -> Option<Self> {
        let mut known = Self::WAS.iter();
        known.find_map(|(key, pattern)| with_the_parts_of(text, key, pattern))
    }

    pub fn exactly(text: &str) -> Option<Self> {
        let mut known = Self::ENGLISH.iter().chain(Self::WAS);
        let (key, _) = known.find(|(_, known)| *known == text)?;
        Self::of(key, |_| None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sentence_of_an_earlier_version_leads_to_its_fact() {
        let known = |text: &str| with_the_parts_of(text, "reading", "Looks into {file}");
        let file = "split.rs".to_owned();
        assert_eq!(known("Looks into split.rs"), Some(Told::Reading { file }));
        assert_eq!(known("Looks into "), None);
        assert_eq!(known("Reading split.rs"), None);
    }
}
