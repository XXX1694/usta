use gpui_kit::{TestAppContext, hsla, size as sized};

use super::*;

const LINES: f32 = 40.0;

struct Stand {
    scene: Scene,
    bounds: Bounds<Pixels>,
}

type Fact = (&'static str, bool, fn(&mut Stand));

fn zone(side: Side, from: f32, to: f32) -> Zone {
    let fade = 40.0;
    Zone {
        side,
        from,
        to,
        fade,
    }
}

fn stand() -> Stand {
    let scene = Scene {
        zones: vec![zone(Side::Left, 0., 300.), zone(Side::Right, 900., 1_200.)],
        foot: px(40.),
        live: false,
        seconds: 0.0,
        sources: Vec::new(),
        generation: 0,
        muted: hsla(0.6, 0.1, 0.5, 1.0),
        accent: hsla(0.1, 0.9, 0.5, 1.0),
        face: font("Mono"),
        strength: 0.3,
        glow: 0.5,
        page: Rc::default(),
    };
    let height = f32::from(field::LINE) * LINES;
    Stand {
        scene,
        bounds: Bounds::new(point(px(0.), px(0.)), sized(px(1_200.), px(height))),
    }
}

impl Stand {
    fn drawn(&self, window: &Window) -> Lines {
        self.scene.lines(self.bounds, window)
    }

    fn drawn_anew(&mut self, window: &Window) -> Lines {
        let kept = std::mem::take(&mut self.scene.page);
        let lines = self.drawn(window);
        self.scene.page = kept;
        lines
    }
}

fn told(lines: &Lines) -> String {
    format!("{lines:?}")
}

fn no_fact_is_forgotten(scene: &Scene) {
    let Scene {
        zones: _,
        foot: _,
        live: _,
        seconds: _,
        sources: _,
        generation: _,
        muted: _,
        accent: _,
        face: _,
        strength: _,
        glow: _,
        page: _,
    } = scene;
}

const FACTS: [Fact; 14] = [
    ("the width of a gutter", true, |it| {
        it.scene.zones[0].to = 240.;
    }),
    ("the place of a gutter", true, |it| {
        it.scene.zones[1].from = 930.;
    }),
    ("the fade of a gutter", true, |it| {
        it.scene.zones[0].fade = 90.;
    }),
    ("a gutter that went", true, |it| {
        it.scene.zones.pop();
    }),
    ("the foot", true, |it| it.scene.foot = px(400.)),
    ("the height", true, |it| it.bounds.size.height = px(300.)),
    ("the place of the window", false, |it| {
        it.bounds.origin = point(px(10.), px(20.));
    }),
    ("the ink", true, |it| {
        it.scene.muted = hsla(0.3, 0.2, 0.7, 1.0);
    }),
    ("the accent", false, |it| {
        it.scene.accent = hsla(0.8, 0.9, 0.5, 1.0);
    }),
    ("the face", false, |it| it.scene.face = font("Another")),
    ("the strength", true, |it| it.scene.strength = 0.15),
    ("the glow", false, |it| it.scene.glow = 0.1),
    ("an agent at work", true, |it| {
        it.scene.live = true;
        it.scene.seconds = 1.3;
    }),
    ("the pointer", true, |it| {
        it.scene.sources = vec![(point(px(60.), px(200.)), 1.0)];
        it.scene.generation = 3;
    }),
];

#[gpui_kit::test]
fn a_field_at_rest_is_written_once(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    cx.update(|window, _| {
        let mut stand = stand();
        let first = stand.drawn(window);
        assert!(first.len() > 5, "there are lines to keep");
        assert!(Rc::ptr_eq(&first, &stand.drawn(window)));
        assert_eq!(told(&first), told(&stand.drawn_anew(window)));
    });
}

#[gpui_kit::test]
fn what_is_kept_is_what_would_be_written_anew(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    cx.update(|window, _| {
        no_fact_is_forgotten(&stand().scene);
        for (name, is_seen, changes) in FACTS {
            let mut stand = stand();
            let before = told(&stand.drawn(window));
            changes(&mut stand);
            let after = told(&stand.drawn(window));
            assert_eq!(after, told(&stand.drawn_anew(window)), "{name}");
            assert_eq!(after != before, is_seen, "{name}");
            let whole = self::stand();
            let page = std::mem::take(&mut stand.scene.page);
            stand = whole;
            stand.scene.page = page;
            assert_eq!(told(&stand.drawn(window)), before, "back from {name}");
        }
    });
}

#[gpui_kit::test]
fn letters_of_one_colour_are_one_run_and_keep_their_colour(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    cx.update(|window, _| {
        for is_live in [false, true] {
            let mut stand = stand();
            stand.scene.live = is_live;
            stand.drawn(window);
            let frame = stand.scene.frame(stand.bounds, window);
            let page = stand.scene.page.borrow();
            for row in page.rows() {
                let (text, runs) = stand.scene.written(row, &frame);
                assert!(runs.windows(2).all(|two| two[0].color != two[1].color));
                let colours = runs.iter().flat_map(|run| vec![run.color; run.len]);
                let colours: Vec<Hsla> = colours.collect();
                assert_eq!(colours.len(), text.len());
                let first = row.glyphs[0].column;
                let places: Vec<usize> = text.char_indices().map(|(at, _)| at).collect();
                for glyph in &row.glyphs {
                    let (ch, colour) = stand.scene.look(glyph, row, &frame);
                    let at = places[glyph.column - first];
                    assert_eq!((text[at..].chars().next(), colours[at]), (Some(ch), colour));
                }
            }
        }
    });
}
