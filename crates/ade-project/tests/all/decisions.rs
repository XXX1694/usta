use std::fs;
use std::path::Path;

use ade_project::{
    DecisionStatus, MadeIn, NewDecision, decide, decisions, keys_to_cut, mark_the_replaced,
};

fn one_cart() -> NewDecision {
    NewDecision {
        title: "One cart per user".to_owned(),
        what: "A guest cart is merged into the user's cart at sign-in.".to_owned(),
        why: "two carts lost items in checkout.".to_owned(),
        date: "2026-12-25".to_owned(),
        made_in: Some(MadeIn {
            session: "6020c294-1a2b-4c3d-8e9f-001122334455".to_owned(),
            event: "0193f0c2-7a10-7e31-9d55-2b8f3c1a9e77".to_owned(),
        }),
        replaces: None,
    }
}

fn name(file: &Path) -> String {
    file.file_name().unwrap().to_string_lossy().into_owned()
}

#[test]
fn a_decision_is_a_file_that_people_and_git_can_read() {
    let root = tempfile::tempdir().unwrap();
    assert!(decisions(root.path()).is_empty());
    let kept = decide(root.path(), &one_cart()).unwrap();
    assert_eq!(keys_to_cut(&one_cart()), 0);
    assert!(!kept.leaves_the_earlier);
    assert_eq!(
        fs::read_to_string(&kept.file).unwrap(),
        "---\n\
         title: One cart per user\n\
         date: 2026-12-25\n\
         status: accepted\n\
         from: 6020c294-1a2b-4c3d-8e9f-001122334455/0193f0c2-7a10-7e31-9d55-2b8f3c1a9e77\n\
         ---\n\
         A guest cart is merged into the user's cart at sign-in.\n\
         \n\
         Why: two carts lost items in checkout.\n"
    );
    let inside = kept.file.strip_prefix(root.path()).unwrap();
    assert_eq!(
        inside,
        Path::new(".ade/decisions/2026-12-25-one-cart-per-user.md")
    );
    let known = decisions(root.path()).remove(0);
    let new = one_cart();
    assert_eq!((known.title, known.what), (new.title, new.what));
    assert_eq!((known.why, known.made_in), (Some(new.why), new.made_in));
}

#[test]
fn two_decisions_of_one_name_and_day_are_two_files() {
    let root = tempfile::tempdir().unwrap();
    let names: Vec<String> = (0..3)
        .map(|_| name(&decide(root.path(), &one_cart()).unwrap().file))
        .collect();
    assert_eq!(
        names,
        [
            "2026-12-25-one-cart-per-user.md",
            "2026-12-25-one-cart-per-user-2.md",
            "2026-12-25-one-cart-per-user-3.md",
        ]
    );
}

#[test]
fn a_russian_title_gets_a_latin_name_and_is_found_by_its_words() {
    let root = tempfile::tempdir().unwrap();
    let new = NewDecision {
        title: "Одна корзина: и для гостя, и для того, кто вошёл позже всех остальных".to_owned(),
        what: "Гостевая корзина вливается при входе.".to_owned(),
        ..one_cart()
    };
    let file = decide(root.path(), &new).unwrap().file;
    let stem = name(&file).trim_end_matches(".md").to_owned();
    assert!(
        stem.starts_with("2026-12-25-odna-korzina-i-dlya-gostya"),
        "{stem}"
    );
    assert!(stem.len() <= 60 && stem.is_ascii(), "{stem}");
    let known = decisions(root.path()).remove(0);
    assert_eq!(known.title, new.title);
    assert!(known.is_about("гостевая ВХОДЕ"));
    assert!(!known.is_about("гостевая оплата"));
    assert!(!known.is_about("  "));

    let signs = NewDecision {
        title: "!!!".to_owned(),
        ..one_cart()
    };
    let file = decide(root.path(), &signs).unwrap().file;
    assert_eq!(name(&file), "2026-12-25-decision.md");
}

#[test]
fn a_new_decision_marks_the_one_it_replaces() {
    let root = tempfile::tempdir().unwrap();
    let before = decide(root.path(), &one_cart()).unwrap().file;
    let new = NewDecision {
        title: "Two carts".to_owned(),
        date: "2026-12-26".to_owned(),
        replaces: Some(before.clone()),
        ..one_cart()
    };
    let after = decide(root.path(), &new).unwrap().file;
    let known = decisions(root.path());
    let order: Vec<&str> = known.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(order, ["Two carts", "One cart per user"]);
    assert_eq!(known[0].status, DecisionStatus::Accepted);
    assert_eq!(
        known[1].status,
        DecisionStatus::Replaced(Some(name(&after)))
    );
    assert_eq!(known[1].what, one_cart().what);
    assert_eq!(known[1].file, before);
}

#[test]
fn a_key_never_reaches_the_file_and_a_plain_note_is_still_told() {
    let root = tempfile::tempdir().unwrap();
    let secret = "ghp_0123456789abcdefghijABCDEFGHIJ012345";
    let new = NewDecision {
        what: format!("Ship with {secret} from the vault."),
        ..one_cart()
    };
    assert_eq!(keys_to_cut(&new), 1);
    let kept = decide(root.path(), &new).unwrap();
    assert!(!fs::read_to_string(&kept.file).unwrap().contains(secret));

    let folder = kept.file.parent().unwrap();
    fs::write(folder.join("by-hand.md"), "We keep one cart.\n").unwrap();
    let known = decisions(root.path());
    let by_hand = known.iter().find(|one| one.title == "by-hand").unwrap();
    assert_eq!(by_hand.what, "We keep one cart.");
    assert_eq!((&by_hand.made_in, &by_hand.why), (&None, &None));

    let empty = NewDecision {
        what: "  ".to_owned(),
        ..one_cart()
    };
    assert!(decide(root.path(), &empty).is_err());
}

#[test]
fn a_decision_of_the_main_folder_is_left_alone_from_a_copy_and_replaced_after_the_merge() {
    let (main, copy) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let before = decide(main.path(), &one_cart()).unwrap().file;
    let text = fs::read_to_string(&before).unwrap();
    let new = NewDecision {
        title: "Two carts".to_owned(),
        replaces: Some(before.clone()),
        ..one_cart()
    };
    let kept = decide(copy.path(), &new).unwrap();
    assert!(kept.leaves_the_earlier, "it lies in another folder");
    assert_eq!(fs::read_to_string(&before).unwrap(), text);
    assert_eq!(decisions(copy.path()).len(), 1, "one file, not two");

    let mut both = decisions(copy.path());
    both.extend(decisions(main.path()));
    mark_the_replaced(&mut both);
    let by = Some(name(&kept.file));
    assert_eq!(both[1].status, DecisionStatus::Replaced(by.clone()));

    fs::copy(&kept.file, before.with_file_name(name(&kept.file))).unwrap();
    let merged = decisions(main.path());
    let earlier = merged.iter().find(|one| one.file == before).unwrap();
    assert_eq!(earlier.status, DecisionStatus::Replaced(by));
}

#[test]
fn a_decision_in_a_copy_that_lies_inside_the_project_is_left_alone() {
    let root = tempfile::tempdir().unwrap();
    let copy = root.path().join(".claude/worktrees/blue");
    fs::create_dir_all(&copy).unwrap();
    let before = decide(&copy, &one_cart()).unwrap().file;
    let text = fs::read_to_string(&before).unwrap();
    let new = NewDecision {
        title: "Two carts".to_owned(),
        replaces: Some(before.clone()),
        ..one_cart()
    };
    let kept = decide(root.path(), &new).unwrap();
    assert!(kept.leaves_the_earlier, "the copy belongs to its session");
    assert_eq!(fs::read_to_string(&before).unwrap(), text);
}
