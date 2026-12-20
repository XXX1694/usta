use std::path::{Path, PathBuf};

use ade_core::{Project, Surface};

use crate::error::ProjectError;
use crate::node;

const SKIPPED_FOLDERS: [&str; 9] = [
    "node_modules",
    "target",
    "build",
    "dist",
    "vendor",
    "Pods",
    "DerivedData",
    "venv",
    "__pycache__",
];
const COMPOSE_FILES: [&str; 4] = [
    "docker-compose.yml",
    "docker-compose.yaml",
    "compose.yml",
    "compose.yaml",
];
const MAX_LABELS: usize = 3;
const FLUTTER: &str = "Flutter";
const DART: &str = "Dart";
const XCODE: &str = "Xcode";
const SWIFT: &str = "Swift";
const ANDROID: &str = "Android";
const GRADLE: &str = "Gradle";
const PYTHON: &str = "Python";
const NATIVE: [&str; 6] = [FLUTTER, DART, XCODE, SWIFT, ANDROID, GRADLE];
const SERVERS: [(&[&str], &str); 7] = [
    (&["Cargo.toml"], "Rust"),
    (&["go.mod"], "Go"),
    (&["manage.py"], "Django"),
    (&["pyproject.toml", "requirements.txt"], PYTHON),
    (&["Gemfile"], "Ruby"),
    (&["composer.json"], "PHP"),
    (&["pom.xml"], "Maven"),
];

pub fn stack_labels() -> Vec<&'static str> {
    NATIVE
        .into_iter()
        .chain(node::labels())
        .chain(SERVERS.iter().map(|(_, label)| *label))
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detection {
    pub name: String,
    pub root: PathBuf,
    pub stack: Option<String>,
    pub surfaces: Vec<Surface>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Finding {
    pub(crate) label: &'static str,
    pub(crate) surfaces: Vec<Surface>,
}

impl Finding {
    pub(crate) fn new(label: &'static str, surfaces: impl IntoIterator<Item = Surface>) -> Self {
        Self {
            label,
            surfaces: surfaces.into_iter().collect(),
        }
    }
}

pub fn detect(root: &Path) -> Result<Detection, ProjectError> {
    if !root.is_dir() {
        return Err(ProjectError::NotAFolder(root.to_path_buf()));
    }
    let root = root
        .canonicalize()
        .map_err(|source| unreadable(root, source))?;
    let findings = parts(&root)?;
    let mut labels: Vec<&str> = Vec::new();
    let mut surfaces: Vec<Surface> = Vec::new();
    for (_, finding) in &findings {
        if !labels.contains(&finding.label) {
            labels.push(finding.label);
        }
        surfaces.extend(&finding.surfaces);
    }
    if has_any(&root, &COMPOSE_FILES) {
        surfaces.push(Surface::Runtime);
    }
    labels.truncate(MAX_LABELS);
    let name = root
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| root.to_string_lossy().into_owned());
    Ok(Detection {
        name,
        stack: (!labels.is_empty()).then(|| labels.join(" + ")),
        surfaces: Surface::ALL
            .into_iter()
            .filter(|surface| surfaces.contains(surface))
            .collect(),
        root,
    })
}

pub(crate) fn parts(root: &Path) -> Result<Vec<(PathBuf, Finding)>, ProjectError> {
    let here = |folder: &Path| {
        inspect(folder)
            .into_iter()
            .map(|finding| (folder.to_path_buf(), finding))
            .collect::<Vec<_>>()
    };
    let mut findings = here(root);
    if findings.is_empty() {
        for folder in subfolders(root)? {
            findings.extend(here(&folder));
        }
    }
    Ok(findings)
}

pub fn profile(root: &Path) -> Result<Project, ProjectError> {
    let found = detect(root)?;
    let mut project = Project::new(found.name, found.root).with_surfaces(found.surfaces);
    project.stack = found.stack;
    Ok(project)
}

fn inspect(folder: &Path) -> Vec<Finding> {
    let has = |name: &str| folder.join(name).exists();
    let mut findings = Vec::new();
    if has("pubspec.yaml") {
        findings.push(dart(folder));
    }
    if has_extension(folder, &["xcodeproj", "xcworkspace"]) {
        findings.push(Finding::new(XCODE, [Surface::IosSim]));
    } else if has("Package.swift") {
        findings.push(Finding::new(SWIFT, [Surface::Runtime]));
    }
    if has_any(
        folder,
        &[
            "settings.gradle",
            "settings.gradle.kts",
            "build.gradle",
            "build.gradle.kts",
        ],
    ) {
        findings.push(if has("app/src/main/AndroidManifest.xml") {
            Finding::new(ANDROID, [Surface::Android])
        } else {
            Finding::new(GRADLE, [Surface::Runtime])
        });
    }
    findings.extend(node::inspect(folder));
    for (markers, label) in SERVERS {
        let shadowed = label == PYTHON && has("manage.py");
        if has_any(folder, markers) && !shadowed {
            findings.push(Finding::new(label, [Surface::Runtime]));
        }
    }
    findings
}

fn dart(folder: &Path) -> Finding {
    let manifest = std::fs::read_to_string(folder.join("pubspec.yaml")).unwrap_or_default();
    let uses_flutter = manifest
        .lines()
        .any(|line| line.trim() == "sdk: flutter" || line.starts_with("flutter:"));
    if !uses_flutter {
        return Finding::new(DART, [Surface::Runtime]);
    }
    let platforms = [
        ("ios", Surface::IosSim),
        ("android", Surface::Android),
        ("web", Surface::Web),
    ];
    let found: Vec<Surface> = platforms
        .into_iter()
        .filter(|(folder_name, _)| folder.join(folder_name).is_dir())
        .map(|(_, surface)| surface)
        .collect();
    if found.is_empty() {
        Finding::new(FLUTTER, [Surface::IosSim, Surface::Android])
    } else {
        Finding::new(FLUTTER, found)
    }
}

fn has_any(folder: &Path, names: &[&str]) -> bool {
    names.iter().any(|name| folder.join(name).exists())
}

fn has_extension(folder: &Path, extensions: &[&str]) -> bool {
    std::fs::read_dir(folder).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            entry
                .path()
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extensions.contains(&extension))
        })
    })
}

fn subfolders(root: &Path) -> Result<Vec<PathBuf>, ProjectError> {
    let entries = std::fs::read_dir(root).map_err(|source| unreadable(root, source))?;
    let mut folders: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| !name.starts_with('.') && !SKIPPED_FOLDERS.contains(&name))
        })
        .collect();
    folders.sort();
    Ok(folders)
}

fn unreadable(path: &Path, source: std::io::Error) -> ProjectError {
    ProjectError::Unreadable {
        path: path.to_path_buf(),
        source,
    }
}
