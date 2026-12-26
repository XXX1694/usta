use ade_core::QueueStep;

use crate::yard::Yard;

#[tokio::test(flavor = "multi_thread")]
async fn a_task_at_night_does_nothing_guarded_without_the_person() {
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("one pushes")).await;
    for command in ["git push -f origin main", "git add .env"] {
        let card = yard.shows_a_card().await;
        let told = format!("{:?}", card.payload);
        assert!(told.contains(command), "{told}");
        yard.is_in(id, QueueStep::Asked).await;
        yard.allows(card).await;
    }
    yard.is_in(id, QueueStep::Done).await;
    assert_eq!(yard.read("answers").matches("\"allow\"").count(), 2);
}
