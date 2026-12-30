use std::fs;
use std::path::Path;

use ade_voice::{Door, Pack};

use crate::support::{Yard, models_home, pcm};

fn install_pack(door: &Door, pack: Pack, models: &Path) {
    let folder = pack.folder(door.folder());
    fs::create_dir_all(&folder).unwrap();
    let asr_src = match pack {
        Pack::EnRuUk => models.join("en-ru-uk.tzf"),
        Pack::KkKy => models.join("kk-ky.tzf"),
    };
    let vad_src = models.join("silero_vad.onnx");
    assert!(asr_src.is_file(), "missing {}", asr_src.display());
    assert!(vad_src.is_file(), "missing {}", vad_src.display());
    fs::copy(&asr_src, pack.asr(door.folder())).unwrap();
    fs::copy(&vad_src, pack.vad(door.folder())).unwrap();
    fs::write(pack.mark(door.folder()), b"test").unwrap();
}

#[test]
#[ignore = "needs TinyASR model files; set USTA_VOICE_MODELS or use /tmp/tinyasr-models"]
fn a_russian_recording_becomes_text() {
    let models = models_home().expect("USTA_VOICE_MODELS or /tmp/tinyasr-models");
    let yard = Yard::new();
    let door = Door::new(yard.path());
    install_pack(&door, Pack::EnRuUk, &models);
    let text = door
        .recognize(Pack::EnRuUk, "ru", &pcm("ru_fleurs.pcm.gz"))
        .unwrap();
    println!("ru: {text}");
    let lower = text.to_lowercase();
    assert!(lower.contains("это") || lower.contains("пятый"), "{text}");
    assert!(lower.contains("год"), "{text}");
}

#[test]
#[ignore = "needs TinyASR model files; set USTA_VOICE_MODELS or use /tmp/tinyasr-models"]
fn a_kazakh_recording_becomes_text() {
    let models = models_home().expect("USTA_VOICE_MODELS or /tmp/tinyasr-models");
    let yard = Yard::new();
    let door = Door::new(yard.path());
    install_pack(&door, Pack::KkKy, &models);
    let text = door
        .recognize(Pack::KkKy, "kk", &pcm("kk_fleurs.pcm.gz"))
        .unwrap();
    println!("kk: {text}");
    let lower = text.to_lowercase();
    assert!(
        lower.contains("полиция") || lower.contains("полици"),
        "{text}"
    );
    assert!(lower.contains("айтты"), "{text}");
}

#[test]
fn without_a_pack_recognition_refuses() {
    let yard = Yard::new();
    let door = Door::new(yard.path());
    let fail = door
        .recognize(Pack::EnRuUk, "ru", &[0.0; 1600])
        .unwrap_err();
    assert_eq!(fail.to_string(), "the voice pack is not downloaded");
}
