use tokio::sync::mpsc;

use crate::session::PermissionMode;

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    SubmitPrompt { text: String },
    SetPermissionMode(PermissionMode),
    Pause,
    Resume,
}

pub type CommandSender = mpsc::UnboundedSender<Command>;
pub type CommandReceiver = mpsc::UnboundedReceiver<Command>;

pub fn command_channel() -> (CommandSender, CommandReceiver) {
    mpsc::unbounded_channel()
}
