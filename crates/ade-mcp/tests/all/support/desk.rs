use std::sync::Arc;

use ade_core::{EventBus, SessionId};
use ade_devices::DEMO_PHONE;
use ade_mcp::{Asked, DemoMachine, Machine, News, Reply, ScreenView, Toolbox};
use serde_json::Value;
use tempfile::TempDir;
use tokio::sync::broadcast::Receiver;

pub struct Desk {
    pub toolbox: Toolbox,
    pub session: SessionId,
    pub bus: EventBus,
    _home: TempDir,
}

pub fn desk(machine: Arc<dyn Machine>, device: &str) -> Desk {
    let home = TempDir::new().unwrap();
    let bus = EventBus::new(4_096);
    let toolbox = Toolbox::on(bus.clone(), home.path(), machine);
    let session = SessionId::new();
    toolbox.hand_over(session, device).unwrap();
    Desk {
        toolbox,
        session,
        bus,
        _home: home,
    }
}

pub fn phone() -> Desk {
    desk(Arc::new(DemoMachine::default()), DEMO_PHONE)
}

impl Desk {
    pub fn call(&self, tool: &str, arguments: Value) -> Reply {
        self.call_as(None, tool, arguments)
    }

    pub fn call_as(&self, tool_use: Option<&str>, tool: &str, arguments: Value) -> Reply {
        self.toolbox.answer_now(&Asked {
            session: self.session,
            tool: tool.to_owned(),
            arguments: super::without_a_look(arguments),
            tool_use: tool_use.map(str::to_owned),
        })
    }

    pub fn screen(&self) -> ScreenView {
        self.toolbox.viewport(self.session).screens().remove(0)
    }
}

pub fn all(news: &mut Receiver<News>) -> Vec<News> {
    std::iter::from_fn(|| news.try_recv().ok()).collect()
}
