use std::cell::RefCell;

use ade_core::time;
use ade_host::Roll;
use anyhow::{Context as _, Result};
use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSCellImagePosition,
    NSImage, NSMenu, NSMenuDelegate, NSMenuItem, NSStatusBar, NSStatusItem,
    NSVariableStatusItemLength,
};
use objc2_foundation::{NSData, NSSize, NSString};
use tokio::sync::mpsc::UnboundedSender;

use super::says::{Line, Press, Says};
use super::unseen::Drawn;

const MARK: &[u8] = include_bytes!("../../../../assets/icon/usta-mark.svg");
const SIDE: f64 = 18.0;
const NAME: &str = "Usta";

pub(super) struct Held {
    tells: UnboundedSender<Press>,
    roll: RefCell<Roll>,
    laid: RefCell<Says>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Held]
    pub(super) struct Hand;

    unsafe impl NSObjectProtocol for Hand {}

    unsafe impl NSApplicationDelegate for Hand {
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn is_asked_to_reopen(&self, _: &NSApplication, _: bool) -> bool {
            let _ = self.ivars().tells.send(Press::Opens(None));
            false
        }
    }

    unsafe impl NSMenuDelegate for Hand {
        #[unsafe(method(menuNeedsUpdate:))]
        fn is_about_to_open(&self, menu: &NSMenu) {
            self.lays_out(menu);
        }
    }

    impl Hand {
        #[unsafe(method(pressed:))]
        fn pressed(&self, item: &NSMenuItem) {
            let at = usize::try_from(item.tag()).ok();
            let press = at.and_then(|at| self.ivars().laid.borrow().press(at).cloned());
            if let Some(press) = press {
                let _ = self.ivars().tells.send(press);
            }
        }
    }
);

impl Hand {
    pub(super) fn new(tells: UnboundedSender<Press>, mtm: MainThreadMarker) -> Retained<Self> {
        let held = Held {
            tells,
            roll: RefCell::default(),
            laid: RefCell::default(),
        };
        let this = Self::alloc(mtm).set_ivars(held);
        unsafe { msg_send![super(this), init] }
    }

    pub(super) fn takes(&self, roll: Roll) -> Says {
        let says = Says::of(&roll, time::now());
        self.ivars().roll.replace(roll);
        says
    }

    fn item_of(&self, at: usize, line: &Line) -> Retained<NSMenuItem> {
        let mtm = self.mtm();
        let Line::Words {
            words,
            is_inner,
            press,
        } = line
        else {
            return NSMenuItem::separatorItem(mtm);
        };
        let action = press.as_ref().map(|_| sel!(pressed:));
        let (words, no_key) = (NSString::from_str(words), NSString::new());
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(mtm.alloc(), &words, action, &no_key)
        };
        let hand: &AnyObject = self;
        unsafe { item.setTarget(Some(hand)) };
        item.setTag(isize::try_from(at).unwrap_or(-1));
        item.setEnabled(press.is_some());
        item.setIndentationLevel(isize::from(*is_inner));
        item
    }

    pub(super) fn lays_out(&self, menu: &NSMenu) {
        let says = Says::of(&self.ivars().roll.borrow(), time::now());
        menu.removeAllItems();
        for (at, line) in says.lines.iter().enumerate() {
            menu.addItem(&self.item_of(at, line));
        }
        self.ivars().laid.replace(says);
    }
}

pub(super) fn menu_of(hand: &Hand) -> Retained<NSMenu> {
    let menu = NSMenu::new(hand.mtm());
    menu.setAutoenablesItems(false);
    menu.setDelegate(Some(ProtocolObject::from_ref(hand)));
    menu
}

pub(super) fn drawn(menu: &NSMenu) -> Vec<(Drawn, Retained<NSMenuItem>)> {
    let items = (0..menu.numberOfItems()).filter_map(|at| menu.itemAtIndex(at));
    let drawn = items.map(|item| {
        let drawn = match item.isSeparatorItem() {
            true => Drawn::Rule,
            false => Drawn::Words {
                words: item.title().to_string(),
                is_inner: item.indentationLevel() > 0,
                is_pressable: item.isEnabled() && item.action().is_some(),
            },
        };
        (drawn, item)
    });
    drawn.collect()
}

pub(super) fn presses(item: &NSMenuItem) {
    let (Some(target), Some(action)) = (item.target(), item.action()) else {
        return;
    };
    let _: *mut AnyObject =
        unsafe { msg_send![&*target, performSelector: action, withObject: item] };
}

pub(super) fn mark() -> Option<Retained<NSImage>> {
    let mark = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(MARK))?;
    mark.setTemplate(true);
    mark.setSize(NSSize::new(SIDE, SIDE));
    mark.setAccessibilityDescription(Some(&NSString::from_str(NAME)));
    Some(mark)
}

struct Lit {
    item: Retained<NSStatusItem>,
    hand: Retained<Hand>,
    has_a_mark: bool,
    _menu: Retained<NSMenu>,
}

thread_local! {
    static LIT: RefCell<Option<Lit>> = const { RefCell::new(None) };
}

impl Lit {
    fn shows(&self, roll: Roll) {
        let says = self.hand.takes(roll);
        self.item.setVisible(!says.is_dark());
        let Some(button) = self.item.button(self.hand.mtm()) else {
            return;
        };
        let count = says.count();
        let (words, place) = match (self.has_a_mark, count.is_empty()) {
            (true, true) => (count, NSCellImagePosition::ImageOnly),
            (true, false) => (count, NSCellImagePosition::ImageLeading),
            (false, _) => (format!("{NAME} {count}"), NSCellImagePosition::NoImage),
        };
        button.setTitle(&NSString::from_str(words.trim_end()));
        button.setImagePosition(place);
        button.setToolTip(Some(&NSString::from_str(&says.tip)));
    }
}

pub(super) fn burns(tells: UnboundedSender<Press>) -> Result<()> {
    let mtm = MainThreadMarker::new().context("the sign of the menu bar needs the main thread")?;
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let hand = Hand::new(tells, mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*hand)));
    let menu = menu_of(&hand);
    let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    item.setVisible(false);
    item.setMenu(Some(&menu));
    let mark = mark();
    if let Some(button) = item.button(mtm) {
        button.setImage(mark.as_deref());
    }
    let lit = Lit {
        item,
        hand,
        has_a_mark: mark.is_some(),
        _menu: menu,
    };
    LIT.with(|kept| kept.replace(Some(lit)));
    app.run();
    Ok(())
}

pub(super) fn shows(roll: Roll) {
    DispatchQueue::main().exec_async(move || {
        LIT.with(|lit| {
            if let Some(lit) = &*lit.borrow() {
                lit.shows(roll);
            }
        });
    });
}

pub(super) fn goes_out() {
    DispatchQueue::main().exec_async(|| {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        if let Some(lit) = LIT.with(RefCell::take) {
            NSStatusBar::systemStatusBar().removeStatusItem(&lit.item);
        }
        NSApplication::sharedApplication(mtm).terminate(None);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appkit_reads_the_mark_as_a_picture_it_may_tint() {
        let mark = mark().expect("the mark is a picture");
        assert!(mark.isValid() && mark.isTemplate());
        assert_eq!(mark.size(), NSSize::new(SIDE, SIDE));
    }
}
