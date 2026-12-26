use std::collections::HashSet;

use ade_files::search::{Hit, InFile};

const AT_FIRST: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    File(usize),
    Line(usize, usize),
    New(usize, usize),
    More(usize),
}

#[derive(Clone, Debug, Default)]
pub struct Found {
    pub path: String,
    pub hits: Vec<Hit>,
    left_out: HashSet<u32>,
    is_whole: bool,
}

#[derive(Debug, Default)]
pub struct Model {
    files: Vec<Found>,
    rows: Vec<Row>,
    at: Option<usize>,
    is_replacing: bool,
}

fn places(hits: &[Hit]) -> usize {
    hits.iter().map(|hit| hit.places.len()).sum()
}

impl Found {
    fn is_in(&self, hit: &Hit) -> bool {
        !self.left_out.contains(&hit.line)
    }

    pub fn places(&self) -> usize {
        places(&self.hits)
    }

    pub fn chosen(&self) -> Vec<Hit> {
        let chosen = self.hits.iter().filter(|hit| self.is_in(hit));
        chosen.cloned().collect()
    }

    fn shown(&self) -> usize {
        match self.is_whole || self.hits.len() <= AT_FIRST + 1 {
            true => self.hits.len(),
            false => AT_FIRST,
        }
    }

    pub fn hidden(&self) -> usize {
        places(&self.hits[self.shown()..])
    }
}

impl Model {
    pub fn files(&self) -> &[Found] {
        &self.files
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn at(&self) -> Option<usize> {
        self.at
    }

    pub fn is_replacing(&self) -> bool {
        self.is_replacing
    }

    pub fn clears(&mut self) {
        self.files.clear();
        self.at = None;
        self.lays();
    }

    pub fn takes(&mut self, mut met: Vec<InFile>) {
        met.sort_by(|one, other| one.path.cmp(&other.path));
        self.files.extend(met.into_iter().map(|file| Found {
            path: file.path,
            hits: file.hits,
            ..Found::default()
        }));
        self.lays();
    }

    fn lays(&mut self) {
        let stood = self.at.and_then(|at| self.rows.get(at)).copied();
        self.rows.clear();
        for (at, file) in self.files.iter().enumerate() {
            self.rows.push(Row::File(at));
            for hit in 0..file.shown() {
                self.rows.push(Row::Line(at, hit));
                if self.is_replacing {
                    self.rows.push(Row::New(at, hit));
                }
            }
            if file.shown() < file.hits.len() {
                self.rows.push(Row::More(at));
            }
        }
        self.at = stood.and_then(|stood| self.rows.iter().position(|row| *row == stood));
    }

    pub fn replaces(&mut self, is_replacing: bool) {
        self.is_replacing = is_replacing;
        self.lays();
    }

    pub fn walks(&mut self, by: isize) -> Option<usize> {
        let mut at = match self.at {
            Some(at) => at.checked_add_signed(by),
            None => Some(0),
        }?;
        while matches!(self.rows.get(at), Some(Row::New(..))) {
            at = at.checked_add_signed(by)?;
        }
        self.rows.get(at)?;
        self.at = Some(at);
        self.at
    }

    pub fn stands_at(&mut self, at: usize) {
        self.at = Some(at).filter(|at| *at < self.rows.len());
    }

    pub fn row(&self, at: usize) -> Option<(Row, &Found)> {
        let row = *self.rows.get(at)?;
        let (Row::File(file) | Row::Line(file, _) | Row::New(file, _) | Row::More(file)) = row;
        Some((row, self.files.get(file)?))
    }

    pub fn shows_all_of(&mut self, file: usize) {
        if let Some(file) = self.files.get_mut(file) {
            file.is_whole = true;
        }
        self.lays();
    }

    pub fn is_chosen(&self, row: Row) -> bool {
        match row {
            Row::File(file) | Row::More(file) => {
                let file = self.files.get(file);
                file.is_some_and(|file| file.left_out.len() < file.hits.len())
            }
            Row::Line(file, hit) | Row::New(file, hit) => {
                let file = self.files.get(file);
                file.is_some_and(|file| file.hits.get(hit).is_some_and(|hit| file.is_in(hit)))
            }
        }
    }

    pub fn ticks(&mut self, row: Row) {
        let is_chosen = self.is_chosen(row);
        let (Row::File(at) | Row::Line(at, _) | Row::New(at, _) | Row::More(at)) = row;
        let Some(file) = self.files.get_mut(at) else {
            return;
        };
        let lines: Vec<u32> = match row {
            Row::Line(_, hit) | Row::New(_, hit) => {
                file.hits.get(hit).map(|hit| hit.line).into_iter().collect()
            }
            Row::File(_) | Row::More(_) => file.hits.iter().map(|hit| hit.line).collect(),
        };
        match is_chosen {
            true => file.left_out.extend(lines),
            false => file.left_out.retain(|line| !lines.contains(line)),
        }
    }

    pub fn count(&self) -> (usize, usize) {
        let places = self.files.iter().map(Found::places).sum();
        (places, self.files.len())
    }

    pub fn chosen(&self) -> (usize, usize) {
        let chosen = self.files.iter().map(|file| places(&file.chosen()));
        let chosen: Vec<usize> = chosen.filter(|places| *places > 0).collect();
        (chosen.iter().sum(), chosen.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, lines: u32) -> InFile {
        let hit = |line| Hit {
            line,
            places: std::iter::once(0..3).collect(),
            shown: "abc".into(),
            lit: Vec::new(),
        };
        InFile {
            path: path.into(),
            hits: (1..=lines).map(hit).collect(),
        }
    }

    #[test]
    fn a_long_file_is_folded_and_what_comes_later_stands_below() {
        let mut model = Model::default();
        model.takes(vec![file("b", 1), file("a", 9)]);
        model.stands_at(2);
        model.takes(vec![file("0", 1)]);
        assert_eq!(model.row(2).unwrap().0, Row::Line(0, 1), "nothing moved");
        let names: Vec<&str> = model.files().iter().map(|it| it.path.as_str()).collect();
        assert_eq!(names, ["a", "b", "0"]);
        assert_eq!(model.rows()[6], Row::More(0));
        assert_eq!(model.files()[0].hidden(), 4);
        model.shows_all_of(0);
        assert_eq!(model.rows()[9], Row::Line(0, 8));
        assert_eq!(model.count(), (11, 3));
    }

    #[test]
    fn a_place_left_out_is_not_replaced_and_neither_is_a_file() {
        let mut model = Model::default();
        model.takes(vec![file("a", 3), file("b", 2)]);
        model.ticks(Row::Line(0, 1));
        assert_eq!(model.chosen(), (4, 2));
        model.ticks(Row::File(1));
        assert_eq!(model.chosen(), (2, 1));
        assert!(!model.is_chosen(Row::Line(1, 0)));
        model.ticks(Row::File(1));
        assert_eq!(model.chosen(), (4, 2));
        let lines: Vec<u32> = model.files()[0].chosen().iter().map(|it| it.line).collect();
        assert_eq!(lines, [1, 3]);
    }

    #[test]
    fn the_keyboard_passes_over_the_new_lines() {
        let mut model = Model::default();
        model.takes(vec![file("a", 2)]);
        model.replaces(true);
        let walked: Vec<usize> = (0..4).filter_map(|_| model.walks(1)).collect();
        assert_eq!(walked, [0, 1, 3]);
        assert_eq!(model.walks(-1), Some(1));
        model.replaces(false);
        assert_eq!(model.at(), Some(1), "it stays on the same line");
    }
}
