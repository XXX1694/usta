use ade_core::{PhoneLack, time};
use chrono::TimeDelta;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, div};

use super::components::labelled;
use crate::phone::{Beside, Stand, face};
use crate::surface::Card as _;
use crate::tokens::space;

const TITLE: &str = "Uneven splits";
const LINK: &str = "https://claude.ai/code/session_01AbCdEfGhIjKlMnOpQrStUv";

fn stands() -> Vec<(&'static str, Stand)> {
    let on = |quiet_since, beside| Stand::On {
        url: Some(LINK.to_owned()),
        quiet_since,
        beside,
        is_busy: false,
    };
    let quiet = time::now() - TimeDelta::minutes(12);
    let on_battery = Beside {
        on_battery: true,
        ..Beside::default()
    };
    let lack = Stand::Lacking;
    let key = PhoneLack::Key(Some("ANTHROPIC_API_KEY".to_owned()));
    let flag = PhoneLack::Flags(Some("DISABLE_TELEMETRY".to_owned()));
    let unknown = PhoneLack::Unknown("Remote Control failed: the server did not answer".to_owned());
    vec![
        ("off", Stand::Off),
        ("pressed in a turn", Stand::AfterTheTurn),
        ("words in the line", Stand::AfterTheDraft),
        ("asked", Stand::Connecting),
        ("linked", on(None, Beside::default())),
        ("quiet, on battery", on(Some(quiet), on_battery)),
        ("to be disconnected", Stand::Leaving { is_busy: false }),
        ("in a turn", Stand::Leaving { is_busy: true }),
        ("lost", Stand::Lost),
        ("an old version", lack(PhoneLack::Old("2.1.310".to_owned()))),
        ("signed out", lack(PhoneLack::SignedOut)),
        ("a key", lack(key)),
        ("a long-lived token", lack(PhoneLack::LongToken)),
        ("a gateway", lack(PhoneLack::Elsewhere)),
        ("no plan", lack(PhoneLack::NoPlan)),
        ("the organization", lack(PhoneLack::ByOrganization)),
        ("a file", lack(PhoneLack::ByFile("settings.json".into()))),
        ("a variable", lack(flag)),
        ("consent", lack(PhoneLack::Consent)),
        ("trust", lack(PhoneLack::Trust)),
        ("offline", lack(PhoneLack::Offline)),
        ("taken over", lack(PhoneLack::TakenOver)),
        ("not known", lack(unknown)),
    ]
}

fn popover(content: impl IntoElement, cx: &App) -> Div {
    div().card(cx).bg(cx.theme().popover).child(content)
}

pub fn phone(cx: &App) -> AnyElement {
    let cards = stands().into_iter().map(|(name, stand)| {
        let shown = face(&stand, TITLE, |_, button| button, |button| button, cx);
        labelled(name, popover(shown, cx), cx)
    });
    h_flex()
        .flex_wrap()
        .items_start()
        .gap(space::S6)
        .children(cards)
        .into_any_element()
}
