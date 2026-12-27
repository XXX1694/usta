mod langs;
mod lexer;
mod stands;
mod versions;

pub use langs::Lang;
pub use lexer::{Lexer, Open, Spans, Token};
pub use stands::{Stands, open_after, stands};
pub use versions::{Before, Version, Versions};

pub fn highlight(lang: Lang, text: &str) -> Spans {
    let mut lexer = Lexer::new(lang);
    let mut spans = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let body = line.strip_suffix('\n').unwrap_or(line);
        let body = body.strip_suffix('\r').unwrap_or(body);
        spans.extend(
            lexer
                .line(body)
                .into_iter()
                .map(|(range, token)| (range.start + offset..range.end + offset, token)),
        );
        offset += line.len();
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(lang: Lang, text: &str) -> Vec<(&str, Token)> {
        highlight(lang, text)
            .into_iter()
            .map(|(range, token)| (&text[range], token))
            .collect()
    }

    #[test]
    fn rust_words_get_their_roles() {
        let found = tokens(
            Lang::Rust,
            "pub fn rate(x: Money) -> u32 { x.cents() } // ok",
        );
        assert!(found.contains(&("pub", Token::Keyword)));
        assert!(found.contains(&("rate", Token::Function)));
        assert!(found.contains(&("Money", Token::Type)));
        assert!(found.contains(&("cents", Token::Function)));
        assert!(found.contains(&("// ok", Token::Comment)));
    }

    #[test]
    fn strings_numbers_and_attributes_are_marked() {
        let found = tokens(
            Lang::Rust,
            "#[derive(Debug)]\nlet s = \"a \\\" b\"; let n = 0x1f;",
        );
        assert!(found.contains(&("#[derive(Debug)]", Token::Attribute)));
        assert!(found.contains(&("\"a \\\" b\"", Token::String)));
        assert!(found.contains(&("0x1f", Token::Number)));
    }

    #[test]
    fn a_block_comment_spans_lines() {
        let found = tokens(Lang::Script, "/* one\ntwo */ const a = 1");
        assert_eq!(found[0], ("/* one", Token::Comment));
        assert_eq!(found[1], ("two */", Token::Comment));
        assert!(found.contains(&("const", Token::Keyword)));
    }

    #[test]
    fn json_keys_differ_from_values() {
        let found = tokens(Lang::Json, "{\"name\": \"usta\", \"ok\": true}");
        assert!(found.contains(&("\"name\"", Token::Property)));
        assert!(found.contains(&("\"usta\"", Token::String)));
        assert!(found.contains(&("true", Token::Constant)));
    }

    #[test]
    fn shell_commands_and_variables_stand_out() {
        let found = tokens(Lang::Shell, "cargo test | grep \"$NAME\" # note");
        assert!(found.contains(&("cargo", Token::Function)));
        assert!(found.contains(&("grep", Token::Function)));
        assert!(found.contains(&("# note", Token::Comment)));
    }

    #[test]
    fn markup_tags_and_attributes() {
        let found = tokens(Lang::Markup, "<a href=\"/x\">go</a>");
        assert!(found.contains(&("a", Token::Tag)));
        assert!(found.contains(&("href", Token::Attribute)));
        assert!(found.contains(&("\"/x\"", Token::String)));
    }

    #[test]
    fn diff_lines_carry_their_side() {
        let found = tokens(Lang::Diff, "@@ -1 +1 @@\n-old\n+new\n same");
        assert_eq!(
            found,
            [
                ("@@ -1 +1 @@", Token::Comment),
                ("-old", Token::Removed),
                ("+new", Token::Added),
            ]
        );
    }

    #[test]
    fn languages_come_from_paths_and_fences() {
        assert_eq!(Lang::of_path("src/rates.rs"), Some(Lang::Rust));
        assert_eq!(Lang::of_path("ios/App/View.swift"), Some(Lang::Swift));
        assert_eq!(Lang::of_path("Cargo.lock"), Some(Lang::Toml));
        assert_eq!(Lang::of_path("Dockerfile"), Some(Lang::Shell));
        assert_eq!(Lang::of_path("README"), None);
        assert_eq!(Lang::named("TSX"), Some(Lang::Script));
    }

    #[test]
    fn ranges_stay_on_char_boundaries() {
        let text = "let ключ = \"значение\"; // примечание";
        for (range, _) in highlight(Lang::Rust, text) {
            assert!(text.is_char_boundary(range.start) && text.is_char_boundary(range.end));
        }
    }
}
