use std::collections::HashSet;

use ade_core::Standing;

use super::plan::{Place, Row};
use crate::tokens::team;

pub(super) fn is_of(row: &Row<'_>, standing: Standing) -> bool {
    matches!(row, Row::Member { member, .. } if member.standing() == standing)
}

fn always_stays(at: usize, row: &Row<'_>) -> bool {
    at == 0 || is_of(row, Standing::Failed) || is_of(row, Standing::AsksYou)
}

pub(super) fn bare(rows: &mut [Row<'_>], room: f32, height: impl Fn(&Row<'_>) -> f32) {
    let room = room - team::ROW.points();
    let stays = |rows: &[Row<'_>]| -> f32 {
        let held = rows.iter().enumerate();
        let held = held.filter(|(at, row)| always_stays(*at, row));
        held.map(|(_, row)| height(row)).sum()
    };
    for at in (0..rows.len()).rev() {
        if stays(rows) <= room {
            return;
        }
        if let Row::Member {
            member, is_bare, ..
        } = &mut rows[at]
        {
            *is_bare = member.standing() == Standing::AsksYou;
        }
    }
}

fn goes_first(row: &Row<'_>, kept_open: &HashSet<Place>) -> bool {
    let Row::Member { member, .. } = row else {
        return false;
    };
    !member.is_open() && !kept_open.contains(&Place::Done(member.launched_by()))
}

pub(super) fn cut(
    rows: &mut Vec<Row<'_>>,
    room: f32,
    kept_open: &HashSet<Place>,
    height: impl Fn(&Row<'_>) -> f32,
) {
    let all = || rows.iter().enumerate();
    let mut kept: HashSet<usize> = all()
        .filter(|(at, row)| always_stays(*at, row))
        .map(|(at, _)| at)
        .collect();
    let mut left = room - team::ROW.points();
    left -= kept.iter().map(|at| height(&rows[*at])).sum::<f32>();
    let (over, open): (Vec<_>, Vec<_>) = all()
        .filter(|(at, _)| !kept.contains(at))
        .partition(|(_, row)| goes_first(row, kept_open));
    for (at, row) in open.into_iter().chain(over) {
        left -= height(row);
        if left < 0.0 {
            break;
        }
        kept.insert(at);
    }
    let (shown, hidden): (Vec<_>, Vec<_>) = rows
        .drain(..)
        .enumerate()
        .partition(|(at, _)| kept.contains(at));
    rows.extend(shown.into_iter().map(|(_, row)| row));
    let count = hidden.iter().map(|(_, row)| match row {
        Row::Done { count, .. } => *count,
        _ => 1,
    });
    let count: usize = count.sum();
    if count > 0 {
        rows.push(Row::More { count });
    }
}
