mod arrival;
mod aside;
#[cfg(target_os = "macos")]
mod board;
mod delivery;
#[cfg(target_os = "macos")]
mod native;
mod picture;
mod seen;

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use gpui_kit::{
    App, AppContext as _, ClipboardEntry, ClipboardItem, DragMoveEvent, ExternalPaths, Global,
    ImageFormat, PlatformInput, Window,
};
use uuid::Uuid;

use crate::offscreen;

pub use arrival::{Came, offer, taken};
pub(crate) use arrival::{claim, is_offered};
pub(crate) use aside::Guard;
pub use aside::{Board, DOOR, LIMIT, fetch, read_with, serve};
pub(crate) use delivery::{Delivery, News};
pub use picture::Failed;
pub(crate) use picture::{has_to_be_turned, settle, settle_guarded, turned};
pub(crate) use seen::{Kind, Seen, is_a_picture, look};

pub(crate) const SILENT: &str = "The other app didn't answer";
const INBOX: &str = "dropped";
const KEPT_FOR: Duration = Duration::from_secs(30 * 24 * 60 * 60);

struct Inbox(PathBuf);

impl Global for Inbox {}

struct Clipboard(String);

impl Global for Clipboard {}

pub(crate) enum Pasted {
    Files(Vec<PathBuf>),
    Picture(Came),
}

pub(crate) fn wakes_the_pointer(
    moved: &DragMoveEvent<ExternalPaths>,
    window: &mut Window,
    cx: &mut App,
) {
    if !window.last_input_was_keyboard() {
        return;
    }
    let moved = moved.event.clone();
    window.defer(cx, move |window, cx| {
        window.dispatch_event(PlatformInput::MouseMove(moved), cx);
    });
}

pub fn install(home: Option<&Path>, window: &Window, cx: &mut App) {
    if let Some(home) = home {
        let inbox = home.join(INBOX);
        cx.set_global(Inbox(inbox.clone()));
        cx.background_spawn(async move { sweep(&inbox, SystemTime::now()) })
            .detach();
    }
    #[cfg(target_os = "macos")]
    if let Err(reason) = native::install(window, cx) {
        tracing::info!(%reason, "only files can be dropped into this window");
    } else if let Some(name) = offscreen::pasteboard(board::general) {
        paste_from(name, cx);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = window;
}

pub(crate) fn takes(anything: bool) {
    #[cfg(target_os = "macos")]
    native::takes(anything);
    #[cfg(not(target_os = "macos"))]
    let _ = anything;
}

pub fn paste_from(name: String, cx: &mut App) {
    cx.set_global(Clipboard(name));
}

fn picture_alone(cx: &App) -> Option<Board> {
    #[cfg(target_os = "macos")]
    return cx
        .try_global::<Clipboard>()
        .and_then(|Clipboard(name)| board::with_only_a_picture(name, fresh_folder(cx)));
    #[cfg(not(target_os = "macos"))]
    {
        let _ = cx;
        None
    }
}

pub(crate) fn is_guarded(cx: &App) -> bool {
    #[cfg(target_os = "macos")]
    return cx
        .try_global::<Clipboard>()
        .is_some_and(|Clipboard(name)| board::is_guarded(name));
    #[cfg(not(target_os = "macos"))]
    {
        let _ = cx;
        false
    }
}

pub(crate) fn told_why(why: Failed, cx: &App) -> Failed {
    match why {
        Failed::Silent | Failed::NotCome if is_guarded(cx) => Failed::Forbidden,
        why => why,
    }
}

pub fn words_to_paste(cx: &App) -> Option<String> {
    match picture_alone(cx) {
        Some(_) => None,
        None => cx.read_from_clipboard()?.text(),
    }
}

pub(crate) fn to_paste(cx: &App) -> Option<Pasted> {
    match picture_alone(cx) {
        Some(board) => Some(Pasted::Picture(Came::OnBoard(board))),
        None => pasted(cx.read_from_clipboard()?, cx),
    }
}

pub(crate) fn still_there(folder: &Path) -> Option<Board> {
    #[cfg(target_os = "macos")]
    return native::still_there(folder);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = folder;
        None
    }
}

pub(crate) fn fresh_folder(cx: &App) -> PathBuf {
    let inbox = match cx.try_global::<Inbox>() {
        Some(Inbox(inbox)) => inbox.clone(),
        None => std::env::temp_dir().join(INBOX),
    };
    folder_in(&inbox)
}

fn folder_in(inbox: &Path) -> PathBuf {
    inbox.join(Uuid::now_v7().simple().to_string())
}

fn pasted(clipboard: ClipboardItem, cx: &App) -> Option<Pasted> {
    let mut picture = None;
    let mut files = Vec::new();
    for entry in clipboard.into_entries() {
        match entry {
            ClipboardEntry::ExternalPaths(paths) => files.extend_from_slice(paths.paths()),
            ClipboardEntry::Image(image) => picture = picture.or(Some(image)),
            ClipboardEntry::String(text) if !text.text().trim().is_empty() && files.is_empty() => {
                return None;
            }
            ClipboardEntry::String(_) => {}
        }
    }
    if !files.is_empty() {
        return Some(Pasted::Files(files));
    }
    let picture = picture?;
    let kind = match picture.format {
        ImageFormat::Png => "png",
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Webp => "webp",
        ImageFormat::Gif => "gif",
        ImageFormat::Bmp => "bmp",
        ImageFormat::Tiff => "tiff",
        _ => return None,
    };
    Some(Pasted::Picture(Came::Picture {
        folder: fresh_folder(cx),
        kind,
        bytes: picture.bytes,
    }))
}

fn sweep(inbox: &Path, now: SystemTime) {
    let Ok(folders) = std::fs::read_dir(inbox) else {
        return;
    };
    for folder in folders.flatten() {
        let is_old = folder
            .metadata()
            .and_then(|known| known.modified())
            .is_ok_and(|since| now.duration_since(since).is_ok_and(|age| age > KEPT_FOR));
        if is_old && Uuid::try_parse(&folder.file_name().to_string_lossy()).is_ok() {
            std::fs::remove_dir_all(folder.path()).ok();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_old_folders_of_dropped_pictures_are_swept() {
        let home = tempfile::tempdir().unwrap();
        let ours = folder_in(home.path());
        let theirs = home.path().join("holiday");
        for folder in [&ours, &theirs] {
            std::fs::create_dir_all(folder).unwrap();
            std::fs::write(folder.join("photo.png"), "png").unwrap();
        }
        sweep(home.path(), SystemTime::now());
        assert!(ours.exists());
        sweep(home.path(), SystemTime::now() + KEPT_FOR * 2);
        assert!(!ours.exists());
        assert!(theirs.exists());
    }
}
