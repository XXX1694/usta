#[path = "../../generate/mod.rs"]
#[allow(dead_code)]
mod generate;

fn refused(text: &str) -> Vec<String> {
    let files = [("shop".to_owned(), text.to_owned())];
    generate::generated(&files).err().unwrap_or_default()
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

#[test]
fn without_the_kazakh_word_the_russian_one_stands_there() {
    let text = "[files]\nwith = [\"n: count\"]\nen = { one = \"{n} file\", other = \"{n} files\" }\nru = { one = \"{n} файл\", few = \"{n} файла\", many = \"{n} файлов\" }";
    let files = [("shop".to_owned(), text.to_owned())];
    let written = generate::generated(&files).unwrap();
    let kazakh = written.split("Tongue::Kazakh => ").nth(1).unwrap();
    assert!(
        kazakh.starts_with("match crate::plural::russian(n)"),
        "{kazakh}"
    );
    assert!(
        written.contains("said: [&[\"{n} file\", \"{n} files\"]"),
        "{written}"
    );
}
