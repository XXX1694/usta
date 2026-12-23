use std::collections::HashSet;

use ade_core::team::Member;
use ade_core::{EventId, Picture, Standing};

use super::words::{is_said, urgent_lines};
use crate::tokens::{size, space, team};

pub(super) type Key = Option<EventId>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Place {
    Member(Key),
    Done(Key),
    More,
    Talk,
}

#[derive(Clone, Debug)]
pub(super) enum Row<'a> {
    Member {
        member: &'a Member,
        depth: usize,
    },
    Done {
        under: Key,
        depth: usize,
        count: usize,
    },
    More {
        count: usize,
        asks: usize,
    },
}

impl Row<'_> {
    pub(super) fn place(&self) -> Place {
        match self {
            Row::Member { member, .. } => Place::Member(member.key()),
            Row::Done { under, .. } => Place::Done(*under),
            Row::More { .. } => Place::More,
        }
    }

    pub(super) fn depth(&self) -> usize {
        match self {
            Row::Member { depth, .. } | Row::Done { depth, .. } => *depth,
            Row::More { .. } => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Room {
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Talk {
    Silent,
    InALine,
    Last,
    Whole,
}

pub(super) struct Plan<'a> {
    pub(super) rows: Vec<Row<'a>>,
    pub(super) is_tight: bool,
    pub(super) left: f32,
    pub(super) width: f32,
    pub(super) talk: Talk,
}

pub(super) fn text_left(depth: usize) -> f32 {
    let icon = f32::from(space::S2 + team::SLOT + space::S2);
    icon + depth as f32 * team::LANE
}

fn in_order(picture: &Picture) -> Vec<(&Member, usize)> {
    fn under<'a>(
        picture: &'a Picture,
        key: Key,
        depth: usize,
        found: &mut Vec<(&'a Member, usize)>,
    ) {
        for member in picture.launched_by(key) {
            if found.len() > picture.members.len() {
                return;
            }
            found.push((member, depth));
            under(picture, member.key(), depth + 1, found);
        }
    }
    let mut found = vec![(&picture.main, 0)];
    under(picture, None, 1, &mut found);
    found
}

fn height_of(row: &Row<'_>, picture: &Picture, is_tight: bool, width: f32) -> f32 {
    let Row::Member { member, depth } = row else {
        return team::TIGHT;
    };
    let lines = urgent_lines(member, picture, width - text_left(*depth));
    let line = f32::from(size::META_LINE);
    match is_tight {
        true => team::TIGHT + lines as f32 * line,
        false if member.standing() == Standing::Done => team::FOLDED,
        false => team::OPEN + lines as f32 * line,
    }
}

fn folded<'a>(
    rows: &[(&'a Member, usize)],
    picture: &'a Picture,
    kept_open: &HashSet<Place>,
) -> Vec<Row<'a>> {
    let is_leaf = |member: &Member| picture.launched_by(member.key()).next().is_none();
    let folds = |member: &Member| member.standing() == Standing::Done && is_leaf(member);
    let done_under = |key: Key| {
        let done = picture.launched_by(key).filter(|member| folds(member));
        let count = done.count();
        (count > 1 && !kept_open.contains(&Place::Done(key))).then_some(count)
    };
    let mut told = HashSet::new();
    let mut found = Vec::new();
    for (member, depth) in rows {
        let under = member.launched_by();
        let fold = (!member.is_main() && folds(member)).then(|| done_under(under));
        match fold.flatten() {
            Some(count) if told.insert(under) => found.push(Row::Done {
                under,
                depth: *depth,
                count,
            }),
            Some(_) => {}
            None => found.push(Row::Member {
                member,
                depth: *depth,
            }),
        }
    }
    found
}

fn cut(rows: &mut Vec<Row<'_>>, room: f32, height: impl Fn(&Row<'_>) -> f32) {
    let mut taken = 0.0;
    let fits = rows.iter().take_while(|row| {
        taken += height(row);
        taken <= room - team::TIGHT
    });
    let kept = fits.count().max(1);
    let hidden: Vec<Row<'_>> = rows.drain(kept..).collect();
    let count = hidden.iter().map(|row| match row {
        Row::Done { count, .. } => *count,
        _ => 1,
    });
    let asks = hidden.iter().filter(
        |row| matches!(row, Row::Member { member, .. } if member.standing() == Standing::AsksYou),
    );
    let (count, asks) = (count.sum(), asks.count());
    rows.push(Row::More { count, asks });
}

impl<'a> Plan<'a> {
    pub(super) fn of(picture: &'a Picture, room: Room, kept_open: &HashSet<Place>) -> Self {
        let members = in_order(picture);
        let whole: Vec<Row<'a>> = members
            .iter()
            .map(|(member, depth)| Row::Member {
                member,
                depth: *depth,
            })
            .collect();
        let sum = |rows: &[Row<'_>], is_tight: bool| -> f32 {
            let heights = rows.iter();
            heights
                .map(|row| height_of(row, picture, is_tight, room.width))
                .sum()
        };
        let has_shared_files = picture.shared_files().next().is_some();
        let files = if has_shared_files {
            f32::from(size::ROW_SM + space::S2)
        } else {
            0.0
        };
        let is_silent = !picture.words.iter().any(|word| is_said(word, picture));
        let wants_all = kept_open.contains(&Place::Talk) && !is_silent;
        let for_talk = match (is_silent, wants_all) {
            (true, _) => 0.0,
            (_, true) => team::TALK_LEAST,
            _ => f32::from(team::NEWEST),
        };
        let free = room.height - files - for_talk;
        let is_tight = picture.members.len() > team::MOST_ROOMY || sum(&whole, false) > free;
        let mut rows = whole;
        if is_tight && sum(&rows, true) > free {
            rows = folded(&members, picture, kept_open);
        }
        if is_tight && sum(&rows, true) > free && !kept_open.contains(&Place::More) {
            cut(&mut rows, free, |row| {
                height_of(row, picture, true, room.width)
            });
        }
        let height = sum(&rows, is_tight);
        let talk = match (is_silent, wants_all) {
            (true, _) => Talk::Silent,
            (_, true) => Talk::Whole,
            _ if room.height - files - height >= team::LAST => Talk::Last,
            _ => Talk::InALine,
        };
        let deepest = members.iter().map(|(_, depth)| *depth).max();
        Self {
            left: text_left(deepest.unwrap_or_default()),
            width: room.width,
            talk,
            rows,
            is_tight,
        }
    }

    pub(super) fn order(&self) -> Vec<Place> {
        let talk = (self.talk != Talk::Silent).then_some(Place::Talk);
        self.rows.iter().map(Row::place).chain(talk).collect()
    }

    pub(super) fn of_everyone(picture: &Picture) -> Vec<Key> {
        let members = in_order(picture);
        members.iter().map(|(member, _)| member.key()).collect()
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{BusEvent, Scene, Teams};

    use super::*;

    const WIDTH: f32 = 416.0;

    fn picture(scene: Scene) -> Picture {
        let staged = scene.set();
        let own = staged.events.iter().filter_map(|event| match event {
            BusEvent::Trace(trace) if Some(trace.session_id) == staged.shown => {
                Some(trace.as_ref())
            }
            _ => None,
        });
        let teams = Teams::from_events(own);
        teams.latest().unwrap().picture(Scene::held_at())
    }

    fn room(height: f32) -> Room {
        Room {
            width: WIDTH,
            height,
        }
    }

    fn height(plan: &Plan<'_>, picture: &Picture) -> f32 {
        let rows = plan.rows.iter();
        rows.map(|row| height_of(row, picture, plan.is_tight, WIDTH))
            .sum()
    }

    fn counted(plan: &Plan<'_>) -> usize {
        let rows = plan.rows.iter().map(|row| match row {
            Row::Member { .. } => 1,
            Row::Done { count, .. } | Row::More { count, .. } => *count,
        });
        rows.sum()
    }

    #[test]
    fn a_few_agents_have_rows_with_room_and_many_have_tight_ones() {
        let few = picture(Scene::Team);
        let plan = Plan::of(&few, room(780.0), &HashSet::new());
        assert!(!plan.is_tight);
        assert_eq!(plan.talk, Talk::Last);
        let many = picture(Scene::TeamCrowd);
        let plan = Plan::of(&many, room(780.0), &HashSet::new());
        assert!(plan.is_tight);
        assert_eq!(plan.rows.len(), 16, "everybody is there");
    }

    #[test]
    fn a_low_window_makes_rows_tight_before_it_hides_anybody() {
        let few = picture(Scene::Team);
        let plan = Plan::of(&few, room(230.0), &HashSet::new());
        assert!(plan.is_tight);
        assert_eq!(plan.rows.len(), 5);
    }

    #[test]
    fn what_is_done_folds_first_and_only_then_the_list_ends_early() {
        let many = picture(Scene::TeamCrowd);
        let folded = Plan::of(&many, room(528.0), &HashSet::new());
        assert!(folded.rows.iter().any(|row| matches!(
            row,
            Row::Done {
                under: None,
                count: 2,
                ..
            }
        )));
        assert!(!folded.order().contains(&Place::More));
        assert_eq!(counted(&folded), 16);

        let low = Plan::of(&many, room(260.0), &HashSet::new());
        assert!(matches!(low.rows.last(), Some(Row::More { .. })));
        assert_eq!(counted(&low), 16, "nobody is lost");
        assert!(height(&low, &many) <= 260.0);
    }

    #[test]
    fn all_messages_take_their_room_from_the_list_and_only_when_asked() {
        let many = picture(Scene::TeamCrowd);
        let line = Plan::of(&many, room(528.0), &HashSet::new());
        assert_eq!(line.talk, Talk::InALine);
        let open = HashSet::from([Place::Talk]);
        let whole = Plan::of(&many, room(528.0), &open);
        assert_eq!(whole.talk, Talk::Whole);
        assert!(height(&whole, &many) + team::TALK_LEAST <= 528.0);
        assert_eq!(counted(&whole), 16);
    }

    #[test]
    fn a_fold_that_was_opened_stays_open() {
        let many = picture(Scene::TeamCrowd);
        let open = HashSet::from([Place::Done(None), Place::More]);
        let plan = Plan::of(&many, room(260.0), &open);
        assert_eq!(plan.rows.len(), 16);
    }
}
