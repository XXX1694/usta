use ade_core::{RunsOn, SessionId, Surface};
use ade_devices::phones::{Make, NoTool, Phone, Snag, Way};
use ade_mcp::Listed;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Context, Div, Entity, Role, SharedString, TestSupportExt, div,
};

use super::Panel;
use super::preview::below_it;
use crate::cockpit::Cockpit;
use crate::fill;
use crate::ids;
use crate::tokens::{Type, size, space, width};
use crate::widgets::{inline_icon, section_label};
use crate::words::Words as _;

const MOST_HERE: usize = 8;

fn sign_of(way: Way) -> IconName {
    match way {
        Way::Cable => IconName::Cable,
        Way::Wifi => IconName::Wifi,
        Way::Away => IconName::Unplug,
    }
}

fn told_of(snag: Snag) -> &'static str {
    match snag {
        Snag::AllowDebugging => say::wired::allow_debugging(),
        Snag::Offline => say::wired::offline(),
        Snag::NoPermissions => say::wired::no_permissions(),
        Snag::NotStarted => say::wired::not_started(),
        Snag::Trust => say::wired::trust(),
        Snag::DeveloperMode => say::wired::developer_mode(),
        Snag::Away => say::wired::away(),
        Snag::Unlock => say::wired::unlock(),
    }
}

fn state_of(phone: &Phone) -> &'static str {
    match (phone.snag, phone.way) {
        (Some(snag), _) => told_of(snag),
        (None, Way::Wifi) => say::wired::over_wifi(),
        (None, _) => say::wired::over_the_cable(),
    }
}

fn told_of_a_tool(lack: NoTool) -> &'static str {
    match lack {
        NoTool::Adb => say::wired::no_adb(),
        NoTool::Xcode15 => say::wired::old_xcode(),
    }
}

fn make_of(surface: Surface) -> Option<Make> {
    match surface {
        Surface::Android => Some(Make::Android),
        Surface::IosSim => Some(Make::Iphone),
        Surface::Web | Surface::Runtime => None,
    }
}

fn is_about(lack: NoTool, make: Make) -> bool {
    match lack {
        NoTool::Adb => make == Make::Android,
        NoTool::Xcode15 => make == Make::Iphone,
    }
}

fn about(phone: &Phone, cx: &App) -> Div {
    let quiet = cx.theme().muted_foreground;
    let ink = match phone.is_usable() {
        true => cx.theme().foreground,
        false => quiet,
    };
    let part = |text: String| div().min_w_0().truncate().child(SharedString::from(text));
    v_flex()
        .flex_1()
        .min_w_0()
        .child(
            h_flex()
                .min_w_0()
                .gap(space::S2)
                .child(part(phone.name.clone()).type_body().text_color(ink))
                .child(part(phone.system.clone()).type_meta().text_color(quiet)),
        )
        .child(div().type_meta().text_color(quiet).child(state_of(phone)))
}

fn spoken(phone: &Phone) -> String {
    format!("{}, {}", phone.name, state_of(phone))
}

fn picks(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    device: Option<(String, String)>,
) -> impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut App) + 'static {
    let cockpit = cockpit.clone();
    move |_, window, cx| {
        let device = device.clone();
        cockpit.update(cx, |cockpit, cx| {
            cockpit.choose_device(session, device, window, cx);
        });
    }
}

fn phone_entry(
    phone: &Phone,
    chosen: Option<&str>,
    session: SessionId,
    cockpit: &Entity<Cockpit>,
) -> PopupMenuItem {
    let id = phone.id();
    let shown = phone.clone();
    PopupMenuItem::element(move |_, cx| {
        h_flex()
            .w_full()
            .max_w(width::NOTE)
            .gap(space::S3)
            .child(inline_icon(sign_of(shown.way)).text_color(fill::idle(cx)))
            .child(about(&shown, cx))
    })
    .accessibility_label(spoken(phone))
    .checked(chosen == Some(id.as_str()))
    .disabled(!phone.is_usable())
    .on_click(picks(cockpit, session, Some((id, phone.name.clone()))))
}

fn here_entry(
    listed: &Listed,
    chosen: Option<&str>,
    session: SessionId,
    cockpit: &Entity<Cockpit>,
) -> PopupMenuItem {
    PopupMenuItem::new(listed.name.clone())
        .checked(chosen == Some(listed.id.as_str()))
        .on_click(picks(
            cockpit,
            session,
            Some((listed.id.clone(), listed.name.clone())),
        ))
}

fn choices(menu: PopupMenu, session: SessionId, entity: &Entity<Cockpit>, cx: &App) -> PopupMenu {
    let cockpit = entity.read(cx);
    let chosen = cockpit.chosen_device(session, cx);
    let chosen = chosen.map(|on| on.device.as_str());
    let any = PopupMenuItem::new(say::wired::any_device());
    let any = any.checked(chosen.is_none());
    let mut menu = menu.item(any.on_click(picks(entity, session, None)));
    let here = cockpit.devices_here(session);
    if !here.is_empty() {
        menu = menu.separator().label(say::wired::on_this_mac());
        for listed in here.into_iter().take(MOST_HERE) {
            menu = menu.item(here_entry(listed, chosen, session, entity));
        }
    }
    let roll = cockpit.phones();
    if !roll.phones.is_empty() || !roll.lacks.is_empty() {
        menu = menu.separator().label(say::wired::by_cable());
    }
    for phone in &roll.phones {
        menu = menu.item(phone_entry(phone, chosen, session, entity));
    }
    for lack in &roll.lacks {
        menu = menu.item(PopupMenuItem::new(told_of_a_tool(*lack)).disabled(true));
    }
    if cockpit.is_flutter(session) {
        let turns = entity.clone();
        let on_save = PopupMenuItem::new(say::wired::reload_on_save())
            .checked(cockpit.reloads_on_save(session, cx))
            .on_click(move |_, _, cx| {
                turns.update(cx, |cockpit, cx| cockpit.turn_reloads_on_save(session, cx));
            });
        menu = menu.separator().item(on_save);
    }
    menu
}

pub(super) fn chooser(panel: &Panel, session: SessionId, cx: &App) -> Option<AnyElement> {
    let cockpit = panel.cockpit.read(cx);
    if !cockpit.has_devices_to_choose(session, cx) {
        return None;
    }
    let chosen = cockpit.chosen_device(session, cx);
    let told = chosen.map_or_else(
        || say::wired::choose_a_device().to_owned(),
        |on| say::wired::runs_on(&on.name),
    );
    let ink = match chosen {
        Some(_) => cx.theme().foreground,
        None => cx.theme().muted_foreground,
    };
    let entity = panel.cockpit.clone();
    let button = Button::new(ids::PREVIEW_DEVICE)
        .icon(inline_icon(IconName::Smartphone))
        .accessibility_label(told.clone())
        .tooltip(told)
        .word(ink, cx)
        .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, cx| {
            choices(menu, session, &entity, cx)
        });
    Some(button.into_any_element())
}

pub(super) fn note(panel: &Panel, session: SessionId, cx: &App) -> Option<AnyElement> {
    let cockpit = panel.cockpit.read(cx);
    let told = match (cockpit.connects_to(session), cockpit.why_no_device(session)) {
        (Some(name), _) => say::wired::connecting(name),
        (None, Some(why)) => say::again(why).into_owned(),
        (None, None) => return None,
    };
    let told = SharedString::from(told);
    let line = div()
        .id(ids::PREVIEW_DEVICE_NOTE)
        .flex_none()
        .w_full()
        .px(space::S5)
        .pb(space::S2)
        .type_note()
        .text_color(cx.theme().muted_foreground)
        .child(told)
        .test_support();
    Some(line.into_any_element())
}

fn row(
    phone: &Phone,
    chosen: Option<&RunsOn>,
    session: SessionId,
    panel: &Panel,
    cx: &App,
) -> AnyElement {
    let id = phone.id();
    let is_chosen = chosen.is_some_and(|on| on.device == id);
    let has_no_screen = phone.make == Make::Iphone || !phone.is_usable();
    let press = Button::new(ids::phone_choice(&id));
    let press = match is_chosen && has_no_screen {
        true => press
            .label(say::wired::let_go())
            .on_click(picks(&panel.cockpit, session, None)),
        false => {
            let device = Some((id.clone(), phone.name.clone()));
            press
                .label(say::wired::choose())
                .on_click(picks(&panel.cockpit, session, device))
        }
    };
    let press = press.word(cx.theme().foreground, cx);
    h_flex()
        .id(ids::phone_row(&id))
        .role(Role::Group)
        .aria_label(SharedString::from(spoken(phone)))
        .w_full()
        .min_h(size::ROW_LG)
        .gap(space::S3)
        .child(inline_icon(sign_of(phone.way)).text_color(fill::idle(cx)))
        .child(about(phone, cx))
        .children((phone.is_usable() || is_chosen).then_some(press))
        .test_support()
        .into_any_element()
}

pub(super) fn by_cable(
    panel: &Panel,
    session: SessionId,
    surface: Surface,
    cx: &App,
) -> Option<AnyElement> {
    let make = make_of(surface)?;
    let cockpit = panel.cockpit.read(cx);
    let roll = cockpit.phones();
    let chosen = cockpit.chosen_device(session, cx);
    let phones: Vec<&Phone> = roll.phones.iter().filter(|it| it.make == make).collect();
    let lack = roll.lacks.iter().find(|lack| is_about(**lack, make));
    if phones.is_empty() && lack.is_none() {
        return None;
    }
    let quiet = cx.theme().muted_foreground;
    let group = v_flex()
        .id(ids::PREVIEW_BY_CABLE)
        .role(Role::Group)
        .aria_label(say::wired::by_cable())
        .w_full()
        .max_w(width::NOTE)
        .gap(space::S1)
        .child(section_label(say::wired::by_cable(), cx))
        .children(
            phones
                .into_iter()
                .map(|phone| row(phone, chosen, session, panel, cx)),
        )
        .children(lack.map(|lack| {
            div()
                .type_meta()
                .text_color(quiet)
                .child(told_of_a_tool(*lack))
        }))
        .test_support();
    let place = h_flex()
        .flex_none()
        .w_full()
        .justify_center()
        .px(space::S5)
        .pb(space::S5)
        .child(group);
    Some(place.into_any_element())
}

pub(super) fn with_phones(
    body: AnyElement,
    panel: &Panel,
    session: SessionId,
    surface: Surface,
    cx: &Context<Panel>,
) -> AnyElement {
    let Some(phones) = by_cable(panel, session, surface, cx) else {
        return body;
    };
    v_flex()
        .size_full()
        .child(div().flex_1().min_h_0().child(body))
        .child(phones)
        .into_any_element()
}

pub(super) fn below(
    panel: &Panel,
    session: SessionId,
    surface: Surface,
    cx: &Context<Panel>,
) -> Vec<AnyElement> {
    if make_of(surface).is_none() {
        return Vec::new();
    }
    let cockpit = panel.cockpit.read(cx);
    let has_a_screen = !panel.screens_on(session, surface).is_empty();
    let fault = cockpit.fault_of_the_run_on_a_device(session, cx);
    let fault = fault.filter(|_| has_a_screen);
    let has_a_log = cockpit.log_source(session, Some(surface), cx).is_some();
    let fault = fault.map(|fault| below_it(ids::SERVER, fault, panel, cx));
    let log = has_a_log.then(|| panel.phone_log.clone().into_any_element());
    fault.into_iter().chain(log).collect()
}
