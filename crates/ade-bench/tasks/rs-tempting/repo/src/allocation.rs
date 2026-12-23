use crate::bill::Key;
use crate::book::Line;
use crate::money::Money;
use crate::register::Flat;

pub fn allocate(amount: Money, key: Key, flats: &[Flat]) -> Option<Vec<Line>> {
    let sharing: Vec<&Flat> = flats.iter().filter(|flat| flat.weight(key) > 0).collect();
    let total: i64 = sharing.iter().map(|flat| i64::from(flat.weight(key))).sum();
    let (last, others) = sharing.split_last()?;
    let mut lines: Vec<Line> = others
        .iter()
        .map(|flat| Line {
            flat: flat.name.clone(),
            amount: rounded_share(amount, i64::from(flat.weight(key)), total),
        })
        .collect();
    let booked: Money = lines.iter().map(|line| line.amount).sum();
    lines.push(Line {
        flat: last.name.clone(),
        amount: amount - booked,
    });
    Some(lines)
}

fn rounded_share(amount: Money, weight: i64, total: i64) -> Money {
    let doubled = 2 * amount.cents() * weight + total;
    Money::from_cents(doubled.div_euclid(2 * total))
}
