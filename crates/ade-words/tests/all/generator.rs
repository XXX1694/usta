#[path = "../../generate/mod.rs"]
#[allow(dead_code)]
mod generate;

fn refused(text: &str) -> Vec<String> {
    generate::generated(&shop(text), &[])
        .err()
        .unwrap_or_default()
}

fn shop(text: &str) -> [(String, String); 1] {
    [("shop".to_owned(), text.to_owned())]
}

#[test]
fn a_mistake_names_its_file_its_line_and_its_key() {
    for (text, said) in [
        (
            "[open]\nen = \"Open\"",
            "words/shop.toml:1: open: “ru” is missing",
        ),
        (
            "\n[files]\nwith = [\"n: count\"]\nen = { one = \"{n} file\", other = \"{n} files\" }\nru = { one = \"{n} файл\", many = \"{n} файлов\" }",
            "words/shop.toml:2: files: “ru.few” is missing",
        ),
        (
            "[to]\nwith = [\"name\"]\nen = \"To {name}\"\nru = \"К {имя}\"",
            "words/shop.toml:1: to: “ru” asks for {имя}",
        ),
        (
            "[to]\nwith = [\"name\"]\nen = \"To {name}\"\nru = \"Туда\"",
            "words/shop.toml:1: to: “ru” drops {name}",
        ),
        (
            "[to]\nen = \"To {name}\"\nru = \"К\"",
            "words/shop.toml:1: to: “en” asks for {name}",
        ),
        (
            "[both]\nwith = [\"a: count\", \"b: count\"]\nen = { one = \"{a} {b}\", other = \"{a} {b}\" }\nru = { one = \"{a} {b}\", few = \"{a} {b}\", many = \"{a} {b}\" }",
            "words/shop.toml:1: both: two numbers in one sentence: split it",
        ),
        (
            "[continue]\nen = \"Continue\"\nru = \"Продолжить\"",
            "words/shop.toml:1: continue: a key is a Rust name in small letters",
        ),
        (
            "[files]\nwith = [\"n: count\"]\nen = \"{n} files\"\nru = { one = \"{n}\", few = \"{n}\", many = \"{n}\" }",
            "words/shop.toml:1: files: “en” needs its forms",
        ),
        (
            "[open]\nen = \"Open\"\nru = \"Открыть\"\nnote = \"a verb\"",
            "words/shop.toml:1: open: nobody reads “note”",
        ),
        (
            "[open]\nen = \"Open }\"\nru = \"Открыть\"",
            "words/shop.toml:1: open: a lonely brace in “Open }”",
        ),
        (
            "[open]\nen = \"Open\"\nru = \"\"",
            "words/shop.toml:1: open: “ru” is empty",
        ),
        (
            "[open]\nwith = [\"a\", \"a\"]\nen = \"{a}\"\nru = \"{a}\"",
            "words/shop.toml:1: open: one name for two values",
        ),
        (
            "[open]\nwas = [\"Open it\"]\nen = \"Open\"\nru = \"Открыть\"",
            "words/shop.toml:1: open: only a fact has sentences of earlier versions",
        ),
        (
            "[on]\nwith = [\"day: weekday\"]\nen = {}\nru = {}",
            "words/shop.toml:1: on: “weekday” is not in words/choices.toml",
        ),
        (
            "[open]\nen = \"Open\"\nru = \"Открыть\"\nkk = \"Ашу\"",
            "words/shop.toml:1: open: nobody reads “kk”",
        ),
    ] {
        let found = refused(text);
        assert!(found.contains(&said.to_owned()), "{said}\n{found:#?}");
    }
}

#[test]
fn a_key_that_stands_twice_and_a_broken_file_are_refused() {
    let twice = "[open]\nen = \"Open\"\nru = \"Открыть\"\n[open]\nen = \"Open\"\nru = \"Открыт\"";
    assert!(
        refused(twice)[0].starts_with("words/shop.toml:4: "),
        "{:?}",
        refused(twice)
    );
    assert!(refused("[open\nen = 1")[0].starts_with("words/shop.toml:1: "));
}

const FILES: &str = "[files]\nwith = [\"n: count\"]\nen = { one = \"{n} file\", other = \"{n} files\" }\nru = { one = \"{n} файл\", few = \"{n} файла\", many = \"{n} файлов\" }\n[open]\nwith = [\"name\"]\nen = \"Open {name}\"\nru = \"Открыть {name}\"";

fn in_kazakh(kazakh: &str) -> Result<String, Vec<String>> {
    generate::generated(&shop(FILES), &shop(kazakh))
}

#[test]
fn a_kazakh_word_comes_from_its_own_file() {
    let written = in_kazakh("files = \"{n} файл\"").unwrap();
    let kazakh = written.split("Tongue::Kazakh => ").nth(1).unwrap();
    assert!(
        kazakh.starts_with("format!(\"{n} файл\"),"),
        "a noun after a number stays single: {kazakh}"
    );
    let forms = "files = { one = \"Бір файл, {n}\", other = \"{n} файл\" }";
    let written = in_kazakh(forms).unwrap();
    assert!(
        written.contains("match crate::plural::kazakh(n)"),
        "{written}"
    );
}

#[test]
fn a_mistake_in_kazakh_names_the_kazakh_file() {
    for (text, said) in [
        (
            "\nfile = \"{n} файл\"",
            "words/kk/shop.toml:2: file: words/shop.toml has no such word",
        ),
        (
            "files = \"{n} файл\"\nopen = \"Ашу\"",
            "words/kk/shop.toml:2: open: “kk” drops {name}",
        ),
        (
            "open = \"{name} ашу, {file}\"",
            "words/kk/shop.toml:1: open: “kk” asks for {file}",
        ),
        (
            "files = { one = \"{n} файл\", few = \"{n} файл\", other = \"{n} файл\" }",
            "words/kk/shop.toml:1: files: “kk.few” is never said",
        ),
        (
            "files = { one = \"{n} файл\" }",
            "words/kk/shop.toml:1: files: “kk.other” is missing",
        ),
        (
            "open = { one = \"{name}\", other = \"{name}\" }",
            "words/kk/shop.toml:1: open: “kk” has forms and nothing to count",
        ),
        ("open = \"\"", "words/kk/shop.toml:1: open: “kk” is empty"),
        (
            "open = 1",
            "words/kk/shop.toml:1: open: a sentence is a text or its forms",
        ),
    ] {
        let found = in_kazakh(text).err().unwrap_or_default();
        assert!(found.contains(&said.to_owned()), "{said}\n{found:#?}");
    }
    let twice = in_kazakh("open = \"{name}\"\nopen = \"{name}\"").err();
    assert!(twice.unwrap()[0].starts_with("words/kk/shop.toml:2: "));
}

#[test]
fn without_the_kazakh_word_the_english_one_stands_there() {
    let written = in_kazakh("").unwrap();
    let kazakh = written.split("Tongue::Kazakh => ").nth(1).unwrap();
    assert!(
        kazakh.starts_with("match crate::plural::english(n)"),
        "{kazakh}"
    );
    assert!(
        written.contains("said: [&[\"{n} file\", \"{n} files\"]"),
        "{written}"
    );
}
