#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalEvent {
    Wakeup,
    Title(String),
    TitleReset,
    Bell,
    NotTyped(u64),
    Copy(String),
    Signalled(i32),
    LetGo,
    Exited(Option<i32>),
}
