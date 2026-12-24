use std::path::PathBuf;

use ade_bridge::quote;
use gpui_kit::component::input::Paste;
use gpui_kit::{AppContext as _, Context, ExternalPaths, Window};

use super::{Link, TerminalView};
use crate::carried;

impl TerminalView {
    pub(super) fn paste(&mut self, _: &Paste, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.paste_text(&text, cx);
        }
    }

    pub fn paste_text(&mut self, text: &str, cx: &mut Context<Self>) {
        if let Link::Live(terminal) = &self.link {
            terminal.paste(text);
            self.stale = true;
            cx.notify();
        }
    }

    pub(super) fn dropped(
        &mut self,
        dropped: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus.focus(window, cx);
        let paths = dropped.paths();
        if let Some((_, mut coming)) = carried::claim(paths) {
            cx.spawn(async move |this, cx| {
                while let Some(came) = coming.recv().await {
                    let settled = cx.background_spawn(async move { carried::settle(came) });
                    if let Some(path) = settled.await {
                        this.update(cx, |view, cx| view.write_paths(&[path], cx))
                            .ok();
                    }
                }
            })
            .detach();
            return;
        }
        self.write_paths(paths, cx);
    }

    fn write_paths(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        let written: Vec<String> = paths
            .iter()
            .map(|path| quote(&path.to_string_lossy()))
            .collect();
        self.paste_text(&format!("{} ", written.join(" ")), cx);
    }
}
