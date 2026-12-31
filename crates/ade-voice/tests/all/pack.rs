use ade_voice::{Lang, Pack, TINYASR_GIT, WEIGHTS_REV};

#[test]
fn russian_and_english_share_one_pack_kazakh_has_its_own() {
    assert_eq!(Lang::English.pack(), Pack::EnRuUk);
    assert_eq!(Lang::Russian.pack(), Pack::EnRuUk);
    assert_eq!(Lang::Kazakh.pack(), Pack::KkKy);
}

#[test]
fn a_language_is_known_by_its_code() {
    for lang in Lang::ALL {
        assert_eq!(Lang::of_code(lang.code()), Some(lang));
    }
    assert_eq!(Lang::of_code("kk-KZ"), Some(Lang::Kazakh));
    assert_eq!(Lang::of_code("de"), None);
}

#[test]
fn the_pinned_tinyasr_and_weights_are_named() {
    assert_eq!(TINYASR_GIT.len(), 40);
    assert_eq!(WEIGHTS_REV.len(), 40);
    for pack in Pack::ALL {
        assert!(pack.parts().iter().all(|part| part.sha256.len() == 64));
    }
}
