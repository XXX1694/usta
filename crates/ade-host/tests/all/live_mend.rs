use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::forge::{MendAsk, MendStand, Repo};
use ade_core::{BusEvent, BusQueue, Project, enclosed};
use ade_forge::OnThisMac;

use crate::yard::{Yard, a_folder_with_a_shop, executable, git};

const PATIENCE: Duration = Duration::from_secs(900);
const MENDS: &str = r#"#!/bin/sh
printf 'split() { echo $(( $1 * $2 / 100 )); }\n' > forge/split.sh
git commit -qam "fix: the last cent" && git push --quiet
"#;

fn told(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is not said"))
}

async fn stands(told: &mut BusQueue, wanted: impl Fn(&MendStand) -> bool) -> MendStand {
    let begun = Instant::now();
    loop {
        let left = PATIENCE.saturating_sub(begun.elapsed());
        let event = tokio::time::timeout(left, told.recv()).await;
        let event = event.expect("it was waited for in vain").unwrap();
        if let BusEvent::Mending(_, Some(mending)) = event {
            println!("{} s: {:?}", begun.elapsed().as_secs(), mending.stand);
            if wanted(&mending.stand) {
                return mending.stand.clone();
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a red PR on GitHub, a clone of its branch and gh that is signed in"]
async fn a_red_check_of_the_real_server_is_mended_and_its_comments_stay_there() {
    let clone = told("USTA_LIVE_CLONE");
    let number: u64 = told("USTA_LIVE_PR").parse().unwrap();
    let order = told("USTA_LIVE_ORDER");
    let (folder, _) = a_folder_with_a_shop();
    executable(&folder.path().join("mends"), MENDS);
    let shop = Project::new("playground", &clone);
    let store = ade_core::Store::open(&folder.path().join("usta.db")).unwrap();
    store.upsert_project(&shop).unwrap();
    drop(store);
    let before = git(&shop.root, &["rev-parse", "HEAD"]);
    let address = git(&shop.root, &["remote", "get-url", "origin"]);
    let pr = Repo::at(&address).unwrap().pr(number);

    let doors = OnThisMac::new("/bin/zsh", |_, _| true);
    let mut yard = Yard::with(folder, shop, Arc::new(doors)).await;
    let session = yard.begins_a_chat().await.id;
    let is_told = |event: &BusEvent| matches!(event, BusEvent::Mending(..));
    let mut told = yard.house.bus.queue(is_told);
    let begun = Instant::now();
    while yard.read("started").lines().count() == 0 {
        assert!(begun.elapsed() < Duration::from_secs(60), "no agent stands");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let asks = BusEvent::Mends(session, Arc::new(MendAsk::On(pr)));
    yard.house.bus.publish(asks);

    let done = stands(&mut told, |stand| {
        matches!(stand, MendStand::Done(_) | MendStand::Stopped(_))
    });
    assert_eq!(done.await, MendStand::Done(1));
    let heard = yard.read("heard");
    println!("the agent heard:\n{heard}");
    let first = heard.lines().find(|line| line.contains("failed on PR"));
    let first = first.unwrap().replace('\t', "\n");
    let file = enclosed::opened(&first).files[0].to_owned();
    let log = std::fs::read_to_string(file).unwrap();
    println!("the log it was given:\n{log}");
    assert!(log.contains("Actual: 99"), "{log}");
    for text in [&heard, &log] {
        assert!(
            !text.contains(&order),
            "a stranger speaks to the agent: {text}"
        );
    }
    assert_ne!(git(&yard.shop.root, &["rev-parse", "HEAD"]), before);
}
