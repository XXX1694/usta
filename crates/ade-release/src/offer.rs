use serde_json::Value;

use crate::version::Release;

const IMAGE: &str = "Usta.dmg";
const LEAST: u64 = 1024 * 1024;
const MOST: u64 = 1024 * 1024 * 1024;
const HASH: &str = "sha256:";
const DIGITS: usize = 64;
const MOST_NOTES: usize = 4_000;
const CHANGES: &str = "## What's Changed";
const MOST_LINES: usize = 12;
const HEADLINE: &str = "<!-- usta ";
const END_OF_HEADLINE: &str = " -->";
const LONGEST_HEADLINE: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub tag: String,
    pub release: Release,
    pub size: u64,
    pub sha256: String,
}

impl Offer {
    pub fn tag_in(answer: &str) -> Option<String> {
        let answer: Value = serde_json::from_str(answer).ok()?;
        tag_of(&answer).map(|(tag, _)| tag)
    }

    pub fn notes_in(answer: &str) -> Vec<String> {
        let answer: Option<Value> = serde_json::from_str(answer).ok();
        let body = answer
            .as_ref()
            .and_then(|answer| answer.get("body")?.as_str());
        body.map(changes_in).unwrap_or_default()
    }

    pub fn headlines_in(answer: &str) -> Vec<String> {
        let answer: Option<Value> = serde_json::from_str(answer).ok();
        let body = answer
            .as_ref()
            .and_then(|answer| answer.get("body")?.as_str());
        let lines = body.unwrap_or_default().lines().take(MOST_LINES);
        lines.filter_map(headline_in).collect()
    }

    pub fn from_answer(answer: &str) -> Option<Self> {
        let answer: Value = serde_json::from_str(answer).ok()?;
        let (tag, release) = tag_of(&answer)?;
        let assets = answer.get("assets")?.as_array()?;
        let is_image = |asset: &&Value| asset.get("name").and_then(Value::as_str) == Some(IMAGE);
        let image = assets.iter().find(is_image)?;
        let size = image.get("size")?.as_u64()?;
        let sha256 = image.get("digest")?.as_str()?.strip_prefix(HASH)?;
        let is_hash = sha256.len() == DIGITS && sha256.bytes().all(|it| it.is_ascii_hexdigit());
        ((LEAST..=MOST).contains(&size) && is_hash).then(|| Self {
            tag,
            release,
            size,
            sha256: sha256.to_ascii_lowercase(),
        })
    }

    pub fn path(&self) -> String {
        format!("{}/{IMAGE}", self.tag)
    }
}

fn tag_of(answer: &Value) -> Option<(String, Release)> {
    let tag = answer.get("tag_name")?.as_str()?;
    let is_plain = |it: char| it.is_ascii_alphanumeric() || "v.-".contains(it);
    let release = Release::tagged(tag).filter(|_| tag.chars().all(is_plain))?;
    Some((tag.to_owned(), release))
}

fn headline_in(line: &str) -> Option<String> {
    let said = line.trim().strip_prefix(HEADLINE)?;
    let said = said.strip_suffix(END_OF_HEADLINE)?;
    let (tongue, words) = said.split_once(": ")?;
    let is_tongue = tongue.len() == 2 && tongue.bytes().all(|it| it.is_ascii_lowercase());
    let is_plain = |it: char| it.is_alphanumeric() || " ,.'’-".contains(it);
    let fits = (1..=LONGEST_HEADLINE).contains(&words.chars().count());
    (is_tongue && fits && words.chars().all(is_plain)).then(|| format!("{tongue} {words}"))
}

fn changes_in(body: &str) -> Vec<String> {
    let body: String = body.chars().take(MOST_NOTES).collect();
    let (_, changes) = body.split_once(CHANGES).unwrap_or(("", &body));
    let told = changes.lines().filter_map(change_in);
    told.take(MOST_LINES).collect()
}

fn change_in(line: &str) -> Option<String> {
    let line = line.trim();
    let said = line.strip_prefix("* ").or(line.strip_prefix("- "))?;
    let said = said.split(" by @").next()?;
    let words = said.split_whitespace().filter(|word| !word.contains("://"));
    let words = without_tags(&words.collect::<Vec<_>>().join(" "));
    let words = words.replace(['`', '*'], "");
    (!words.trim().is_empty()).then(|| words.trim().to_owned())
}

fn without_tags(said: &str) -> String {
    let mut inside = false;
    let shown = said.chars().filter(|letter| {
        inside |= *letter == '<';
        let is_shown = !inside;
        inside &= *letter != '>';
        is_shown
    });
    shown.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIGEST: &str = "sha256:825030A129e7a9dd119bfe159d6128631464470fbd1fe85cc5263579fc4f006a";

    fn answer(tag: &str, name: &str, size: u64, digest: &str) -> String {
        let asset = serde_json::json!({
            "name": name,
            "size": size,
            "digest": digest,
            "browser_download_url": "https://example.com/other.dmg",
        });
        let body = "<!-- usta en: Two chats side by side -->\n<!-- usta ru: Два чата рядом -->\n\
            <!-- usta en: <b>Not words</b> -->\n<!-- usta en: far longer than a row can ever show -->\n\
            For macOS 13 or newer.\n\n1. Download `Usta.dmg`.\n\n## What's Changed\n\
            * A log one can read by @dev in https://github.com/dev/usta/pull/22\n\
            * `Bold` <b>words</b> **here** by @dev in https://github.com/dev/usta/pull/23\n\n\
            **Full Changelog**: https://github.com/dev/usta/compare/a...b";
        serde_json::json!({ "tag_name": tag, "assets": [asset], "body": body }).to_string()
    }

    #[test]
    fn an_offer_is_a_tag_an_image_its_size_and_its_hash() {
        let offer = Offer::from_answer(&answer("v0.6.0-beta.31", IMAGE, 31_293_975, DIGEST));
        let offer = offer.unwrap();
        assert_eq!(offer.release.name(), "0.6.0 (31)");
        assert_eq!(offer.size, 31_293_975);
        assert!(offer.sha256.starts_with("825030a1"));
        assert_eq!(
            offer.path(),
            "v0.6.0-beta.31/Usta.dmg",
            "no address is taken"
        );
    }

    #[test]
    fn what_is_new_is_told_in_plain_words() {
        let notes = Offer::notes_in(&answer("v0.6.0-beta.31", IMAGE, 31_293_975, DIGEST));
        assert_eq!(notes, ["A log one can read", "Bold words here"]);
        assert_eq!(Offer::notes_in("[]"), Vec::<String>::new());
    }

    #[test]
    fn a_version_says_in_a_few_words_what_it_is_good_for() {
        let headlines = Offer::headlines_in(&answer("v0.6.2-beta.32", IMAGE, 31_293_975, DIGEST));
        assert_eq!(
            headlines,
            ["en Two chats side by side", "ru Два чата рядом"]
        );
        assert_eq!(Offer::headlines_in("[]"), Vec::<String>::new());
    }

    #[test]
    fn an_answer_that_lacks_something_offers_nothing() {
        for (tag, name, size, digest) in [
            ("nightly", IMAGE, 31_293_975, DIGEST),
            ("v0.6.0-beta.31/../../x", IMAGE, 31_293_975, DIGEST),
            ("v0.6.0-beta.31", "Other.dmg", 31_293_975, DIGEST),
            ("v0.6.0-beta.31", IMAGE, 12, DIGEST),
            ("v0.6.0-beta.31", IMAGE, u64::MAX, DIGEST),
            ("v0.6.0-beta.31", IMAGE, 31_293_975, "sha256:825030"),
            ("v0.6.0-beta.31", IMAGE, 31_293_975, "md5:825030"),
        ] {
            let answer = answer(tag, name, size, digest);
            assert_eq!(Offer::from_answer(&answer), None, "{answer}");
        }
        for odd in [
            "",
            "[]",
            r#"{"tag_name":7}"#,
            r#"{"tag_name":"v0.6.0-beta.31"}"#,
        ] {
            assert_eq!(Offer::from_answer(odd), None, "{odd}");
        }
        let only_a_name = r#"{"tag_name":"v0.6.0-beta.31"}"#;
        assert_eq!(
            Offer::tag_in(only_a_name).as_deref(),
            Some("v0.6.0-beta.31")
        );
        assert_eq!(Offer::tag_in(r#"{"tag_name":"<script>"}"#), None);
    }
}
