#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Seen {
    pub id: String,
    pub name: String,
}

fn bare(id: &str) -> String {
    let letters = id.chars().filter(char::is_ascii_alphanumeric);
    letters.map(|letter| letter.to_ascii_lowercase()).collect()
}

fn is_of_a_phone(id: &str) -> bool {
    let id = bare(id);
    [24, 40].contains(&id.len()) && id.chars().all(|letter| letter.is_ascii_hexdigit())
}

pub(super) fn which(seen: &[Seen], udid: &str, name: &str) -> Option<usize> {
    let wanted = bare(udid);
    let by_id = seen
        .iter()
        .position(|one| !wanted.is_empty() && bare(&one.id) == wanted);
    by_id.or_else(|| {
        let mut alike = seen
            .iter()
            .enumerate()
            .filter(|(_, one)| !name.is_empty() && one.name == name);
        match (alike.next(), alike.next()) {
            (Some((at, one)), None) if !is_of_a_phone(&one.id) => Some(at),
            _ => None,
        }
    })
}

pub(super) fn told(seen: &[Seen]) -> String {
    let all = seen.iter().map(|one| format!("{} ({})", one.name, one.id));
    let all: Vec<String> = all.collect();
    format!("{} devices with a screen: {}", all.len(), all.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(all: &[(&str, &str)]) -> Vec<Seen> {
        let one = |(id, name): &(&str, &str)| Seen {
            id: (*id).to_owned(),
            name: (*name).to_owned(),
        };
        all.iter().map(one).collect()
    }

    #[test]
    fn a_phone_is_known_by_its_number_and_else_by_a_name_nobody_shares() {
        let both = seen(&[("aaa", "iPhone"), ("00008120000A1C2E3F40001E", "iPhone")]);
        assert_eq!(which(&both, "00008120-000A1C2E3F40001E", "iPhone"), Some(1));
        assert_eq!(which(&both, "00008101-1", "iPhone"), None, "two are alike");
        assert_eq!(which(&both, "00008101-1", "Another"), None);
        assert_eq!(which(&both[..1], "00008101-1", "iPhone"), Some(0));
        let another = seen(&[("00008120000A1C2E3F40001E", "iPhone")]);
        let wanted = "00008101-001122334455001E";
        assert_eq!(
            which(&another, wanted, "iPhone"),
            None,
            "it is not this one"
        );
        assert_eq!(which(&seen(&[("", "")]), "", ""), None);
        assert_eq!(told(&both[..1]), "1 devices with a screen: iPhone (aaa)");
    }
}
