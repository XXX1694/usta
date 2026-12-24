use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::mem;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::sync::OnceLock;

use block2::RcBlock;
use gpui_kit::{
    AnyWindowHandle, App, AsyncApp, ExternalPaths, FileDropEvent, PlatformInput, Window,
};
use objc2::exception::catch;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, Imp, Sel};
use objc2::{ClassType, msg_send, sel};
use objc2_app_kit::{NSFilePromiseReceiver, NSPasteboard};
use objc2_foundation::{NSArray, NSDictionary, NSError, NSOperationQueue, NSString, NSURL};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tokio::sync::mpsc::UnboundedSender;

use super::arrival::{self, Came};
use super::fresh_folder;

const FILES: &str = "NSFilenamesPboardType";
const PICTURES: [(&str, &str); 7] = [
    ("public.png", "png"),
    ("public.jpeg", "jpg"),
    ("com.compuserve.gif", "gif"),
    ("org.webmproject.webp", "webp"),
    ("public.heic", "heic"),
    ("public.avif", "avif"),
    ("public.tiff", "tiff"),
];
const REFUSED: usize = 0;
const MOST_HELD: usize = 16;

type Moves = extern "C" fn(&AnyObject, Sel, *mut AnyObject) -> usize;
type Drops = extern "C" fn(&AnyObject, Sel, *mut AnyObject) -> Bool;

struct Usual {
    enters: Moves,
    moves: Moves,
    drops: Drops,
}

static USUAL: OnceLock<Usual> = OnceLock::new();

#[derive(Clone, Copy, PartialEq, Eq)]
enum Load {
    Files,
    Gift,
    Strange,
}

struct Watched {
    window: *const AnyObject,
    handle: AnyWindowHandle,
    app: AsyncApp,
}

struct Left {
    folder: PathBuf,
    board: Retained<NSPasteboard>,
    written: isize,
}

struct Held {
    _receivers: Vec<Retained<NSFilePromiseReceiver>>,
    _queue: Retained<NSOperationQueue>,
}

thread_local! {
    static WATCHED: RefCell<Option<Watched>> = const { RefCell::new(None) };
    static LOAD: Cell<Load> = const { Cell::new(Load::Strange) };
    static TAKES: Cell<bool> = const { Cell::new(false) };
    static LEFT: RefCell<Option<Left>> = const { RefCell::new(None) };
    static NEXT: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static HELD: RefCell<VecDeque<Held>> = const { RefCell::new(VecDeque::new()) };
}

pub(super) fn takes(anything: bool) {
    TAKES.set(anything);
}

pub(super) fn install(window: &Window, cx: &App) -> Result<(), String> {
    let native = native_window(window)?;
    hook(&native)?;
    let types = every_type();
    let types: Vec<&NSString> = types.iter().map(|kind| &**kind).collect();
    let types = NSArray::from_slice(&types);
    let () = unsafe { msg_send![&*native, registerForDraggedTypes: &*types] };
    WATCHED.set(Some(Watched {
        window: Retained::as_ptr(&native),
        handle: window.window_handle(),
        app: cx.to_async(),
    }));
    Ok(())
}

fn native_window(window: &Window) -> Result<Retained<AnyObject>, String> {
    let handle = HasWindowHandle::window_handle(window).map_err(|error| error.to_string())?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return Err("the window is not of AppKit".to_owned());
    };
    let view: NonNull<AnyObject> = handle.ns_view.cast::<c_void>().cast();
    let found: Option<Retained<AnyObject>> = unsafe { msg_send![view.as_ref(), window] };
    found.ok_or_else(|| "the view stands in no window".to_owned())
}

fn hook(window: &AnyObject) -> Result<(), String> {
    if USUAL.get().is_some() {
        return Ok(());
    }
    let class = window.class();
    let method = |name: Sel| {
        let found = class.instance_method(name);
        found.ok_or_else(|| format!("the window does not answer {name}"))
    };
    let enters = method(sel!(draggingEntered:))?;
    let moves = method(sel!(draggingUpdated:))?;
    let drops = method(sel!(performDragOperation:))?;
    let usual = unsafe {
        Usual {
            enters: mem::transmute::<Imp, Moves>(enters.implementation()),
            moves: mem::transmute::<Imp, Moves>(moves.implementation()),
            drops: mem::transmute::<Imp, Drops>(drops.implementation()),
        }
    };
    if USUAL.set(usual).is_ok() {
        unsafe {
            enters.set_implementation(mem::transmute::<Moves, Imp>(entered));
            moves.set_implementation(mem::transmute::<Moves, Imp>(moved));
            drops.set_implementation(mem::transmute::<Drops, Imp>(dropped));
        }
    }
    Ok(())
}

fn every_type() -> Vec<Retained<NSString>> {
    let promised = NSFilePromiseReceiver::readableDraggedTypes();
    let pictures = PICTURES.iter().map(|(kind, _)| NSString::from_str(kind));
    promised
        .iter()
        .chain([NSString::from_str(FILES)])
        .chain(pictures)
        .collect()
}

fn holds(board: &NSPasteboard, kinds: &[&NSString]) -> bool {
    let kinds = NSArray::from_slice(kinds);
    board.availableTypeFromArray(&kinds).is_some()
}

fn load_of(board: &NSPasteboard) -> Load {
    if holds(board, &[&NSString::from_str(FILES)]) {
        return Load::Files;
    }
    let types = every_type();
    let types: Vec<&NSString> = types.iter().map(|kind| &**kind).collect();
    match holds(board, &types) {
        true => Load::Gift,
        false => Load::Strange,
    }
}

fn board_of(info: *mut AnyObject) -> Option<Retained<NSPasteboard>> {
    let info = unsafe { info.as_ref() }?;
    unsafe { msg_send![info, draggingPasteboard] }
}

fn is_watched(window: &AnyObject) -> bool {
    WATCHED.with_borrow(|watched| {
        let watched = watched.as_ref();
        watched.is_some_and(|watched| std::ptr::eq(watched.window, window))
    })
}

fn next_folder(cx: &App) -> PathBuf {
    NEXT.with_borrow_mut(|next| {
        next.get_or_insert_with(|| {
            let folder = fresh_folder(cx);
            let made = folder.clone();
            cx.background_executor()
                .spawn(async move { std::fs::create_dir_all(made) })
                .detach();
            folder
        })
        .clone()
    })
}

fn announce() -> bool {
    let known = WATCHED.with_borrow(|watched| {
        let watched = watched.as_ref()?;
        Some((watched.handle, watched.app.clone()))
    });
    let Some((handle, mut app)) = known else {
        return false;
    };
    let told = handle.update(&mut app, |_, window, cx| {
        let folder = next_folder(cx);
        arrival::offer(folder.clone());
        let entered = FileDropEvent::Entered {
            position: window.mouse_position(),
            paths: ExternalPaths(vec![folder].into()),
        };
        window.dispatch_event(PlatformInput::FileDrop(entered), cx);
    });
    told.is_ok()
}

extern "C" fn entered(this: &AnyObject, name: Sel, info: *mut AnyObject) -> usize {
    let Some(usual) = USUAL.get() else {
        return REFUSED;
    };
    if !is_watched(this) {
        return (usual.enters)(this, name, info);
    }
    let load = board_of(info).map_or(Load::Strange, |board| load_of(&board));
    LOAD.set(load);
    match load {
        Load::Files => (usual.enters)(this, name, info),
        Load::Gift if TAKES.get() && announce() => {
            (usual.moves)(this, sel!(draggingUpdated:), info)
        }
        Load::Gift | Load::Strange => {
            LOAD.set(Load::Strange);
            REFUSED
        }
    }
}

extern "C" fn moved(this: &AnyObject, name: Sel, info: *mut AnyObject) -> usize {
    match USUAL.get() {
        Some(_) if is_watched(this) && LOAD.get() == Load::Strange => REFUSED,
        Some(usual) => (usual.moves)(this, name, info),
        None => REFUSED,
    }
}

extern "C" fn dropped(this: &AnyObject, name: Sel, info: *mut AnyObject) -> Bool {
    let Some(usual) = USUAL.get() else {
        return Bool::NO;
    };
    let is_gift = is_watched(this) && LOAD.get() == Load::Gift;
    if is_watched(this) && LOAD.get() == Load::Strange {
        return Bool::NO;
    }
    let done = (usual.drops)(this, name, info);
    if !is_gift {
        return done;
    }
    let Some(((folder, sender), board)) = arrival::taken().zip(board_of(info)) else {
        return Bool::NO;
    };
    NEXT.take();
    receive(&board, &folder, &sender);
    Bool::YES
}

fn receive(board: &Retained<NSPasteboard>, folder: &Path, sender: &UnboundedSender<Came>) {
    LEFT.set(Some(Left {
        folder: folder.to_path_buf(),
        board: board.clone(),
        written: board.changeCount(),
    }));
    let asked = catch(AssertUnwindSafe(|| ask_for_files(board, folder, sender)));
    let count = asked.unwrap_or_else(|error| {
        tracing::warn!(?error, "a promised file was refused");
        0
    });
    if count == 0 {
        sender
            .send(picture_on(board, folder).unwrap_or(Came::Nothing))
            .ok();
    }
}

fn ask_for_files(board: &NSPasteboard, folder: &Path, sender: &UnboundedSender<Came>) -> usize {
    let kinds = NSArray::from_slice(&[NSFilePromiseReceiver::class()]);
    let found = unsafe { board.readObjectsForClasses_options(&kinds, None) };
    let promised: Vec<Retained<NSFilePromiseReceiver>> = found
        .into_iter()
        .flat_map(|found| found.to_vec())
        .filter_map(|found| found.downcast::<NSFilePromiseReceiver>().ok())
        .collect();
    let count = promised.len();
    if count > 0 {
        sender.send(Came::Promised(count)).ok();
    }
    let queue = NSOperationQueue::new();
    let target = NSURL::fileURLWithPath(&NSString::from_str(&folder.to_string_lossy()));
    for receiver in &promised {
        let sender = sender.clone();
        let reader = RcBlock::new(move |file: NonNull<NSURL>, error: *mut NSError| {
            let came = match unsafe { (file.as_ref().path(), error.as_ref()) } {
                (Some(path), None) => Came::File(PathBuf::from(path.to_string())),
                (_, error) => {
                    tracing::info!(?error, "a promised file did not come");
                    Came::Nothing
                }
            };
            sender.send(came).ok();
        });
        unsafe {
            receiver.receivePromisedFilesAtDestination_options_operationQueue_reader(
                &target,
                &NSDictionary::new(),
                &queue,
                &reader,
            );
        }
    }
    HELD.with_borrow_mut(|held| {
        held.push_back(Held {
            _receivers: promised,
            _queue: queue,
        });
        while held.len() > MOST_HELD {
            held.pop_front();
        }
    });
    count
}

fn picture_on(board: &NSPasteboard, folder: &Path) -> Option<Came> {
    let read = catch(AssertUnwindSafe(|| read_a_picture(board, folder)));
    read.unwrap_or_else(|error| {
        tracing::warn!(?error, "the pasteboard gave no picture");
        None
    })
}

fn read_a_picture(board: &NSPasteboard, folder: &Path) -> Option<Came> {
    PICTURES.iter().find_map(|(name, kind)| {
        let bytes = board.dataForType(&NSString::from_str(name))?.to_vec();
        (!bytes.is_empty()).then(|| Came::Picture {
            folder: folder.to_path_buf(),
            kind,
            bytes,
        })
    })
}

pub(super) fn still_there(folder: &Path) -> Option<Came> {
    let left = LEFT.with_borrow_mut(|left| left.take_if(|left| left.folder == folder))?;
    (left.board.changeCount() == left.written)
        .then(|| picture_on(&left.board, folder))
        .flatten()
}
