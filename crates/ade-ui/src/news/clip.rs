use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Kind {
    Rect,
    Dot,
    Feather,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Ink {
    Text,
    Quiet,
    Line,
    Raised,
    Page,
    Waiting,
    Agent,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Key {
    t: u32,
    x: Option<f32>,
    y: Option<f32>,
    w: Option<f32>,
    h: Option<f32>,
    o: Option<f32>,
    fill: Option<f32>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Actor {
    pub kind: Kind,
    pub ink: Ink,
    x: f32,
    y: f32,
    w: f32,
    #[serde(default)]
    h: f32,
    #[serde(default)]
    r: f32,
    #[serde(default)]
    keys: Vec<Key>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Clip {
    pub ms: u32,
    pub actors: Vec<Actor>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Posed {
    pub at: (f32, f32),
    pub size: (f32, f32),
    pub round: f32,
    pub seen: f32,
    pub fill: f32,
}

fn eased(share: f32) -> f32 {
    let left = 1.0 - share;
    1.0 - left * left * left
}

impl Actor {
    fn value(&self, ms: u32, of: impl Fn(&Key) -> Option<f32>, usual: f32) -> f32 {
        let known = || self.keys.iter().filter_map(|key| Some((key.t, of(key)?)));
        let before = known().filter(|(at, _)| *at <= ms).last();
        let after = known().find(|(at, _)| *at > ms);
        match (before, after) {
            (None, _) => usual,
            (Some((_, value)), None) => value,
            (Some((from, start)), Some((to, end))) => {
                let share = (ms - from) as f32 / (to - from) as f32;
                start + (end - start) * eased(share)
            }
        }
    }

    pub(super) fn posed(&self, ms: u32) -> Posed {
        let wide = self.value(ms, |key| key.w, self.w);
        let high = match self.kind {
            Kind::Rect => self.value(ms, |key| key.h, self.h),
            Kind::Dot | Kind::Feather => wide,
        };
        Posed {
            at: (
                self.value(ms, |key| key.x, self.x),
                self.value(ms, |key| key.y, self.y),
            ),
            size: (wide, high),
            round: match self.kind {
                Kind::Dot => wide / 2.0,
                Kind::Rect | Kind::Feather => self.r,
            },
            seen: self.value(ms, |key| key.o, 1.0),
            fill: self.value(ms, |key| key.fill, 1.0),
        }
    }
}

impl Clip {
    pub(super) fn read(words: &str) -> Option<Self> {
        serde_json::from_str(words).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOVES: &str = r#"{ "ms": 1000, "actors": [
        { "kind": "rect", "ink": "text", "x": 10, "y": 5, "w": 20, "h": 6,
          "keys": [{ "t": 0, "x": 10, "o": 0 }, { "t": 200, "o": 0 }, { "t": 400, "x": 50, "o": 1 }] },
        { "kind": "dot", "ink": "waiting", "x": 1, "y": 2, "w": 8 } ] }"#;

    #[test]
    fn a_key_holds_its_value_until_the_next_one_that_names_it() {
        let clip = Clip::read(MOVES).unwrap();
        let at = |ms| clip.actors[0].posed(ms);
        assert_eq!((at(0).at, at(0).seen), ((10.0, 5.0), 0.0));
        assert_eq!(at(200).seen, 0.0);
        assert!(
            (at(200).at.0 - 45.0).abs() < 0.01,
            "half way in time is far on"
        );
        assert_eq!((at(400).at.0, at(400).seen), (50.0, 1.0));
        assert_eq!(at(1_000), at(400));
        let dot = clip.actors[1].posed(500);
        assert_eq!((dot.size, dot.round, dot.seen), ((8.0, 8.0), 4.0, 1.0));
        assert!(Clip::read(r#"{ "ms": 1, "actors": [{ "kind": "star" }] }"#).is_none());
    }
}
