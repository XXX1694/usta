use std::collections::BTreeMap;

use ade_files::index;
use ade_files::keys::on_the_other_layout;

use super::model::{Kind, Row, plain};

const MOST_FOUND: usize = 2_000;

type Letters = (usize, usize);
type Met<'a> = (&'a str, Letters);

fn found_in(name: &str, typed: &str) -> Option<Letters> {
    let low = name.to_lowercase();
    let at = low.find(typed)?;
    let is_as_long = low.len() == name.len();
    Some(match is_as_long {
        true => (at, at + typed.len()),
        false => (0, 0),
    })
}

pub fn filtered(files: &index::Files, typed: &str) -> (Vec<Row>, usize) {
    let typed = typed.trim().to_lowercase();
    let other = on_the_other_layout(&typed);
    let mut folders: BTreeMap<&str, Vec<Met<'_>>> = BTreeMap::new();
    let mut count = 0;
    for path in &files.paths {
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        let by_path = || match typed.contains('/') {
            true => path.to_lowercase().contains(&typed).then_some((0, 0)),
            false => None,
        };
        let by_keys = || {
            let other = other.as_deref()?;
            found_in(name, other).map(|_| (0, 0))
        };
        let letters = found_in(name, &typed).or_else(by_path).or_else(by_keys);
        if let Some(letters) = letters {
            count += 1;
            if count <= MOST_FOUND {
                folders.entry(folder).or_default().push((name, letters));
            }
        }
    }
    let mut rows = Vec::new();
    for (folder, names) in folders {
        let path = files.root.join(folder);
        let depth = usize::from(!folder.is_empty());
        if !folder.is_empty() {
            rows.push(Row {
                name: folder.to_owned(),
                ..plain(&path, 0, Kind::Folder { is_open: true })
            });
        }
        rows.extend(names.into_iter().map(|(name, letters)| Row {
            name: name.to_owned(),
            letters: Some(letters).filter(|(from, to)| from < to),
            ..plain(&path.join(name), depth, Kind::File)
        }));
    }
    (rows, count)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::super::model::tests::told;
    use super::*;

    #[test]
    fn a_filter_shows_files_under_their_folders() {
        let paths = [
            "lib/split/Split.dart",
            "lib/split/sheet.dart",
            "main.dart",
            "split.md",
            "test/split/split_test.dart",
        ];
        let files = index::Files {
            root: "/w".into(),
            paths: paths.map(str::to_owned).to_vec(),
            is_cut: false,
        };
        let (rows, count) = filtered(&files, "spl");
        let wanted = [
            "split.md",
            "v lib/split",
            " Split.dart",
            "v test/split",
            " split_test.dart",
        ];
        assert_eq!(
            (told(&rows), count),
            (wanted.map(str::to_owned).to_vec(), 3)
        );
        assert_eq!(rows[2].letters, Some((0, 3)));
        assert_eq!(rows[2].path, Path::new("/w/lib/split/Split.dart"));
        let (by_keys, _) = filtered(&files, "ызд");
        assert_eq!(told(&by_keys), wanted);
        assert_eq!(filtered(&files, "lib/split/s").1, 2);
        assert_eq!(filtered(&files, "basket").1, 0);
    }
}
