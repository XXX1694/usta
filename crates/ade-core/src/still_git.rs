use std::env;

const COUNT: &str = "GIT_CONFIG_COUNT";
const STARTS_NOTHING: (&str, &str) = ("core.fsmonitor", "false");

pub fn git_starts_nothing() -> Vec<(String, String)> {
    git_is_told(&[])
}

pub fn git_is_told(more: &[(&str, &str)]) -> Vec<(String, String)> {
    let known = env::var(COUNT).ok().and_then(|count| count.parse().ok());
    told_after(known.unwrap_or(0), more)
}

fn told_after(known: usize, more: &[(&str, &str)]) -> Vec<(String, String)> {
    let all = more.iter().chain([&STARTS_NOTHING]);
    let mut told: Vec<(String, String)> = (known..)
        .zip(all)
        .flat_map(|(index, (key, value))| {
            [
                (format!("GIT_CONFIG_KEY_{index}"), (*key).to_owned()),
                (format!("GIT_CONFIG_VALUE_{index}"), (*value).to_owned()),
            ]
        })
        .collect();
    told.push((COUNT.to_owned(), (known + more.len() + 1).to_string()));
    told
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_person_told_git_by_the_environment_stays() {
        let told = told_after(2, &[("user.name", "Usta")]);
        let told: Vec<(&str, &str)> = told
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        assert_eq!(
            told,
            [
                ("GIT_CONFIG_KEY_2", "user.name"),
                ("GIT_CONFIG_VALUE_2", "Usta"),
                ("GIT_CONFIG_KEY_3", "core.fsmonitor"),
                ("GIT_CONFIG_VALUE_3", "false"),
                ("GIT_CONFIG_COUNT", "4"),
            ]
        );
    }
}
