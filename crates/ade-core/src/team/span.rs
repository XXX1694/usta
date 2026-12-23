use chrono::{DateTime, TimeDelta, Utc};

pub(super) const QUIET: TimeDelta = TimeDelta::seconds(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanKind {
    Work,
    Waits,
    Asks,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub kind: SpanKind,
    pub from: DateTime<Utc>,
    pub until: Option<DateTime<Utc>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stretch {
    pub(super) from: DateTime<Utc>,
    pub(super) until: Option<DateTime<Utc>>,
}

impl Stretch {
    fn ends(&self, now: DateTime<Utc>) -> DateTime<Utc> {
        self.until.unwrap_or(now)
    }

    fn within(&self, other: &Self, now: DateTime<Utc>) -> Option<(DateTime<Utc>, DateTime<Utc>)> {
        let from = self.from.max(other.from);
        let until = self.ends(now).min(other.ends(now));
        (from < until).then_some((from, until))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Spans(Vec<Span>);

impl Spans {
    pub(super) fn all(&self) -> &[Span] {
        &self.0
    }

    pub(super) fn turn(&mut self, kind: SpanKind, at: DateTime<Utc>) {
        if self.now() == Some(kind) {
            return;
        }
        self.close(at);
        self.0.push(Span {
            kind,
            from: at,
            until: None,
        });
    }

    pub(super) fn close(&mut self, at: DateTime<Utc>) {
        if let Some(open) = self.0.last_mut().filter(|span| span.until.is_none()) {
            open.until = Some(at.max(open.from));
        }
    }

    pub(super) fn whole(&self) -> impl Iterator<Item = Stretch> + '_ {
        self.0.iter().map(|span| Stretch {
            from: span.from,
            until: span.until,
        })
    }

    pub(super) fn rests_in(&mut self, waits: &[Stretch], now: DateTime<Utc>) {
        let spans = std::mem::take(&mut self.0);
        for span in spans {
            match span.kind {
                SpanKind::Work => self.divide(span, waits, now),
                SpanKind::Waits | SpanKind::Asks => self.0.push(span),
            }
        }
    }

    fn divide(&mut self, span: Span, waits: &[Stretch], now: DateTime<Utc>) {
        let whole = Stretch {
            from: span.from,
            until: span.until,
        };
        let mut from = span.from;
        for (starts, ends) in waits.iter().filter_map(|wait| wait.within(&whole, now)) {
            if starts > from {
                self.0.push(Span {
                    kind: SpanKind::Work,
                    from,
                    until: Some(starts),
                });
            }
            let goes_on = span.until.is_none() && ends >= now;
            self.0.push(Span {
                kind: SpanKind::Waits,
                from: starts.max(from),
                until: (!goes_on).then_some(ends),
            });
            if goes_on {
                return;
            }
            from = ends;
        }
        if span.until.is_none_or(|until| until > from) || from == span.from {
            self.0.push(Span { from, ..span });
        }
    }

    fn now(&self) -> Option<SpanKind> {
        let open = self.0.last().filter(|span| span.until.is_none())?;
        Some(open.kind)
    }
}

pub(super) fn joined(mut stretches: Vec<Stretch>, now: DateTime<Utc>) -> Vec<Stretch> {
    stretches.sort_by_key(|stretch| stretch.from);
    let mut whole: Vec<Stretch> = Vec::new();
    for stretch in stretches {
        match whole.last_mut() {
            Some(last) if stretch.from <= last.ends(now) => {
                if stretch.ends(now) >= last.ends(now) {
                    last.until = stretch.until;
                }
            }
            _ => whole.push(stretch),
        }
    }
    whole
}

pub(super) fn idle_while(
    others: &[Stretch],
    acts: &[Stretch],
    began: DateTime<Utc>,
    now: DateTime<Utc>,
) -> Vec<Stretch> {
    let mut idle = Vec::new();
    let mut quiet_from = began;
    let mut find = |from: DateTime<Utc>, until: Option<DateTime<Utc>>| {
        let gap = Stretch {
            from: from + QUIET,
            until,
        };
        for other in others {
            if let Some((from, ends)) = gap.within(other, now) {
                let goes_on = until.is_none() && ends >= now;
                idle.push(Stretch {
                    from,
                    until: (!goes_on).then_some(ends),
                });
            }
        }
    };
    for act in acts {
        find(quiet_from, Some(act.from));
        quiet_from = quiet_from.max(act.ends(now));
        if act.until.is_none() {
            return idle;
        }
    }
    find(quiet_from, None);
    idle
}
