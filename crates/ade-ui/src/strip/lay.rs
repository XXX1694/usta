use gpui_kit::Pixels;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Sizes {
    pub(super) bare: Pixels,
    pub(super) dot: Pixels,
    pub(super) before_a_name: Pixels,
    pub(super) between: Pixels,
    pub(super) more: Pixels,
    pub(super) name_least: Pixels,
    pub(super) name_most: Pixels,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Lay {
    pub(super) name_room: Option<Pixels>,
    pub(super) shown: Vec<usize>,
    pub(super) more: usize,
}

impl Sizes {
    pub(super) fn bare_of(self, waits: bool) -> Pixels {
        match waits {
            true => self.bare + self.dot,
            false => self.bare,
        }
    }

    fn all_bare(self, waits: &[bool]) -> Pixels {
        let pills = waits.iter().map(|waits| self.bare_of(*waits));
        let gaps = self.between * waits.len().saturating_sub(1) as f32;
        pills.fold(gaps, |all, pill| all + pill)
    }
}

impl Lay {
    pub(super) fn of(
        room: Pixels,
        sizes: Sizes,
        waits: &[bool],
        chosen: Option<usize>,
        worded: bool,
    ) -> Self {
        let all = || (0..waits.len()).collect();
        if waits.is_empty() {
            return Self {
                name_room: None,
                shown: Vec::new(),
                more: 0,
            };
        }
        let bare = sizes.all_bare(waits);
        let count = waits.len() as f32;
        let each = (room - bare) / count - sizes.before_a_name;
        if worded && each >= sizes.name_least {
            return Self {
                name_room: Some(each.min(sizes.name_most)),
                shown: all(),
                more: 0,
            };
        }
        if bare <= room {
            return Self {
                name_room: None,
                shown: all(),
                more: 0,
            };
        }
        let mut taken = sizes.more;
        let mut shown: Vec<usize> = Vec::new();
        for (at, waits) in waits.iter().enumerate() {
            let pill = sizes.bare_of(*waits) + sizes.between;
            if taken + pill > room {
                break;
            }
            taken += pill;
            shown.push(at);
        }
        if let Some(chosen) = chosen.filter(|chosen| !shown.contains(chosen))
            && let Some(last) = shown.last_mut()
        {
            *last = chosen;
        }
        Self {
            name_room: None,
            more: waits.len() - shown.len(),
            shown,
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    const SIZES: Sizes = Sizes {
        bare: px(34.),
        dot: px(14.),
        before_a_name: px(6.),
        between: px(2.),
        more: px(40.),
        name_least: px(44.),
        name_most: px(132.),
    };

    fn lay(room: f32, count: usize, chosen: Option<usize>, worded: bool) -> Lay {
        Lay::of(px(room), SIZES, &vec![false; count], chosen, worded)
    }

    #[test]
    fn six_sessions_have_their_names_and_no_name_is_wider_than_it_needs() {
        let wide = lay(1200., 6, None, true);
        assert_eq!(wide.name_room, Some(px(132.)), "no wider than a name needs");
        let usual = lay(900., 6, None, true).name_room.unwrap_or_default();
        assert!(usual > px(100.) && usual < px(132.), "{usual:?}");
        assert_eq!((wide.shown.len(), wide.more), (6, 0));
        let twelve = lay(1100., 12, None, true);
        let room = twelve.name_room.unwrap_or_default();
        assert!(room >= px(44.) && room < px(132.), "they share: {room:?}");
        let whole = (px(34.) + px(6.) + room) * 12. + px(2.) * 11.;
        assert!(whole <= px(1100.), "and fit: {whole:?}");
    }

    #[test]
    fn where_names_have_no_room_or_the_window_is_narrow_only_signs_stand() {
        let tight = lay(520., 12, Some(3), true);
        assert_eq!(tight.name_room, None, "a name of 3 letters says nothing");
        assert_eq!((tight.shown.len(), tight.more), (12, 0));
        let narrow = lay(900., 6, None, false);
        assert_eq!(narrow.name_room, None, "under 1184 the strip is signs");
        assert_eq!(narrow.shown, vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn signs_that_do_not_fit_fold_and_the_chosen_one_stays_in_sight() {
        let folded = lay(200., 12, Some(9), false);
        assert_eq!(folded.shown, vec![0, 1, 2, 9], "the open one is not hidden");
        assert_eq!(folded.more, 8);
        let near = lay(200., 12, Some(1), false);
        assert_eq!((near.shown, near.more), (vec![0, 1, 2, 3], 8));
        let waits = [true, false, true];
        let with_dots = Lay::of(px(134.), SIZES, &waits, None, false);
        assert_eq!(with_dots.shown.len(), 3, "34 + 14 + 2 + 34 + 2 + 34 + 14");
        let short = Lay::of(px(133.), SIZES, &waits, None, false);
        assert!(short.more > 0, "a dot takes its room too");
        let none = lay(200., 0, None, true);
        assert_eq!((none.shown.len(), none.more, none.name_room), (0, 0, None));
    }
}
