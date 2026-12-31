use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use ade_voice::{Door, Fail, Hearing, Lang, Listening, Pack, SayFail, Told};

use crate::support::{Yard, models_home, pcm};

const A_PIECE: usize = 1_600;
const LONG_ENOUGH: Duration = Duration::from_secs(120);

fn installs(door: &Door, pack: Pack, models: &Path) {
    let folder = pack.folder(door.folder());
    fs::create_dir_all(&folder).unwrap();
    for part in pack.parts() {
        let name = match (pack, part.local) {
            (Pack::EnRuUk, "asr.tzf") => "en-ru-uk.tzf",
            (Pack::KkKy, "asr.tzf") => "kk-ky.tzf",
            (_, name) => name,
        };
        fs::copy(models.join(name), folder.join(part.local)).unwrap();
    }
    fs::write(pack.mark(door.folder()), b"test").unwrap();
}

fn a_door(yard: &Yard, packs: &[Pack]) -> Door {
    let models = models_home().expect("USTA_VOICE_MODELS or /tmp/tinyasr-models");
    let door = Door::new(yard.path());
    for pack in packs {
        installs(&door, *pack, &models);
    }
    door
}

fn waits(listening: &Listening, mut until: impl FnMut(&Told) -> bool) -> Told {
    let since = Instant::now();
    loop {
        let told = listening.told();
        if until(&told) {
            return told;
        }
        assert!(since.elapsed() < LONG_ENOUGH, "{told:?}");
        thread::sleep(Duration::from_millis(5));
    }
}

fn hears(door: &Door, sounds: &[&str], first: Lang) -> Told {
    let (mouth, hearing) = Hearing::of_a_mouth();
    let listening = door.follows(hearing, first);
    for sound in sounds {
        for piece in pcm(sound).chunks(A_PIECE) {
            mouth.says(piece);
        }
        mouth.says(&[0.0; 32_000]);
    }
    drop(mouth);
    waits(&listening, |told| told.over.is_some())
}

#[test]
#[ignore = "needs TinyASR model files; set USTA_VOICE_MODELS or use /tmp/tinyasr-models"]
fn words_stand_there_while_the_person_still_speaks() {
    let yard = Yard::new();
    let door = a_door(&yard, &[Pack::EnRuUk, Pack::Ear]);
    let (mouth, hearing) = Hearing::of_a_mouth();
    let listening = door.follows(hearing, Lang::Russian);
    let sound = pcm("ru_fleurs.pcm.gz");
    let (first, rest) = sound.split_at(sound.len() * 2 / 3);
    for piece in first.chunks(A_PIECE) {
        mouth.says(piece);
    }
    let early = waits(&listening, |told| !told.text.is_empty());
    assert!(early.over.is_none(), "nobody has stopped it");
    assert!(early.text.to_lowercase().contains("это"), "{early:?}");
    for piece in rest.chunks(A_PIECE) {
        mouth.says(piece);
    }
    listening.stops();
    let whole = waits(&listening, |told| told.over.is_some());
    assert_eq!(whole.over, Some(Ok(())));
    assert!(whole.text.to_lowercase().contains("год"), "{whole:?}");
}

#[test]
#[ignore = "needs TinyASR model files; set USTA_VOICE_MODELS or use /tmp/tinyasr-models"]
fn the_language_is_heard_whatever_the_window_speaks() {
    let yard = Yard::new();
    let door = a_door(&yard, &[Pack::EnRuUk, Pack::KkKy, Pack::Ear]);
    for first in Lang::ALL {
        let russian = hears(&door, &["ru_fleurs.pcm.gz"], first);
        assert_eq!(russian.lang, Lang::Russian, "{russian:?}");
        assert!(russian.text.to_lowercase().contains("год"), "{russian:?}");
        let kazakh = hears(&door, &["kk_fleurs.pcm.gz"], first);
        assert_eq!(kazakh.lang, Lang::Kazakh, "{kazakh:?}");
        assert!(kazakh.text.to_lowercase().contains("айтты"), "{kazakh:?}");
    }
}

#[test]
#[ignore = "needs TinyASR model files; set USTA_VOICE_MODELS or use /tmp/tinyasr-models"]
fn after_a_pause_the_next_sentence_may_be_in_another_language() {
    let yard = Yard::new();
    let door = a_door(&yard, &[Pack::EnRuUk, Pack::KkKy, Pack::Ear]);
    let sounds = ["ru_fleurs.pcm.gz", "kk_fleurs.pcm.gz"];
    let told = hears(&door, &sounds, Lang::English);
    let text = told.text.to_lowercase();
    let russian = text.find("год");
    let kazakh = text.find("айтты");
    assert!(russian.is_some() && russian < kazakh, "{told:?}");
}

#[test]
#[ignore = "needs TinyASR model files; set USTA_VOICE_MODELS or use /tmp/tinyasr-models"]
fn without_the_ear_the_language_of_the_window_is_heard() {
    let yard = Yard::new();
    let door = a_door(&yard, &[Pack::EnRuUk]);
    let told = hears(&door, &["ru_fleurs.pcm.gz"], Lang::Russian);
    assert_eq!((told.lang, told.over), (Lang::Russian, Some(Ok(()))));
    assert!(told.text.to_lowercase().contains("год"), "{told:?}");
}

#[test]
#[ignore = "needs TinyASR model files; set USTA_VOICE_MODELS or use /tmp/tinyasr-models"]
fn a_language_that_cannot_be_downloaded_leaves_the_one_that_is_here() {
    let yard = Yard::new();
    let web = ade_voice::Web::at("https://127.0.0.1:1/", "dead");
    a_door(&yard, &[Pack::EnRuUk, Pack::Ear]);
    let door = Door::with_web(yard.path(), web);
    let told = hears(&door, &["kk_fleurs.pcm.gz"], Lang::Russian);
    assert_eq!(told.over, Some(Ok(())), "{told:?}");
    assert_eq!(told.lang, Lang::Russian);
    assert!(!told.text.is_empty());
}

#[test]
fn without_a_pack_nothing_is_heard() {
    let yard = Yard::new();
    let door = Door::new(yard.path());
    let told = hears(&door, &["ru_fleurs.pcm.gz"], Lang::Russian);
    assert_eq!(told.over, Some(Err(Fail::Say(SayFail::NoPack))));
}

#[test]
fn a_pack_that_cannot_be_read_is_named() {
    let yard = Yard::new();
    let door = Door::new(yard.path());
    let folder = Pack::EnRuUk.folder(door.folder());
    fs::create_dir_all(&folder).unwrap();
    for part in Pack::EnRuUk.parts() {
        fs::write(folder.join(part.local), b"nothing").unwrap();
    }
    fs::write(Pack::EnRuUk.mark(door.folder()), b"test").unwrap();
    let told = hears(&door, &["ru_fleurs.pcm.gz"], Lang::English);
    let fail = Fail::Say(SayFail::BadPack(Pack::EnRuUk));
    assert_eq!(told.over, Some(Err(fail)));
    door.forgets(Pack::EnRuUk);
    assert!(!door.has(Pack::EnRuUk));
}
