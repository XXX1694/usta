use std::fs;
use std::thread;
use std::time::Duration;

use ade_git::{
    Begun, GitError, Halfway, Settled, Side, Sides, finish_merging, give_up_merging, is_parted,
    merge_here, merging, settle, take_a_side,
};

use crate::support::{Repo, git, try_git};

const CART: &str = "one\ntwo\nthree\nfour\nfive\nsix\nseven\n";

fn two_branches() -> Repo {
    let repo = Repo::new();
    repo.write("cart.rs", CART);
    repo.write("left.rs", "left\n");
    repo.write("taken.rs", "taken\n");
    repo.write("mark.bin", "\0first");
    repo.write("цена товара.txt", "цена\n");
    repo.commit_all("first");
    repo.git(&["checkout", "--quiet", "-b", "splits"]);
    repo.write("cart.rs", &CART.replace("two", "TWO").replace("six", "SIX"));
    repo.write("left.rs", "left, and mine\n");
    fs::remove_file(repo.path("taken.rs")).unwrap();
    repo.write("mark.bin", "\0mine");
    repo.write("цена товара.txt", "моя цена\n");
    repo.commit_all("mine");
    repo.git(&["checkout", "--quiet", "main"]);
    let theirs = CART.replace("two", "2").replace("six", "6");
    repo.write("cart.rs", &theirs.replace("four", "four, theirs"));
    fs::remove_file(repo.path("left.rs")).unwrap();
    repo.write("taken.rs", "taken, and theirs\n");
    repo.write("mark.bin", "\0theirs");
    repo.write("цена товара.txt", "их цена\n");
    repo.write("new.rs", "new\n");
    repo.commit_all("theirs");
    repo.git(&["checkout", "--quiet", "splits"]);
    repo
}

fn left(repo: &Repo) -> Vec<String> {
    let merging = merging(&repo.root).unwrap().unwrap();
    merging.left.into_iter().map(|parted| parted.path).collect()
}

#[test]
fn a_merge_with_conflicts_stays_open_and_says_who_has_what() {
    let repo = two_branches();
    assert_eq!(merging(&repo.root).unwrap(), None);
    let all = [
        "cart.rs",
        "left.rs",
        "mark.bin",
        "taken.rs",
        "цена товара.txt",
    ];
    let begun = merge_here(&repo.root, "main").unwrap();
    assert_eq!(begun, Begun::Parted(all.map(str::to_owned).to_vec()));
    let open = merging(&repo.root).unwrap().unwrap();
    assert_eq!((open.other.as_str(), open.files()), ("main", 5));
    assert!(!open.is_whole() && open.settled.is_empty());
    let sides = |path: &str| open.left_at(path).unwrap().sides;
    assert_eq!(sides("cart.rs"), Sides::Both);
    assert_eq!(sides("left.rs"), Sides::OnlyOurs);
    assert_eq!(sides("taken.rs"), Sides::OnlyTheirs);
    let text = repo.read("cart.rs");
    assert!(text.contains("<<<<<<< HEAD\nTWO\n||||||| "), "{text}");
    assert!(text.contains("=======\n2\n>>>>>>> main"), "{text}");
    assert!(
        text.contains("four, theirs"),
        "what does not clash is joined"
    );
    assert!(is_parted(&repo.path("цена товара.txt")) && !is_parted(&repo.path("new.rs")));
    let again = merge_here(&repo.root, "main");
    assert!(matches!(again, Err(GitError::Unfinished(Halfway::Merge))));
}

#[test]
fn every_file_is_settled_in_its_own_way_and_the_merge_is_made() {
    let repo = two_branches();
    merge_here(&repo.root, "main").unwrap();
    let refused = finish_merging(&repo.root);
    assert!(matches!(refused, Err(GitError::Conflicted(file)) if file == "cart.rs"));
    repo.write("cart.rs", "one\nTWO\n2\n");
    let tells = || settle(&repo.path("cart.rs")).unwrap();
    assert_eq!(tells(), Settled::Told);
    assert_eq!(tells(), Settled::NotAsked, "only once");
    take_a_side(&repo.root, "left.rs", Side::Theirs).unwrap();
    take_a_side(&repo.root, "taken.rs", Side::Theirs).unwrap();
    take_a_side(&repo.root, "mark.bin", Side::Ours).unwrap();
    assert_eq!(left(&repo), ["цена товара.txt"]);
    take_a_side(&repo.root, "цена товара.txt", Side::Theirs).unwrap();
    let open = merging(&repo.root).unwrap().unwrap();
    assert!(open.is_whole() && open.files() == 5, "{open:?}");
    assert!(open.is_about("cart.rs") && !open.is_about("new.rs"));
    let made = finish_merging(&repo.root).unwrap();
    assert!(repo.git(&["rev-parse", "HEAD"]).starts_with(&made));
    assert_eq!(merging(&repo.root).unwrap(), None);
    assert!(!repo.path("left.rs").exists());
    assert_eq!(repo.read("taken.rs"), "taken, and theirs\n");
    assert_eq!(repo.read("mark.bin"), "\0mine");
    assert_eq!(repo.read("цена товара.txt"), "их цена\n");
    let parents = repo.git(&["log", "-1", "--format=%P"]);
    assert_eq!(parents.split_whitespace().count(), 2);
    let words = repo.git(&["log", "-1", "--format=%B"]);
    assert!(!words.contains('#'), "{words}");
}

fn settled() -> Repo {
    let repo = two_branches();
    merge_here(&repo.root, "main").unwrap();
    repo.write("cart.rs", "one\nTWO\n2\n");
    settle(&repo.path("cart.rs")).unwrap();
    for (path, side) in [
        ("left.rs", Side::Ours),
        ("taken.rs", Side::Theirs),
        ("mark.bin", Side::Ours),
        ("цена товара.txt", Side::Ours),
    ] {
        take_a_side(&repo.root, path, side).unwrap();
    }
    repo
}

#[test]
fn what_is_written_after_a_file_was_settled_goes_into_the_merge() {
    let repo = settled();
    repo.write("cart.rs", "one\nTWO\nby hand\n");
    repo.write("цена товара.txt", "цена от руки\n");
    repo.write("new.rs", "new, by hand\n");
    repo.write("own.rs", "of nobody's merge\n");
    finish_merging(&repo.root).unwrap();
    let made = |path: &str| repo.git(&["show", &format!("HEAD:{path}")]);
    assert!(made("cart.rs").contains("by hand"), "a settled file");
    assert!(made("цена товара.txt").contains("от руки"), "kept as ours");
    assert!(made("new.rs").contains("by hand"), "it came with the merge");
    assert_eq!(repo.git(&["status", "--porcelain"]).trim(), "?? own.rs");
}

#[test]
fn a_settled_file_with_marks_again_stops_the_merge() {
    let repo = settled();
    repo.write("cart.rs", "one\n<<<<<<< mine\nTWO\n");
    let refused = finish_merging(&repo.root);
    assert!(matches!(refused, Err(GitError::Conflicted(file)) if file == "cart.rs"));
    assert!(merging(&repo.root).unwrap().is_some(), "it stays open");
}

#[test]
fn a_merge_given_up_leaves_every_byte_as_it_was() {
    let repo = two_branches();
    let stands = || {
        (
            repo.git(&["rev-parse", "HEAD"]),
            repo.git(&["ls-files", "-s"]),
        )
    };
    let before = stands();
    merge_here(&repo.root, "main").unwrap();
    repo.write("cart.rs", "half done\n");
    settle(&repo.path("cart.rs")).unwrap();
    give_up_merging(&repo.root).unwrap();
    assert_eq!(stands(), before);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert_eq!(repo.read("left.rs"), "left, and mine\n");
    assert!(!repo.path("new.rs").exists() && !repo.path("taken.rs").exists());
    give_up_merging(&repo.root).unwrap();
}

#[test]
fn a_merge_without_conflicts_is_made_at_once() {
    let repo = Repo::new();
    repo.write("a.rs", "a\n");
    repo.commit_all("first");
    repo.git(&["checkout", "--quiet", "-b", "splits"]);
    repo.write("b.rs", "b\n");
    repo.commit_all("mine");
    assert_eq!(merge_here(&repo.root, "main").unwrap(), Begun::Nothing);
    repo.git(&["checkout", "--quiet", "main"]);
    repo.write("c.rs", "c\n");
    repo.commit_all("theirs");
    repo.git(&["checkout", "--quiet", "splits"]);
    let begun = merge_here(&repo.root, "main").unwrap();
    assert!(matches!(begun, Begun::Whole(_)), "{begun:?}");
    assert!(repo.path("c.rs").exists());
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

#[test]
fn work_nobody_committed_is_not_mixed_into_a_merge() {
    let repo = two_branches();
    repo.write("cart.rs", "not saved in git\n");
    let refused = merge_here(&repo.root, "main");
    assert!(matches!(refused, Err(GitError::EditsInTheWay(files)) if files == ["cart.rs"]));
    assert_eq!(repo.read("cart.rs"), "not saved in git\n");
    repo.git(&["checkout", "--", "cart.rs"]);
    repo.write("new.rs", "only here\n");
    let refused = merge_here(&repo.root, "main");
    assert!(matches!(refused, Err(GitError::EditsInTheWay(files)) if files == ["new.rs"]));
    assert_eq!(repo.read("new.rs"), "only here\n");
    assert_eq!(merging(&repo.root).unwrap(), None);
    let nowhere = merge_here(&repo.root, "--upload-pack=x");
    assert!(matches!(nowhere, Err(GitError::InvalidName(_))));
}

#[test]
fn a_file_that_is_only_here_stays_when_the_merge_is_given_up() {
    let repo = two_branches();
    repo.write("draft of mine.txt", "nobody committed it\n");
    merge_here(&repo.root, "main").unwrap();
    assert!(left(&repo).iter().all(|path| path != "draft of mine.txt"));
    give_up_merging(&repo.root).unwrap();
    assert_eq!(repo.read("draft of mine.txt"), "nobody committed it\n");
}

#[test]
fn a_merge_begun_in_the_terminal_is_known_too() {
    let repo = two_branches();
    let begun = try_git(&repo.root, &["merge", "main"]);
    assert!(!begun.status.success());
    assert_eq!(left(&repo).len(), 5);
    git(&repo.root, &["merge", "--abort"]);
}

#[test]
fn a_file_with_a_mark_in_it_is_not_settled() {
    let repo = two_branches();
    merge_here(&repo.root, "main").unwrap();
    let whole = repo.read("cart.rs");
    let begins = whole
        .replacen("=======\n", "", 2)
        .replace(">>>>>>> main\n", "");
    let ends = whole.replace("<<<<<<< HEAD\n", "");
    for text in [&whole, &begins, &ends] {
        repo.write("cart.rs", text);
        let told = settle(&repo.path("cart.rs")).unwrap();
        assert_eq!(told, Settled::HasMarks, "{text}");
        assert!(left(&repo).contains(&"cart.rs".to_owned()), "{text}");
    }
    repo.write("cart.rs", "let mark = \"<<<<<<< HEAD\";\n");
    settle(&repo.path("cart.rs")).unwrap();
    assert!(!left(&repo).contains(&"cart.rs".to_owned()));
}

#[test]
fn a_file_seen_before_git_has_written_its_list_is_waited_for() {
    let repo = two_branches();
    let (list, lock) = (repo.path(".git/index"), repo.path(".git/index.lock"));
    let before = fs::read(&list).unwrap();
    merge_here(&repo.root, "main").unwrap();
    let after = fs::read(&list).unwrap();
    fs::write(&list, before).unwrap();
    assert!(!is_parted(&repo.path("cart.rs")));
    fs::write(&lock, "").unwrap();
    let writes = thread::spawn(move || {
        thread::sleep(Duration::from_millis(200));
        fs::write(&list, after).unwrap();
        fs::remove_file(&lock).unwrap();
    });
    assert!(is_parted(&repo.path("cart.rs")));
    writes.join().unwrap();
}

fn theirs_adds_an_ignored_file(with_conflict: bool) -> Repo {
    let repo = Repo::new();
    repo.write(".gitignore", "*.log\n");
    repo.write("a.txt", "new\n");
    if with_conflict {
        repo.write("c.txt", "base\n");
    }
    repo.commit_all("base");
    repo.git(&["checkout", "--quiet", "-b", "splits"]);
    repo.write("mine.txt", "mine\n");
    if with_conflict {
        repo.write("c.txt", "mine\n");
    }
    repo.commit_all("mine");
    repo.git(&["checkout", "--quiet", "main"]);
    repo.write("a.txt", "old\n");
    repo.write("b/c/d.txt", "theirs\n");
    repo.write("z.log", "theirs\n");
    repo.git(&["add", "--force", "z.log"]);
    if with_conflict {
        repo.write("c.txt", "theirs\n");
    }
    repo.commit_all("theirs");
    repo.git(&["checkout", "--quiet", "splits"]);
    repo
}

fn plants_when_the_old_text_comes_back(repo: &Repo) {
    let (place, done) = (repo.path("z.log"), repo.path(".git/planted"));
    let script = format!(
        "text=$(cat); if [ \"$text\" = old ] && (echo 'an hour of work' > '{}') 2>/dev/null; then touch '{}'; fi; printf '%s\\n' \"$text\"",
        place.display(),
        done.display()
    );
    repo.runs("filter.plant.smudge", &script);
    let attributes = repo.path(".git/info/attributes");
    fs::create_dir_all(attributes.parent().unwrap()).unwrap();
    fs::write(attributes, "a.txt filter=plant\n").unwrap();
}

#[test]
fn an_ignored_file_cannot_be_planted_and_overwritten_during_merge_here() {
    for with_conflict in [false, true] {
        let repo = theirs_adds_an_ignored_file(with_conflict);
        plants_when_the_old_text_comes_back(&repo);
        let begun = merge_here(&repo.root, "main").unwrap();
        assert!(
            !repo.path(".git/planted").exists(),
            "with_conflict={with_conflict}"
        );
        assert_eq!(repo.read("z.log"), "theirs\n");
        assert_eq!(repo.read("b/c/d.txt"), "theirs\n");
        if with_conflict {
            assert_eq!(begun, Begun::Parted(vec!["c.txt".to_owned()]));
        } else {
            assert!(matches!(begun, Begun::Whole(_)), "{begun:?}");
        }
    }
}

#[test]
fn an_ignored_file_already_in_the_way_stops_merge_here() {
    let repo = theirs_adds_an_ignored_file(false);
    repo.write("z.log", "an hour of work\n");
    let ended = merge_here(&repo.root, "main");
    assert!(
        matches!(&ended, Err(GitError::InTheWay(files)) if files == &["z.log"]),
        "{ended:?}"
    );
    assert_eq!(repo.read("z.log"), "an hour of work\n");
    assert!(!repo.path("b").exists());
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}
