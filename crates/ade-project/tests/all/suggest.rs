use std::fs;
use std::path::Path;

use ade_project::{Check, suggest};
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

fn checks(pairs: &[(&str, &str)]) -> Vec<Check> {
    pairs
        .iter()
        .map(|(name, line)| Check::new(*name, *line))
        .collect()
}

const FLUTTER: &str = "name: harbor\ndependencies:\n  flutter:\n    sdk: flutter\n";

#[test]
fn a_flutter_app_is_analysed_and_tested_and_gets_a_tester() {
    let app = folder(&[
        ("pubspec.yaml", FLUTTER),
        ("ios/Runner/Info.plist", ""),
        ("test/widget_test.dart", ""),
    ]);
    let found = suggest(app.path()).unwrap();
    assert_eq!(found.run.setup.as_deref(), Some("flutter pub get"));
    assert_eq!(found.run.dev.as_deref(), Some("flutter run"));
    assert_eq!(found.run.preview, None);
    assert_eq!(
        found.checks,
        checks(&[("analyze", "flutter analyze"), ("test", "flutter test")])
    );
    assert_eq!(found.agents, ["planner", "implementer", "reviewer", "qa"]);

    let untested = folder(&[("pubspec.yaml", FLUTTER)]);
    assert_eq!(
        suggest(untested.path()).unwrap().checks,
        checks(&[("analyze", "flutter analyze")])
    );
}

#[test]
fn a_web_app_uses_its_own_scripts_and_package_manager() {
    let next = folder(&[
        (
            "package.json",
            r#"{"dependencies":{"next":"16","react":"19"},
                "scripts":{"dev":"next dev","lint":"eslint .","type-check":"tsc --noEmit","test":"vitest run","build":"next build"}}"#,
        ),
        ("pnpm-lock.yaml", ""),
    ]);
    let found = suggest(next.path()).unwrap();
    assert_eq!(found.run.setup.as_deref(), Some("pnpm install"));
    assert_eq!(found.run.dev.as_deref(), Some("pnpm run dev"));
    assert_eq!(found.run.preview.as_deref(), Some("http://localhost:3000"));
    assert_eq!(
        found.checks,
        checks(&[
            ("lint", "pnpm run lint"),
            ("typecheck", "pnpm run type-check"),
            ("test", "pnpm run test")
        ])
    );
    assert!(found.agents.contains(&"qa"));

    let vite = folder(&[(
        "package.json",
        r#"{"dependencies":{"react":"19"},"devDependencies":{"vite":"7"},
            "scripts":{"dev":"vite","test":"echo \"Error: no test specified\" && exit 1"}}"#,
    )]);
    let found = suggest(vite.path()).unwrap();
    assert_eq!(found.run.setup.as_deref(), Some("npm install"));
    assert_eq!(found.run.preview.as_deref(), Some("http://localhost:5173"));
    assert_eq!(found.checks, Vec::new());
}

#[test]
fn a_backend_gets_checks_and_no_tester() {
    let rust = folder(&[
        ("Cargo.toml", "[workspace]\nmembers = [\"crates/api\"]\n"),
        ("src/main.rs", "fn main() {}"),
    ]);
    let found = suggest(rust.path()).unwrap();
    assert_eq!(found.run.setup, None);
    assert_eq!(found.run.dev.as_deref(), Some("cargo run"));
    assert_eq!(found.run.preview, None);
    assert_eq!(
        found.checks,
        checks(&[
            ("check", "cargo check --workspace --all-targets"),
            ("test", "cargo test --workspace")
        ])
    );
    assert_eq!(found.agents, ["planner", "implementer", "reviewer"]);

    let go = folder(&[("go.mod", "module api\n"), ("main.go", "package main\n")]);
    let found = suggest(go.path()).unwrap();
    assert_eq!(found.run.dev.as_deref(), Some("go run ."));
    assert_eq!(
        found.checks,
        checks(&[("vet", "go vet ./..."), ("test", "go test ./...")])
    );

    let python = folder(&[
        ("pyproject.toml", "[tool.ruff]\nline-length = 100\n"),
        ("tests/test_api.py", ""),
    ]);
    assert_eq!(
        suggest(python.path()).unwrap().checks,
        checks(&[("lint", "ruff check ."), ("test", "pytest")])
    );

    let express = folder(&[(
        "package.json",
        r#"{"dependencies":{"express":"5"},"scripts":{"start":"node server.js"}}"#,
    )]);
    let found = suggest(express.path()).unwrap();
    assert_eq!(found.run.dev.as_deref(), Some("npm run start"));
    assert_eq!(found.run.preview, None);
}

#[test]
fn a_monorepo_runs_each_part_in_its_own_folder() {
    let both = folder(&[
        ("app/pubspec.yaml", FLUTTER),
        ("app/test/a_test.dart", ""),
        ("back end/go.mod", "module api\n"),
    ]);
    let found = suggest(both.path()).unwrap();
    assert_eq!(
        found.run.setup.as_deref(),
        Some("cd app && flutter pub get")
    );
    assert_eq!(found.run.dev.as_deref(), Some("cd app && flutter run"));
    assert_eq!(
        found.checks,
        checks(&[
            ("app analyze", "cd app && flutter analyze"),
            ("app test", "cd app && flutter test"),
            ("back end vet", "cd 'back end' && go vet ./..."),
            ("back end test", "cd 'back end' && go test ./..."),
        ])
    );

    let mixed = folder(&[
        ("Cargo.toml", "[package]\nname = \"api\"\n"),
        ("package.json", r#"{"scripts":{"lint":"eslint ."}}"#),
    ]);
    let found = suggest(mixed.path()).unwrap();
    assert_eq!(
        found.checks,
        checks(&[
            ("node lint", "npm run lint"),
            ("rust check", "cargo check --all-targets"),
            ("rust test", "cargo test"),
        ])
    );

    let empty = tempfile::tempdir().unwrap();
    let nothing = suggest(empty.path()).unwrap();
    assert_eq!(nothing.checks, Vec::new());
    assert_eq!(nothing.run.dev, None);
    assert!(suggest(&empty.path().join("missing")).is_err());
}

fn dev_of(script: &str, needs: &str, more: &[(&str, &str)]) -> Option<String> {
    let manifest =
        format!(r#"{{"devDependencies":{{"{needs}":"1"}},"scripts":{{"dev":"{script}"}}}}"#);
    let mut files = vec![("package.json", manifest.as_str())];
    files.extend_from_slice(more);
    suggest(folder(&files).path()).unwrap().run.dev
}

#[test]
fn a_server_that_does_not_read_its_port_is_told_it() {
    let npm = "npm run dev -- --port ${USTA_PORT:-5173}";
    assert_eq!(dev_of("vite", "vite", &[]).as_deref(), Some(npm));
    assert_eq!(dev_of("vite dev --host", "vite", &[]).as_deref(), Some(npm));
    let pnpm = [("pnpm-lock.yaml", "")];
    assert_eq!(
        dev_of("astro dev", "astro", &pnpm).as_deref(),
        Some("pnpm run dev --port ${USTA_PORT:-4321}")
    );
    assert_eq!(
        dev_of("ng serve", "@angular/core", &[]).as_deref(),
        Some("npm run dev -- --port ${USTA_PORT:-4200}")
    );
}

#[test]
fn a_server_with_a_port_of_its_own_or_with_neighbours_is_left_alone() {
    let own = [(
        "vite.config.ts",
        "export default { server: { port: 3000 } }",
    )];
    for (script, needs, more) in [
        ("next dev", "next", &[][..]),
        ("nuxt dev", "nuxt", &[]),
        ("vite --port 3000", "vite", &[]),
        ("vite & node api.js", "vite", &[]),
        ("concurrently vite api", "vite", &[]),
        ("vite", "vite", &own),
    ] {
        let dev = dev_of(script, needs, more);
        assert_eq!(dev.as_deref(), Some("npm run dev"), "{script}");
    }
}
