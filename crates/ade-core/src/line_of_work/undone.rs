use chrono::{DateTime, TimeDelta, Utc};

use crate::ids::EventId;

pub(super) const BELONGS_WITHIN: TimeDelta = TimeDelta::seconds(15);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Return {
    pub(super) id: EventId,
    pub(super) at: DateTime<Utc>,
    pub(super) to: DateTime<Utc>,
    pub(super) before: DateTime<Utc>,
}

struct Moment {
    at: DateTime<Utc>,
    undone: Vec<bool>,
}

fn files_as_at(moments: &[Moment], to: DateTime<Utc>, now: &[bool]) -> Vec<bool> {
    let apart = |moment: &&Moment| (moment.at - to).abs();
    let nearest = moments.iter().min_by_key(apart);
    let nearest = nearest.filter(|moment| apart(moment) <= BELONGS_WITHIN);
    let after = || moments.iter().find(|moment| moment.at > to);
    let stood = nearest.or_else(after);
    let mut undone = stood.map_or(now, |moment| &moment.undone[..]).to_vec();
    undone.resize(now.len(), true);
    undone
}

pub(super) fn undone(asked: &[DateTime<Utc>], returns: &[Return]) -> Vec<bool> {
    if returns.is_empty() {
        return vec![false; asked.len()];
    }
    let mut now: Vec<bool> = Vec::with_capacity(asked.len());
    let mut moments: Vec<Moment> = Vec::with_capacity(asked.len() + returns.len());
    let mut backs = returns.iter().peekable();
    let ends = asked.iter().copied().map(Some).chain([None]);
    for next in ends {
        while let Some(back) = backs.next_if(|back| next.is_none_or(|next| back.at < next)) {
            let goes = files_as_at(&moments, back.to, &now);
            moments.push(Moment {
                at: back.before,
                undone: std::mem::replace(&mut now, goes),
            });
        }
        if let Some(at) = next {
            moments.push(Moment {
                at,
                undone: now.clone(),
            });
            now.push(false);
        }
    }
    now
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(minute: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_798_000_000, 0).unwrap() + TimeDelta::minutes(minute)
    }

    fn back(minute: i64, to: DateTime<Utc>) -> Return {
        Return {
            id: EventId::new(),
            at: at(minute),
            to,
            before: at(minute) + TimeDelta::seconds(1),
        }
    }

    fn told(asked: &[i64], returns: &[Return]) -> String {
        let asked: Vec<_> = asked.iter().map(|minute| at(*minute)).collect();
        let undone = undone(&asked, returns);
        undone
            .iter()
            .map(|it| if *it { 'x' } else { '.' })
            .collect()
    }

    #[test]
    fn a_return_undoes_what_was_asked_after_its_point() {
        let four = [1, 2, 3, 4];
        assert_eq!(told(&four, &[]), "....");
        let near = at(3) - TimeDelta::seconds(2);
        assert_eq!(told(&four, &[back(5, near)]), "..xx");
        let late = at(3) + TimeDelta::seconds(4);
        assert_eq!(told(&four, &[back(5, late)]), "..xx", "a late point too");
        assert_eq!(told(&[1, 2, 3, 4, 6], &[back(5, near)]), "..xx.");
    }

    #[test]
    fn a_return_that_is_undone_brings_everything_back() {
        let first = back(5, at(3));
        let undoes = back(6, first.before);
        assert_eq!(told(&[1, 2, 3, 4], &[first.clone(), undoes]), "....");
        let asked_meanwhile = back(8, first.before);
        let five = [1, 2, 3, 4, 6];
        assert_eq!(told(&five, &[first, asked_meanwhile]), "....x");
    }

    #[test]
    fn a_second_return_goes_by_what_stood_at_its_point() {
        let earlier = [back(5, at(4)), back(6, at(2))];
        assert_eq!(told(&[1, 2, 3, 4], &earlier), ".xxx");
        let to_the_new_one = [back(5, at(3)), back(8, at(6))];
        assert_eq!(told(&[1, 2, 3, 4, 6, 7], &to_the_new_one), "..xxxx");
        let past_the_return = [back(5, at(3)), back(8, at(4))];
        assert_eq!(told(&[1, 2, 3, 4, 6], &past_the_return), "...xx");
    }

    #[test]
    fn a_point_that_belongs_to_nobody_goes_by_the_hour() {
        let between = at(2) + TimeDelta::seconds(30);
        assert_eq!(told(&[1, 2, 3, 4], &[back(9, between)]), "..xx");
        let after_all = at(4) + TimeDelta::seconds(30);
        assert_eq!(told(&[1, 2, 3, 4], &[back(9, after_all)]), "....");
    }
}
