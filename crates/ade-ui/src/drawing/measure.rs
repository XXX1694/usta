use ade_draw::picture::{Change, Sight};
use gpui_kit::RenderImage;

const FAINT: u8 = 16;
const APART: u8 = 32;
const BLACK: u8 = 8;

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
    for at in 0..own.len() {
        if differ(own[at], lit[at], APART) {
            change.taken += 1;
            change.unseen += usize::from(!differ(own[at], page, BLACK));
        }
        let beside = (at % wide + 1 < wide).then_some(at + 1);
        let below = (at + wide < own.len()).then_some(at + wide);
        for next in [beside, below].into_iter().flatten() {
            let was = differ(own[at], own[next], APART);
            let is = differ(lit[at], lit[next], APART);
            change.edges += usize::from(was);
            change.lost += usize::from(was && !is);
            change.gained += usize::from(is && !was);
        }
    }
    change
}
