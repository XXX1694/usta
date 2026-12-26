use ade_core::EventId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Patch {
    pub event: EventId,
    pub(super) hunks: Option<Vec<Change>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Change {
    pub(super) from: usize,
    pub(super) lines: Vec<(Sign, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sign {
    Stays,
    Goes,
    Comes,
}

impl Patch {
    pub fn read(event: EventId, diff: &str) -> Self {
        Self {
            event,
            hunks: read(diff),
        }
    }

    pub(super) fn added(&self) -> impl Iterator<Item = &str> {
        let lines = self.hunks.iter().flatten().flat_map(|hunk| &hunk.lines);
        lines
            .filter(|(sign, _)| *sign == Sign::Comes)
            .map(|(_, text)| text.as_str())
    }
}

impl Change {
    pub(super) fn old(&self) -> Vec<&str> {
        let old = self.lines.iter().filter(|(sign, _)| *sign != Sign::Comes);
        old.map(|(_, text)| text.as_str()).collect()
    }
}

fn read(diff: &str) -> Option<Vec<Change>> {
    let mut hunks: Vec<(Change, [usize; 2])> = Vec::new();
    for line in diff.lines() {
        if line.starts_with("@@") {
            let (from, long) = head(line)?;
            let lines = Vec::new();
            hunks.push((Change { from, lines }, long));
            continue;
        }
        let (hunk, _) = hunks.last_mut()?;
        let sign = match line.chars().next() {
            Some('+') => Sign::Comes,
            Some('-') => Sign::Goes,
            Some('\\') => continue,
            Some(' ') | None => Sign::Stays,
            Some(_) => return None,
        };
        hunk.lines
            .push((sign, line.get(1..).unwrap_or_default().to_owned()));
    }
    let is_whole = |(hunk, [old, new]): &(Change, [usize; 2])| {
        let count = |without: Sign| {
            hunk.lines
                .iter()
                .filter(|(sign, _)| *sign != without)
                .count()
        };
        count(Sign::Comes) == *old && count(Sign::Goes) == *new
    };
    if hunks.is_empty() || !hunks.iter().all(is_whole) {
        return None;
    }
    Some(hunks.into_iter().map(|(hunk, _)| hunk).collect())
}

fn head(line: &str) -> Option<(usize, [usize; 2])> {
    let mut parts = line.split_whitespace().skip(1);
    let (from, old) = span(parts.next()?.strip_prefix('-')?)?;
    let (_, new) = span(parts.next()?.strip_prefix('+')?)?;
    let before = match old {
        0 => from,
        _ => from.checked_sub(1)?,
    };
    Some((before, [old, new]))
}

fn span(told: &str) -> Option<(usize, usize)> {
    match told.split_once(',') {
        Some((from, long)) => Some((from.parse().ok()?, long.parse().ok()?)),
        None => Some((told.parse().ok()?, 1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_is_read_whole_or_not_at_all() {
        let event = EventId::new();
        let whole = Patch::read(event, "@@ -2,2 +2,3 @@\n one\n-two\n+2\n+3");
        let hunks = whole.hunks.unwrap();
        assert_eq!(hunks[0].from, 1);
        assert_eq!(hunks[0].old(), ["one", "two"]);
        let cut = Patch::read(event, "@@ -2,2 +2,3 @@\n one\n-two\n+2");
        assert_eq!(cut.hunks, None);
        assert_eq!(Patch::read(event, "").hunks, None);
        let new = Patch::read(event, "@@ -0,0 +1,2 @@\n+a\n+b");
        assert_eq!(new.added().collect::<Vec<_>>(), ["a", "b"]);
    }
}
