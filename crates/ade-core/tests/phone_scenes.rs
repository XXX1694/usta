#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use ade_core::Scene;

#[test]
fn the_agents_of_a_phone_scene_really_call_their_tools() {
    for (scene, agents) in [
        (Scene::Preview, vec!["qa"]),
        (Scene::PreviewPair, vec!["design", "qa"]),
    ] {
        let mut staged = scene.set();
        let mut callers = BTreeSet::new();
        while let Some(played) = staged.player.play() {
            for called in played.called {
                callers.insert(called.agent.unwrap());
                for call in called.calls {
                    assert!(call.arguments().is_object(), "{}", call.tool);
                }
            }
        }
        assert_eq!(Vec::from_iter(callers), agents);
    }
}
