use gpui_kit::SharedString;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hit {
    Start,
    Word,
    Inside,
    Also,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sought {
    whole: String,
    words: Vec<String>,
}

fn plain(text: &str) -> String {
    text.to_lowercase().replace('ё', "е")
}

fn in_a_name(name: &str, sought: &str) -> Option<Hit> {
    let mut found = None;
    for (at, _) in name.match_indices(sought) {
        let before = name[..at].chars().next_back();
        match before {
            None => return Some(Hit::Start),
            Some(letter) if !letter.is_alphanumeric() => found = Some(Hit::Word),
            Some(_) => found = found.or(Some(Hit::Inside)),
        }
    }
    found
}

impl Sought {
    pub fn new(typed: &str) -> Self {
        let words: Vec<String> = plain(typed).split_whitespace().map(str::to_owned).collect();
        Self {
            whole: words.join(" "),
            words,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    pub fn hit<'a>(
        &self,
        names: impl IntoIterator<Item = &'a SharedString>,
        also: impl IntoIterator<Item = &'a SharedString>,
    ) -> Option<Hit> {
        if self.is_empty() {
            return Some(Hit::Start);
        }
        let names: Vec<String> = names.into_iter().map(|name| plain(name)).collect();
        let best = |sought: &str| {
            names
                .iter()
                .filter_map(|name| in_a_name(name, sought))
                .min()
        };
        if let Some(hit) = best(&self.whole) {
            return Some(hit);
        }
        let also: Vec<String> = also.into_iter().map(|word| plain(word)).collect();
        let is_also = |sought: &str| also.iter().any(|word| word.contains(sought));
        let each = self.words.iter().map(|word| {
            let named = best(word).map(|hit| hit.max(Hit::Word));
            named.or_else(|| is_also(word).then_some(Hit::Also))
        });
        let hits: Option<Vec<Hit>> = each.collect();
        hits?.into_iter().max()
    }
}

pub fn ranked<'a, T>(rows: &'a [T], hit: impl Fn(&T) -> Option<Hit>) -> (Option<Hit>, Vec<&'a T>) {
    let mut found: Vec<(Hit, &T)> = rows
        .iter()
        .filter_map(|row| hit(row).map(|hit| (hit, row)))
        .collect();
    found.sort_by_key(|(hit, _)| *hit);
    let best = found.first().map(|(hit, _)| *hit);
    (best, found.into_iter().map(|(_, row)| row).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(typed: &str, name: &str, also: &[&'static str]) -> Option<Hit> {
        let also: Vec<SharedString> = also.iter().map(|word| SharedString::from(*word)).collect();
        Sought::new(typed).hit([&SharedString::from(name.to_owned())], &also)
    }

    #[test]
    fn the_start_of_a_name_leads_then_a_word_then_the_middle_then_a_synonym() {
        assert_eq!(hit("comm", "Commit", &[]), Some(Hit::Start));
        assert_eq!(hit("comm", "Fix the comments", &[]), Some(Hit::Word));
        assert_eq!(hit("comm", "Telecommuting", &[]), Some(Hit::Inside));
        assert_eq!(hit("comm", "Changes", &["diff", "commit"]), Some(Hit::Also));
        assert_eq!(hit("comm", "Preview", &["device"]), None);
        assert_eq!(hit("export", "csv-export", &[]), Some(Hit::Word));
        assert_eq!(hit("com", "Telecom and commits", &[]), Some(Hit::Word));
    }

    #[test]
    fn words_are_found_in_any_order_and_letters_of_any_case() {
        assert_eq!(hit("session new", "New session", &[]), Some(Hit::Word));
        assert_eq!(hit("new  SESSION ", "New session", &[]), Some(Hit::Start));
        assert_eq!(
            hit("currency harbor", "Currency picker", &["harbor_app"]),
            Some(Hit::Also)
        );
        assert_eq!(
            hit("currency atlas", "Currency picker", &["harbor_app"]),
            None
        );
        assert_eq!(hit("отчет", "Недельный Отчёт", &[]), Some(Hit::Word));
        assert_eq!(hit("", "Anything", &[]), Some(Hit::Start));
    }
}
