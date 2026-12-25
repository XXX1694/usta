use crate::syntax::Lang;

pub const PLAIN: &str = "text";
const DART: &str = "dart";
const LEXED: [&str; 6] = ["c", "java", "less", "ruby", "shell", "sql"];

#[cfg(feature = "code")]
pub fn learn() {
    use std::sync::Once;

    use gpui_kit::component::highlighter::{GrammarConfig, LanguageRegistry};

    static LEARNT: Once = Once::new();
    LEARNT.call_once(|| {
        let dart = GrammarConfig::new(
            DART,
            tree_sitter_dart::LANGUAGE.into(),
            Vec::new(),
            tree_sitter_dart::HIGHLIGHTS_QUERY,
            "",
            "",
        );
        LanguageRegistry::singleton().register(DART, &dart);
    });
}

#[cfg(not(feature = "code"))]
pub fn learn() {}

pub fn of_path(path: &str) -> &'static str {
    let file = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    let by_extension = || of_extension(file.rsplit_once('.')?.1);
    let by_lexer = || lexed(Lang::of_path(&file)?);
    let known = of_name(&file).or_else(by_extension).or_else(by_lexer);
    known.unwrap_or(PLAIN)
}

pub fn is_lexed(language: &str) -> bool {
    cfg!(not(feature = "code")) || LEXED.contains(&language)
}

fn lexed(lang: Lang) -> Option<&'static str> {
    Some(match lang {
        Lang::C => "c",
        Lang::Kotlin => "java",
        Lang::Css => "less",
        Lang::Ruby => "ruby",
        Lang::Shell => "shell",
        Lang::Sql => "sql",
        _ => return None,
    })
}

fn of_name(file: &str) -> Option<&'static str> {
    Some(match file {
        "cargo.lock" | "poetry.lock" | "uv.lock" | "pipfile" => "toml",
        "pubspec.lock" | "podfile.lock" => "yaml",
        ".babelrc" | ".prettierrc" | ".swcrc" | "pipfile.lock" | "composer.lock" => "json",
        ".bashrc" | ".bash_profile" | ".profile" | ".zprofile" | ".zshenv" | ".zshrc"
        | "gradlew" => "bash",
        _ if file == ".env" || file.starts_with(".env.") => "bash",
        _ => return None,
    })
}

fn of_extension(extension: &str) -> Option<&'static str> {
    Some(match extension {
        "rs" => "rust",
        "ts" | "mts" | "cts" => "typescript",
        "tsx" => "tsx",
        "js" | "jsx" | "mjs" | "cjs" => "javascript",
        "swift" => "swift",
        "kt" | "kts" => "kotlin",
        "go" => "go",
        "py" | "pyi" => "python",
        "dart" => DART,
        "sh" | "bash" | "zsh" | "command" => "bash",
        "json" | "jsonc" | "arb" | "geojson" | "webmanifest" | "xcstrings" => "json",
        "toml" => "toml",
        "yaml" | "yml" => "yaml",
        "css" | "scss" => "css",
        "html" | "htm" | "xhtml" | "vue" | "svelte" | "xml" | "svg" | "plist" | "storyboard"
        | "xib" => "html",
        "md" | "markdown" | "mdx" => "markdown",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_comes_from_the_name_of_the_file() {
        for (path, language) in [
            ("lib/split/split_controller.dart", "dart"),
            ("ios/App/View.swift", "swift"),
            ("src/App.TSX", "tsx"),
            ("Cargo.lock", "toml"),
            ("pubspec.lock", "yaml"),
            (".env.local", "bash"),
            ("ios/Info.plist", "html"),
            ("README.md", "markdown"),
            ("db/schema.sql", "sql"),
            ("Dockerfile", "shell"),
            ("ios/Podfile", "ruby"),
            ("src/Main.java", "java"),
            ("src/total.hpp", "c"),
            ("notes.d/README", PLAIN),
            ("total.xls", PLAIN),
            ("", PLAIN),
        ] {
            assert_eq!(of_path(path), language, "{path}");
        }
        for language in LEXED {
            let lang = Lang::named(language).unwrap();
            assert_eq!(lexed(lang), Some(language));
        }
    }

    #[cfg(feature = "code")]
    mod painted {
        use gpui_kit::component::ActiveTheme as _;
        use gpui_kit::component::highlighter::SyntaxHighlighter;
        use gpui_kit::component::input::Rope;
        use gpui_kit::{App, TestAppContext};

        use super::super::*;
        use crate::look::{ActiveLook as _, hex};

        fn colour_of(word: &str, language: &str, text: &str, cx: &App) -> Option<String> {
            let mut highlighter = SyntaxHighlighter::new(language);
            let known = highlighter.language().to_string();
            assert_eq!(known, language, "it is not known");
            highlighter.update(None, &Rope::from_str(text), None);
            let styles = highlighter.styles(&(0..text.len()), &*cx.theme().highlight_theme);
            let at = text.find(word).unwrap();
            let mut styles = styles.into_iter();
            let (_, style) = styles.find(|(range, _)| range.contains(&at)).unwrap();
            style.color.map(|color| hex(color).to_string())
        }

        #[gpui_kit::test]
        fn every_language_is_painted_as_in_the_chat(cx: &mut TestAppContext) {
            cx.update(|cx| {
                gpui_kit::init(cx);
                crate::theme::apply(cx, false);
                learn();
                let code = cx.look().code;
                for (path, text, keyword) in [
                    ("total.rs", "fn total() { let a = \"word\"; } // why", "fn"),
                    ("total.ts", "const a = \"word\"; // why", "const"),
                    ("total.tsx", "const a = \"word\"; // why", "const"),
                    ("total.js", "const a = \"word\"; // why", "const"),
                    ("total.go", "package a\nvar b = \"word\" // why", "package"),
                    (
                        "Total.swift",
                        "func total() { let a = \"word\" } // why",
                        "func",
                    ),
                    ("total.py", "def total():\n    return \"word\" # why", "def"),
                    ("Total.kt", "fun total() { val a = \"word\" } // why", "fun"),
                    ("total.dart", "final a = \"word\"; // why", "final"),
                    ("total.sh", "if true; then echo \"word\"; fi # why", "if"),
                    (
                        "total.css",
                        "@media print { a { content: \"word\"; } } /* why */",
                        "@media",
                    ),
                    ("total.toml", "a = \"word\" # why", ""),
                    ("total.yaml", "a: \"word\" # why", ""),
                    ("total.html", "<p title=\"word\"></p><!-- why -->", ""),
                ] {
                    let language = of_path(path);
                    let colour = |word: &str| colour_of(word, language, text, cx);
                    let role = |color| Some(hex(color).to_string());
                    assert_eq!(colour("word"), role(code.string), "{path}: a string");
                    assert_eq!(colour("why"), role(code.comment), "{path}: a comment");
                    if !keyword.is_empty() {
                        assert_eq!(colour(keyword), role(code.keyword), "{path}: a keyword");
                    }
                }
                let tag = colour_of("p", "html", "<p>go</p>", cx);
                assert_eq!(tag, Some(hex(code.tag).to_string()));
                for language in ["json", "markdown"] {
                    let highlighter = SyntaxHighlighter::new(language);
                    assert_eq!(highlighter.language().to_string(), language);
                }
            });
        }
    }
}
