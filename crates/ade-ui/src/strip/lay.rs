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

fn grow(
    sizes: Sizes,
    wishes: &[Wish],
    (open, others): (Option<usize>, &[usize]),
    mut spare: Pixels,
    names: &mut [Option<Pixels>],
) {
    if let Some(open) = open
        && let Some(name) = names[open]
        && name + sizes.before_a_name == sizes.named(&wishes[open])
    {
        let grows = sizes.lacks(&wishes[open]).min(spare);
        names[open] = Some(name + grows);
        spare -= grows;
    }
    let wants: Vec<Pixels> = others.iter().map(|at| sizes.lacks(&wishes[*at])).collect();
    let shared = level(&wants, spare);
    for (at, want) in others.iter().zip(wants) {
        let grows = shared.map_or(want, |shared| want.min(shared));
        names[*at] = names[*at].map(|name| name + grows);
    }
}

impl Lay {
    pub(super) fn of(room: Pixels, sizes: Sizes, wishes: &[Wish], chosen: Option<usize>) -> Self {
        let bare = sizes.all_bare(wishes);
        match bare <= room {
            true => Self::named(room - bare, sizes, wishes, chosen),
            false => Self::folded(room, sizes, wishes, chosen),
        }
    }

    fn named(mut left: Pixels, sizes: Sizes, wishes: &[Wish], chosen: Option<usize>) -> Self {
        let mut names: Vec<Option<Pixels>> = vec![None; wishes.len()];
        let give =
            |(at, cut): (usize, bool), left: &mut Pixels, names: &mut Vec<Option<Pixels>>| {
                let whole = sizes.named(&wishes[at]);
                let given = match (whole <= *left, cut && *left >= sizes.least_named()) {
                    (true, _) => whole,
                    (false, true) => *left,
                    (false, false) => return false,
                };
                names[at] = Some(given - sizes.before_a_name);
                *left -= given;
                given == whole
            };
        let open = chosen.filter(|open| *open < wishes.len());
        if let Some(open) = open {
            give((open, true), &mut left, &mut names);
        }
        let others: Vec<usize> = (0..wishes.len()).filter(|at| Some(*at) != open).collect();
        let wants: Vec<Pixels> = others.iter().map(|at| sizes.named(&wishes[*at])).collect();
        match level(&wants, left) {
            Some(shared) if shared < sizes.least_named() => {
                for at in others {
                    if !give((at, false), &mut left, &mut names) {
                        break;
                    }
                }
            }
            Some(shared) => {
                for (at, want) in others.into_iter().zip(wants) {
                    names[at] = Some(want.min(shared) - sizes.before_a_name);
                }
            }
            None => {
                for (at, want) in others.iter().zip(&wants) {
                    names[*at] = Some(*want - sizes.before_a_name);
                    left -= *want;
                }
                grow(sizes, wishes, (open, &others), left, &mut names);
            }
        }
        Self {
            names,
            shown: (0..wishes.len()).collect(),
            more: 0,
        }
    }

    fn folded(room: Pixels, sizes: Sizes, wishes: &[Wish], chosen: Option<usize>) -> Self {
        let open = chosen.filter(|open| *open < wishes.len());
        let alone = sizes.more + sizes.bare + sizes.mark;
        let named = open.map(|open| sizes.named(&wishes[open]));
        let named = named.filter(|named| alone + *named <= room);
        let mut taken = sizes.more + named.unwrap_or_default();
        let mut shown: Vec<usize> = Vec::new();
        for (at, wish) in wishes.iter().enumerate() {
            let pill = sizes.bare_of(wish.is_marked) + sizes.between;
            if taken + pill > room {
                break;
            }
            taken += pill;
            shown.push(at);
        }
        if let Some(open) = open.filter(|open| !shown.contains(open))
            && let Some(last) = shown.last_mut()
        {
            *last = open;
        }
        let mut names: Vec<Option<Pixels>> = vec![None; wishes.len()];
        if let Some((open, named)) = open.zip(named).filter(|(open, _)| shown.contains(open)) {
            names[open] = Some(named - sizes.before_a_name);
        }
        Self {
            names,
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
        Lay::of(px(room), SIZES, &wishes(names), chosen)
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
        let whole_or_none = [100., 0., 0., 0., 100., 0.];
        assert_eq!(widths(&part), whole_or_none, "no stub beside whole names");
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
        let waits = [marked(true), marked(false), marked(true)];
        let with_marks = Lay::of(px(134.), SIZES, &waits, None);
        assert_eq!(with_marks.shown.len(), 3, "34 + 14 + 2 + 34 + 2 + 34 + 14");
        let short = Lay::of(px(133.), SIZES, &waits, None);
        assert!(short.more > 0, "a mark takes its room too");
        let empty = lay(200., &[], None);
        assert_eq!((empty.shown.len(), empty.more), (0, 0));
    }
}
