# cursor/voice-tinyasr-slice1-d60d

## Changelog

- Голосовой ввод в поле сессии: зажал F4 или микрофон — слушает, отпустил — текст в поле без отправки. Пакеты TinyASR скачиваются по требованию.

## Progress

- Срез 1 Б-75: крейт `ade-voice` (запись, TinyASR, скачивание с SHA-256), проводка во ввод сессии, слова en/ru/kk, `NSMicrophoneUsageDescription` обновлён в `Info.plist`.
- TinyASR git `c2e03f26442ab2e4b9e14c3919a85eede2f86d84`; веса HF `TelegramMessenger/TinyASR` rev `0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239`.
- Тесты: без микрофона / без сети / отмена / битый пакет; распознавание FLEURS ru/kk (`#[ignore]` + прогон с `/tmp/tinyasr-models`).
- Живой микрофон и `--smoke` с диктовкой — только на Mac владельца.
- Замер на Linux (только TinyASR + `en-ru-uk`): release-тест-бинарь `ade-voice` 3,0 МиБ; `libade_voice.rlib` 479 КиБ; `libtinyasr` ~4,4 МиБ; пик RSS при распознавании FLEURS ru ≈ 101 МиБ (`VmHWM` 103600 KiB). Полный `Usta.dmg` без пакетов — срез 5 / Mac.
- `scripts/check.sh` на Linux: `fmt` ok; полный прогон падает на macOS-only коде (`ade-devices` chrome, `ade-files`/`ade-release` renamex) — то же семейство ошибок, что и на `origin/beta` после починки `disk::free_space` (на beta Linux clippy ещё падает на `useless_conversion` в `ade-core`). Точечно: clippy `ade-core`+`ade-voice`, тесты `ade-voice` / `ade-words voice::` / `ade-ui voice::`.
- macOS CI: полный Mac suite через `super/release-ci-voice-slice1` (`touched.sh` на обычном `super/ci-*` ставит только Linux window); временные ветки удалить после зелёного.
- Bugbot: после отпускания не стартует микрофон; cancel не даёт второй загрузке писать `.part`; `on_mouse_up_out`; sync готовность cpal; unpack через `.tmp`; TOO_MUCH чистит partial; `Door::forget` на BadPack; диктовка привязана к сессии; InfoPlist.strings en/ru/kk.
- CI quick/window: короткий kk `voice::working`, `voice::mic` в aria, убран неиспользуемый `hold_to_talk`, `VOICE_TELLS` в motion, English-on-purpose в ade-voice без «слов» для outside.
- compile (for-the-mac): импорты `HearFail`/`Hearing` в UI-тесте только под `cfg(not(macos))`, иначе unused на aarch64-apple-darwin.
- Bugbot: открытие микрофона в background; cancel сразу показывает отказ, повторный hold после cancel поднимает запись когда загрузка дозакрылась.

- Merged origin/beta (#51/#79): took beta `disk::free_space`/`space()`; voice slice kept.
- Merged origin/beta (#82/#83).
- Bugbot: early release still recognizes; hold waves drop stale mic opens off the UI thread; Fn+F4 allowed; window leave / shell F4 key-up ends hold; resume after Working; continuous resample; stream errors surface a reason; finished `.part` + 416 is not Offline.
- compile (Mac): `cpal::SampleRate` is `u32`, not a tuple — `sample_rate()` without `.0`.
- Feature map: `session/voice` after the module split. Signing test looks for `release create` after `usage/version.sh` asks `gh release view usage`.
- Bugbot: curl resolve/connect/timeout is `FetchFail::Offline`, so the composer shows the no-network reason.

## Design

- Один крейт `ade-voice` для всех будущих полей (срезы 2–4 только подключают дверь).
- Пакеты в `{data}/voice/<pack>/`, не в dmg.
- Клавиша среза 1: F4 (удержание) или кнопка микрофона у ввода.
