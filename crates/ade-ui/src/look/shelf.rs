use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fs, io};

use ade_words as say;
use gpui_kit::{App, AppContext as _, Global};

use super::file::{Mistake, Wrong};
use super::own::{self, MOST_BYTES, Own, Refused};
use super::{follow, named};
use crate::prefs;

const FOLDER: &str = "themes";
const KIND: &str = "toml";
const MOST: usize = 60;
const FIRST_COPY: usize = 2;
const LAST_COPY: usize = 99;

#[derive(Clone)]
pub struct Kept {
    pub file: PathBuf,
    pub own: Result<Own, Refused>,
}

#[derive(Clone, Default)]
pub struct Shelf {
    folder: Option<PathBuf>,
    kept: Vec<Kept>,
    fonts: Option<Arc<HashSet<String>>>,
}

impl Global for Shelf {}

fn stem_of(file: &Path) -> String {
    let stem = file.file_stem().unwrap_or_default();
    stem.to_string_lossy().into_owned()
}

fn read(file: &Path) -> Result<Own, Refused> {
    let is_large = fs::metadata(file).is_ok_and(|about| about.len() > MOST_BYTES as u64);
    if is_large {
        return Err(Refused::TooLarge);
    }
    let text = fs::read_to_string(file).map_err(|error| Refused::Closed(error.to_string()))?;
    Own::read(&stem_of(file), &text)
}

impl Shelf {
    pub fn beside(settings: Option<&Path>) -> Self {
        let folder = settings
            .and_then(Path::parent)
            .map(|home| home.join(FOLDER));
        Self::of(folder)
    }

    fn of(folder: Option<PathBuf>) -> Self {
        let entries = folder
            .as_deref()
            .and_then(|folder| fs::read_dir(folder).ok());
        let files = entries.into_iter().flatten().flatten();
        let files = files.map(|entry| entry.path());
        let is_theme = |file: &PathBuf| file.extension().is_some_and(|kind| kind == KIND);
        let mut files: Vec<PathBuf> = files.filter(is_theme).collect();
        files.sort();
        files.truncate(MOST);
        let kept = files.into_iter().map(|file| Kept {
            own: read(&file),
            file,
        });
        Self {
            kept: kept.collect(),
            folder,
            fonts: None,
        }
    }

    pub fn kept(&self, id: &str) -> Option<&Kept> {
        let wanted = own::file_of(id)?;
        self.kept.iter().find(|kept| stem_of(&kept.file) == wanted)
    }

    pub fn own(&self, id: &str) -> Option<&Own> {
        self.kept(id)?.own.as_ref().ok()
    }

    pub fn owns(&self) -> impl Iterator<Item = &Own> {
        self.kept.iter().filter_map(|kept| kept.own.as_ref().ok())
    }

    pub fn fonts(&self) -> Option<&HashSet<String>> {
        self.fonts.as_deref()
    }

    #[cfg(test)]
    pub(super) fn where_there_is(font: &str) -> Self {
        Self {
            fonts: Some(Arc::new(HashSet::from([font.to_owned()]))),
            ..Self::default()
        }
    }

    fn asks_for_fonts(&self) -> bool {
        self.owns()
            .any(|own| own.look.fonts.asked().next().is_some())
    }

    pub fn has_room(&self) -> bool {
        self.folder.is_some()
    }
}

pub fn put_up(mut shelf: Shelf, cx: &mut App) {
    shelf.fonts = cx.default_global::<Shelf>().fonts.take();
    let is_curious = shelf.asks_for_fonts();
    cx.set_global(shelf);
    if is_curious {
        learn_the_fonts(cx);
    }
}

pub fn learn_the_fonts(cx: &mut App) {
    if cx.default_global::<Shelf>().fonts.is_some() {
        return;
    }
    let system = cx.text_system().clone();
    let listing = cx.background_spawn(async move { system.all_font_names() });
    cx.spawn(async move |cx| {
        let names: HashSet<String> = listing.await.into_iter().collect();
        cx.update(|cx| {
            let shelf = cx.default_global::<Shelf>();
            shelf.fonts = Some(Arc::new(names));
            let is_asked = shelf.asks_for_fonts();
            let choice = prefs::read(cx).look.clone();
            if is_asked || choice.font.is_some() {
                follow(&choice, cx);
            }
            cx.refresh_windows();
        });
    })
    .detach();
}

fn free_place(folder: &Path, stem: &str) -> io::Result<PathBuf> {
    let copies = (FIRST_COPY..=LAST_COPY).map(|copy| format!("{stem} {copy}"));
    let names = [stem.to_owned()].into_iter().chain(copies);
    let mut places = names.map(|name| folder.join(format!("{name}.{KIND}")));
    let free = places.find(|place| !place.exists());
    free.ok_or_else(|| io::Error::from(io::ErrorKind::AlreadyExists))
}

fn taken_in(folder: &Path, file: &Path) -> Result<String, Refused> {
    read(file)?;
    let closed = |error: io::Error| Refused::Closed(error.to_string());
    fs::create_dir_all(folder).map_err(closed)?;
    let place = free_place(folder, &stem_of(file)).map_err(closed)?;
    fs::copy(file, &place).map_err(closed)?;
    Ok(own::id_of(&stem_of(&place)))
}

fn added(folder: PathBuf, file: &Path) -> Result<(String, Shelf), Refused> {
    let id = taken_in(&folder, file)?;
    Ok((id, Shelf::of(Some(folder))))
}

pub fn add(
    file: PathBuf,
    cx: &mut App,
    then: impl FnOnce(Result<(), Refused>, &mut App) + 'static,
) {
    let Some(folder) = cx.default_global::<Shelf>().folder.clone() else {
        return;
    };
    let taking = cx.background_spawn(async move { added(folder, &file) });
    cx.spawn(async move |cx| {
        let taken = taking.await;
        cx.update(|cx| {
            let done = taken.map(|(id, shelf)| {
                put_up(shelf, cx);
                choose(&id, cx);
            });
            then(done, cx);
        });
    })
    .detach();
}

pub fn choose(id: &str, cx: &mut App) {
    let own = cx.default_global::<Shelf>().own(id);
    let (density, is_dark) = match own {
        Some(own) => (own.density, own.look.is_dark),
        None => (None, named(id).is_none_or(|look| look.is_dark)),
    };
    prefs::change(cx, |prefs| {
        let look = &mut prefs.look;
        let place = match (look.follows_system, is_dark) {
            (false, _) => &mut look.theme,
            (true, true) => &mut look.by_night,
            (true, false) => &mut look.by_day,
        };
        *place = Some(id.to_owned());
        prefs.density = density.unwrap_or(prefs.density);
    });
}

pub fn look_again(cx: &mut App) {
    let shelf = cx.default_global::<Shelf>();
    let Some(folder) = shelf.folder.clone().filter(|_| !shelf.kept.is_empty()) else {
        return;
    };
    let looking = cx.background_spawn(async move { Shelf::of(Some(folder)) });
    cx.spawn(async move |cx| {
        let shelf = looking.await;
        cx.update(|cx| {
            put_up(shelf, cx);
            let choice = prefs::read(cx).look.clone();
            follow(&choice, cx);
            cx.refresh_windows();
        });
    })
    .detach();
}

pub fn why(refused: &Refused) -> String {
    match refused {
        Refused::TooLarge => say::themes::too_large().to_owned(),
        Refused::FromLater => say::themes::from_a_newer_usta().to_owned(),
        Refused::NoSuchBase(base) => say::themes::no_such_base(base),
        Refused::TakenAccent => say::themes::taken_accent().to_owned(),
        Refused::NothingReads => say::themes::nothing_reads().to_owned(),
        Refused::Closed(said) => say::themes::cannot_be_opened(said),
        Refused::Mistaken(Mistake { line, wrong }) => {
            let what = match wrong {
                Wrong::Unreadable(said) => said.clone(),
                Wrong::Missing(role) => say::themes::it_lacks(role),
                Wrong::Unclear(written) => say::themes::not_a_value(written),
            };
            match line {
                Some(line) => say::themes::wrong_at_a_line(line, what),
                None => say::themes::wrong(what),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_theme_is_copied_and_a_second_one_of_its_name_gets_a_number() {
        let home = tempfile::tempdir().unwrap();
        let given = home.path().join("Кеш.toml");
        fs::write(&given, "name = \"Кеш\"\nbase = \"light\"\n").unwrap();
        let folder = home.path().join(FOLDER);
        let first = taken_in(&folder, &given);
        let second = taken_in(&folder, &given);
        assert_eq!(first, Ok("own:Кеш".to_owned()));
        assert_eq!(second, Ok("own:Кеш 2".to_owned()));
        let shelf = Shelf::beside(Some(&home.path().join("settings.json")));
        assert_eq!(shelf.owns().count(), 2);
        assert!(!shelf.own("own:Кеш 2").unwrap().look.is_dark);
        assert!(shelf.own("light").is_none() && shelf.own("own:gone").is_none());
    }

    #[test]
    fn a_broken_theme_is_not_copied_and_does_not_hide_the_others() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join(FOLDER);
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("good.toml"), "name = \"Good\"\n").unwrap();
        fs::write(
            folder.join("bad.toml"),
            "name = \"Bad\"\n[ink]\ntext = \"red\"\n",
        )
        .unwrap();
        fs::write(folder.join("notes.txt"), "name = \"Notes\"\n").unwrap();
        let bad = taken_in(&folder, &folder.join("bad.toml")).err().unwrap();
        assert_eq!(
            why(&bad),
            "This theme cannot be read. Line 3: “red” is not a value here"
        );
        let shelf = Shelf::of(Some(folder));
        let names: Vec<&str> = shelf.owns().map(|own| own.name.as_str()).collect();
        assert_eq!(names, ["Good"]);
        assert!(shelf.kept("own:bad").is_some_and(|kept| kept.own.is_err()));
    }
}
