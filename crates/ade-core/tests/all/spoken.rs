use ade_core::{
    BusEvent, Project, Spoken, Stage, Store, TaskSession, TraceEvent, TraceKind, TracePayload, time,
};
use ade_words::{Told, Tongue, said_in};
use chrono::TimeDelta;

fn session(title: &str) -> TaskSession {
    TaskSession::new(title, "", "/work/harbor_app")
}

fn said(session: &TaskSession, kind: TraceKind, text: &str) -> TraceEvent {
    TraceEvent::new(session.id, Stage::Direct, "claude", kind, text).with_payload(
        TracePayload::Text {
            text: text.to_owned(),
        },
    )
}

fn command(session: &TaskSession, line: &str) -> TraceEvent {
    let ran = TraceEvent::new(
        session.id,
        Stage::Direct,
        "claude",
        TraceKind::Command,
        line,
    );
    ran.with_payload(TracePayload::Command {
        command: line.to_owned(),
        exit_code: Some(0),
        output: "a very long output".to_owned(),
    })
}

fn kept(session: &TaskSession, events: Vec<TraceEvent>) -> Store {
    let store = Store::open_in_memory().unwrap();
    keep(&store, session, events);
    store
}

fn keep(store: &Store, session: &TaskSession, events: Vec<TraceEvent>) {
    let session = BusEvent::Session(session.clone().into());
    let events = events
        .into_iter()
        .map(|event| BusEvent::Trace(event.into()));
    let all: Vec<BusEvent> = std::iter::once(session).chain(events).collect();
    store.record(&all).unwrap();
}

fn found(store: &Store, typed: &str) -> Vec<Spoken> {
    store.find_spoken(typed, 20).unwrap()
}

fn texts(store: &Store, typed: &str) -> Vec<String> {
    let found = found(store, typed).into_iter();
    found.map(|spoken| spoken.excerpt.text).collect()
}

#[test]
fn a_word_is_found_in_every_form_and_in_any_case() {
    let session = session("Uneven splits");
    let store = kept(
        &session,
        vec![said(
            &session,
            TraceKind::Message,
            "Отчёт лежит на Сервере, the tests of the caching layer passed. Файлдарды сақтадым",
        )],
    );
    for typed in [
        "сервер",
        "СЕРВЕРЫ",
        "сервером",
        "отчет",
        "Отчёты",
        "test",
        "tests",
        "testing",
        "cached",
        "файл",
        "файлдар",
        "файлдың",
        "сервер tests",
        "tests сервер",
        "сер",
    ] {
        assert_eq!(found(&store, typed).len(), 1, "{typed}");
    }
    for typed in ["серверная", "сервер phones", "output", "", "  ", "…"] {
        assert!(found(&store, typed).is_empty(), "{typed}");
    }
}

#[test]
fn what_usta_told_is_found_in_the_language_of_the_person() {
    let session = session("Uneven splits");
    let reading = Told::Reading {
        file: "split_sheet.dart".to_owned(),
    };
    let step = TraceEvent::new(
        session.id,
        Stage::Direct,
        "claude",
        TraceKind::ToolCall,
        reading,
    );
    let store = kept(&session, vec![step]);
    for (tongue, typed, shown) in [
        (Tongue::English, "reading split", "Reading split_sheet.dart"),
        (Tongue::Russian, "читает split", "Читает split_sheet.dart"),
        (Tongue::Russian, "reading sheet", "Reading split_sheet.dart"),
    ] {
        let told = said_in(tongue, || texts(&store, typed));
        assert_eq!(told, [shown], "{typed}");
    }
}

#[test]
fn a_session_is_told_once_by_the_best_place_in_it() {
    let (old, new) = (session("Old talk"), session("New talk"));
    let at = |event: TraceEvent, minutes: i64| {
        let when = time::now() - TimeDelta::minutes(minutes);
        event.with_timestamps(when, Some(when))
    };
    let store = kept(
        &old,
        vec![
            at(said(&old, TraceKind::Prompt, "Rename the basket"), 90),
            at(said(&old, TraceKind::Message, "The basket is renamed"), 80),
            at(command(&old, "grep basket lib"), 70),
        ],
    );
    keep(&store, &new, vec![at(command(&new, "rm basket.txt"), 5)]);
    let found = found(&store, "basket");
    let told: Vec<(&str, &str)> = found
        .iter()
        .map(|spoken| (spoken.title.as_str(), spoken.excerpt.text.as_str()))
        .collect();
    assert_eq!(
        told,
        [
            ("Old talk", "The basket is renamed"),
            ("New talk", "rm basket.txt")
        ],
        "words come before steps, the newest of them stands for its session"
    );
    assert_eq!(store.find_spoken("basket", 1).unwrap().len(), 1);
}

#[test]
fn the_archive_is_searched_and_what_was_deleted_is_gone() {
    let project = Project::new("harbor_app", "/work/harbor_app");
    let mut shelved = session("Shelved").with_project(project.id);
    let gone = session("Deleted");
    let store = kept(
        &shelved,
        vec![said(&shelved, TraceKind::Prompt, "Paint the harbour")],
    );
    store
        .record(&[BusEvent::Project(project.clone().into())])
        .unwrap();
    keep(
        &store,
        &gone,
        vec![said(&gone, TraceKind::Prompt, "Paint the boat")],
    );
    shelved.archived = true;
    store.keep_marks(&shelved).unwrap();
    assert_eq!(found(&store, "paint").len(), 2);

    store.delete_session(gone.id).unwrap();
    let left = found(&store, "paint");
    assert_eq!(left.len(), 1);
    assert!(left[0].archived);
    assert_eq!(left[0].project, Some(project.id));
    keep(
        &store,
        &gone,
        vec![said(&gone, TraceKind::Prompt, "Paint it again")],
    );
    assert_eq!(found(&store, "paint").len(), 1, "nothing of it comes back");

    store.remove_project(project.id).unwrap();
    assert!(found(&store, "paint").is_empty());
}

#[test]
fn what_changed_is_found_by_its_new_words_only() {
    let session = session("Uneven splits");
    let first = said(&session, TraceKind::Message, "It begins with a draft");
    let id = first.id;
    let store = kept(&session, vec![first]);
    let last = said(&session, TraceKind::Message, "It ends with a summary").with_id(id);
    keep(&store, &session, vec![last]);
    assert!(found(&store, "draft").is_empty());
    assert_eq!(found(&store, "summary").len(), 1);
}

#[test]
fn an_excerpt_is_short_and_lights_what_was_found() {
    let session = session("Uneven splits");
    let long = format!(
        "{} the harbour master said\nthat boats {}",
        "Long before that ".repeat(20),
        "sleep at night ".repeat(20)
    );
    let store = kept(&session, vec![said(&session, TraceKind::Message, &long)]);
    let spoken = found(&store, "harbour boat").remove(0).excerpt;
    assert!(spoken.text.chars().count() <= 92, "{}", spoken.text);
    assert!(spoken.text.starts_with('…') && spoken.text.ends_with('…'));
    let lit: Vec<&str> = spoken
        .lit
        .iter()
        .map(|at| &spoken.text[at.clone()])
        .collect();
    assert_eq!(lit, ["harbour", "boats"]);
}

#[test]
fn signs_of_the_search_language_are_only_letters() {
    let session = session("Uneven splits");
    let store = kept(
        &session,
        vec![said(
            &session,
            TraceKind::Prompt,
            "near and or not \"quoted\" (x) a*b",
        )],
    );
    for typed in [
        "\"",
        "NEAR(",
        "a* OR",
        "- (",
        "quoted\"",
        "words:near",
        "^near",
        "AND",
    ] {
        store.find_spoken(typed, 5).unwrap();
    }
    assert_eq!(found(&store, "\"quoted\"").len(), 1);
}

#[test]
fn keys_never_come_into_the_index_nor_out_of_it() {
    let session = session("Uneven splits");
    let secret = [
        "Use sk-ant-api03-AbCdEf1234567890 for the shop and tell me",
        "export STRIPE=whsec_9f8e7d6c5b4a39281706 && run it",
        "password: hunter2",
        "Authorization: Bearer abcdef123456",
        "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBg\n-----END PRIVATE KEY-----\nafter it",
        "see https://anna:hunter3@example.com/a?token=zzz111",
        "token ghp_16C7e42F292c6912E7710c838347Ae178B4a",
    ];
    let events = secret.map(|text| said(&session, TraceKind::Prompt, text));
    let store = kept(&session, events.into());
    for key in [
        "AbCdEf1234567890",
        "api03",
        "whsec",
        "9f8e7d6c5b4a39281706",
        "hunter2",
        "abcdef123456",
        "MIIEvQIBADANBg",
        "hunter3",
        "zzz111",
        "ghp",
        "16C7e42F292c6912E7710c838347Ae178B4a",
    ] {
        assert!(found(&store, key).is_empty(), "{key}");
    }
    for word in ["shop", "after", "example", "authorization"] {
        let told = texts(&store, word);
        assert_eq!(told.len(), 1, "{word}");
        for key in ["sk-ant", "hunter", "Bearer a", "MII", "zzz"] {
            assert!(!told[0].contains(key), "{told:?}");
        }
    }
}

#[test]
fn keys_in_addresses_in_paths_and_passwords_in_three_languages_stay_out() {
    let session = session("Uneven splits");
    let secret = [
        [
            "Post to https://hooks.slack",
            ".com/services/T0AB12CD3/B0EF45GH6/q7Rk2LmN8pXw3TzY5vBc9dFg then",
        ],
        ["or https://hooks.slack", ".com/services/T0/B0/Zz12 later"],
        [
            "curl https://api.telegram.org/bot123456789:AAHdqTcv",
            "CH1vGWJxfSeofSAs0K5PALDsaw/sendMessage now",
        ],
        ["curl https://api.telegram.org/bot123:", "AA77/getMe again"],
        [
            "the pair is wJalrXUtnFEMI/K7MDENG",
            "/bPxRfiCYEXAMPLEKEY here",
        ],
        ["Пароль: qwerty", ""],
        ["токен = zxcvbn", ""],
        ["Құпия сөз: almaty", ""],
        ["кілт: baiterek", ""],
    ];
    let events = secret.map(|parts| said(&session, TraceKind::Prompt, &parts.concat()));
    let store = kept(&session, events.into());
    for key in [
        "q7Rk2LmN8pXw3TzY5vBc9dFg",
        "T0AB12CD3",
        "Zz12",
        "CH1vGWJxfSeofSAs0K5PALDsaw",
        "AA77",
        "K7MDENG",
        "bPxRfiCYEXAMPLEKEY",
        "qwerty",
        "zxcvbn",
        "almaty",
        "baiterek",
    ] {
        assert!(found(&store, key).is_empty(), "{key}");
    }
    for word in ["then", "later", "sendMessage", "getMe", "pair", "пароль"] {
        assert_eq!(texts(&store, word).len(), 1, "{word}");
    }
}

#[test]
fn the_end_of_a_very_long_line_is_found() {
    let session = session("Uneven splits");
    let long = format!("{}lighthouse", "a boat ".repeat(2_000));
    let store = kept(&session, vec![said(&session, TraceKind::Prompt, &long)]);
    assert_eq!(texts(&store, "lighthouse").len(), 1);
}
