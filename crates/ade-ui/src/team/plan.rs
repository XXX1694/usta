use std::collections::HashSet;

use ade_core::team::Member;
use ade_core::{EventId, Picture, Standing};

use super::words::{is_said, urgent_lines};
use crate::tokens::{score, size, space, team};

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
    Whole,
}

pub(super) struct Plan<'a> {
    pub(super) rows: Vec<Row<'a>>,
    pub(super) width: f32,
    pub(super) talk: Talk,
}

pub(super) fn text_left(depth: usize) -> f32 {
    let icon = f32::from(space::S2 + team::SLOT + space::S2);
    icon + depth as f32 * team::LANE.points()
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

fn height_of(row: &Row<'_>, picture: &Picture, width: f32) -> f32 {
    let Row::Member { member, depth } = row else {
        return team::ROW.points();
    };
    let lines = urgent_lines(member, picture, width - text_left(*depth));
    let under = lines as f32 * f32::from(size::CODE_LINE);
    let pad = if lines > 0 { team::UNDER.points() } else { 0.0 };
    team::ROW.points() + under + pad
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

fn is_of(row: &Row<'_>, standing: Standing) -> bool {
    matches!(row, Row::Member { member, .. } if member.standing() == standing)
}

fn cut(rows: &mut Vec<Row<'_>>, room: f32, height: impl Fn(&Row<'_>) -> f32) {
    let stays = |at: usize, row: &Row<'_>| at == 0 || is_of(row, Standing::Failed);
    let room = room - team::ROW.points();
    let held = rows.iter().enumerate().filter(|(at, row)| stays(*at, row));
    let mut taken: f32 = held.map(|(_, row)| height(row)).sum();
    let asking: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(at, row)| !stays(*at, row) && is_of(row, Standing::AsksYou))
        .filter(|(_, row)| {
            let fits = taken + height(row) <= room;
            taken += if fits { height(row) } else { 0.0 };
            fits
        })
        .map(|(at, _)| at)
        .collect();
    let mut open = true;
    let (kept, hidden): (Vec<_>, Vec<_>) =
        rows.drain(..).enumerate().partition(|(at, row)| {
            if stays(*at, row) || asking.contains(at) {
                return true;
            }
            taken += height(row);
            open &= taken <= room && !is_of(row, Standing::AsksYou);
            open
        });
    rows.extend(kept.into_iter().map(|(_, row)| row));
    let count = hidden.iter().map(|(_, row)| match row {
        Row::Done { count, .. } => *count,
        _ => 1,
    });
    let asks = hidden
        .iter()
        .filter(|(_, row)| is_of(row, Standing::AsksYou));
    let (count, asks): (usize, usize) = (count.sum(), asks.count());
    if count > 0 {
        rows.push(Row::More { count, asks });
    }
}

fn everybody(picture: &Picture) -> Vec<Row<'_>> {
    let members = in_order(picture).into_iter();
    members
        .map(|(member, depth)| Row::Member { member, depth })
        .collect()
}

impl<'a> Plan<'a> {
    pub(super) fn of(picture: &'a Picture, room: Room, kept_open: &HashSet<Place>) -> Self {
        let height = |row: &Row<'_>| height_of(row, picture, room.width);
        let sum = |rows: &[Row<'_>]| -> f32 { rows.iter().map(height).sum() };
        let files = picture.shared_files().count() as f32 * f32::from(size::ROW_SM);
        let is_silent = !picture.words.iter().any(|word| is_said(word, picture));
        let wants_all = kept_open.contains(&Place::Talk) && !is_silent;
        let (talk, for_talk) = match (is_silent, wants_all) {
            (true, _) => (Talk::Silent, 0.0),
            (_, true) => (Talk::Whole, team::TALK_LEAST.points()),
            _ => (Talk::InALine, f32::from(team::NEWEST)),
        };
        let under = if files + for_talk > 0.0 {
            f32::from(space::S3)
        } else {
            0.0
        };
        let free = room.height - files - for_talk - under;
        let mut rows = everybody(picture);
        if sum(&rows) > free {
            rows = folded(&in_order(picture), picture, kept_open);
        }
        if sum(&rows) > free && !kept_open.contains(&Place::More) {
            cut(&mut rows, free, height);
        }
        Self {
            rows,
            width: room.width,
            talk,
        }
    }

    pub(super) fn of_a_score(
        whole: &'a Picture,
        (width, height): (f32, f32),
        kept_open: &HashSet<Place>,
    ) -> Self {
        let mut rows = everybody(whole);
        let is_long = |rows: &[Row<'_>]| {
            let tall = rows.len() as f32 * score::ROW.points();
            rows.len() > score::ROWS_WHOLE || tall > height
        };
        if is_long(&rows) {
            rows = folded(&in_order(whole), whole, kept_open);
        }
        Self {
            rows,
            width,
            talk: Talk::Silent,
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
        rows.map(|row| height_of(row, picture, WIDTH)).sum()
    }

    fn counted(plan: &Plan<'_>) -> usize {
        let rows = plan.rows.iter().map(|row| match row {
            Row::Member { .. } => 1,
            Row::Done { count, .. } | Row::More { count, .. } => *count,
        });
        rows.sum()
    }

    #[test]
    fn everybody_has_a_row_where_there_is_room() {
        for (scene, count) in [(Scene::Team, 5), (Scene::TeamCrowd, 16)] {
            let picture = picture(scene);
            let plan = Plan::of(&picture, room(780.0), &HashSet::new());
            assert_eq!(plan.talk, Talk::InALine);
            assert_eq!(plan.rows.len(), count, "everybody is there");
        }
    }

    #[test]
    fn a_score_shows_sixteen_whole_and_folds_who_is_done_in_a_low_window() {
        let many = picture(Scene::TeamCrowd);
        let whole = Plan::of_a_score(&many, (1_000.0, 640.0), &HashSet::new());
        assert_eq!(whole.rows.len(), 16);
        let low = Plan::of_a_score(&many, (560.0, 380.0), &HashSet::new());
        assert!(low.rows.len() < 16);
        assert_eq!(counted(&low), 16, "nobody is lost, the rest is scrolled to");
        assert!(!low.order().contains(&Place::More));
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
    fn who_failed_is_never_folded_into_the_rest() {
        let long = picture(Scene::TeamLong);
        let failed = |rows: &[Row<'_>]| {
            let failed = rows.iter().filter(|row| is_of(row, Standing::Failed));
            failed.count()
        };
        let all = Plan::of(&long, room(2_000.0), &HashSet::new());
        let low = Plan::of(&long, room(120.0), &HashSet::new());
        assert!(failed(&all.rows) > 0);
        assert!(matches!(low.rows.last(), Some(Row::More { asks: 1.., .. })));
        assert_eq!(failed(&low.rows), failed(&all.rows));
        assert_eq!(counted(&low), counted(&all), "nobody is lost");
    }

    #[test]
    fn all_messages_take_their_room_from_the_list_and_only_when_asked() {
        let many = picture(Scene::TeamCrowd);
        let line = Plan::of(&many, room(528.0), &HashSet::new());
        assert_eq!(line.talk, Talk::InALine);
        let open = HashSet::from([Place::Talk]);
        let whole = Plan::of(&many, room(528.0), &open);
        assert_eq!(whole.talk, Talk::Whole);
        assert!(height(&whole, &many) + team::TALK_LEAST.points() <= 528.0);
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
