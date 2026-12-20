#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;

use ade_core::Surface;
use ade_project::{ProjectError, detect, profile, stack_labels};
use tempfile::TempDir;

fn folder(files: &[(&str, &str)]) -> TempDir {
    let directory = tempfile::tempdir().unwrap();
    for (path, content) in files {
        write(directory.path(), path, content);
    }
    directory
}

fn write(root: &Path, path: &str, content: &str) {
    let target = root.join(path);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(target, content).unwrap();
}

fn stack(files: &[(&str, &str)]) -> (Option<String>, Vec<Surface>) {
    let directory = folder(files);
    let found = detect(directory.path()).unwrap();
    (found.stack, found.surfaces)
}

const FLUTTER: &str = "name: harbor\ndependencies:\n  flutter:\n    sdk: flutter\n";

#[test]
fn a_flutter_app_offers_the_platforms_it_has_folders_for() {
    let (label, surfaces) = stack(&[
        ("pubspec.yaml", FLUTTER),
        ("ios/Runner/Info.plist", ""),
        ("android/app/build.gradle", ""),
    ]);
    assert_eq!(label.as_deref(), Some("Flutter"));
    assert_eq!(surfaces, [Surface::IosSim, Surface::Android]);

    let (_, with_web) = stack(&[("pubspec.yaml", FLUTTER), ("web/index.html", "")]);
    assert_eq!(with_web, [Surface::Web]);

    let (_, bare) = stack(&[("pubspec.yaml", FLUTTER)]);
    assert_eq!(bare, [Surface::IosSim, Surface::Android]);

    let (dart, cli) = stack(&[("pubspec.yaml", "name: tool\n")]);
    assert_eq!(dart.as_deref(), Some("Dart"));
    assert_eq!(cli, [Surface::Runtime]);
}

#[test]
fn native_mobile_projects_are_told_apart() {
    let (xcode, ios) = stack(&[("Pulse.xcodeproj/project.pbxproj", "")]);
    assert_eq!(xcode.as_deref(), Some("Xcode"));
    assert_eq!(ios, [Surface::IosSim]);

    let (swift, package) = stack(&[("Package.swift", "")]);
    assert_eq!(swift.as_deref(), Some("Swift"));
    assert_eq!(package, [Surface::Runtime]);

    let (android, emulator) = stack(&[
        ("settings.gradle.kts", ""),
        ("app/src/main/AndroidManifest.xml", "<manifest/>"),
    ]);
    assert_eq!(android.as_deref(), Some("Android"));
    assert_eq!(emulator, [Surface::Android]);

    let (gradle, jvm) = stack(&[("build.gradle", "")]);
    assert_eq!(gradle.as_deref(), Some("Gradle"));
    assert_eq!(jvm, [Surface::Runtime]);
}

#[test]
fn a_package_json_is_read_for_its_framework() {
    let cases: [(&str, &str, &[Surface]); 6] = [
        (
            r#"{"dependencies":{"next":"15","react":"19"}}"#,
            "Next.js",
            &[Surface::Web],
        ),
        (
            r#"{"devDependencies":{"vite":"6"},"dependencies":{"react":"19"}}"#,
            "React",
            &[Surface::Web],
        ),
        (
            r#"{"dependencies":{"expo":"52","react":"19","react-native":"0.76"}}"#,
            "Expo",
            &[Surface::IosSim, Surface::Android],
        ),
        (
            r#"{"dependencies":{"express":"5"}}"#,
            "Express",
            &[Surface::Runtime],
        ),
        (r#"{"name":"scripts"}"#, "Node", &[Surface::Runtime]),
        ("not json at all", "Node", &[Surface::Runtime]),
    ];
    for (manifest, label, surfaces) in cases {
        let (found, offered) = stack(&[("package.json", manifest)]);
        assert_eq!(found.as_deref(), Some(label), "{manifest}");
        assert_eq!(offered, surfaces, "{manifest}");
    }
}

#[test]
fn backend_projects_get_the_runtime_surface() {
    for (marker, label) in [
        ("Cargo.toml", "Rust"),
        ("go.mod", "Go"),
        ("pyproject.toml", "Python"),
        ("requirements.txt", "Python"),
        ("Gemfile", "Ruby"),
        ("composer.json", "PHP"),
        ("pom.xml", "Maven"),
    ] {
        let (found, surfaces) = stack(&[(marker, "")]);
        assert_eq!(found.as_deref(), Some(label), "{marker}");
        assert_eq!(surfaces, [Surface::Runtime], "{marker}");
    }
    let (django, _) = stack(&[("manage.py", ""), ("requirements.txt", "")]);
    assert_eq!(django.as_deref(), Some("Django"));
}

#[test]
fn a_monorepo_is_described_by_its_parts() {
    let (label, surfaces) = stack(&[
        ("mobile/pubspec.yaml", FLUTTER),
        ("mobile/ios/Runner/Info.plist", ""),
        ("web/package.json", r#"{"dependencies":{"next":"15"}}"#),
        ("api/go.mod", ""),
        ("node_modules/left-pad/package.json", "{}"),
        (".git/config", ""),
        ("docker-compose.yml", ""),
    ]);
    assert_eq!(label.as_deref(), Some("Go + Flutter + Next.js"));
    assert_eq!(surfaces, [Surface::IosSim, Surface::Web, Surface::Runtime]);

    let (root_wins, _) = stack(&[("Cargo.toml", ""), ("tools/package.json", "{}")]);
    assert_eq!(root_wins.as_deref(), Some("Rust"));
}

#[test]
fn an_unknown_folder_is_still_a_project() {
    let directory = folder(&[("notes.txt", "hello")]);
    let found = detect(directory.path()).unwrap();
    assert_eq!(found.stack, None);
    assert!(found.surfaces.is_empty());
    assert_eq!(found.root, directory.path().canonicalize().unwrap());
    assert_eq!(
        found.name,
        directory.path().file_name().unwrap().to_string_lossy()
    );
}

#[test]
fn the_profile_is_a_project_ready_to_store() {
    let directory = folder(&[("Cargo.toml", ""), ("compose.yaml", "")]);
    let project = profile(directory.path()).unwrap();
    assert_eq!(project.stack.as_deref(), Some("Rust"));
    assert_eq!(project.surfaces, [Surface::Runtime]);
    assert_eq!(project.root, directory.path().canonicalize().unwrap());
    assert_eq!(project.position, 0);
}

#[test]
fn a_file_or_a_missing_path_is_refused() {
    let directory = folder(&[("notes.txt", "hello")]);
    let file = directory.path().join("notes.txt");
    assert!(matches!(detect(&file), Err(ProjectError::NotAFolder(path)) if path == file));
    let missing = directory.path().join("nowhere");
    assert!(matches!(detect(&missing), Err(ProjectError::NotAFolder(_))));
}

#[test]
fn every_label_the_detector_writes_is_listed_once() {
    let labels = stack_labels();
    for (files, label) in [
        (vec![("pubspec.yaml", FLUTTER)], "Flutter"),
        (vec![("pubspec.yaml", "name: tool\n")], "Dart"),
        (vec![("Package.swift", "")], "Swift"),
        (vec![("build.gradle", "")], "Gradle"),
        (vec![("package.json", "{}")], "Node"),
        (vec![("Cargo.toml", "")], "Rust"),
        (vec![("manage.py", "")], "Django"),
    ] {
        let (found, _) = stack(&files);
        assert_eq!(found.as_deref(), Some(label));
        assert!(labels.contains(&label), "{label}");
    }
    let mut unique = labels.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), labels.len());
}
