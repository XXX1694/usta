use std::path::PathBuf;

use ade_bridge::quote;
use ade_words as say;
use gpui_kit::component::input::Paste;
use gpui_kit::{AppContext as _, Context, ExternalPaths, Window};

use super::{Link, TerminalView};
use crate::carried::{self, Delivery, Failed, News};
use crate::toasts::{self, Toast};

impl TerminalView {
    pub(super) fn paste(&mut self, _: &Paste, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = carried::words_to_paste(cx) {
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
        if let Some(delivery) = carried::claim(paths) {
            return self.wait_for_a_gift(delivery, window, cx);
        }
        self.write_paths(paths, cx);
    }

    fn wait_for_a_gift(&self, mut delivery: Delivery, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            let clock = cx.background_executor().clone();
            let mut has_come = false;
            while let Some(news) = delivery.next(&clock).await {
                match news {
                    News::Came(came) => {
                        let settled = cx.background_spawn(async move { carried::settle(came) });
                        if let Ok(path) = settled.await {
                            has_come = true;
                            this.update(cx, |view, cx| view.write_paths(&[path], cx))
                                .ok();
                        }
                    }
                    News::Over(why) if !has_come => {
                        let title = match why {
                            Failed::Silent => say::window::other_app_didnt_answer(),
                            Failed::NotCome | Failed::Forbidden | Failed::NotReadable => {
                                say::window::picture_didnt_arrive()
                            }
                        };
                        cx.update(|window, cx| {
                            toasts::push(
                                Toast::info(say::window::save_it_then_drop()).title(title),
                                window,
                                cx,
                            );
                        })
                        .ok();
                    }
                    News::Promised(_) | News::Late | News::Over(_) => {}
                }
            }
        })
        .detach();
    }

    fn write_paths(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        let written: Vec<String> = paths
            .iter()
            .map(|path| quote(&path.to_string_lossy()))
            .collect();
        self.paste_text(&format!("{} ", written.join(" ")), cx);
    }
}
