use ade_core::{AgentStatus, Cause, Fact, SessionTask, Trouble, time, wish};
use ade_words::{Told, Tongue, said_in};
use chrono::{Local, TimeZone as _};

use super::*;
use crate::gallery::samples::SAMPLES;
use crate::signal::Turn;

type Expected = (
    &'static str,
    Sign,
    &'static str,
    &'static str,
    Option<(usize, usize)>,
);

const EXPECTED: [Expected; 30] = [
    (
        "1 reads a file",
        Sign::Works(Toil::Reads),
        "Reading split_sheet.dart",
        "Читает split_sheet.dart",
        Some((3, 5)),
    ),
    (
        "2 looks for something",
        Sign::Works(Toil::Reads),
        "Searching the project",
        "Ищет по проекту",
        Some((3, 5)),
    ),
    (
        "3 edits a file",
        Sign::Works(Toil::Writes),
        "Editing PaymentsList.tsx",
        "Правит PaymentsList.tsx",
        Some((3, 5)),
    ),
    (
        "4 between two steps",
        Sign::Works(Toil::Thinks),
        "Thinking",
        "Думает",
        Some((3, 5)),
    ),
    (
        "5 runs the tests itself",
        Sign::Works(Toil::Checks),
        "Running tests",
        "Прогоняет тесты",
        Some((3, 5)),
    ),
    (
        "6 the checks of the project",
        Sign::Works(Toil::Checks),
        "Checking: tests, 1 of 3",
        "Проверяет: тесты, 1 из 3",
        Some((3, 5)),
    ),
    (
        "7 a known command",
        Sign::Works(Toil::Thinks),
        "Installing a package",
        "Ставит пакет",
        Some((3, 5)),
    ),
    (
        "8 a command nobody knows",
        Sign::Works(Toil::Thinks),
        "Running a command",
        "Выполняет команду",
        Some((3, 5)),
    ),
    (
        "9 a step that takes long",
        Sign::Works(Toil::Checks),
        "Running tests, 6 min",
        "Прогоняет тесты, 6\u{a0}мин",
        Some((3, 5)),
    ),
    (
        "10 waits for two agents",
        Sign::WaitsForAgents,
        "Waiting for Builder 2 and Tester",
        "Ждёт: Builder 2 и Tester",
        Some((3, 5)),
    ),
    (
        "11 waits for many agents",
        Sign::WaitsForAgents,
        "6 agents at work",
        "6 агентов работают",
        Some((3, 5)),
    ),
    (
        "12 is silent",
        Sign::Silent,
        "Silent for 6 min",
        "Молчит 6\u{a0}мин",
        Some((3, 5)),
    ),
    ("13 starts", Sign::Starts, "Starting", "Запускается", None),
    (
        "14 asks a question",
        Sign::NeedsYou,
        "Which port should it take?",
        "Which port should it take?",
        None,
    ),
    (
        "15 asks for a permission",
        Sign::NeedsYou,
        "Wants to install a package",
        "Хочет поставить пакет",
        None,
    ),
    (
        "16 has a plan",
        Sign::NeedsYou,
        "Plan ready to read",
        "План готов, прочитайте",
        None,
    ),
    (
        "17 asks in the terminal",
        Sign::NeedsYou,
        "Answer in the terminal",
        "Ответьте в терминале",
        None,
    ),
    (
        "18 is signed out",
        Sign::NeedsYou,
        "Not signed in",
        "Нужно войти",
        None,
    ),
    (
        "19 the checks failed",
        Sign::Failed,
        "Tests failed",
        "Тесты упали",
        None,
    ),
    (
        "20 closed by itself",
        Sign::Failed,
        "Claude Code closed with an error",
        "Claude Code упал",
        None,
    ),
    (
        "21 is at its limit",
        Sign::Paused,
        "Limit, resets 15:45",
        "Лимит, сброс в 15:45",
        Some((3, 5)),
    ),
    (
        "22 its limit is over",
        Sign::NeedsYou,
        "Your limit has reset",
        "Лимит снова есть",
        None,
    ),
    (
        "23 a message waits",
        Sign::Paused,
        "Message queued",
        "Сообщение в очереди",
        None,
    ),
    (
        "24 ready and proven",
        Sign::Ready,
        "Ready, tests passed",
        "Готово, тесты прошли",
        None,
    ),
    (
        "25 ready and not checked",
        Sign::Ready,
        "Finished, not checked",
        "Закончено, не проверено",
        None,
    ),
    (
        "26 steps are left",
        Sign::Answered,
        "Answered, 2 steps left",
        "Ответил, осталось 2 шага",
        None,
    ),
    (
        "27 only answered",
        Sign::Answered,
        "Answered, no files changed",
        "Ответил, файлы не менял",
        None,
    ),
    (
        "28 not begun",
        Sign::NotStarted,
        "Not started",
        "Не начато",
        None,
    ),
    (
        "29 stopped by the person",
        Sign::Stopped,
        "You stopped it",
        "Вы остановили",
        Some((3, 5)),
    ),
    ("30 ended", Sign::Ended, "", "", None),
];

fn noon() -> DateTime<Utc> {
    let day = time::now().with_timezone(&Local).date_naive();
    let clock = day.and_hms_opt(12, 0, 0).unwrap();
    Local
        .from_local_datetime(&clock)
        .unwrap()
        .with_timezone(&Utc)
}

#[test]
fn every_state_of_a_session_has_its_sign_and_its_words() {
    for (sample, expected) in SAMPLES.iter().zip(&EXPECTED) {
        let (state, sign, english, russian, steps) = expected;
        for (tongue, words) in [(Tongue::English, english), (Tongue::Russian, russian)] {
            let line = said_in(tongue, || {
                let (_, line) = sample.told(noon());
                (line.said(), line)
            });
            let (said, line) = line;
            assert_eq!(line.sign, *sign, "{}", state);
            assert_eq!(said.unwrap_or_default(), *words, "{}", state);
            let counted = line.steps.map(|steps| (steps.done, steps.total));
            assert_eq!(counted, *steps, "{}", state);
        }
    }
}

fn session() -> TaskSession {
    let mut session = TaskSession::new("Uneven splits", "Split it", "/work/harbor_app");
    session.agent_status = AgentStatus::Working;
    session.heard_at = Some(noon());
    session
}

fn asks(session: &mut TaskSession, attention: impl Into<ade_core::Line>) {
    session.agent_status = AgentStatus::NeedsYou;
    session.asks_for(attention);
}

#[test]
fn no_line_holds_a_raw_command_or_a_code() {
    for command in [
        "npm install left-pad && exit 1",
        "cd /tmp && ./run.sh",
        "mcp__usta__x",
    ] {
        for asked in [true, false] {
            let mut session = session();
            match asked {
                true => asks(&mut session, Fact::Wants(wish::of(command))),
                false => session.does(Fact::Runs(wish::of(command))),
            }
            let around = Around::default();
            let text = line(&session, &around, noon()).text.unwrap_or_default();
            for raw in ["npm", "&&", "exit", "mcp__", "/tmp"] {
                assert!(!text.contains(raw), "{command}: {text}");
            }
        }
    }
}

#[test]
fn what_waits_for_the_person_goes_before_what_works() {
    let mut session = session();
    session.goes_back_to(Told::SearchingTheProject, noon());
    let around = Around {
        starts: true,
        is_open: true,
        queued: 2,
        ..Around::default()
    };
    assert_eq!(
        line(&session, &around, noon()).sign,
        Sign::Works(Toil::Reads)
    );
    asks(&mut session, Told::PlanReady);
    assert_eq!(line(&session, &around, noon()).sign, Sign::NeedsYou);
    session.trouble = Some(Trouble::new(Cause::SignedOut));
    let told = line(&session, &around, noon());
    assert_eq!(told.text.as_deref(), Some("Not signed in"));
    session.trouble = None;
    session.agent_status = AgentStatus::ReadyForReview;
    assert_eq!(line(&session, &around, noon()).sign, Sign::Starts);
}

fn after_a_turn(status: AgentStatus, turn: Turn, is_clean: bool) -> (Sign, String) {
    let mut session = session();
    session.agent_status = status;
    session.does(Told::Finished);
    let around = Around {
        is_open: true,
        turn,
        is_clean,
        ..Around::default()
    };
    let line = line(&session, &around, noon());
    (line.sign, line.text.unwrap_or_default())
}

#[test]
fn a_row_says_nothing_about_files_that_usta_does_not_know() {
    let turn = |files, has_run_something| Turn {
        files,
        has_run_something,
        ..Turn::default()
    };
    let (idle, ready) = (AgentStatus::Idle, AgentStatus::ReadyForReview);
    let answered = "Answered, no files changed";
    let (edited, finished) = ("Finished, not checked", "Finished");
    for (status, turn, is_clean, sign, words) in [
        (
            idle,
            turn(Files::Untouched, false),
            false,
            Sign::Answered,
            answered,
        ),
        (
            idle,
            turn(Files::Untouched, true),
            true,
            Sign::Answered,
            answered,
        ),
        (
            idle,
            turn(Files::Untouched, true),
            false,
            Sign::Answered,
            finished,
        ),
        (idle, turn(Files::Edited, true), true, Sign::Ready, edited),
        (
            ready,
            turn(Files::Edited, false),
            false,
            Sign::Ready,
            edited,
        ),
        (
            ready,
            turn(Files::Untouched, true),
            false,
            Sign::Ready,
            finished,
        ),
        (
            ready,
            turn(Files::Untouched, false),
            false,
            Sign::Answered,
            answered,
        ),
        (
            idle,
            turn(Files::Unknown, false),
            true,
            Sign::Answered,
            finished,
        ),
        (
            ready,
            turn(Files::Unknown, false),
            false,
            Sign::Ready,
            finished,
        ),
    ] {
        let told = after_a_turn(status, turn.clone(), is_clean);
        assert_eq!(
            told,
            (sign, words.to_owned()),
            "{status:?} {turn:?} {is_clean}"
        );
    }
}

#[test]
fn steps_belong_to_the_request_they_were_made_for() {
    let mut session = session();
    session.goes_back_to(Told::SearchingTheProject, noon());
    session.tasks = vec![
        SessionTask::new("Write the form"),
        SessionTask::new("Test it"),
    ];
    let around = Around {
        is_open: true,
        ..Around::default()
    };
    assert!(line(&session, &around, noon()).steps.is_some());
    for task in &mut session.tasks {
        task.is_current = false;
    }
    assert_eq!(line(&session, &around, noon()).steps, None);
    session.agent_status = AgentStatus::Idle;
    session.does(Told::Finished);
    let text = line(&session, &around, noon()).text;
    assert_eq!(
        text.as_deref(),
        Some("Finished"),
        "the old plan is not told"
    );
}

#[test]
fn a_session_cut_off_by_the_end_of_usta_says_so() {
    let mut session = session();
    session.agent_status = AgentStatus::Failed;
    session.trouble = Some(Trouble::new(Cause::Cut).cutting_short(true));
    let line = line(&session, &Around::default(), noon());
    assert_eq!(line.sign, Sign::NeedsYou);
    assert_eq!(line.text.as_deref(), Some("Cut off when Usta closed"));
}
