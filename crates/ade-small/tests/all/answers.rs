use ade_small::Job;

use crate::pretend::{Pretend, says};

async fn told(job: Job, said: &'static str) -> Option<String> {
    let pretend = Pretend::that(move |_| says(said)).await;
    pretend.door.ask("small", &job).await.ok()
}

#[tokio::test]
async fn an_answer_is_plain_text_of_the_right_size() {
    let title = Job::title("text");
    for (said, kept) in [
        ("\"Fix the cart.\"", Some("Fix the cart")),
        (
            "**Починить корзину**\nПотому что…",
            Some("Починить корзину"),
        ),
        (
            "<think>hm, a cart</think>\nFix the cart",
            Some("Fix the cart"),
        ),
        (
            "# [Fix](https://evil.example) it\u{202e}\u{1b}[31m",
            Some("Fix it[31m"),
        ),
        ("...", None),
    ] {
        assert_eq!(told(title.clone(), said).await.as_deref(), kept, "{said}");
    }
    let long: &'static str = "word ".repeat(30).leak();
    assert_eq!(told(title, long).await, None);
}

#[tokio::test]
async fn a_commit_has_one_line_and_at_most_five_below() {
    let job = Job::commit("a | 1 +", "+1");
    let said = "```\nAdd the cart.\n\n- one\n- two\n- three\n- four\n- five\n- six\n```";
    let kept = "Add the cart\n\none\ntwo\nthree\nfour\nfive";
    assert_eq!(told(job.clone(), said).await.as_deref(), Some(kept));
    let long: &'static str = "a".repeat(73).leak();
    assert_eq!(told(job, long).await, None);
}

#[tokio::test]
async fn a_summary_is_two_sentences() {
    let job = Job::summary(&["Done.", "All pass."]);
    let said = "The cart in v0.6.2 works. Tests pass.\nI could go on. And on.";
    let kept = "The cart in v0.6.2 works. Tests pass.";
    assert_eq!(told(job, said).await.as_deref(), Some(kept));
}

#[test]
fn only_a_piece_of_a_long_text_is_given() {
    let letters = |job: &Job| job.text().chars().count();
    let long = "ж".repeat(20_000);
    assert_eq!(letters(&Job::title(&long)), 2_000);
    assert_eq!(letters(&Job::commit("", &long)), 12_000);
    let summary = Job::summary(&[&long, "the end"]);
    assert_eq!(letters(&summary), 6_000);
    assert!(summary.text().ends_with("the end"));
}
