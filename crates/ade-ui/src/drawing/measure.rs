use ade_draw::picture::{Change, Sight};
use gpui_kit::RenderImage;

const FAINT: u8 = 16;
const APART: u8 = 32;
const BLACK: u8 = 8;
const BRIGHT: [u32; 3] = [2126, 7152, 722];

type Shown = [u8; 3];

fn over(pixel: &[u8; 4], page: Shown) -> Shown {
    let cover = u32::from(pixel[3]);
    [0, 1, 2].map(|part| {
        let (own, under) = (u32::from(pixel[2 - part]), u32::from(page[part]));
        ((own * cover + under * (255 - cover)) / 255) as u8
    })
}

fn differ(one: Shown, other: Shown, by: u8) -> bool {
    (0..3).any(|part| one[part].abs_diff(other[part]) > by)
}

fn bright(shown: Shown) -> u32 {
    let weighed = [0, 1, 2].map(|part| u32::from(shown[part]) * BRIGHT[part]);
    weighed.iter().sum()
}

fn step(one: Shown, other: Shown) -> u32 {
    bright(one).abs_diff(bright(other))
}

fn pixels(image: &RenderImage) -> &[[u8; 4]] {
    image.as_bytes(0).unwrap_or_default().as_chunks::<4>().0
}

pub(super) fn seen(image: &RenderImage, page: Shown) -> Sight {
    let mut sight = Sight::default();
    for pixel in pixels(image) {
        sight.all += 1;
        if pixel[3] <= FAINT {
            continue;
        }
        sight.painted += 1;
        sight.seen += usize::from(differ(over(pixel, page), page, APART));
    }
    sight
}

#[derive(Clone, Copy)]
struct Edge {
    was: bool,
    is: bool,
    holds: bool,
}

#[derive(Clone, Copy)]
enum Lies {
    Beside,
    Below,
}

struct Both {
    own: Vec<Shown>,
    lit: Vec<Shown>,
    wide: usize,
}

impl Both {
    fn edge(&self, at: usize, next: usize) -> Edge {
        let written = (self.own[at], self.own[next]);
        let inked = (self.lit[at], self.lit[next]);
        let is = differ(inked.0, inked.1, APART);
        Edge {
            was: differ(written.0, written.1, APART),
            is,
            holds: is && step(inked.0, inked.1) * 2 >= step(written.0, written.1),
        }
    }

    fn holds_along(&self, at: usize, next: usize, lies: Lies) -> bool {
        let (wide, column) = (self.wide, at % self.wide);
        let (along, back, on) = match lies {
            Lies::Beside => (wide, at >= wide, next + wide < self.own.len()),
            Lies::Below => (1, column > 0, column + 1 < wide),
        };
        let before = back.then(|| (at - along, next - along));
        let after = on.then(|| (at + along, next + along));
        let mut neighbours = [before, after].into_iter().flatten();
        neighbours.any(|(at, next)| {
            let edge = self.edge(at, next);
            edge.was && edge.holds
        })
    }
}

pub(super) fn changed(own: &RenderImage, lit: &RenderImage, page: Shown) -> Change {
    let wide = own.size(0).width.0.max(1) as usize;
    let shown = |image: &RenderImage| -> Vec<Shown> {
        let pixels = pixels(image).iter();
        pixels.map(|pixel| over(pixel, page)).collect()
    };
    let (own, lit) = (shown(own), shown(lit));
    let mut change = Change::default();
    if own.len() != lit.len() {
        return change;
    }
    let both = Both { own, lit, wide };
    for at in 0..both.own.len() {
        if differ(both.own[at], both.lit[at], APART) {
            change.taken += 1;
            change.unseen += usize::from(!differ(both.own[at], page, BLACK));
        }
        let beside = (at % wide + 1 < wide).then_some((at + 1, Lies::Beside));
        let below = (at + wide < both.own.len()).then_some((at + wide, Lies::Below));
        for (next, lies) in [beside, below].into_iter().flatten() {
            let edge = both.edge(at, next);
            change.edges += usize::from(edge.was);
            change.gained += usize::from(edge.is && !edge.was);
            let is_hidden = edge.was && !edge.holds && !both.holds_along(at, next, lies);
            change.lost += usize::from(is_hidden);
        }
    }
    change
}
