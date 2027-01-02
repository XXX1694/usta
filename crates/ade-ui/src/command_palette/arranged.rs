use std::collections::HashSet;
use std::rc::Rc;

use ade_words as say;

use super::found::rest_row;
use super::rank::{Hit, Sought};
use super::rows::{AtRest, Kind, Row, Section, Target};

const RECENT: usize = 5;
const FILES: usize = 6;
const SESSIONS: usize = 4;
const COMMANDS: usize = 4;
const PROJECTS: usize = 3;
const AT_REST: usize = 3;

type Hits = Vec<(Hit, Rc<Row>)>;

pub(super) struct Sources<'a> {
    pub sections: &'a [Section],
    pub earlier: &'a [Rc<Row>],
    pub files: &'a [Rc<Row>],
    pub recent: &'a [Rc<Row>],
}

pub(super) struct Arranged {
    pub sections: Vec<Section>,
    pub best: Option<Rc<Row>>,
    pub sought: Sought,
}

impl Sources<'_> {
    fn of(&self, kind: Kind) -> &[Rc<Row>] {
        let mut sections = self.sections.iter();
        let section = sections.find(|section| section.kind == kind);
        section.map_or(&[], |section| section.rows.as_slice())
    }

    fn hits(&self, kind: Kind, sought: &Sought) -> Hits {
        let met = |rows: &[Rc<Row>]| {
            let hit = |row: &Rc<Row>| Some((row.hit(sought)?, Rc::clone(row)));
            let mut hits: Hits = rows.iter().filter_map(hit).collect();
            hits.sort_by_key(|(hit, _)| *hit);
            hits
        };
        let mut hits = met(self.of(kind));
        if kind == Kind::Sessions {
            hits.extend(met(self.earlier));
        }
        hits
    }

    fn is_recent(&self, row: &Row) -> bool {
        self.recent.iter().any(|recent| recent.is_same(row))
    }

    fn place_at_a_draw(&self, kind: Kind, row: &Row) -> usize {
        match kind {
            Kind::Files if self.is_recent(row) => 0,
            Kind::Sessions => 1,
            Kind::Projects => 2,
            Kind::Commands | Kind::Back => 3,
            Kind::Servers => 4,
            _ => 5,
        }
    }
}

fn title(kind: Kind) -> &'static str {
    match kind {
        Kind::Best | Kind::Further => "",
        Kind::Files => say::commands::files(),
        Kind::Sessions | Kind::Earlier => say::commands::sessions(),
        Kind::Commands => say::commands::commands(),
        Kind::Back => say::back::ways_back(),
        Kind::Projects => say::commands::projects(),
        Kind::Servers => say::servers::servers(),
        Kind::Decisions => say::knowledge::decisions(),
        Kind::Talks => say::commands::in_conversations(),
    }
}

pub(super) fn section(kind: Kind, rows: Vec<Rc<Row>>) -> Section {
    Section {
        kind,
        title: title(kind),
        told: None,
        rows,
    }
}

fn most(kind: Kind) -> usize {
    match kind {
        Kind::Files => FILES,
        Kind::Sessions => SESSIONS,
        Kind::Commands | Kind::Back => COMMANDS,
        Kind::Projects | Kind::Servers => PROJECTS,
        _ => usize::MAX,
    }
}

fn shortened(kind: Kind, mut rows: Vec<Rc<Row>>, open: &HashSet<Kind>) -> Section {
    let left = rows.len().saturating_sub(most(kind));
    if left > 1 && !open.contains(&kind) {
        rows.truncate(most(kind));
        rows.push(Rc::new(rest_row(kind, left)));
    }
    section(kind, rows)
}

fn files_met(files: &[Rc<Row>], sought: &Sought) -> Hits {
    let other = sought.on_the_other_keyboard();
    let hit = |row: &Rc<Row>| {
        let hit = row.hit(sought).or_else(|| row.hit(&other));
        (hit.unwrap_or(Hit::Letters), Rc::clone(row))
    };
    files.iter().map(hit).collect()
}

const FAST: [Kind; 5] = [
    Kind::Sessions,
    Kind::Commands,
    Kind::Back,
    Kind::Projects,
    Kind::Servers,
];

pub(super) fn arranged(
    from: &Sources<'_>,
    sought: &Sought,
    stands: Option<&Rc<Row>>,
    open: &HashSet<Kind>,
) -> Arranged {
    let among = |sought: &Sought| FAST.map(|kind| (kind, from.hits(kind, sought)));
    let typed = among(sought);
    let (fast, meant) = match typed.iter().all(|(_, hits)| hits.is_empty()) {
        true => {
            let other = sought.on_the_other_keyboard();
            (among(&other), other)
        }
        false => (typed, sought.clone()),
    };
    let groups: Vec<(Kind, Hits)> = [(Kind::Files, files_met(from.files, sought))]
        .into_iter()
        .chain(fast)
        .collect();
    let stood = stands.and_then(|stands| {
        let mut rows = groups.iter().flat_map(|(_, hits)| hits);
        rows.find(|(_, row)| row.is_same(stands))
    });
    let first = || {
        let firsts = groups
            .iter()
            .filter_map(|(kind, hits)| Some((*kind, hits.first()?)));
        firsts
            .min_by_key(|(kind, (hit, row))| (*hit, from.place_at_a_draw(*kind, row)))
            .map(|(_, first)| first)
    };
    let best = stood.or_else(first).map(|(_, row)| Rc::clone(row));
    let is_another = |row: &Rc<Row>| !best.as_ref().is_some_and(|best| Rc::ptr_eq(best, row));
    let rest = groups.iter().map(|(kind, hits)| {
        let rows = hits.iter().map(|(_, row)| row);
        let rows = rows.filter(|row| is_another(row)).cloned().collect();
        shortened(*kind, rows, open)
    });
    Arranged {
        sections: [Section {
            title: say::commands::best_match(),
            ..section(Kind::Best, best.iter().cloned().collect())
        }]
        .into_iter()
        .chain(rest)
        .collect(),
        sought: meant,
        best: best.clone(),
    }
}

pub(super) fn only_commands(from: &Sources<'_>, sought: &Sought) -> Vec<Section> {
    let met = |sought: &Sought| {
        let of = |kind: Kind| (kind, from.hits(kind, sought));
        let met = [Kind::Commands, Kind::Back].map(of).into_iter();
        let met = met.filter(|(_, hits)| !hits.is_empty());
        let met = met.map(|(kind, hits)| {
            let rows = hits.into_iter().map(|(_, row)| row);
            section(kind, rows.collect())
        });
        met.collect::<Vec<_>>()
    };
    let found = met(sought);
    match found.is_empty() {
        true => met(&sought.on_the_other_keyboard()),
        false => found,
    }
}

pub(super) fn resting(from: &Sources<'_>) -> Vec<Section> {
    let at_rest = |kind: Kind, wanted: AtRest, most: usize| {
        let rows = from.of(kind).iter();
        let rows = rows.filter(|row| row.at_rest == wanted).take(most);
        rows.cloned().collect::<Vec<_>>()
    };
    let recent = from.recent.iter().take(RECENT).cloned().collect();
    vec![
        section(
            Kind::Best,
            at_rest(Kind::Sessions, AtRest::Always, usize::MAX),
        ),
        Section {
            kind: Kind::Files,
            title: say::commands::recent_files(),
            told: None,
            rows: recent,
        },
        section(
            Kind::Sessions,
            at_rest(Kind::Sessions, AtRest::IfThereIsRoom, AT_REST),
        ),
        section(
            Kind::Commands,
            at_rest(Kind::Commands, AtRest::Always, usize::MAX),
        ),
        section(
            Kind::Projects,
            at_rest(Kind::Projects, AtRest::IfThereIsRoom, AT_REST),
        ),
    ]
}

impl Row {
    pub(super) fn is_same(&self, other: &Row) -> bool {
        match (&self.target, &other.target) {
            (Target::File { path, .. }, Target::File { path: other, .. }) => path == other,
            (Target::Session(id), Target::Session(other)) => id == other,
            (Target::Project(id), Target::Project(other)) => id == other,
            (Target::Saved(one), Target::Saved(other)) => one.id == other.id,
            (Target::Server(name), Target::Server(other)) => name == other,
            (Target::Services, Target::Services) | (Target::Connections, Target::Connections) => {
                true
            }
            (Target::Run(_), Target::Run(_)) | (Target::Step(..), Target::Step(..)) => {
                self.label == other.label
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use gpui_kit::assets::IconName;

    use super::super::face::Face;
    use super::super::rows::found_row;
    use super::*;
    use crate::shortcuts::OpenPalette;

    fn file(path: &str) -> Rc<Row> {
        let name = path.rsplit('/').next().unwrap_or(path);
        let target = Target::File {
            path: PathBuf::from("/work").join(path),
            spot: None,
        };
        Rc::new(found_row(name.to_owned(), target, Face::Plain))
    }

    fn command(label: &str) -> Rc<Row> {
        let target = Target::Run(|| Box::new(OpenPalette));
        let face = Face::Command {
            icon: IconName::Search,
            aside: None,
            action: || Box::new(OpenPalette),
        };
        Rc::new(found_row(label.to_owned(), target, face))
    }

    fn told(sections: &[Section]) -> Vec<String> {
        let told = sections.iter().filter(|section| !section.rows.is_empty());
        told.map(|section| {
            let labels: Vec<&str> = section.rows.iter().map(|row| row.label.as_ref()).collect();
            format!("{:?}: {}", section.kind, labels.join(", "))
        })
        .collect()
    }

    #[test]
    fn one_row_leads_and_the_groups_keep_their_order() {
        let commands = [section(
            Kind::Commands,
            vec![
                command("Split the code"),
                command("Commit"),
                command("Stop"),
            ],
        )];
        let files = ["lib/split.dart", "lib/split_sheet.dart"].map(file);
        let recent = [file("lib/split.dart")];
        let seen = |typed: &str, recent: &[Rc<Row>], stands: Option<&Rc<Row>>| {
            let from = Sources {
                sections: &commands,
                earlier: &[],
                files: &files,
                recent,
            };
            let arranged = arranged(&from, &Sought::new(typed), stands, &HashSet::new());
            told(&arranged.sections)
        };
        assert_eq!(
            seen("spl", &recent, None),
            [
                "Best: split.dart",
                "Files: split_sheet.dart",
                "Commands: Split the code"
            ],
            "at a draw the file that was open leads"
        );
        let of_a_command = [
            "Best: Split the code",
            "Files: split.dart, split_sheet.dart",
        ];
        assert_eq!(seen("spl", &[], None), of_a_command);
        assert_eq!(
            seen("spl", &recent, Some(&command("Split the code"))),
            of_a_command,
            "what stands first stays there"
        );
        assert_eq!(
            seen("split_sheet", &recent, None)[0],
            "Best: split.dart",
            "the ranker has said which file leads"
        );
        assert_eq!(seen("comm", &[], None)[0], "Best: Commit");
        assert_eq!(seen("сщьь", &[], None)[0], "Best: Commit");
    }

    #[test]
    fn the_row_that_leads_stands_under_its_own_heading() {
        let commands = [section(Kind::Commands, vec![command("Commit")])];
        let from = Sources {
            sections: &commands,
            earlier: &[],
            files: &[],
            recent: &[],
        };
        let arranged = arranged(&from, &Sought::new("comm"), None, &HashSet::new());
        assert_eq!(arranged.sections[0].title, "Best match");
        assert_eq!(arranged.sections[0].rows.len(), 1);
    }

    #[test]
    fn a_long_group_is_short_until_it_is_opened() {
        let files: Vec<Rc<Row>> = (0..30)
            .map(|at| file(&format!("lib/file_{at}.dart")))
            .collect();
        let from = Sources {
            sections: &[],
            earlier: &[],
            files: &files,
            recent: &[],
        };
        let count = |open: &HashSet<Kind>| {
            let arranged = arranged(&from, &Sought::new("file"), None, open);
            let rows = &arranged.sections[1].rows;
            (rows.len(), rows[rows.len() - 1].label.to_string())
        };
        assert_eq!(count(&HashSet::new()), (7, "23 more".to_owned()));
        let open = HashSet::from([Kind::Files]);
        assert_eq!(count(&open), (29, "file_29.dart".to_owned()));
    }

    #[test]
    fn at_rest_there_are_the_files_that_were_open() {
        let recent: Vec<Rc<Row>> = (0..9).map(|at| file(&format!("{at}.dart"))).collect();
        let from = Sources {
            sections: &[],
            earlier: &[],
            files: &[],
            recent: &recent,
        };
        let sections = resting(&from);
        assert_eq!(sections[1].rows.len(), RECENT);
        assert_eq!(sections[1].title, "Recent files");
    }
}
