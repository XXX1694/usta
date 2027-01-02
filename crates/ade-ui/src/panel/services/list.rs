use std::rc::Rc;

use ade_services::{Seen, Service};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Context, Div, Pixels, Role, SharedString, Stateful, TestSupportExt,
    Window, canvas, div,
};

use super::{Key, ServicesView, row, told};
use crate::focus::{Keyboard as _, scrolled_to};
use crate::ids;
use crate::names::Script;
use crate::surface::pointed_row;
use crate::tokens::{Type, face, press, services, size, space};
use crate::widgets::{empty_state, inline_icon};
use crate::words::Words as _;

fn quiet_line(text: String, cx: &Context<ServicesView>) -> Div {
    let text = SharedString::from(text);
    div()
        .px(space::S3)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(div().truncate().child(text.clone()).test_text(text))
}

impl ServicesView {
    pub(super) fn file(&self, cx: &Context<Self>) -> String {
        let project = self.of;
        let file = project.and_then(|project| self.cockpit.read(cx).compose_file_of(project));
        file.map(told::file_name).unwrap_or_default()
    }

    fn in_order<'a>(&self, seen: &'a Seen) -> Vec<&'a Service> {
        let mut services: Vec<&Service> = seen.services.iter().collect();
        services.sort_by_key(|service| {
            let key = Key::of(service);
            self.order.iter().position(|known| *known == key)
        });
        services
    }

    pub(super) fn list(
        &mut self,
        seen: &Seen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if seen.services.is_empty() && seen.others.is_empty() {
            let title = match &seen.unread {
                Some(_) => say::services::could_not_be_read(self.file(cx)),
                None => say::services::no_services_in(self.file(cx)),
            };
            return empty_state(title, None, cx).into_any_element();
        }
        let held = self.walk.is_focused(window);
        self.walk.lay(self.stops(cx), None, held);
        let services = self.in_order(seen);
        let far = self.far(cx);
        let own = services.iter().map(|service| told::name(service));
        let names = own.chain(far.iter().map(|source| source.name.clone()));
        let column = name_column(names, window, cx);
        let mut rows = Vec::new();
        for service in services {
            rows.push(self.row(service, column, window, cx));
        }
        let pointed = cx.listener(|this, is_there: &bool, _, cx| this.points(*is_there, cx));
        let rows = v_flex()
            .id(ids::SERVICES_LIST)
            .w_full()
            .role(Role::List)
            .aria_label(say::services::services())
            .on_hover(pointed)
            .children(rows)
            .test_support();
        v_flex()
            .id(ids::SERVICES_SCROLL)
            .w_full()
            .map(|list| self.gives_room(list))
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            .px(space::S2)
            .pt(space::S1)
            .pb(space::S4)
            .gap(space::S2)
            .children(self.unread(seen, cx))
            .children(self.why(None, cx))
            .child(rows)
            .children(self.question(cx))
            .children(self.shared(cx))
            .children(self.others(seen, window, cx))
            .children(self.on_servers(column, window, cx))
            .children(self.add_a_log(cx))
            .test_support()
            .into_any_element()
    }

    pub(super) fn keeps_in_sight(&self, key: Key) -> impl IntoElement + use<> {
        let (scroll, known) = (self.scroll.clone(), Rc::clone(&self.in_sight));
        let shift = move |row: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            let now = Some((key, scroll.bounds().size.height));
            if known.replace(now) != now {
                scrolled_to(&scroll, row, window, cx);
            }
        };
        canvas(shift, |_, (), _, _| {}).absolute().inset_0()
    }

    fn gives_room(&self, list: Stateful<Div>) -> Stateful<Div> {
        match self.log {
            Some(_) => list.min_h(services::LIST_LEAST),
            None => list.flex_1().min_h_0(),
        }
    }

    fn stops(&self, cx: &Context<Self>) -> Vec<Key> {
        let far = self.far(cx).into_iter();
        let far = far.map(|source| Key::of_a_source(&source.name));
        self.order.iter().copied().chain(far).collect()
    }

    pub(super) fn far_alone(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let held = self.walk.is_focused(window);
        self.walk.lay(self.stops(cx), None, held);
        let names = self.far(cx).into_iter().map(|source| source.name);
        let column = name_column(names, window, cx);
        let rows = self.on_servers(column, window, cx)?;
        let list = v_flex()
            .id(ids::SERVICES_SCROLL)
            .w_full()
            .map(|list| self.gives_room(list))
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            .px(space::S2)
            .pb(space::S4)
            .gap(space::S2)
            .child(rows)
            .children(self.add_a_log(cx))
            .test_support();
        Some(list.into_any_element())
    }

    fn unread(&self, seen: &Seen, cx: &mut Context<Self>) -> Option<AnyElement> {
        let why = seen.unread.clone()?;
        let open = Button::new(ids::SERVICES_OPEN_UNREAD)
            .label(say::services::open_the_file())
            .word(cx.theme().foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(|this, _, _, cx| this.open_the_file(cx)));
        let line = quiet_line(say::services::could_not_be_read(self.file(cx)), cx);
        let line = line
            .text_color(cx.theme().foreground)
            .child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child(SharedString::from(why)),
            )
            .child(h_flex().child(open))
            .id(ids::SERVICES_UNREAD);
        Some(line.test_support().into_any_element())
    }

    fn shared(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.log.is_some() {
            return None;
        }
        let told = match self.shared.as_slice() {
            [] => return None,
            [name] => say::services::shared_with(name),
            many => say::services::shared_with_sessions(many.len()),
        };
        let line = quiet_line(told, cx).id(ids::SERVICES_SHARED);
        Some(line.test_support().into_any_element())
    }

    fn others(
        &self,
        seen: &Seen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if seen.others.is_empty() || self.log.is_some() {
            return None;
        }
        let is_open = self.shows_others;
        let told = SharedString::from(say::services::others_here(seen.others.len()));
        let quiet = cx.theme().muted_foreground;
        let chevron = match is_open {
            true => IconName::ChevronDown,
            false => IconName::ChevronRight,
        };
        let line = pointed_row(ids::SERVICES_OTHERS, false, |_, _| (), window, cx)
            .h(size::ROW_SM)
            .type_meta()
            .text_color(quiet)
            .role(Role::Button)
            .aria_label(told.clone())
            .aria_expanded(is_open)
            .keyboard_stop(cx)
            .on_click(cx.listener(|this, _, _, cx| {
                this.shows_others = !this.shows_others;
                cx.notify();
            }))
            .child(told.clone())
            .child(inline_icon(chevron))
            .test_support();
        let others = seen.others.iter().filter(|_| is_open);
        let others: Vec<AnyElement> = others.map(|other| row::other(other, cx)).collect();
        Some(
            v_flex()
                .w_full()
                .child(h_flex().child(line))
                .children(others)
                .into_any_element(),
        )
    }
}

fn name_column(names: impl Iterator<Item = String>, window: &Window, cx: &App) -> Pixels {
    let script = Script::name(face::BODY.px());
    let widest = names
        .map(|name| script.reaches(&name, window, cx))
        .fold(Pixels::ZERO, Pixels::max);
    widest.min(services::NAME.px()).ceil()
}
