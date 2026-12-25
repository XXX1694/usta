const ASKED_TO_END: [i64; 3] = [0, 130, 143];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    Healthy,
    Running,
    Starting,
    Unhealthy,
    Restarting,
    Stopped,
    Failed(i64),
    Paused,
    Dead,
    Unknown(String),
}

impl Condition {
    pub fn of(state: &str, status: &str) -> Self {
        match state {
            "running" if status.contains("(healthy)") => Condition::Healthy,
            "running" if status.contains("(unhealthy)") => Condition::Unhealthy,
            "running" if status.contains("(health: starting)") => Condition::Starting,
            "running" => Condition::Running,
            "restarting" => Condition::Restarting,
            "exited" => match exit_code(status) {
                Some(code) if !ASKED_TO_END.contains(&code) => Condition::Failed(code),
                _ => Condition::Stopped,
            },
            "created" => Condition::Stopped,
            "paused" => Condition::Paused,
            "dead" | "removing" => Condition::Dead,
            other => Condition::Unknown(other.to_owned()),
        }
    }

    pub fn is_up(&self) -> bool {
        matches!(
            self,
            Condition::Healthy | Condition::Running | Condition::Starting | Condition::Unhealthy
        )
    }

    pub fn is_trouble(&self) -> bool {
        matches!(
            self,
            Condition::Failed(_) | Condition::Unhealthy | Condition::Restarting | Condition::Dead
        )
    }

    pub(crate) fn rank(&self) -> u8 {
        match self {
            Condition::Failed(_) | Condition::Dead => 0,
            Condition::Unhealthy => 1,
            Condition::Restarting => 2,
            Condition::Starting => 3,
            Condition::Healthy | Condition::Running | Condition::Unknown(_) => 4,
            Condition::Paused => 5,
            Condition::Stopped => 6,
        }
    }
}

fn exit_code(status: &str) -> Option<i64> {
    let (_, after) = status.split_once('(')?;
    let (code, _) = after.split_once(')')?;
    code.parse().ok()
}
