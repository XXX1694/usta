#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalEvent {
    Wakeup,
    Title(String),
    TitleReset,
    Bell,
    Copy(String),
    Exited(Option<i32>),
}
