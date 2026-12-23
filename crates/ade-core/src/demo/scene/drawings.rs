use super::beat::{Beat, Cue, Move, Role, Who};
use super::cast::HARBOR;
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus};

const ASKED: &str =
    "Объясни, как устроен harbor_app: покажи схемой, и отдельно, что происходит без сети.";
const BUILT: &str = "Приложение держится на одном правиле: экран никогда не ждёт сервера. Всё, что вводит человек, сначала попадает в базу на телефоне, а уже оттуда уходит дальше.";
const OFFLINE: &str = "Вот что происходит с одной тратой, если её добавили в самолёте.";
const ASKED_FOR_A_CHART: &str = "And did the cold start get better this month? Make a chart.";
const FASTER: &str = "Yes. It went from 1.2 s to 742 ms, and it has stayed under the goal for three days. This is the order now:\n\n```mermaid\nflowchart LR\n  A[Launch] --> B[First frame]\n  B --> C[Trips from the phone]\n  B -.-> D[Exchange rates]\n```\n\nBefore the change the rates stood in front of the first frame.";
const ASKED_ABOUT_THE_CENT: &str = "А сто евро на троих как делим? Нарисуй.";
const CENT: &str = "Доли округляются вниз, а остаток целиком берёт тот, кто платил. Поэтому сумма всегда сходится, и цент не прыгает между людьми при пересчёте.";
const ASKED_ABOUT_STATES: &str = "Покажи ещё, какие у траты бывают состояния.";
const STATES: &str =
    "Из поездки трата выходит двумя путями: её рассчитали, или с ней не согласились.";

const ARCHITECTURE: Step = Step::Draw {
    key: "architecture",
    title: "Как устроен harbor_app",
    drawing: include_str!("../../../assets/drawings/architecture.json"),
};
const WITHOUT_A_NETWORK: Step = Step::Draw {
    key: "offline",
    title: "An expense added without a network",
    drawing: include_str!("../../../assets/drawings/offline.json"),
};
const COLD_START: Step = Step::Draw {
    key: "cold-start",
    title: "Cold start over two weeks",
    drawing: include_str!("../../../assets/drawings/cold-start.json"),
};
const THE_CENT: Step = Step::Draw {
    key: "cent",
    title: "Куда девается лишний цент",
    drawing: include_str!("../../../assets/drawings/cent.json"),
};
const LIFE: Step = Step::Draw {
    key: "states",
    title: "Жизнь одной траты",
    drawing: include_str!("../../../assets/drawings/states.json"),
};

const LOOKED: Step = Step::Tool {
    tool: "Read",
    target: "lib/repositories/expenses.dart",
    output: "",
    millis: 400,
    tokens: 900,
};

pub(super) const ROLE: Role = Role {
    key: 0x0d2a_0001,
    project: HARBOR,
    title: "How harbor_app works",
    prompt: ASKED,
    branch: "main",
    orchestrates: false,
    status: AgentStatus::Working,
    gate: GateStatus::NotRun,
    activity: Some("Drawing a diagram"),
    context: 31_700,
    began: 900,
    turn: 9,
    beats: &[
        Beat::Prompt(ASKED),
        Beat::Play(&[
            LOOKED,
            Step::Say(BUILT),
            ARCHITECTURE,
            Step::Say(OFFLINE),
            WITHOUT_A_NETWORK,
        ]),
        Beat::Prompt(ASKED_FOR_A_CHART),
        Beat::Play(&[COLD_START, Step::Say(FASTER)]),
        Beat::Prompt(ASKED_ABOUT_THE_CENT),
        Beat::Play(&[THE_CENT, Step::Say(CENT)]),
        Beat::Prompt(ASKED_ABOUT_STATES),
    ],
    cues: &[
        Cue {
            after: 900,
            moves: &[Move::Does(Who::Main, &LIFE)],
        },
        Cue {
            after: 1_600,
            moves: &[
                Move::Does(Who::Main, &Step::Say(STATES)),
                Move::Turns {
                    status: AgentStatus::ReadyForReview,
                    activity: "",
                },
            ],
        },
    ],
    ..Role::CLAUDE
};
