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
    Whole,
}

pub(super) struct Plan<'a> {
    pub(super) rows: Vec<Row<'a>>,
    pub(super) row: f32,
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

fn height_of(row: &Row<'_>, picture: &Picture, tall: f32, width: f32) -> f32 {
    let Row::Member { member, depth } = row else {
        return team::TIGHT;
    };
    let lines = urgent_lines(member, picture, width - text_left(*depth));
    let under = lines as f32 * f32::from(size::CODE_LINE);
    let pad = if lines > 0 { team::UNDER } else { 0.0 };
    tall + under + pad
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

fn everybody(picture: &Picture) -> Vec<Row<'_>> {
    let members = in_order(picture).into_iter();
    members
        .map(|(member, depth)| Row::Member { member, depth })
        .collect()
}

impl<'a> Plan<'a> {
    pub(super) fn of(
        picture: &'a Picture,
        room: Room,
        roomy: f32,
        kept_open: &HashSet<Place>,
    ) -> Self {
        let sum = |rows: &[Row<'_>], tall: f32| -> f32 {
            let heights = rows.iter();
            heights
                .map(|row| height_of(row, picture, tall, room.width))
                .sum()
        };
        let files = picture.shared_files().count() as f32 * f32::from(size::ROW_SM);
        let is_silent = !picture.words.iter().any(|word| is_said(word, picture));
        let wants_all = kept_open.contains(&Place::Talk) && !is_silent;
        let (talk, for_talk) = match (is_silent, wants_all) {
            (true, _) => (Talk::Silent, 0.0),
            (_, true) => (Talk::Whole, team::TALK_LEAST),
            _ => (Talk::InALine, f32::from(team::NEWEST)),
        };
        let under = if files + for_talk > 0.0 {
            f32::from(space::S3)
        } else {
            0.0
        };
        let free = room.height - files - for_talk - under;
        let mut rows = everybody(picture);
        let row = match sum(&rows, roomy) > free {
            true => team::TIGHT,
            false => roomy,
        };
        if sum(&rows, row) > free {
            rows = folded(&in_order(picture), picture, kept_open);
        }
        if sum(&rows, row) > free && !kept_open.contains(&Place::More) {
            cut(&mut rows, free, |line| {
                height_of(line, picture, row, room.width)
            });
        }
        Self {
            rows,
            row,
            width: room.width,
            talk,
        }
    }

    pub(super) fn of_a_film(whole: &'a Picture, room: Room, roomy: f32) -> Self {
        let rows = everybody(whole);
        let has_words = whole.words.iter().any(|word| is_said(word, whole));
        let free = room.height - f32::from(team::NEWEST + space::S3) - team::AXIS;
        let row = match rows.len() as f32 * roomy > free {
            true => team::TIGHT,
            false => roomy,
        };
        Self {
            rows,
            row,
            width: room.width,
            talk: match has_words {
                true => Talk::InALine,
                false => Talk::Silent,
            },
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
        rows.map(|row| height_of(row, picture, plan.row, WIDTH))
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
    fn everybody_has_a_row_with_room_where_there_is_room() {
        for (scene, count) in [(Scene::Team, 5), (Scene::TeamCrowd, 16)] {
            let picture = picture(scene);
            let plan = Plan::of(&picture, room(780.0), team::ROOMY, &HashSet::new());
            assert_eq!(plan.row, team::ROOMY);
            assert_eq!(plan.talk, Talk::InALine);
            assert_eq!(plan.rows.len(), count, "everybody is there");
        }
    }

    #[test]
    fn a_low_window_makes_rows_tight_before_it_hides_anybody() {
        let few = picture(Scene::Team);
        let plan = Plan::of(&few, room(214.0), team::ROOMY, &HashSet::new());
        assert_eq!(plan.row, team::TIGHT);
        assert_eq!(plan.rows.len(), 5);
    }

    #[test]
    fn a_replay_has_a_row_for_everybody_from_the_start() {
        let many = picture(Scene::TeamCrowd);
        let plan = Plan::of_a_film(&many, room(260.0), team::ROOMY);
        assert_eq!(plan.rows.len(), 16);
        assert_eq!(plan.row, team::TIGHT);
    }

    #[test]
    fn what_is_done_folds_first_and_only_then_the_list_ends_early() {
        let many = picture(Scene::TeamCrowd);
        let folded = Plan::of(&many, room(528.0), team::ROOMY, &HashSet::new());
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

        let low = Plan::of(&many, room(260.0), team::ROOMY, &HashSet::new());
        assert!(matches!(low.rows.last(), Some(Row::More { .. })));
        assert_eq!(counted(&low), 16, "nobody is lost");
        assert!(height(&low, &many) <= 260.0);
    }

    #[test]
    fn all_messages_take_their_room_from_the_list_and_only_when_asked() {
        let many = picture(Scene::TeamCrowd);
        let line = Plan::of(&many, room(528.0), team::ROOMY, &HashSet::new());
        assert_eq!(line.talk, Talk::InALine);
        let open = HashSet::from([Place::Talk]);
        let whole = Plan::of(&many, room(528.0), team::ROOMY, &open);
        assert_eq!(whole.talk, Talk::Whole);
        assert!(height(&whole, &many) + team::TALK_LEAST <= 528.0);
        assert_eq!(counted(&whole), 16);
    }

    #[test]
    fn a_fold_that_was_opened_stays_open() {
        let many = picture(Scene::TeamCrowd);
        let open = HashSet::from([Place::Done(None), Place::More]);
        let plan = Plan::of(&many, room(260.0), team::ROOMY, &open);
        assert_eq!(plan.rows.len(), 16);
    }
}
