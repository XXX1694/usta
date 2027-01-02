use gpui_kit::Pixels;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Sizes {
    pub(super) bare: Pixels,
    pub(super) mark: Pixels,
    pub(super) before_a_name: Pixels,
    pub(super) between: Pixels,
    pub(super) more: Pixels,
    pub(super) name_least: Pixels,
    pub(super) name_most: Pixels,
    pub(super) name_whole: Pixels,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Wish {
    pub(super) is_marked: bool,
    pub(super) name: Pixels,
    pub(super) whole: Pixels,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Lay {
    pub(super) names: Vec<Option<Pixels>>,
    pub(super) shown: Vec<usize>,
    pub(super) more: usize,
}

impl Sizes {
    pub(super) fn bare_of(self, is_marked: bool) -> Pixels {
        match is_marked {
            true => self.bare + self.mark,
            false => self.bare,
        }
    }

    fn all_bare(self, wishes: &[Wish]) -> Pixels {
        let pills = wishes.iter().map(|wish| self.bare_of(wish.is_marked));
        let gaps = self.between * wishes.len().saturating_sub(1) as f32;
        pills.fold(gaps, |all, pill| all + pill)
    }

    fn named(self, wish: &Wish) -> Pixels {
        self.before_a_name + wish.name.min(self.name_most)
    }

    fn lacks(self, wish: &Wish) -> Pixels {
        let whole = wish.whole.min(self.name_whole);
        (self.before_a_name + whole - self.named(wish)).max(Pixels::ZERO)
    }

    fn least_named(self) -> Pixels {
        self.before_a_name + self.name_least
    }
}

fn level(wants: &[Pixels], room: Pixels) -> Option<Pixels> {
    let mut sorted = wants.to_vec();
    sorted.sort_by(|one, other| f32::from(*one).total_cmp(&f32::from(*other)));
    let (mut left, mut count) = (room, sorted.len());
    for want in sorted {
        if want * count as f32 > left {
            return Some(left / count as f32);
        }
        left -= want;
        count -= 1;
    }
    None
}

struct Shares<'a> {
    sizes: Sizes,
    wishes: &'a [Wish],
    takes: &'a dyn Fn(usize, Pixels) -> Pixels,
    names: Vec<Option<Pixels>>,
    left: Pixels,
}

impl Shares<'_> {
    fn gives(&mut self, at: usize, named: Pixels) {
        let name = (self.takes)(at, named - self.sizes.before_a_name);
        self.names[at] = Some(name);
        self.left -= self.sizes.before_a_name + name;
    }

    fn names_as_far_as_it_goes(&mut self, at: usize) -> bool {
        let whole = self.sizes.named(&self.wishes[at]);
        let has_room = whole <= self.left || self.left >= self.sizes.least_named();
        if has_room {
            self.gives(at, whole.min(self.left));
        }
        has_room
    }

    fn grows(&mut self, at: usize) {
        let wish = &self.wishes[at];
        let short = wish.name.min(self.sizes.name_most);
        let Some(name) = self.names[at].filter(|name| *name >= short) else {
            return;
        };
        let more = self.sizes.lacks(wish).min(self.left);
        if more > Pixels::ZERO {
            let grown = (self.takes)(at, name + more).max(name);
            self.names[at] = Some(grown);
            self.left -= grown - name;
        }
    }

    fn shares_out(&mut self, tier: &[usize], kept: Pixels) {
        let wants = tier.iter().map(|at| self.sizes.named(&self.wishes[*at]));
        let wants: Vec<Pixels> = wants.collect();
        let shared = level(&wants, self.left - kept);
        for (at, want) in tier.iter().zip(wants) {
            self.gives(*at, shared.map_or(want, |shared| want.min(shared)));
        }
    }
}

impl Lay {
    pub(super) fn of(
        room: Pixels,
        sizes: Sizes,
        wishes: &[Wish],
        chosen: Option<usize>,
        takes: &dyn Fn(usize, Pixels) -> Pixels,
    ) -> Self {
        let bare = sizes.all_bare(wishes);
        let open = chosen.filter(|open| *open < wishes.len());
        let shares = Shares {
            sizes,
            wishes,
            takes,
            names: vec![None; wishes.len()],
            left: room - bare,
        };
        let of_the_open = open.map_or(Pixels::ZERO, |open| {
            sizes.named(&wishes[open]).min(sizes.least_named())
        });
        match bare + of_the_open <= room {
            true => Self::named(shares, open),
            false => Self::folded(room, shares, open),
        }
    }

    fn named(mut shares: Shares, open: Option<usize>) -> Self {
        let (sizes, wishes) = (shares.sizes, shares.wishes);
        let goes_on = open.is_none_or(|open| shares.names_as_far_as_it_goes(open));
        if let Some(open) = open {
            shares.grows(open);
        }
        let others = (0..wishes.len()).filter(|at| Some(*at) != open);
        let (waiting, resting): (Vec<usize>, Vec<usize>) =
            others.partition(|at| wishes[*at].is_marked);
        let least = |tier: &[usize]| {
            let least = tier.iter().map(|at| sizes.named(&wishes[*at]));
            least.fold(Pixels::ZERO, |all, one| all + one.min(sizes.least_named()))
        };
        if least(&waiting) + least(&resting) <= shares.left {
            shares.shares_out(&waiting, least(&resting));
            shares.shares_out(&resting, Pixels::ZERO);
        } else if goes_on {
            let mut in_order = waiting.iter().chain(&resting);
            in_order.all(|at| shares.names_as_far_as_it_goes(*at));
        }
        for at in waiting.iter().chain(&resting) {
            shares.grows(*at);
        }
        Self {
            names: shares.names,
            shown: (0..wishes.len()).collect(),
            more: 0,
        }
    }

    fn folded(room: Pixels, mut shares: Shares, open: Option<usize>) -> Self {
        let (sizes, wishes) = (shares.sizes, shares.wishes);
        let sign = |at: usize| sizes.bare_of(wishes[at].is_marked) + sizes.between;
        shares.left = room - sizes.more - sizes.bare - sizes.mark;
        if let Some(open) = open {
            shares.names_as_far_as_it_goes(open);
        }
        let named = open.and_then(|open| shares.names[open]);
        let named = named.map_or(Pixels::ZERO, |name| sizes.before_a_name + name);
        let of_the_open = open.map_or(Pixels::ZERO, sign);
        let mut left = room - sizes.more - named - of_the_open;
        let mut shown: Vec<usize> = Vec::new();
        for at in 0..wishes.len() {
            if Some(at) == open {
                shown.push(at);
                continue;
            }
            if sign(at) > left {
                break;
            }
            left -= sign(at);
            shown.push(at);
        }
        if let Some(open) = open.filter(|open| !shown.contains(open)) {
            shown.push(open);
        }
        shares.left = left;
        if let Some(open) = open {
            match shown.contains(&open) {
                true => shares.grows(open),
                false => shares.names[open] = None,
            }
        }
        Self {
            names: shares.names,
            more: wishes.len() - shown.len(),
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
        mark: px(14.),
        before_a_name: px(6.),
        between: px(2.),
        more: px(40.),
        name_least: px(44.),
        name_most: px(132.),
        name_whole: px(360.),
    };

    fn wishes(names: &[f32]) -> Vec<Wish> {
        let wish = |name: &f32| Wish {
            is_marked: false,
            name: px(*name),
            whole: px(*name),
        };
        names.iter().map(wish).collect()
    }

    fn lay(room: f32, names: &[f32], chosen: Option<usize>) -> Lay {
        Lay::of(px(room), SIZES, &wishes(names), chosen, &|_, given| given)
    }

    fn widths(lay: &Lay) -> Vec<f32> {
        let width = |name: &Option<Pixels>| name.map_or(0., f32::from);
        lay.names.iter().map(width).collect()
    }

    #[test]
    fn names_are_whole_where_they_fit_and_a_short_one_leaves_its_room_to_a_long_one() {
        let six = [100., 80., 120., 60., 90., 70.];
        let wide = lay(1200., &six, None);
        assert_eq!(widths(&wide), six, "every name whole");
        let long = lay(1200., &[300.], Some(0));
        assert_eq!(widths(&long), [300.], "with room a name is whole");
        let capped = lay(1200., &[400.], None);
        assert_eq!(widths(&capped), [360.], "no name wider than the most");
        let beside = lay(34. * 3. + 4. + 6. * 3. + 500., &[300., 300., 50.], Some(1));
        assert_eq!(
            widths(&beside),
            [150., 300., 50.],
            "the open one is whole first, the other long one takes what is left"
        );
        let bare = 34. * 6. + 2. * 5.;
        let shared = lay(bare + 6. * 6. + 480., &six, None);
        let got = widths(&shared);
        assert_eq!(got[3], 60., "a short name takes what it needs");
        assert_eq!(got[5], 70.);
        assert!(
            got[2] > 87. && got[2] < 120.,
            "the long ones share: {got:?}"
        );
        assert!(
            (got.iter().sum::<f32>() - 480.).abs() < 0.5,
            "nothing is left over: {got:?}"
        );
    }

    #[test]
    fn the_open_pill_is_named_first_and_names_come_one_by_one_as_room_comes() {
        let six = [100., 100., 100., 100., 100., 100.];
        let bare = 34. * 6. + 2. * 5.;
        let tight = lay(bare + 110., &six, Some(4));
        assert_eq!(widths(&tight), [0., 0., 0., 0., 100., 0.], "the open one");
        let more = lay(bare + 106. * 3. + 20., &six, Some(4));
        assert_eq!(
            widths(&more),
            [100., 100., 0., 0., 100., 0.],
            "then the first ones"
        );
        let part = lay(bare + 106. * 2. + 60., &six, Some(4));
        let one_is_cut = [100., 54., 0., 0., 100., 0.];
        assert_eq!(widths(&part), one_is_cut, "what is left goes to the next");
        let scrap = lay(bare + 106. * 2. + 40., &six, Some(4));
        let whole_or_none = [100., 0., 0., 0., 100., 0.];
        assert_eq!(widths(&scrap), whole_or_none, "no name of three letters");
        let cut = lay(bare + 60., &six, Some(4));
        let only_the_open = [0., 0., 0., 0., 54., 0.];
        assert_eq!(widths(&cut), only_the_open, "the open one alone may be cut");
        let none = lay(bare + 20., &six, None);
        assert_eq!(widths(&none), [0.; 6], "no name of three letters");
        assert_eq!((none.shown.len(), none.more), (6, 0));
    }

    #[test]
    fn signs_that_do_not_fit_fold_and_the_open_one_stays_in_sight_with_its_name() {
        let twelve = [100.; 12];
        let folded = lay(310., &twelve, Some(9));
        assert_eq!(folded.shown, vec![0, 1, 2, 9], "the open one is not hidden");
        assert_eq!(folded.more, 8);
        assert_eq!(widths(&folded)[9], 100., "and it keeps its name");
        let near = lay(310., &twelve, Some(1));
        assert_eq!((near.shown.clone(), near.more), (vec![0, 1, 2, 3], 8));
        let nobody = lay(200., &twelve, None);
        assert_eq!((nobody.shown.clone(), nobody.more), (vec![0, 1, 2, 3], 8));
        assert_eq!(widths(&nobody), [0.; 12]);
        let tiny = lay(120., &twelve, Some(9));
        assert_eq!(
            tiny.shown,
            vec![0, 9],
            "without room for its name it is a sign"
        );
        assert_eq!(widths(&tiny)[9], 0.);
        let marked = |is_marked| Wish {
            is_marked,
            name: px(100.),
            whole: px(100.),
        };
        let mut last_is_marked = vec![marked(false); 11];
        last_is_marked.push(marked(true));
        let room = px(290.);
        let open_last = Lay::of(room, SIZES, &last_is_marked, Some(11), &|_, given| given);
        let signs = open_last.shown.iter();
        let signs = signs.map(|at| SIZES.bare_of(last_is_marked[*at].is_marked) + SIZES.between);
        let signs = signs.fold(SIZES.more, |all, sign| all + sign);
        let name = open_last.names[11].map_or(Pixels::ZERO, |name| SIZES.before_a_name + name);
        assert!(signs + name <= room, "{open_last:?}");
        let waits = [marked(true), marked(false), marked(true)];
        let with_marks = Lay::of(px(134.), SIZES, &waits, None, &|_, given| given);
        assert_eq!(with_marks.shown.len(), 3, "34 + 14 + 2 + 34 + 2 + 34 + 14");
        let short = Lay::of(px(133.), SIZES, &waits, None, &|_, given| given);
        assert!(short.more > 0, "a mark takes its room too");
        let empty = lay(200., &[], None);
        assert_eq!((empty.shown.len(), empty.more), (0, 0));
    }

    #[test]
    fn who_waits_is_named_before_the_others_and_nobody_over_its_head() {
        let wish = |is_marked, name: f32| Wish {
            is_marked,
            name: px(name),
            whole: px(name),
        };
        let four = [
            wish(false, 100.),
            wish(false, 30.),
            wish(true, 100.),
            wish(false, 80.),
        ];
        let bare = 34. * 4. + 14. + 2. * 3.;
        let lay = |room: f32| Lay::of(px(bare + room), SIZES, &four, Some(3), &|_, given| given);
        assert_eq!(widths(&lay(86. + 106.)), [0., 0., 100., 80.]);
        assert_eq!(widths(&lay(86. + 60.)), [0., 0., 54., 80.]);
        let nobody_over_its_head = [0., 0., 0., 80.];
        assert_eq!(widths(&lay(86. + 40.)), nobody_over_its_head);
        let all = widths(&lay(86. + 36. + 106. + 60.));
        assert_eq!(all, [54., 30., 100., 80.], "the one that waits stays whole");
    }

    #[test]
    fn others_fold_before_the_open_pill_loses_its_name() {
        let six = [100.; 6];
        let bare = 34. * 6. + 2. * 5.;
        let folds = lay(bare + 40., &six, Some(4));
        assert!(folds.more > 0 && folds.shown.contains(&4), "{folds:?}");
        assert!(widths(&folds)[4] >= 44., "{folds:?}");
        let nobody = lay(bare + 40., &six, None);
        assert_eq!(nobody.more, 0, "without an open one nothing folds");
    }

    #[test]
    fn what_a_name_leaves_at_the_end_of_a_word_goes_to_the_next_one() {
        let long = Wish {
            is_marked: false,
            name: px(100.),
            whole: px(300.),
        };
        let by_words = |_: usize, given: Pixels| given.min(px(160.));
        let room = 34. * 2. + 2. + 6. * 2. + 320.;
        let lay = Lay::of(px(room), SIZES, &[long, long], Some(0), &by_words);
        assert_eq!(widths(&lay), [160., 160.]);
    }
}
