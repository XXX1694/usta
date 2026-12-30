use ade_ui::ids;
use ade_ui::look::{self, ActiveLook as _};
use gpui_kit::{Bounds, Hsla, Pixels, TestAppContext, VisualTestContext};

use crate::composer_island::{island, on_glass};
use crate::support::frame;
use crate::two_sessions::side_by_side;

const ROUND: f32 = 14.;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Side {
    round: (f32, f32),
    lined: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Sheet {
    left: Side,
    right: Side,
}

fn sheet_at(cx: &mut VisualTestContext, at: Bounds<Pixels>, fill: Hsla, hair: Hsla) -> Sheet {
    frame(cx);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let place = at.scale(scale);
        let near = |one: f32, other: f32| (one - other).abs() < 2.;
        let quads = window.painted_quads().into_iter();
        let here: Vec<_> = quads
            .filter(|quad| {
                near(quad.bounds.left().0, place.left().0)
                    && near(quad.bounds.right().0, place.right().0)
                    && near(quad.bounds.top().0, place.top().0)
            })
            .collect();
        let fills = here
            .iter()
            .filter(|quad| quad.background.as_solid() == Some(fill));
        let roundest = fills.fold([0_f32; 4], |most, quad| {
            let round = quad.corner_radii;
            let here = [
                round.top_left.0,
                round.bottom_left.0,
                round.top_right.0,
                round.bottom_right.0,
            ];
            [0, 1, 2, 3].map(|corner| most[corner].max(here[corner] / scale))
        });
        let rims = here
            .iter()
            .filter(|quad| quad.border_color == hair && quad.border_widths.top.0 > 0.);
        let (lined_left, lined_right) = rims.fold((false, false), |(left, right), rim| {
            let widths = rim.border_widths;
            (left || widths.left.0 > 0., right || widths.right.0 > 0.)
        });
        Sheet {
            left: Side {
                round: (roundest[0], roundest[1]),
                lined: lined_left,
            },
            right: Side {
                round: (roundest[2], roundest[3]),
                lined: lined_right,
            },
        }
    })
}

#[gpui_kit::test]
fn two_chats_are_one_sheet_with_a_seam(cx: &mut TestAppContext) {
    let pair = side_by_side(cx);
    let cx = pair.cx;
    cx.update(|_, cx| look::wear(look::usual(), false, cx));
    on_glass(cx);
    let glass = cx.update(|_, cx| cx.look().glass);
    let front = island(cx, ids::ISLAND_CHAT);
    let behind = island(cx, ids::CHAT_BESIDE);
    let (left, right) = match front.left() < behind.left() {
        true => (front, behind),
        false => (behind, front),
    };
    assert_eq!(left.right(), right.left(), "nothing lies between them");
    let outer = Side {
        round: (ROUND, ROUND),
        lined: true,
    };
    let seam = Side {
        round: (0., 0.),
        lined: false,
    };
    assert_eq!(
        sheet_at(cx, left, glass.pane, glass.hair),
        Sheet {
            left: outer,
            right: seam
        },
        "the left chat is square and bare at the seam"
    );
    assert_eq!(
        sheet_at(cx, right, glass.pane, glass.hair),
        Sheet {
            left: seam,
            right: outer
        },
        "the right chat is square and bare at the seam"
    );
}
