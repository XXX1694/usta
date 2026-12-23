#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalEvent {
    Wakeup,
    Title(String),
    TitleReset,
    Bell,
    Copy(String),
    Signalled(i32),
    Exited(Option<i32>),
}
