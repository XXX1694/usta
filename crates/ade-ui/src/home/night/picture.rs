use ade_draw::card::{self, Card, Count, Dress};
use ade_words as say;
use gpui_kit::{App, AppContext as _, ClipboardItem, Entity, Image, ImageFormat, Window};

use super::super::away::Away;
use super::super::summary::{over, when};
use crate::berkut;
use crate::cockpit::Cockpit;
use crate::drawing::{FONT, png, written};
use crate::look;
use crate::queue::morning::{Night, When};
use crate::toasts::{self, Toast};

const COPIED_KEY: &str = "picture-copied";
const NAME: &str = "Usta";
const HOME: &str = env!("CARGO_PKG_REPOSITORY");
const SCHEME: &str = "https://";
const DOWNLOAD: &str = "/releases/latest";
const MINUTE: u64 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Numbers {
    pub(crate) done: usize,
    pub(crate) all: usize,
    pub(crate) checked: usize,
    pub(crate) seconds: u64,
    pub(crate) is_of_a_night: bool,
}

pub(crate) fn numbers(cockpit: &Cockpit) -> Option<Numbers> {
    let away = Away::told_whole(cockpit);
    let queued = cockpit.state().queue();
    let tasks = over(cockpit, &away);
    let night = Night::counted(tasks, queued, |it| cockpit.changed_since_night(it))?;
    let mornings = over(cockpit, &away).filter_map(|task| queued.morning(task.id));
    let seconds = mornings.map(|morning| morning.cost.seconds).sum();
    (night.done > 0).then(|| Numbers {
        done: night.done,
        all: night.all(),
        checked: night.checked,
        seconds,
        is_of_a_night: when(cockpit, &away) == When::Overnight,
    })
}

fn lasted(seconds: u64) -> String {
    let minutes = seconds.div_ceil(MINUTE);
    match (minutes / MINUTE, minutes % MINUTE) {
        (0, minutes) => say::units::whole_minutes(minutes),
        (hours, 0) => say::units::whole_hours(hours),
        (hours, minutes) => say::units::whole_hours_and_minutes(hours, minutes),
    }
}

pub(crate) fn card(numbers: Numbers) -> Card {
    let count = |figure: String, says: String| Count { figure, says };
    let done = match numbers.all > numbers.done {
        true => format!("{} / {}", numbers.done, numbers.all),
        false => numbers.done.to_string(),
    };
    let checked = numbers.checked.to_string();
    let mut counts = vec![
        count(done, say::night::card_done(numbers.done)),
        count(checked, say::night::card_checked(numbers.checked)),
    ];
    if numbers.seconds > 0 {
        let worked = say::night::card_worked().to_owned();
        counts.push(count(lasted(numbers.seconds), worked));
    }
    let title = match numbers.is_of_a_night {
        true => say::night::card_night(),
        false => say::night::card_queue(),
    };
    let page = HOME.strip_prefix(SCHEME).unwrap_or(HOME);
    Card {
        name: NAME.to_owned(),
        title: title.to_owned(),
        counts,
        link: format!("{page}{DOWNLOAD}"),
    }
}

pub(crate) fn svg(numbers: Numbers) -> String {
    let look = look::usual();
    let mark = berkut::written();
    let inks = [
        look.ground.page,
        look.ink.text,
        look.ink.quiet,
        look.accent.mark,
        look.line.hair,
    ];
    let [ground, text, quiet, accent, hairline] = inks.map(written);
    let dress = Dress {
        ground: &ground,
        text: &text,
        quiet: &quiet,
        accent: &accent,
        hairline: &hairline,
        font: FONT,
        mark: &mark,
        mark_field: berkut::FIELD,
    };
    card::svg(&card(numbers), &dress)
}

pub(crate) fn is_there(cockpit: &Cockpit) -> bool {
    numbers(cockpit).is_some()
}

pub(crate) fn copy(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let Some(numbers) = numbers(cockpit.read(cx)) else {
        let none = Toast::info(say::home::no_picture()).key(COPIED_KEY);
        return toasts::push(none, window, cx);
    };
    let text = svg(numbers);
    let renderer = cx.svg_renderer();
    let drawn = cx.background_spawn(async move { png(&text, 1.0, &renderer) });
    window
        .spawn(cx, async move |cx| {
            let drawn = drawn.await;
            let _ = cx.update(|window, cx| {
                let told = match drawn {
                    Ok(bytes) => {
                        let image = Image::from_bytes(ImageFormat::Png, bytes);
                        cx.write_to_clipboard(ClipboardItem::new_image(&image));
                        Toast::info(say::home::picture_copied())
                    }
                    Err(error) => {
                        Toast::error(error.to_string()).title(say::home::picture_was_not_copied())
                    }
                };
                toasts::push(told.key(COPIED_KEY), window, cx);
            });
        })
        .detach();
}
