use ade_voice::{Pack, TINYASR_GIT, WEIGHTS_REV, pack_for};

#[test]
fn russian_and_english_share_one_pack_kazakh_has_its_own() {
    assert_eq!(pack_for("en"), Pack::EnRuUk);
    assert_eq!(pack_for("ru"), Pack::EnRuUk);
    assert_eq!(pack_for("uk"), Pack::EnRuUk);
    assert_eq!(pack_for("kk"), Pack::KkKy);
    assert_eq!(pack_for("kk-KZ"), Pack::KkKy);
}

#[test]
fn the_pinned_tinyasr_and_weights_are_named() {
    assert_eq!(TINYASR_GIT.len(), 40);
    assert_eq!(WEIGHTS_REV.len(), 40);
    assert!(Pack::EnRuUk.parts()[0].sha256.len() == 64);
    assert!(Pack::KkKy.parts()[0].sha256.len() == 64);
}
