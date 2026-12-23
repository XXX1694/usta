#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_draw::{
    Actor, Align, Area, Axis, Chart, Figure, Form, Guess, Ink, Limit, Moment, Part, Ruler,
    Sequence, Series, Shape, Step, Timeline, chart, sequence, timeline,
};

fn series(name: &str, values: &[f64]) -> Series {
    Series {
        name: name.to_owned(),
        values: values.iter().map(|value| Some(*value)).collect(),
        at: Vec::new(),
    }
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|word| (*word).to_owned()).collect()
}

fn texts(figure: &Figure) -> Vec<(String, Area)> {
    figure
        .marks
        .iter()
        .filter_map(|mark| match &mark.shape {
            Shape::Text {
                at,
                text,
                face,
                align,
                ..
            } => {
                let wide = Guess.width(text, *face);
                let left = match align {
                    Align::Start => at.x,
                    Align::Middle => at.x - wide / 2.0,
                    Align::End => at.x - wide,
                };
                let tall = face.size();
                Some((text.clone(), Area::new(left, at.y - tall / 2.0, wide, tall)))
            }
            _ => None,
        })
        .collect()
}

#[track_caller]
fn is_neat(name: &str, figure: &Figure) {
    let page = Area::new(-0.6, -0.6, figure.width + 1.2, figure.height + 1.2);
    let texts = texts(figure);
    for (ix, (text, area)) in texts.iter().enumerate() {
        let is_inside = area.x >= page.x && area.right() <= page.right();
        assert!(is_inside, "{name}: “{text}” leaves the drawing");
        assert!(
            area.y >= page.y - 2.0 && area.bottom() <= page.bottom() + 2.0,
            "{name}: “{text}” leaves the drawing"
        );
        for (other, own) in &texts[ix + 1..] {
            assert!(!area.meets(own), "{name}: “{text}” lies on “{other}”");
        }
    }
    for mark in &figure.marks {
        if let Shape::Bar { area, .. } = &mark.shape {
            assert!(
                area.width > 0.0 && area.height > 0.0,
                "{name}: an empty bar"
            );
            assert!(area.x >= page.x && area.right() <= page.right(), "{name}");
            assert!(area.y >= page.y && area.bottom() <= page.bottom(), "{name}");
        }
    }
}

fn charts() -> Vec<(&'static str, Chart)> {
    let days: Vec<String> = (1..=22).map(|day| format!("2026-12-{day:02}")).collect();
    let rising: Vec<f64> = (0..22).map(|at| 48.0 - f64::from(at)).collect();
    let long = words(&[
        "Проверка прав доступа",
        "Согласование с руководителем",
        "Возврат средств",
        "Отчёт за квартал",
    ]);
    let made = |form, y: &str, unit: &str, labels: Vec<String>, series: Vec<Series>| Chart {
        form,
        y: Axis {
            name: y.to_owned(),
            unit: unit.to_owned(),
        },
        labels,
        series,
        ..Chart::default()
    };
    let near = [
        series("Before the change", &[40.0, 41.0, 40.5]),
        series("After it", &[42.0, 41.5, 40.4]),
        series("Someone else", &[39.0, 40.0, 40.6]),
    ];
    let mut goal = made(Form::Line, "Build", "s", days, vec![series("", &rising)]);
    goal.limits.push(Limit {
        name: "Goal".to_owned(),
        value: 30.0,
    });
    let mut below = made(
        Form::Bar,
        "Change",
        "%",
        words(&["a", "b", "c", "d"]),
        vec![series("", &[4.0, -7.5, 0.0, 2.25])],
    );
    let parts = words(&["Reading", "Editing", "Commands"]);
    let share = made(
        Form::Share,
        "Time",
        "min",
        parts,
        vec![series("", &[60.0, 39.5, 0.5])],
    );
    let many: Vec<String> = (0..9).map(|at| format!("part {at}")).collect();
    let nine: Vec<f64> = (1..10).map(f64::from).collect();
    below.lying = Some(false);
    vec![
        ("a line with a goal", goal),
        (
            "lines that end together",
            made(
                Form::Line,
                "Score",
                "",
                words(&["a", "b", "c"]),
                near.to_vec(),
            ),
        ),
        (
            "long names lie down",
            made(
                Form::Bar,
                "Часы",
                "ч",
                long,
                vec![series("", &[4.0, 9.0, 2.5, 12.0])],
            ),
        ),
        ("below zero", below),
        (
            "groups",
            made(
                Form::Bar,
                "Latency",
                "ms",
                words(&["p50", "p90", "p99"]),
                near.to_vec(),
            ),
        ),
        (
            "stacked",
            made(
                Form::Stacked,
                "Tests",
                "",
                words(&["core", "git", "ui"]),
                near.to_vec(),
            ),
        ),
        ("parts", share),
        (
            "many parts",
            made(Form::Share, "Parts", "", many, vec![series("", &nine)]),
        ),
        (
            "one point",
            made(
                Form::Line,
                "One",
                "",
                words(&["a"]),
                vec![series("", &[5.0])],
            ),
        ),
        (
            "all the same",
            made(
                Form::Area,
                "Flat",
                "",
                words(&["a", "b"]),
                vec![series("", &[0.0, 0.0])],
            ),
        ),
    ]
}

#[test]
fn every_chart_keeps_its_words_inside_and_apart_at_every_width() {
    for (name, read) in charts() {
        for room in [600.0, 440.0, 320.0] {
            let figure = chart::figure(&read, chart::Tongue::Russian, room, &Guess);
            is_neat(&format!("{name} at {room}"), &figure);
        }
    }
}

#[test]
fn what_matters_is_the_one_bright_thing() {
    let mut read = Chart {
        form: Form::Bar,
        labels: words(&["a", "b", "c"]),
        series: vec![series("", &[1.0, 2.0, 3.0])],
        matters: Some("B".to_owned()),
        ..Chart::default()
    };
    let inks = |read: &Chart| -> Vec<Ink> {
        chart::figure(read, chart::Tongue::Russian, 600.0, &Guess)
            .marks
            .iter()
            .filter_map(|mark| match mark.shape {
                Shape::Bar { ink, .. } => Some(ink),
                _ => None,
            })
            .collect()
    };
    assert_eq!(inks(&read), [Ink::Series(4), Ink::Accent, Ink::Series(4)]);
    read.matters = None;
    assert_eq!(inks(&read), [Ink::Series(0); 3]);
}

#[test]
fn a_gap_in_the_numbers_is_a_gap_in_the_line() {
    let read = Chart {
        labels: words(&["a", "b", "c", "d", "e"]),
        series: vec![Series {
            values: vec![Some(1.0), Some(2.0), None, Some(3.0), Some(4.0)],
            ..Series::default()
        }],
        ..Chart::default()
    };
    let figure = chart::figure(&read, chart::Tongue::Russian, 600.0, &Guess);
    let lines = figure.marks.iter().filter(|mark| {
        mark.part == Part::Series(0)
            && matches!(&mark.shape, Shape::Line { width, .. } if *width > 1.0)
    });
    assert_eq!(lines.count(), 2);
    assert_eq!(figure.stops.len(), 4);
}

#[test]
fn a_story_keeps_its_words_inside_and_apart() {
    let actors = ["Человек", "Usta", "Claude Code", "ade-bridge"].map(|name| Actor {
        name: name.to_owned(),
        kind: None,
    });
    let say = |from, to, text: &str| Step::Message {
        from,
        to,
        text: text.to_owned(),
        reply: false,
        matters: false,
    };
    let story = Sequence {
        actors: actors.into(),
        steps: vec![
            say(0, 1, "Пишет сообщение, и довольно длинное"),
            say(1, 1, "проверяет"),
            Step::Open {
                word: "alt".to_owned(),
                text: "нужно разрешение".to_owned(),
            },
            say(3, 0, "Карточка с вопросом"),
            Step::Else {
                text: "правило уже есть".to_owned(),
            },
            say(2, 3, "дальше"),
            Step::Close,
            Step::Note {
                from: 1,
                to: 2,
                text: "Всё лежит в базе".to_owned(),
            },
        ],
    };
    for room in [600.0, 440.0] {
        is_neat("a story", &sequence::figure(&story, room, &Guess));
    }
    let moment = |when: &str, name: &str| Moment {
        when: when.to_owned(),
        name: name.to_owned(),
        note: "Одна строка о том, что случилось в этот день и почему это важно".to_owned(),
        ..Moment::default()
    };
    let days = Timeline {
        moments: vec![
            moment("2026-12-18", "Начало"),
            moment("2026-12-22", "Рисунки"),
        ],
    };
    for room in [600.0, 320.0] {
        is_neat("a timeline", &timeline::figure(&days, room, &Guess));
    }
}
