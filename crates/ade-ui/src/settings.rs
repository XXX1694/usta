use ade_core::{Effort, ModelChoice, PermissionMode, Prefs};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, Pixels, ScrollHandle, TestSupportExt, Window, div,
};

use self::chapters::Chapter;
use self::index::Index;
use self::isle::Isle;
use self::line::{Line, Sought};
use self::stepper::Stepper;
use crate::choice::{Hang, Options, choice};
use crate::closed::Part;
use crate::cockpit::Cockpit;
use crate::connections::connections;
use crate::fault::{Notice, Pane};
use crate::home;
use crate::ids;
use crate::page::{self, Aside};
use crate::prefs;
use crate::sounds;
use crate::tokens::{self, Type as _, leaf, space};
use crate::words::Words as _;

pub(crate) mod chapters;
mod counted;
mod fonts;
mod here;
mod history;
mod index;
mod isle;
mod keys;
mod leads;
mod lid;
pub(crate) mod line;
mod looks;
mod menu_bar;
mod phone;
mod projects;
mod saves;
mod small;
mod stepper;
mod themes;
mod trusted;
mod usage;
mod usta;

fn switch(
    id: &'static str,
    name: &'static str,
    on: bool,
    set: impl Fn(&mut Prefs, bool) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .child(
            Switch::new(ElementId::from((ElementId::from(id), "switch")))
                .accessibility_label(name)
                .checked(on)
                .small()
                .on_click(move |wanted: &bool, _, cx| {
                    let wanted = *wanted;
                    prefs::change(cx, |prefs| set(prefs, wanted));
                }),
        )
        .test_support()
}

fn motion_choice(chosen: Option<bool>, cx: &App) -> impl IntoElement {
    let reduced = cx.reduce_motion();
    h_flex()
        .gap(space::S2)
        .when(chosen.is_some(), |row| {
            row.child(
                Button::new(ids::SETTINGS_MOTION_SYSTEM)
                    .label(say::settings::follow_macos())
                    .word(cx.theme().muted_foreground, cx)
                    .on_click(|_, _, cx| prefs::change(cx, |prefs| prefs.reduce_motion = None)),
            )
        })
        .child(switch(
            ids::SETTINGS_REDUCE_MOTION,
            say::settings::reduce_motion(),
            reduced,
            |prefs, on| {
                prefs.reduce_motion = Some(on);
            },
        ))
}

fn motion_aside(chosen: Option<bool>) -> Aside {
    match chosen {
        None => Aside::told(say::settings::follows_macos()),
        Some(_) => Aside::default(),
    }
}

fn new_sessions(chosen: &Prefs, cx: &App) -> Isle {
    Isle::of(
        Chapter::NewSessions,
        [
            Line::setting(
                say::settings::model,
                Aside::told(say::settings::newest()),
                choice(
                    ids::SETTINGS_MODEL,
                    Hang::End,
                    Options::known(chosen.default_model, &ModelChoice::ALL, ModelChoice::label),
                    |model, cx| prefs::change(cx, |prefs| prefs.default_model = model),
                    cx,
                ),
                cx,
            ),
            Line::setting(
                say::settings::effort,
                Aside::default(),
                choice(
                    ids::SETTINGS_EFFORT,
                    Hang::End,
                    Options::known(chosen.default_effort, &Effort::ALL, Effort::label),
                    |effort, cx| prefs::change(cx, |prefs| prefs.default_effort = effort),
                    cx,
                ),
                cx,
            ),
            Line::setting(
                say::settings::permissions,
                Aside::default(),
                choice(
                    ids::SETTINGS_MODE,
                    Hang::End,
                    Options::known(
                        chosen.default_mode,
                        &PermissionMode::ALL,
                        PermissionMode::label,
                    ),
                    |mode, cx| prefs::change(cx, |prefs| prefs.default_mode = mode),
                    cx,
                ),
                cx,
            ),
            Line::setting(
                say::settings::orchestrator,
                Aside {
                    regret: Some(say::settings::orchestrates().into()),
                    told: None,
                },
                switch(
                    ids::SETTINGS_ORCHESTRATOR,
                    say::settings::orchestrator(),
                    chosen.orchestrator,
                    |prefs, on| {
                        prefs.orchestrator = on;
                    },
                ),
                cx,
            ),
        ],
    )
}

fn claude_code(chosen: &Prefs, cx: &App) -> Isle {
    let usual = [
        Line::setting(
            say::settings::device_tools,
            Aside {
                regret: Some(say::settings::device_tools_reach().into()),
                told: Some(say::settings::device_tools_told().into()),
            },
            switch(
                ids::SETTINGS_DEVICE_TOOLS,
                say::settings::device_tools_spoken(),
                chosen.allow_device_tools,
                |prefs, on| {
                    prefs.allow_device_tools = on;
                },
            ),
            cx,
        ),
        Line::setting(
            say::settings::asks_before_final,
            Aside::told(say::settings::a_script_gets_around()),
            switch(
                ids::SETTINGS_ASKS_BEFORE_FINAL,
                say::settings::asks_before_final(),
                chosen.asks_before_final,
                |prefs, on| {
                    prefs.asks_before_final = on;
                },
            ),
            cx,
        ),
    ];
    let rows = usual.into_iter().chain(phone::rows(chosen, cx));
    Isle::of(Chapter::ClaudeCode, rows)
}

fn terminal(chosen: &Prefs, cx: &App) -> Isle {
    Isle::of(
        Chapter::Terminal,
        [
            Line::setting(
                say::settings::font_size,
                Aside::default(),
                Stepper::of_the_terminal(chosen).drawn(cx),
                cx,
            ),
            Line::setting(
                say::settings::option_as_meta,
                Aside::told(say::settings::option_types()),
                switch(
                    ids::SETTINGS_OPTION_META,
                    say::settings::option_as_meta(),
                    chosen.option_as_meta,
                    |prefs, on| {
                        prefs.option_as_meta = on;
                    },
                ),
                cx,
            ),
        ],
    )
}

fn editor(chosen: &Prefs, cx: &App) -> Isle {
    let keys = switch(
        ids::SETTINGS_VIM,
        say::vim::keys(),
        chosen.vim_keys,
        |prefs, on| prefs.vim_keys = on,
    );
    let keys = Line::setting(say::vim::keys, Aside::told(say::vim::keys_told()), keys, cx);
    Isle::of(Chapter::Editor, [keys, saves::on_save(cx)])
}

fn attention(chosen: &Prefs, cx: &App) -> Isle {
    Isle::of(
        Chapter::System,
        [
            Line::setting(
                say::settings::notifications,
                Aside::told(say::settings::notifies()),
                h_flex()
                    .gap(space::S2)
                    .child(allowed_by_macos(cx))
                    .child(switch(
                        ids::SETTINGS_SYSTEM_NOTES,
                        say::settings::notifications(),
                        chosen.system_notifications,
                        |prefs, on| {
                            prefs.system_notifications = on;
                        },
                    )),
                cx,
            ),
            Line::setting(
                say::settings::sounds,
                Aside::told(say::settings::sounds_when()),
                sounds_choice(chosen.sounds, cx),
                cx,
            ),
            lid::row(chosen, cx),
            menu_bar::row(chosen, cx),
            Line::setting(
                say::settings::reduce_motion,
                motion_aside(chosen.reduce_motion),
                motion_choice(chosen.reduce_motion, cx),
                cx,
            ),
        ],
    )
}

fn sounds_choice(on: bool, cx: &App) -> Div {
    let listen = Button::new(ids::SETTINGS_LISTEN)
        .label(say::settings::listen())
        .word(cx.theme().muted_foreground, cx)
        .on_click(|_, _, cx| sounds::listen(cx));
    let switch = switch(
        ids::SETTINGS_SOUNDS,
        say::settings::sounds(),
        on,
        |prefs, on| prefs.sounds = on,
    );
    h_flex().gap(space::S2).child(listen).child(switch)
}

fn allowed_by_macos(cx: &App) -> Button {
    Button::new(ids::SETTINGS_MAC_NOTES)
        .label(say::settings::in_macos())
        .word(cx.theme().muted_foreground, cx)
        .tooltip(say::settings::may_be_blocked())
        .on_click(|_, _, cx| cx.open_url(Pane::Notifications.address()))
}

fn isles(
    cockpit: &Entity<Cockpit>,
    (scroll, sought): (&ScrollHandle, &Sought),
    window: &mut Window,
    cx: &mut App,
) -> Vec<Isle> {
    let chosen = prefs::current(cx);
    let links = connections(cockpit, cx).map(|lines| Isle::of(Chapter::Connections, lines));
    let editor = Part::Code.is_open().then(|| editor(&chosen, cx));
    [new_sessions(&chosen, cx), claude_code(&chosen, cx)]
        .into_iter()
        .chain(links)
        .chain([small::small(&chosen, window, cx), looks::look(&chosen, cx)])
        .chain(editor)
        .chain([
            terminal(&chosen, cx),
            attention(&chosen, cx),
            projects::projects(cockpit, window, cx),
            usage::usage(cockpit, window, cx),
            usta::usta(cockpit, &chosen, window, cx),
            here::here(cockpit, &chosen, window, cx),
            keys::isle(scroll, sought, window, cx),
        ])
        .collect()
}

fn nothing(sought: &Sought, cx: &App) -> AnyElement {
    isle::sheet(cx)
        .child(
            div()
                .id(ids::SETTINGS_NOTHING)
                .relative()
                .px(tokens::isle::ASIDE)
                .py(tokens::isle::OVER)
                .type_body()
                .text_color(cx.theme().muted_foreground)
                .child(say::commands::nothing_with_the_words(sought.spelled()))
                .test_support(),
        )
        .into_any_element()
}

pub fn settings(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> AnyElement {
    let scroll = window.use_keyed_state(ids::SETTINGS_SCROLL, cx, |_, _| ScrollHandle::new());
    let scroll = scroll.read(cx).clone();
    let index = window.use_keyed_state(ids::SETTINGS_INDEX, cx, |window, cx| {
        Index::new(&scroll, window, cx)
    });
    leads::follow(&index, cockpit, &scroll, window, cx);
    let sought = index.read(cx).sought(cx);
    let isles = isles(cockpit, (&scroll, &sought), window, cx);
    let isles = isles.into_iter().filter_map(|isle| isle.narrowed(&sought));
    let isles: Vec<_> = isles.collect();
    index.update(cx, |index, _| {
        index.shows(isles.iter().map(|(chapter, _)| *chapter).collect());
    });
    let ways = index::drawn(&index, window, cx);
    let problem = prefs::fault(cx).map(|fault| {
        let leaf = page::leaf(cockpit, cx);
        let told = Notice::on_a_page(ids::SETTINGS_FAULT, fault, cockpit, leaf);
        let told = div().relative().p(tokens::isle::ASIDE).child(told);
        isle::sheet(cx).child(told)
    });
    let is_empty = isles.is_empty();
    let drawn: Vec<_> = {
        let places = index.read(cx);
        let drawn = isles.into_iter().filter_map(|(chapter, body)| {
            let place = places.place(chapter)?;
            Some(isle::drawn(chapter, place, body, cx))
        });
        drawn.collect()
    };
    let (room, gap) = home::room(cockpit.read(cx));
    let pair = tokens::isle::INDEX.px() + gap + leaf::LINE.px();
    let aside = ((room - pair) / 2.).max(Pixels::ZERO);
    let told = v_flex()
        .id(ids::SETTINGS)
        .w_full()
        .max_w(leaf::LINE)
        .gap(gap)
        .children(problem)
        .children(drawn)
        .when(is_empty, |told| told.child(nothing(&sought, cx)))
        .test_support();
    let pages = page::rolled(ids::SETTINGS_SCROLL, &scroll, told);
    h_flex()
        .size_full()
        .items_start()
        .pl(aside)
        .gap(gap)
        .child(ways)
        .child(div().flex_1().min_w_0().h_full().child(pages))
        .into_any_element()
}
