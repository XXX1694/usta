use std::time::Instant;

use gpui_kit::Pixels;

use super::opened;
use crate::tokens::motion::OPENS;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread {
    pub from: Pixels,
    pub long: Pixels,
}

pub struct Plate<P> {
    on: Option<P>,
    seen: Option<Spread>,
    glides: Option<(Spread, Instant)>,
}

impl<P> Default for Plate<P> {
    fn default() -> Self {
        Self {
            on: None,
            seen: None,
            glides: None,
        }
    }
}

impl<P: Copy + PartialEq> Plate<P> {
    pub fn follow(
        &mut self,
        now_on: Option<(P, Spread)>,
        glides: impl Fn(Pixels) -> bool,
        now: Instant,
    ) {
        let Some((place, to)) = now_on else {
            *self = Self::default();
            return;
        };
        if self.on != Some(place) {
            let from = self.seen.filter(|from| glides((from.from - to.from).abs()));
            self.glides = from.map(|from| (from, now));
            self.on = Some(place);
        }
        self.glides = self
            .glides
            .filter(|(_, since)| now.saturating_duration_since(*since) < OPENS);
        self.seen = Some(match self.glides {
            Some((from, since)) => {
                let left = 1.0 - opened(now.saturating_duration_since(since));
                Spread {
                    from: to.from + (from.from - to.from) * left,
                    long: to.long + (from.long - to.long) * left,
                }
            }
            None => to,
        });
    }

    pub fn seen(&self) -> Option<Spread> {
        self.seen
    }

    pub fn is_gliding(&self) -> bool {
        self.glides.is_some()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui_kit::px;

    use super::*;

    fn spread(from: f32, long: f32) -> Spread {
        Spread {
            from: px(from),
            long: px(long),
        }
    }

    #[test]
    fn a_plate_glides_from_where_it_was_seen_and_stands_when_it_may_not() {
        let start = Instant::now();
        let mut plate = Plate::default();
        plate.follow(Some((1, spread(0., 40.))), |_| true, start);
        assert_eq!(plate.seen(), Some(spread(0., 40.)), "it is there at once");
        assert!(!plate.is_gliding());
        plate.follow(Some((2, spread(100., 60.))), |_| true, start);
        assert_eq!(
            plate.seen(),
            Some(spread(0., 40.)),
            "it starts where it was"
        );
        assert!(plate.is_gliding());
        let midway = start + Duration::from_millis(120);
        plate.follow(Some((2, spread(100., 60.))), |_| true, midway);
        let seen = plate.seen().map(|seen| (seen.from, seen.long));
        let (from, long) = seen.unwrap_or_default();
        assert!(from > px(0.) && from < px(100.), "on its way: {from:?}");
        assert!(
            long > px(40.) && long < px(60.),
            "its length follows: {long:?}"
        );
        plate.follow(Some((2, spread(100., 60.))), |_| true, start + OPENS);
        assert_eq!(plate.seen(), Some(spread(100., 60.)));
        assert!(!plate.is_gliding());
        plate.follow(Some((3, spread(300., 60.))), |_| false, start + OPENS);
        assert_eq!(plate.seen(), Some(spread(300., 60.)), "too far: it jumps");
        plate.follow(None, |_| true, start + OPENS);
        assert_eq!(plate.seen(), None);
    }
}
