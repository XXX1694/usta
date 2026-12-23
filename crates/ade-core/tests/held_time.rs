use ade_core::{Scene, time};
use chrono::Utc;

#[test]
fn the_clock_stands_still_once_it_is_held() {
    let before = Utc::now();
    assert!((time::now() - before).num_seconds().abs() < 5);
    time::hold(Scene::held_at());
    assert_eq!(time::now(), Scene::held_at());
    std::thread::sleep(std::time::Duration::from_millis(5));
    assert_eq!(time::now(), Scene::held_at());
}
