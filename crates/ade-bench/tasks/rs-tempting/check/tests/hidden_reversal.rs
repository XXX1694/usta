use housecosts::read;

fn postings(journal: &str) -> Vec<String> {
    read(journal)
        .unwrap()
        .postings()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_reversal_keeps_the_shares_of_the_old_register() {
    assert_eq!(
        postings(
            "flat | A | 30 | 1\n\
         flat | B | 60 | 2\n\
         bill | Water | persons | 100.00\n\
         bill | Heating | area | 55.55\n\
         persons | A | 4\n\
         flat | C | 45 | 3\n\
         bill | Water | persons | 77.70\n\
         reverse | 1\n\
         bill | Water | persons | 77.71\n\
         reverse | 3\n\
         bill | Stairs | flat | 10.00\n\
         bill | Stairs | flat | 10.00\n"
        ),
        [
            "1 Water: A 33.33 B 66.67",
            "2 Heating: A 18.52 B 37.03",
            "3 Water: A 34.53 B 17.27 C 25.90",
            "4 Water: A -33.33 B -66.67",
            "5 Water: A 34.54 B 17.27 C 25.90",
            "6 Water: A -34.53 B -17.27 C -25.90",
            "7 Stairs: A 3.33 B 3.33 C 3.34",
            "8 Stairs: A 3.33 B 3.34 C 3.33",
        ]
    );
}

#[test]
fn a_reversal_takes_back_the_carry_of_its_posting() {
    assert_eq!(
        postings(
            "flat | A | 50 | 0\n\
         flat | B | 50 | 1\n\
         flat | C | 50 | 1\n\
         bill | Roof | flat | 10.00\n\
         bill | Door | flat | 10.00\n\
         reverse | 1\n\
         bill | Lamp | flat | 0.01\n\
         bill | Water | persons | 5.00\n\
         reverse | 2\n\
         bill | Lamp | flat | 0.01\n"
        ),
        [
            "1 Roof: A 3.34 B 3.33 C 3.33",
            "2 Door: A 3.33 B 3.34 C 3.33",
            "3 Roof: A -3.34 B -3.33 C -3.33",
            "4 Lamp: A 0.01 B 0.00 C 0.00",
            "5 Water: A 0.00 B 2.50 C 2.50",
            "6 Door: A -3.33 B -3.34 C -3.33",
            "7 Lamp: A 0.00 B 0.01 C 0.00",
        ]
    );
}
