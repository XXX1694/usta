use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::address::Address;

const FILES: [&str; 4] = [
    ".env",
    ".env.development",
    ".env.local",
    ".env.development.local",
];

const NAMES_ALONE: [&str; 5] = [
    "DB_DATABASE",
    "DB_NAME",
    "PGDATABASE",
    "POSTGRES_DB",
    "MYSQL_DATABASE",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    Address(Address),
    Built,
    TwoAnswers,
    InParts,
}

fn unquoted(value: &str) -> &str {
    let value = value.trim();
    for quote in ['"', '\'', '`'] {
        if let Some(rest) = value.strip_prefix(quote) {
            return rest.split(quote).next().unwrap_or(rest);
        }
    }
    value.split(" #").next().unwrap_or(value).trim_end()
}

fn assigned(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    let line = line.strip_prefix("export ").unwrap_or(line);
    let (name, value) = line.split_once('=')?;
    let name = name.trim();
    let is_a_name = |sign: char| sign.is_ascii_alphanumeric() || sign == '_';
    let is_one = !name.is_empty() && name.chars().all(is_a_name);
    is_one.then(|| (name, unquoted(value)))
}

fn looks_like_a_base(value: &str) -> bool {
    let known = ["postgres", "postgis", "pgsql", "mysql", "mariadb"];
    let value = value.strip_prefix("jdbc:").unwrap_or(value);
    let scheme = value.split_once("://").map(|(scheme, _)| scheme);
    scheme.is_some_and(|scheme| known.iter().any(|known| scheme.starts_with(known)))
}

fn named_in_parts(root: &Path) -> Option<&'static str> {
    let texts = FILES.map(|file| fs::read_to_string(root.join(file)).unwrap_or_default());
    let lines = texts.iter().flat_map(|text| text.lines());
    let mut names = lines
        .filter_map(assigned)
        .filter(|(_, value)| !value.is_empty());
    names.find_map(|(name, _)| NAMES_ALONE.into_iter().find(|known| *known == name))
}

pub(crate) fn bases_in(root: &Path) -> BTreeMap<String, Value> {
    let mut read = addresses_in(root);
    if read.is_empty()
        && let Some(name) = named_in_parts(root)
    {
        read.insert(name.to_owned(), Value::InParts);
    }
    read
}

fn addresses_in(root: &Path) -> BTreeMap<String, Value> {
    let mut told: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for file in FILES {
        let text = fs::read_to_string(root.join(file)).unwrap_or_default();
        let own: BTreeMap<&str, &str> = text.lines().filter_map(assigned).collect();
        for (name, value) in own
            .into_iter()
            .filter(|(_, value)| looks_like_a_base(value))
        {
            let known = told.entry(name.to_owned()).or_default();
            if !known.iter().any(|known| known == value) {
                known.push(value.to_owned());
            }
        }
    }
    let read = told.into_iter().filter_map(|(name, values)| {
        let value = match &values[..] {
            [one] if one.contains('$') => Value::Built,
            [one] => Value::Address(Address::read(one)?),
            _ => Value::TwoAnswers,
        };
        Some((name, value))
    });
    read.collect()
}

pub(crate) fn that_name(root: &Path, path: &str) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for file in FILES {
        let text = fs::read_to_string(root.join(file)).unwrap_or_default();
        let own = text.lines().filter_map(assigned);
        let own = own.filter(|(_, value)| value.contains(path));
        found.extend(own.map(|(name, value)| (name.to_owned(), value.to_owned())));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(files: &[(&str, &str)]) -> BTreeMap<String, Value> {
        let folder = tempfile::tempdir().unwrap();
        for (name, text) in files {
            fs::write(folder.path().join(name), text).unwrap();
        }
        bases_in(folder.path())
    }

    #[test]
    fn the_variables_of_a_project_are_read_as_they_are_written() {
        let env = "# the base\nexport DATABASE_URL=\"postgres://app:x@localhost/harbor\" # dev\n\
                   DIRECT_URL='postgres://app:x@localhost/harbor'\nKEY=postgres\n\
                   CACHE=redis://localhost\nPLAIN=mysql://root@localhost/shop # note\n";
        let found = written(&[(".env", env)]);
        let names: Vec<&str> = found.keys().map(String::as_str).collect();
        assert_eq!(names, ["DATABASE_URL", "DIRECT_URL", "PLAIN"]);
        let is_read = |value: &Value| matches!(value, Value::Address(_));
        assert!(found.values().all(is_read), "{found:?}");
    }

    #[test]
    fn what_cannot_be_known_is_said_and_not_guessed() {
        let built = "DATABASE_URL=postgres://${WHO}:${PASS}@localhost/harbor\n";
        assert_eq!(written(&[(".env", built)])["DATABASE_URL"], Value::Built);
        let one = "DATABASE_URL=postgres://app@localhost/harbor\n";
        let other = "DATABASE_URL=postgres://app@localhost/other\n";
        let both = written(&[(".env", one), (".env.local", other)]);
        assert_eq!(both["DATABASE_URL"], Value::TwoAnswers);
        let same = written(&[(".env", one), (".env.local", one)]);
        assert!(matches!(same["DATABASE_URL"], Value::Address(_)));
        assert!(written(&[]).is_empty());
        let parts = "DB_HOST=127.0.0.1\nDB_DATABASE=harbor\nDB_PASSWORD=x\n";
        let parts = written(&[(".env", parts)]);
        assert_eq!(
            parts.into_iter().collect::<Vec<_>>(),
            [("DB_DATABASE".to_owned(), Value::InParts)]
        );
        let both = format!("{one}DB_NAME=harbor\n");
        assert_eq!(
            written(&[(".env", &both)]).len(),
            1,
            "the address is enough"
        );
    }
}
