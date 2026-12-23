use std::path::{Path, PathBuf};

const SHELVES: [&str; 8] = [
    "Desktop",
    "Documents",
    "Downloads",
    "Library",
    "Movies",
    "Music",
    "Pictures",
    "Applications",
];
const OF_THE_SYSTEM: [&str; 6] = [
    "/",
    "/Users",
    "/Volumes",
    "/Applications",
    "/System",
    "/Library",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Concern {
    WholeMac,
    Home,
    Shelf,
    Inside(PathBuf),
    Around(PathBuf),
}

pub fn concern<'a>(
    root: &Path,
    home: Option<&Path>,
    known: impl IntoIterator<Item = &'a Path>,
) -> Option<Concern> {
    if OF_THE_SYSTEM.iter().any(|place| root == Path::new(place)) {
        return Some(Concern::WholeMac);
    }
    if let Some(home) = home {
        if root == home {
            return Some(Concern::Home);
        }
        if SHELVES.iter().any(|shelf| root == home.join(shelf)) {
            return Some(Concern::Shelf);
        }
    }
    let known: Vec<&Path> = known.into_iter().filter(|other| *other != root).collect();
    let outer = known
        .iter()
        .filter(|other| root.starts_with(other))
        .max_by_key(|other| other.components().count());
    if let Some(outer) = outer {
        return Some(Concern::Inside(outer.to_path_buf()));
    }
    known
        .iter()
        .find(|other| other.starts_with(root))
        .map(|inner| Concern::Around(inner.to_path_buf()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn about(root: &str, known: &[&str]) -> Option<Concern> {
        let known = known.iter().map(Path::new);
        concern(Path::new(root), Some(Path::new("/Users/dev")), known)
    }

    #[test]
    fn a_folder_that_holds_everything_is_no_project() {
        assert_eq!(about("/", &[]), Some(Concern::WholeMac));
        assert_eq!(about("/Users/dev", &[]), Some(Concern::Home));
        assert_eq!(about("/Users/dev/Desktop", &[]), Some(Concern::Shelf));
        assert_eq!(about("/Users/dev/Desktop/shop", &[]), None);
    }

    #[test]
    fn a_folder_inside_a_project_names_the_nearest_one() {
        let known = ["/work", "/work/shop", "/work/shopping"];
        assert_eq!(
            about("/work/shop/api", &known),
            Some(Concern::Inside("/work/shop".into()))
        );
        assert_eq!(about("/work/shop", &["/work/shop"]), None);
        assert_eq!(about("/work/shopper", &["/work/shop"]), None);
        assert_eq!(
            about("/work", &["/work/shop"]),
            Some(Concern::Around("/work/shop".into()))
        );
    }
}
