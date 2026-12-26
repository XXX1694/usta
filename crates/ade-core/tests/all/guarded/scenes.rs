use ade_core::guard::Kind;
use ade_core::strangers::Strangers;
use ade_core::wish::Wish;
use ade_core::{PermissionMode, Scene, TracePayload};
use ade_words::{Tongue, here};

use crate::common::{sessions, traces};

fn wish_of(scene: Scene) -> Wish {
    let staged = scene.set();
    let shown = staged.shown.unwrap();
    let session = sessions(&staged.events)
        .into_iter()
        .find(|session| session.id == shown)
        .unwrap();
    assert_eq!(session.permission_mode, PermissionMode::Auto);
    let own = traces(&staged.events)
        .into_iter()
        .filter(|event| event.session_id == shown);
    let mut asked = own.filter_map(|event| match &event.payload {
        TracePayload::Permission {
            asked: Some(asked),
            decision: None,
            ..
        } => asked.wish.as_deref().cloned(),
        _ => None,
    });
    asked.next_back().unwrap()
}

#[test]
fn the_scenes_show_the_three_kinds_of_the_guard() {
    let _here = here(Tongue::English);
    for (scene, kind, wants) in [
        (Scene::Guard, Kind::Final, "Wants to merge a pull request"),
        (
            Scene::GuardServer,
            Kind::Server,
            "Wants to restart harbor on harbor-web",
        ),
        (
            Scene::GuardText,
            Kind::Foreign,
            "Wants to run the project's “seed” script",
        ),
    ] {
        let wish = wish_of(scene);
        assert_eq!(wish.guard(), Some(kind), "{}", scene.name());
        assert_eq!(wish.wants(), wants);
        let is_foreign = kind == Kind::Foreign;
        let devon = Strangers::person("devon");
        assert_eq!(wish.strangers(), is_foreign.then_some(&devon));
    }
}
