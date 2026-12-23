use chrono::{DateTime, Utc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanKind {
    Work,
    Asks,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub kind: SpanKind,
    pub from: DateTime<Utc>,
    pub until: Option<DateTime<Utc>>,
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

    fn now(&self) -> Option<SpanKind> {
        let open = self.0.last().filter(|span| span.until.is_none())?;
        Some(open.kind)
    }
}
