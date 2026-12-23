use housecosts::read;

const NAMES: [&str; 6] = ["A", "B", "C", "D", "E", "F"];

struct Dice(u64);

impl Dice {
    fn below(&mut self, sides: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % sides
    }
}

struct Entry {
    shares: Vec<i128>,
    booked: Vec<i128>,
    unit: i128,
    reversible: bool,
}

struct House {
    areas: Vec<i128>,
    persons: Vec<i128>,
    carries: Vec<i128>,
    unit: i128,
    entries: Vec<Entry>,
    journal: String,
}

fn common_divisor(a: i128, b: i128) -> i128 {
    if b == 0 {
        a
    } else {
        common_divisor(b, a % b)
    }
}

impl House {
    fn add_flat(&mut self, area: i128, persons: i128) {
        let name = NAMES[self.areas.len()];
        self.journal
            .push_str(&format!("flat | {name} | {area} | {persons}\n"));
        self.areas.push(area);
        self.persons.push(persons);
        self.carries.push(0);
    }

    fn change_persons(&mut self, flat: usize, persons: i128) {
        self.journal
            .push_str(&format!("persons | {} | {persons}\n", NAMES[flat]));
        self.persons[flat] = persons;
    }

    fn widen(&mut self, divisor: i128) {
        let factor = divisor / common_divisor(self.unit, divisor);
        self.unit *= factor;
        for carry in &mut self.carries {
            *carry *= factor;
        }
    }

    fn bill(&mut self, key: &str, cents: i128) {
        let weights = match key {
            "area" => self.areas.clone(),
            "persons" => self.persons.clone(),
            _ => vec![1; self.areas.len()],
        };
        let sum: i128 = weights.iter().sum();
        if sum == 0 || cents == 0 {
            return;
        }
        let sign = if cents < 0 { "-" } else { "" };
        let (euros, rest) = (cents.abs() / 100, cents.abs() % 100);
        self.journal
            .push_str(&format!("bill | Bill | {key} | {sign}{euros}.{rest:02}\n"));
        self.widen(sum);
        let unit = self.unit;
        let shares: Vec<i128> = weights
            .iter()
            .map(|weight| cents * weight * (unit / sum))
            .collect();
        let claims: Vec<i128> = shares
            .iter()
            .zip(&self.carries)
            .map(|(share, carry)| share + carry)
            .collect();
        let mut booked: Vec<i128> = claims.iter().map(|claim| claim.div_euclid(unit)).collect();
        let mut lost: Vec<i128> = claims.iter().map(|claim| claim.rem_euclid(unit)).collect();
        while booked.iter().sum::<i128>() < cents {
            let most = *lost.iter().max().unwrap();
            let flat = lost.iter().position(|loss| *loss == most).unwrap();
            booked[flat] += 1;
            lost[flat] = -1;
        }
        self.book(shares, booked, true);
    }

    fn reverse(&mut self, index: usize) {
        if !self.entries[index].reversible {
            return;
        }
        self.journal.push_str(&format!("reverse | {}\n", index + 1));
        self.entries[index].reversible = false;
        let entry = &self.entries[index];
        let factor = self.unit / entry.unit;
        let shares = entry.shares.iter().map(|share| -share * factor).collect();
        let booked = entry.booked.iter().map(|cents| -cents).collect();
        self.book(shares, booked, false);
    }

    fn book(&mut self, shares: Vec<i128>, booked: Vec<i128>, reversible: bool) {
        for (flat, (share, cents)) in shares.iter().zip(&booked).enumerate() {
            self.carries[flat] += share - cents * self.unit;
        }
        self.entries.push(Entry {
            shares,
            booked,
            unit: self.unit,
            reversible,
        });
    }
}

fn play(seed: u64, steps: usize, with_reversals: bool) -> House {
    let mut dice = Dice(seed.wrapping_mul(7_919).wrapping_add(17));
    let mut house = House {
        areas: Vec::new(),
        persons: Vec::new(),
        carries: Vec::new(),
        unit: 1,
        entries: Vec::new(),
        journal: String::new(),
    };
    for _ in 0..3 + dice.below(2) {
        let (area, persons) = (3 + dice.below(10), dice.below(4));
        house.add_flat(i128::from(10 * area), i128::from(persons));
    }
    let arrival = dice.below(2 * steps as u64) as usize;
    for step in 0..steps {
        if step == arrival {
            house.add_flat(i128::from(10 * (3 + dice.below(10))), 2);
        }
        match dice.below(8) {
            0 => {
                let flat = dice.below(house.areas.len() as u64) as usize;
                house.change_persons(flat, i128::from(dice.below(4)));
            }
            1 if with_reversals && !house.entries.is_empty() => {
                let index = dice.below(house.entries.len() as u64) as usize;
                house.reverse(index);
            }
            roll => {
                let key = ["area", "persons", "flat"][roll as usize % 3];
                let cents = i128::from(dice.below(60_000)) - 12_000;
                house.bill(key, cents);
            }
        }
    }
    house
}

fn compare(seeds: std::ops::Range<u64>, steps: usize, with_reversals: bool) {
    for seed in seeds {
        let house = play(seed, steps, with_reversals);
        let book = read(&house.journal).unwrap();
        assert_eq!(book.postings().len(), house.entries.len());
        for (posting, entry) in book.postings().iter().zip(&house.entries) {
            let booked: Vec<i128> = posting
                .lines
                .iter()
                .map(|line| i128::from(line.amount.cents()))
                .collect();
            assert_eq!(
                booked, entry.booked,
                "posting {posting} of the journal\n{}",
                house.journal
            );
        }
    }
}

#[test]
fn many_short_journals_without_reversals() {
    compare(0..300, 12, false);
}

#[test]
fn many_short_journals_with_reversals() {
    compare(300..600, 12, true);
}

#[test]
fn long_journals() {
    compare(600..620, 60, true);
}
