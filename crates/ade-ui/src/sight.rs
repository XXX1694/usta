use gpui_kit::{App, Global};
use tokio::sync::watch;

struct Sight(watch::Sender<bool>);

impl Global for Sight {}

impl Default for Sight {
    fn default() -> Self {
        Self(watch::Sender::new(true))
    }
}

pub fn tell(is_seen: bool, cx: &mut App) {
    cx.default_global::<Sight>().0.send_replace(is_seen);
}

pub fn returns(cx: &mut App) -> impl Future<Output = ()> + Send + use<> {
    let mut seen = cx.default_global::<Sight>().0.subscribe();
    async move {
        let _ = seen.wait_for(|is_seen| *is_seen).await;
    }
}
