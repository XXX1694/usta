use std::fs;
use std::path::Path;

const FOLDERS: [&str; 42] = [
    "node_modules",
    "bower_components",
    "target",
    "build",
    "dist",
    "out",
    "vendor",
    "coverage",
    "htmlcov",
    "Pods",
    "DerivedData",
    "venv",
    "ephemeral",
    "zig-out",
    "__pycache__",
    ".angular",
    ".build",
    ".cache",
    ".cxx",
    ".dart_tool",
    ".eggs",
    ".externalNativeBuild",
    ".gradle",
    ".kotlin",
    ".mypy_cache",
    ".next",
    ".nox",
    ".nuxt",
    ".nx",
    ".output",
    ".parcel-cache",
    ".pytest_cache",
    ".ruff_cache",
    ".svelte-kit",
    ".swiftpm",
    ".symlinks",
    ".terraform",
    ".tox",
    ".turbo",
    ".venv",
    ".vite",
    ".zig-cache",
];
const FILES: [&str; 12] = [
    ".DS_Store",
    ".eslintcache",
    ".flutter-plugins",
    ".flutter-plugins-dependencies",
    ".packages",
    "Generated.xcconfig",
    "GeneratedPluginRegistrant.h",
    "GeneratedPluginRegistrant.java",
    "GeneratedPluginRegistrant.m",
    "GeneratedPluginRegistrant.swift",
    "flutter_export_environment.sh",
    "next-env.d.ts",
];
const ENDS: [&str; 5] = ["class", "o", "pyc", "pyo", "tsbuildinfo"];
const PLACES_OF_TOOLS: &str = "local.properties";
const TOLD_THERE: [&str; 7] = [
    "sdk.dir",
    "ndk.dir",
    "cmake.dir",
    "flutter.sdk",
    "flutter.buildMode",
    "flutter.versionName",
    "flutter.versionCode",
];

pub(super) fn is_folder(path: &Path) -> bool {
    named(path).is_some_and(|name| FOLDERS.contains(&name))
}

pub(super) fn is_file(path: &Path) -> bool {
    let is_known = named(path).is_some_and(|name| FILES.contains(&name));
    let end = path.extension().and_then(|end| end.to_str());
    is_known || end.is_some_and(|end| ENDS.contains(&end)) || only_places_tools(path)
}

fn named(path: &Path) -> Option<&str> {
    path.file_name()?.to_str()
}

fn only_places_tools(path: &Path) -> bool {
    named(path) == Some(PLACES_OF_TOOLS)
        && fs::read_to_string(path).is_ok_and(|text| text.lines().all(places_a_tool))
}

fn places_a_tool(line: &str) -> bool {
    let line = line.trim();
    let key = line.split_once('=').map(|(key, _)| key.trim());
    line.is_empty() || line.starts_with('#') || key.is_some_and(|key| TOLD_THERE.contains(&key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_build_makes_is_known_and_the_rest_belongs_to_somebody() {
        for made in [
            "node_modules",
            "crates/app/target",
            "ios/Pods",
            ".dart_tool",
        ] {
            assert!(is_folder(Path::new(made)), "{made}");
        }
        for own in [
            "data", "secrets", "builds", "Target", "logs", ".idea", "bin",
        ] {
            assert!(!is_folder(Path::new(own)), "{own}");
        }
        for made in [".DS_Store", "app/x.pyc", "ios/Flutter/Generated.xcconfig"] {
            assert!(is_file(Path::new(made)), "{made}");
        }
        for own in [".env", "dev.sqlite", "notes.txt", "build", "o", "pyc"] {
            assert!(!is_file(Path::new(own)), "{own}");
        }
    }

    #[test]
    fn the_places_of_tools_are_made_until_somebody_writes_a_key_there() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(PLACES_OF_TOOLS);
        fs::write(
            &file,
            "# made by a tool\n\nsdk.dir=/sdk\nflutter.sdk = /flutter\n",
        )
        .unwrap();
        assert!(is_file(&file));
        fs::write(&file, "sdk.dir=/sdk\nMAPS_KEY=abc\n").unwrap();
        assert!(!is_file(&file));
    }
}
