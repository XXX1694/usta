use ade_core::{Base, ProjectId};
use ade_services::{Found, Unsure};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, SharedString, Stateful, TestSupportExt, div};

use super::ProjectView;
use crate::cockpit::ProjectSetup;
use crate::ids;
use crate::page::{self, Aside, Leaf};
use crate::tokens::Type;
use crate::widgets::mono;
use crate::words::Words as _;

const EXAMPLE: &str = "_copy_2";

fn what_it_is(base: &Base) -> String {
    match base {
        Base::File { .. } => say::bases::a_file().to_owned(),
        Base::Server {
            engine,
            service,
            variables,
            ..
        } => say::bases::of_a_service(engine.label(), service, variables.join(", ")),
    }
}

fn why_unsure(unsure: &Unsure) -> String {
    let variable = unsure.variable();
    match unsure {
        Unsure::IsElsewhere { .. } => say::bases::is_elsewhere(variable),
        Unsure::IsNobodys { port, .. } => say::bases::is_nobodys(variable, port),
        Unsure::IsBuilt { .. } => say::bases::is_built(variable),
        Unsure::HasTwoAnswers { .. } => say::bases::has_two_answers(variable),
        Unsure::ComposeUnread { .. } => say::bases::compose_unread(variable),
        Unsure::IsInParts { .. } => say::bases::is_in_parts(variable),
    }
}

fn line(base: &Base, cx: &Context<ProjectView>) -> Stateful<Div> {
    let told = SharedString::from(what_it_is(base));
    page::entry(ids::base(base.name()))
        .child(
            mono(base.name().to_owned(), cx)
                .flex_1()
                .min_w_0()
                .truncate()
                .type_code(),
        )
        .child(page::hint(told, cx).min_w_0().truncate())
}

fn example(bases: &[Base]) -> String {
    let named = bases
        .iter()
        .find(|base| matches!(base, Base::Server { .. }));
    match named {
        Some(base) => say::bases::what_a_copy_gets(format!("{}{EXAMPLE}", base.name())),
        None => say::bases::what_a_copy_gets_of_files().to_owned(),
    }
}

fn switch(
    project: ProjectId,
    found: &Found,
    is_on: bool,
    cx: &Context<ProjectView>,
) -> Stateful<Div> {
    let bases = found.bases.clone();
    let turn = Switch::new(ids::BASES_SWITCH_ITSELF)
        .accessibility_label(say::bases::own_for_every_copy())
        .checked(is_on)
        .small()
        .on_click(cx.listener(move |this, wanted: &bool, _, cx| {
            let bases = if *wanted { bases.clone() } else { Vec::new() };
            this.cockpit.update(cx, |cockpit, cx| {
                cockpit.gives_every_copy_a_base(project, bases, cx);
            });
        }));
    let turn = div().id(ids::BASES_SWITCH).child(turn).test_support();
    let told = Aside::told(example(&found.bases));
    page::setting(say::bases::own_for_every_copy, told, turn, cx)
}

fn changed(project: ProjectId, found: &Found, cx: &Context<ProjectView>) -> Stateful<Div> {
    let bases = found.bases.clone();
    let again = Button::new(ids::BASES_AGAIN)
        .label(say::bases::take_these())
        .word(cx.theme().foreground, cx)
        .on_click(cx.listener(move |this, _, _, cx| {
            let bases = bases.clone();
            this.cockpit.update(cx, |cockpit, cx| {
                cockpit.gives_every_copy_a_base(project, bases, cx);
            });
        }));
    page::entry(ids::BASES_CHANGED)
        .child(
            page::hint(say::bases::have_changed(), cx)
                .flex_1()
                .min_w_0(),
        )
        .child(again.flex_none())
}

pub(super) fn bases(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> Option<Div> {
    let found = view.cockpit.read(cx).found_bases(project)?.clone();
    let approved = &setup.approved_bases;
    if found.is_empty() && approved.is_empty() {
        return None;
    }
    let is_on = !approved.is_empty();
    let mut rows = Vec::new();
    if is_on || !found.bases.is_empty() {
        rows.push(switch(project, &found, is_on, cx));
    }
    if is_on && !found.bases.is_empty() && *approved != found.bases {
        rows.push(changed(project, &found, cx));
    }
    rows.extend(found.bases.iter().map(|base| line(base, cx)));
    let unsure = found
        .unsure
        .iter()
        .map(|unsure| page::quiet_row(ids::unsure_base(unsure.variable()), why_unsure(unsure), cx));
    rows.extend(unsure);
    Some(page::section(leaf, say::bases::title(), rows, cx))
}

#[cfg(test)]
mod tests {
    use ade_core::{Engine, Lack};
    use ade_services::Trouble;
    use ade_words::{Tongue, said_in};

    use super::*;
    use crate::cockpit::why_not;

    #[test]
    fn whatever_is_not_known_is_said_in_both_languages_with_its_name() {
        let variable = || "DATABASE_URL".to_owned();
        let all = [
            Unsure::IsElsewhere {
                variable: variable(),
            },
            Unsure::IsNobodys {
                variable: variable(),
                port: 3306,
            },
            Unsure::IsBuilt {
                variable: variable(),
            },
            Unsure::HasTwoAnswers {
                variable: variable(),
            },
            Unsure::ComposeUnread {
                variable: variable(),
            },
            Unsure::IsInParts {
                variable: variable(),
            },
        ];
        for unsure in all {
            let told =
                [Tongue::English, Tongue::Russian].map(|it| said_in(it, || why_unsure(&unsure)));
            assert!(told.iter().all(|it| it.starts_with("DATABASE_URL")));
            assert_ne!(told[0], told[1]);
        }
    }

    #[test]
    fn whatever_kept_a_base_from_being_made_is_a_sentence() {
        let name = || "harbor_dev_copy_2".to_owned();
        for trouble in [
            Trouble::Docker(Lack::NoProgram),
            Trouble::Docker(Lack::NotRunning),
            Trouble::ServiceSleeps {
                service: "db".to_owned(),
            },
            Trouble::Strange { name: name() },
            Trouble::IsAnother {
                variable: "DATABASE_URL".to_owned(),
            },
            Trouble::Said {
                name: name(),
                why: "no space left".to_owned(),
            },
        ] {
            let told =
                [Tongue::English, Tongue::Russian].map(|it| said_in(it, || why_not(&trouble)));
            assert!(told.iter().all(|it| it.ends_with('.')), "{told:?}");
            assert_ne!(told[0], told[1]);
        }
    }

    #[test]
    fn the_example_names_a_base_of_a_server_and_never_a_path() {
        let file = Base::File {
            path: "db/dev.sqlite3".to_owned(),
        };
        let server = Base::Server {
            engine: Engine::Postgres,
            service: "db".to_owned(),
            name: "harbor_dev".to_owned(),
            variables: Vec::new(),
        };
        assert!(example(&[file.clone(), server]).contains("harbor_dev_copy_2"));
        assert!(!example(&[file]).contains("db/dev"));
    }
}
