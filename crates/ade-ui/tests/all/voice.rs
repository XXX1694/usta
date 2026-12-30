use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession};
use gpui_kit::TestAppContext;

use crate::support::agent::{write, written};
use crate::support::{feed, open, open_session, project, session};

#[gpui_kit::test]
fn without_a_microphone_the_composer_stays_alive(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let chat: TaskSession = session(&harbor, "Voice", AgentStatus::Idle);
    let id = chat.id;
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(chat)),
        ],
    );
    open_session(&shell, cx, id);
    write(cx, "still here", "");
    assert_eq!(written(&shell, cx), "still here");
    #[cfg(not(target_os = "macos"))]
    {
        use ade_voice::{HearFail, Hearing};
        let fail = Hearing::open().unwrap_err();
        assert_eq!(fail, HearFail::Unavailable);
        assert!(!fail.to_string().is_empty());
    }
}
