use ade_voice::{HearFail, Hearing};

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
fn recorded_pcm_can_stand_in_for_the_microphone() {
    let pcm = vec![0.1_f32; 1600];
    let hearing = Hearing::from_pcm(pcm.clone());
    let taken = hearing.take().unwrap();
    assert_eq!(taken, pcm);
}
