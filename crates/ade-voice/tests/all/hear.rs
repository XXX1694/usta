use std::time::Duration;

use ade_voice::{HearFail, Hearing, Sound};

#[test]
fn without_a_microphone_hearing_fails_with_a_reason() {
    #[cfg(not(target_os = "macos"))]
    {
        let fail = Hearing::open().unwrap_err();
        assert_eq!(fail, HearFail::Unavailable);
        assert!(!fail.to_string().is_empty());
    }
    #[cfg(target_os = "macos")]
    {
        match Hearing::open() {
            Ok(hearing) => drop(hearing),
            Err(fail) => {
                assert!(matches!(
                    fail,
                    HearFail::NoDevice | HearFail::NoPermission | HearFail::Unavailable
                ));
                assert!(!fail.to_string().is_empty());
            }
        }
    }
}

#[test]
fn a_mouth_can_stand_in_for_the_microphone() {
    let (mouth, hearing) = Hearing::of_a_mouth();
    let soon = Duration::from_millis(20);
    assert_eq!(hearing.waits(soon), Ok(Sound::Quiet));
    mouth.says(&[0.1; 800]);
    mouth.says(&[0.2; 800]);
    let Ok(Sound::Came(sound)) = hearing.waits(soon) else {
        panic!("nothing came");
    };
    assert_eq!(sound.len(), 1_600, "all that was said comes");
    drop(mouth);
    assert_eq!(hearing.waits(soon), Ok(Sound::Over));
}
