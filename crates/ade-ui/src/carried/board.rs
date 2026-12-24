use std::panic::AssertUnwindSafe;
use std::path::PathBuf;

use objc2::exception::catch;
use objc2::rc::Retained;
use objc2::{msg_send, sel};
use objc2_app_kit::{NSPasteboard, NSPasteboardAccessBehavior, NSPasteboardNameGeneral};
use objc2_foundation::{NSArray, NSObjectProtocol as _, NSString};

use super::Board;

pub(super) const FILES: &str = "NSFilenamesPboardType";
pub(super) const PICTURES: [(&str, &str); 8] = [
    ("public.png", "png"),
    ("public.jpeg", "jpg"),
    ("com.compuserve.gif", "gif"),
    ("org.webmproject.webp", "webp"),
    ("public.heic", "heic"),
    ("public.avif", "avif"),
    ("public.tiff", "tiff"),
    ("com.microsoft.bmp", "bmp"),
];
const WORDS: &str = "public.utf8-plain-text";

pub(super) fn holds(board: &NSPasteboard, kinds: &[&str]) -> bool {
    let kinds: Vec<Retained<NSString>> =
        kinds.iter().map(|kind| NSString::from_str(kind)).collect();
    let kinds = NSArray::from_retained_slice(&kinds);
    board.availableTypeFromArray(&kinds).is_some()
}

pub(super) fn holds_a_picture(board: &NSPasteboard) -> bool {
    holds(board, &PICTURES.map(|(kind, _)| kind))
}

pub(super) fn general() -> String {
    unsafe { NSPasteboardNameGeneral }.to_string()
}

pub(super) fn with_only_a_picture(name: &str, folder: PathBuf) -> Option<Board> {
    let board = NSPasteboard::pasteboardWithName(&NSString::from_str(name));
    let is_one = !holds(&board, &[FILES, WORDS]) && holds_a_picture(&board);
    is_one.then(|| told_of(&board, folder))
}

pub(super) fn told_of(board: &NSPasteboard, folder: PathBuf) -> Board {
    Board {
        name: board.name().to_string(),
        written: board.changeCount(),
        folder,
    }
}

pub(super) fn is_guarded(name: &str) -> bool {
    let board = NSPasteboard::pasteboardWithName(&NSString::from_str(name));
    if !board.respondsToSelector(sel!(accessBehavior)) {
        return false;
    }
    let stands: NSPasteboardAccessBehavior = unsafe { msg_send![&board, accessBehavior] };
    stands == NSPasteboardAccessBehavior::Ask || stands == NSPasteboardAccessBehavior::AlwaysDeny
}

pub(super) fn picture_on(board: &Board) -> Option<(&'static str, Vec<u8>)> {
    let read = catch(AssertUnwindSafe(|| {
        let native = NSPasteboard::pasteboardWithName(&NSString::from_str(&board.name));
        if native.changeCount() != board.written {
            return None;
        }
        PICTURES.iter().find_map(|(name, kind)| {
            let bytes = native.dataForType(&NSString::from_str(name))?.to_vec();
            (!bytes.is_empty()).then_some((*kind, bytes))
        })
    }));
    read.unwrap_or_default()
}
