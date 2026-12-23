use std::cmp::Reverse;

use crate::bill::Key;
use crate::fraction::Fraction;
use crate::money::Money;
use crate::register::Flat;

pub fn exact_shares(amount: Money, key: Key, flats: &[Flat]) -> Option<Vec<Fraction>> {
    let total: i128 = flats.iter().map(|flat| i128::from(flat.weight(key))).sum();
    if total == 0 {
        return None;
    }
    let shares = flats
        .iter()
        .map(|flat| {
            let weight = i128::from(flat.weight(key));
            Fraction::new(i128::from(amount.cents()) * weight, total)
        })
        .collect();
    Some(shares)
}

pub fn whole_cents(amount: Money, claims: &[Fraction]) -> Vec<Money> {
    let mut cents: Vec<i128> = claims.iter().map(|claim| claim.floor()).collect();
    let missing = i128::from(amount.cents()) - cents.iter().sum::<i128>();
    let mut by_loss: Vec<usize> = (0..claims.len()).collect();
    by_loss.sort_by_key(|index| Reverse(claims[*index].above_floor()));
    for index in by_loss.into_iter().take(missing as usize) {
        cents[index] += 1;
    }
    cents
        .into_iter()
        .map(|cents| Money::from_cents(cents as i64))
        .collect()
}
