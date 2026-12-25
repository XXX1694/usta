use std::path::Path;
use std::time::Duration;

use ade_core::Program;
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tongue {
    Rust,
    TypeScript,
    Go,
    Swift,
    Dart,
    Python,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub program: &'static str,
    pub args: &'static [&'static str],
    pub install: &'static str,
}

const ASKS_FOR: Duration = Duration::from_secs(5);
const TYPESCRIPT: Recipe = Recipe {
    program: "tsc",
    args: &["--lsp", "--stdio"],
    install: "npm install -g typescript",
};
const TYPESCRIPT_BEFORE_7: Recipe = Recipe {
    program: "typescript-language-server",
    args: &["--stdio"],
    install: "npm install -g typescript-language-server",
};

fn major_typescript(root: &Path) -> Option<u32> {
    let mut known = root
        .ancestors()
        .map(|folder| folder.join("node_modules/typescript/package.json"));
    let known = known.find_map(|known| std::fs::read(known).ok())?;
    let known: Value = serde_json::from_slice(&known).ok()?;
    major(known.get("version")?.as_str()?)
}

fn major(version: &str) -> Option<u32> {
    version.split('.').next()?.trim().parse().ok()
}

fn is_before_7(tsc: &Program) -> bool {
    let told = tsc.text(&["--version"], ASKS_FOR);
    let told = told.unwrap_or_default();
    let version = told.split_whitespace().last().and_then(major);
    version.is_some_and(|major| major < 7)
}

impl Recipe {
    pub(crate) fn that_fits(self, found: Option<&Program>) -> Self {
        match found {
            Some(tsc) if self == TYPESCRIPT && is_before_7(tsc) => TYPESCRIPT_BEFORE_7,
            _ => self,
        }
    }
}

impl Tongue {
    pub const ALL: [Tongue; 6] = [
        Tongue::Rust,
        Tongue::TypeScript,
        Tongue::Go,
        Tongue::Swift,
        Tongue::Dart,
        Tongue::Python,
    ];

    pub fn of_path(path: &Path) -> Option<Self> {
        Some(match path.extension()?.to_str()? {
            "rs" => Tongue::Rust,
            "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => Tongue::TypeScript,
            "go" => Tongue::Go,
            "swift" => Tongue::Swift,
            "dart" => Tongue::Dart,
            "py" | "pyi" => Tongue::Python,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Tongue::Rust => "rust",
            Tongue::TypeScript => "typescript",
            Tongue::Go => "go",
            Tongue::Swift => "swift",
            Tongue::Dart => "dart",
            Tongue::Python => "python",
        }
    }

    pub(crate) fn id_of(path: &Path) -> &'static str {
        match path.extension().and_then(|end| end.to_str()) {
            Some("tsx") => "typescriptreact",
            Some("jsx") => "javascriptreact",
            Some("js" | "mjs" | "cjs") => "javascript",
            _ => Self::of_path(path).map_or("plaintext", Self::name),
        }
    }

    pub(crate) fn signs(self) -> &'static [&'static str] {
        match self {
            Tongue::Rust => &["Cargo.toml"],
            Tongue::TypeScript => &["tsconfig.json", "jsconfig.json", "package.json"],
            Tongue::Go => &["go.work", "go.mod"],
            Tongue::Swift => &["Package.swift"],
            Tongue::Dart => &["pubspec.yaml"],
            Tongue::Python => &["pyproject.toml", "setup.py", "requirements.txt"],
        }
    }

    pub(crate) fn is_made_of(self, path: &Path) -> bool {
        const LOCKED: [&str; 2] = ["Cargo.lock", "go.sum"];
        let name = path.file_name().and_then(|name| name.to_str());
        Self::of_path(path) == Some(self)
            || name.is_some_and(|name| self.signs().contains(&name) || LOCKED.contains(&name))
    }

    pub(crate) fn takes_the_topmost(self) -> bool {
        self == Tongue::Rust
    }

    pub fn recipe(self, root: &Path) -> Recipe {
        let (program, args, install): (_, &[&str], _) = match self {
            Tongue::Rust => ("rust-analyzer", &[], "rustup component add rust-analyzer"),
            Tongue::TypeScript => {
                return match major_typescript(root) {
                    Some(major) if major < 7 => TYPESCRIPT_BEFORE_7,
                    _ => TYPESCRIPT,
                };
            }
            Tongue::Go => ("gopls", &[], "go install golang.org/x/tools/gopls@latest"),
            Tongue::Swift => ("sourcekit-lsp", &[], "xcode-select --install"),
            Tongue::Dart => (
                "dart",
                &["language-server", "--protocol=lsp"],
                "brew install --cask flutter",
            ),
            Tongue::Python => ("pyright-langserver", &["--stdio"], "npm install -g pyright"),
        };
        Recipe {
            program,
            args,
            install,
        }
    }

    pub(crate) fn settings(self) -> Value {
        match self {
            Tongue::Rust => json!({
                "cargo": { "targetDir": true },
                "cachePriming": { "enable": false },
                "checkOnSave": false,
            }),
            _ => json!({}),
        }
    }

    pub(crate) fn check(self) -> Option<&'static str> {
        (self == Tongue::Rust).then_some("rust-analyzer/runFlycheck")
    }

    pub(crate) fn section(self) -> &'static str {
        match self {
            Tongue::Rust => "rust-analyzer",
            Tongue::TypeScript => "typescript",
            Tongue::Go => "gopls",
            Tongue::Swift => "swift",
            Tongue::Dart => "dart",
            Tongue::Python => "python",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_typescript_has_a_server_of_its_own() {
        let root = tempfile::tempdir().unwrap();
        let of_the_project = |version: &str| {
            let folder = root.path().join("node_modules/typescript");
            std::fs::create_dir_all(&folder).unwrap();
            let known = json!({ "version": version }).to_string();
            std::fs::write(folder.join("package.json"), known).unwrap();
            Tongue::TypeScript.recipe(root.path()).program
        };
        assert_eq!(Tongue::TypeScript.recipe(root.path()).program, "tsc");
        assert_eq!(of_the_project("5.9.2"), "typescript-language-server");
        assert_eq!(of_the_project("7.0.2"), "tsc");
        assert_eq!(of_the_project("5.9.2"), "typescript-language-server");
        let inside = root.path().join("packages/shop");
        std::fs::create_dir_all(&inside).unwrap();
        let shared = Tongue::TypeScript.recipe(&inside).program;
        assert_eq!(shared, "typescript-language-server");
    }

    #[test]
    fn an_older_compiler_on_the_path_is_not_asked_to_serve() {
        let says = |version: &str| {
            let words = format!("echo Version {version}");
            Program::at("/bin/sh").with(&["-c", &words, "tsc"])
        };
        let fits = |version: &str| TYPESCRIPT.that_fits(Some(&says(version)));
        assert_eq!(fits("5.9.2"), TYPESCRIPT_BEFORE_7);
        assert_eq!(fits("7.0.1"), TYPESCRIPT);
        assert_eq!(TYPESCRIPT.that_fits(None), TYPESCRIPT);
    }

    #[test]
    fn a_file_names_its_tongue() {
        for (path, tongue, id) in [
            ("a.rs", Some(Tongue::Rust), "rust"),
            ("a.tsx", Some(Tongue::TypeScript), "typescriptreact"),
            ("a.mjs", Some(Tongue::TypeScript), "javascript"),
            ("a.dart", Some(Tongue::Dart), "dart"),
            ("a.md", None, "plaintext"),
            ("Makefile", None, "plaintext"),
        ] {
            let path = Path::new(path);
            assert_eq!((Tongue::of_path(path), Tongue::id_of(path)), (tongue, id));
        }
    }
}
