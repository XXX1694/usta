use crate::asked::{Asked, AskedKind, revealed};
use crate::ids::SessionId;
use crate::reply::UserReply;
use crate::trace::{PermissionDecision, QuestionAnswer, TraceEvent, TracePayload};
use crate::wish::Wish;

pub const PLAN_TOOL: &str = "ExitPlanMode";
const MOST_OPTIONS: usize = 6;
const LONGEST: usize = 400;
const GRANTS: [(Answer, PermissionDecision); 2] = [
    (Answer::Allow, PermissionDecision::AllowOnce),
    (Answer::Deny, PermissionDecision::Deny),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asks {
    Command(String),
    Question {
        question: String,
        options: Vec<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Allow,
    Deny,
    Option(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnePress {
    pub session: SessionId,
    pub request: String,
    pub asks: Asks,
}

fn is_read_whole(asked: &Asked) -> bool {
    let is_whole = asked.hidden == 0 && asked.notes.is_empty();
    asked.kind == AskedKind::Command && is_whole && !asked.in_terminal
}

fn command_of(tool: &str, detail: &str, asked: &Asked) -> Option<String> {
    let wish = Wish::asked(tool, detail, Some(asked));
    let command = revealed(asked.shown().trim()).into_owned();
    let may_be_granted = is_read_whole(asked) && wish.may_be_allowed_beside_the_chat();
    (tool != PLAN_TOOL && may_be_granted && !command.is_empty()).then_some(command)
}

impl OnePress {
    pub fn of(card: &TraceEvent) -> Option<Self> {
        let (request, asks) = match &card.payload {
            TracePayload::Question {
                request_id,
                question,
                options,
                several: None,
                answer: None,
                ..
            } if !card.is_shown_elsewhere() => {
                let options: Vec<String> = options
                    .iter()
                    .map(|option| revealed(option).into_owned())
                    .collect();
                let length = options.iter().map(String::len).sum::<usize>() + question.len();
                let fits = !options.is_empty() && options.len() <= MOST_OPTIONS;
                let question = revealed(question.trim()).into_owned();
                let asks = Asks::Question { question, options };
                (request_id, (fits && length <= LONGEST).then_some(asks)?)
            }
            TracePayload::Permission {
                request_id,
                tool,
                detail,
                asked: Some(asked),
                decision: None,
                ..
            } => (request_id, Asks::Command(command_of(tool, detail, asked)?)),
            _ => return None,
        };
        Some(Self {
            session: card.session_id,
            request: request.clone(),
            asks,
        })
    }

    pub fn answers(&self) -> Vec<(Answer, UserReply)> {
        let (session_id, request_id) = (self.session, &self.request);
        match &self.asks {
            Asks::Command(_) => {
                let grants = GRANTS.into_iter().map(|(answer, decision)| {
                    let reply = UserReply::Permission {
                        session_id,
                        request_id: request_id.clone(),
                        decision,
                        reason: None,
                    };
                    (answer, reply)
                });
                grants.collect()
            }
            Asks::Question { options, .. } => {
                let chosen = options.iter().enumerate().map(|(index, option)| {
                    let reply = UserReply::Question {
                        session_id,
                        request_id: request_id.clone(),
                        answer: QuestionAnswer::Chosen { index },
                    };
                    (Answer::Option(option.clone()), reply)
                });
                chosen.collect()
            }
        }
    }

    pub fn takes(&self, reply: &UserReply) -> bool {
        self.answers().iter().any(|(_, own)| own == reply)
    }
}
