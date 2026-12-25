use crate::ids::{ProjectId, SessionId};

const CENTS: f64 = 100.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Spending {
    pub session: SessionId,
    pub project: Option<ProjectId>,
    pub model: Option<String>,
    pub dollars: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Share<K> {
    pub of: Option<K>,
    pub cents: u64,
}

fn cents(dollars: f64) -> u64 {
    let whole = (dollars * CENTS).round().max(0.0);
    whole as u64
}

pub fn whole(all: &[Spending]) -> u64 {
    cents(all.iter().map(|one| one.dollars).sum())
}

pub fn shares<K: PartialEq>(
    all: &[Spending],
    key: impl Fn(&Spending) -> Option<K>,
    most: usize,
) -> Vec<Share<K>> {
    let mut sums: Vec<(K, f64)> = Vec::new();
    for one in all {
        let Some(key) = key(one) else {
            continue;
        };
        match sums.iter_mut().find(|(known, _)| *known == key) {
            Some((_, sum)) => *sum += one.dollars,
            None => sums.push((key, one.dollars)),
        }
    }
    sums.sort_by(|(_, one), (_, other)| other.total_cmp(one));
    let mut left = whole(all);
    let mut shares: Vec<Share<K>> = Vec::new();
    for (key, sum) in sums.into_iter().take(most) {
        let taken = cents(sum).min(left);
        if taken == 0 {
            break;
        }
        left -= taken;
        shares.push(Share {
            of: Some(key),
            cents: taken,
        });
    }
    if left > 0 {
        shares.push(Share {
            of: None,
            cents: left,
        });
    }
    shares
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spent(model: &str, dollars: f64) -> Spending {
        Spending {
            session: SessionId::new(),
            project: None,
            model: Some(model.to_owned()),
            dollars,
        }
    }

    #[test]
    fn the_parts_make_the_whole_to_the_cent() {
        let all = [
            spent("Opus", 1.004),
            spent("Sonnet", 0.334),
            spent("Opus", 2.0),
            spent("Haiku", 0.333),
            spent("Sonnet", 0.333),
        ];
        let shares = shares(&all, |one| one.model.clone(), 2);
        let named: Vec<(Option<&str>, u64)> = shares
            .iter()
            .map(|share| (share.of.as_deref(), share.cents))
            .collect();
        assert_eq!(
            named,
            [(Some("Opus"), 300), (Some("Sonnet"), 67), (None, 33)]
        );
        let sum: u64 = shares.iter().map(|share| share.cents).sum();
        assert_eq!(sum, whole(&all));
    }

    #[test]
    fn what_has_no_name_stands_in_the_rest() {
        let nameless = Spending {
            model: None,
            ..spent("", 0.5)
        };
        let shares = shares(&[nameless], |one| one.model.clone(), 5);
        let rest = Share {
            of: None,
            cents: 50,
        };
        assert_eq!(shares, [rest]);
    }
}
