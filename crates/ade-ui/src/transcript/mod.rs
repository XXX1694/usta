mod words;

use std::path::PathBuf;

use ade_core::SessionId;
use ade_words as say;
use gpui_kit::{App, AppContext as _, ClipboardItem, Entity, Task, Window};

use self::words::{Told, written};
use crate::cockpit::Cockpit;
use crate::status::name_of;
use crate::toasts::{self, Toast};

const KEY: &str = "transcript";
const WORDS_IN_A_NAME: usize = 8;
const ENDS: &str = "md";

type Written = Result<Option<String>, String>;

fn tells(toast: Toast, window: &mut Window, cx: &mut App) {
    toasts::push(toast.key(KEY), window, cx);
}

fn could_not_read(error: String) -> Toast {
    Toast::error(error).title(say::session_menu::talk_was_not_read())
}

fn read(cockpit: &Entity<Cockpit>, id: SessionId, cx: &App) -> Task<Written> {
    let view = cockpit.read(cx);
    let Some(session) = view.known_session(id) else {
        return Task::ready(Ok(None));
    };
    let project = session.project_id.and_then(|id| view.state().project(id));
    let project = project.map(|project| project.name.clone());
    let whole = view.whole_chat(id);
    let tongue = say::tongue();
    cx.background_spawn(async move {
        let _here = say::here(tongue);
        let whole = whole();
        if let Some(error) = whole.lacks {
            return Err(error.to_string());
        }
        let told = Told {
            title: session.shown_title(),
            agent: name_of(&session),
            project: project.as_deref(),
            root: &session.project_root,
        };
        Ok((!whole.told.is_empty()).then(|| written(&told, &whole.told)))
    })
}

pub fn copy(cockpit: &Entity<Cockpit>, id: SessionId, window: &mut Window, cx: &mut App) {
    let text = read(cockpit, id, cx);
    window
        .spawn(cx, async move |cx| {
            let text = text.await;
            let _ = cx.update(|window, cx| {
                let toast = match text {
                    Ok(Some(text)) => {
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                        Toast::info(say::session_menu::talk_is_copied())
                    }
                    Ok(None) => Toast::info(say::session_menu::talk_is_empty()),
                    Err(error) => could_not_read(error),
                };
                tells(toast, window, cx);
            });
        })
        .detach();
}

fn file_name(title: &str) -> String {
    let plain = title.replace(|letter: char| !letter.is_alphanumeric(), " ");
    let words: Vec<&str> = plain.split_whitespace().take(WORDS_IN_A_NAME).collect();
    match words.is_empty() {
        true => format!("conversation.{ENDS}"),
        false => format!("{}.{ENDS}", words.join(" ")),
    }
}

pub fn save(cockpit: &Entity<Cockpit>, id: SessionId, window: &mut Window, cx: &mut App) {
    let Some(session) = cockpit.read(cx).known_session(id) else {
        return;
    };
    let name = file_name(session.shown_title());
    let folder = std::env::var_os("HOME").map_or_else(PathBuf::new, PathBuf::from);
    let text = read(cockpit, id, cx);
    let cockpit_window = window.window_handle();
    window
        .spawn(cx, async move |cx| {
            let text = match text.await {
                Ok(Some(text)) => text,
                Ok(None) => {
                    let empty = Toast::info(say::session_menu::talk_is_empty());
                    let _ = cx.update(|window, cx| tells(empty, window, cx));
                    return;
                }
                Err(error) => {
                    let _ = cx.update(|window, cx| tells(could_not_read(error), window, cx));
                    return;
                }
            };
            let chosen = cockpit_window.update(cx, |_, _, cx| {
                cx.prompt_for_new_path(&folder.join("Downloads"), Some(&name))
            });
            let Ok(chosen) = chosen else {
                return;
            };
            let Ok(Ok(Some(path))) = chosen.await else {
                return;
            };
            let kept = cx.background_spawn(async move { std::fs::write(&path, text) });
            let kept = kept.await;
            let _ = cx.update(|window, cx| {
                let toast = match kept {
                    Ok(()) => Toast::info(say::session_menu::talk_is_saved()),
                    Err(error) => Toast::error(error.to_string())
                        .title(say::session_menu::talk_was_not_saved()),
                };
                tells(toast, window, cx);
            });
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use super::file_name;

    #[test]
    fn a_file_is_named_after_its_session() {
        assert_eq!(file_name("Fix: a/b total"), "Fix a b total.md");
        assert_eq!(file_name("../.."), "conversation.md");
    }
}
