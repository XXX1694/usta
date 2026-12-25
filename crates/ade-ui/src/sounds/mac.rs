use std::cell::RefCell;

use objc2::AnyThread as _;
use objc2::rc::Retained;
use objc2_app_kit::NSSound;
use objc2_foundation::{NSData, NSString};
use objc2_user_notifications::{
    UNMutableNotificationContent, UNNotificationRequest, UNNotificationSound,
    UNUserNotificationCenter,
};

use super::{Person, Sound};
use crate::demo;

const NAMED: &str = "usta-sound";

thread_local! {
    static SOUNDING: RefCell<Option<Retained<NSSound>>> = const { RefCell::new(None) };
}

pub(super) fn play(sound: Sound, person: Person) {
    match person {
        Person::Here => here(sound),
        Person::Away => through_macos(sound),
    }
}

fn here(sound: Sound) {
    let data = NSData::with_bytes(&sound.wav());
    let Some(sound) = NSSound::initWithData(NSSound::alloc(), &data) else {
        return;
    };
    sound.play();
    SOUNDING.set(Some(sound));
}

fn through_macos(sound: Sound) {
    let program = std::env::current_exe().ok();
    if program
        .and_then(|program| demo::bundle_of(&program))
        .is_none()
    {
        return;
    }
    let content = UNMutableNotificationContent::new();
    let named = UNNotificationSound::soundNamed(&NSString::from_str(sound.file()));
    content.setSound(Some(&named));
    let name = NSString::from_str(NAMED);
    let request =
        UNNotificationRequest::requestWithIdentifier_content_trigger(&name, &content, None);
    UNUserNotificationCenter::currentNotificationCenter()
        .addNotificationRequest_withCompletionHandler(&request, None);
}
