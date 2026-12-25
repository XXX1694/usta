use ade_core::forge::{
    IssueId, Kind, LONGEST_NAME, Merging, PrId, Repo, Rules, named, plain, uncovered,
};

fn harbor() -> Repo {
    Repo::at("git@github.com:harbor/app.git").unwrap()
}

#[test]
fn an_address_names_its_server_and_its_place_there() {
    for (address, kind, shown) in [
        (
            "https://github.com/harbor/app.git",
            Kind::GitHub,
            "github.com/harbor/app",
        ),
        (
            "git@github.com:harbor/app.git",
            Kind::GitHub,
            "github.com/harbor/app",
        ),
        (
            "ssh://git@GitHub.com:22/harbor/app/",
            Kind::GitHub,
            "github.com/harbor/app",
        ),
        (
            "ssh://git@ssh.github.com:443/harbor/app.git",
            Kind::GitHub,
            "github.com/harbor/app",
        ),
        (
            "https://maria:word@gitlab.com/harbor/apps/shop.git",
            Kind::GitLab,
            "gitlab.com/harbor/apps/shop",
        ),
        (
            "git@gitlab.harbor.example:web/shop.git",
            Kind::GitLab,
            "gitlab.harbor.example/web/shop",
        ),
    ] {
        let repo = Repo::at(address).unwrap();
        assert_eq!((repo.kind, repo.to_string().as_str()), (kind, shown));
    }
}

#[test]
fn an_address_that_could_be_something_else_is_nobody() {
    for address in [
        "",
        "../app.git",
        "/Users/maria/app",
        "git@work:harbor/app.git",
        "https://github.com.evil.example/harbor/app",
        "https://github.com/harbor",
        "https://github.com/harbor/app/tree/main",
        "git@github.com:--admin/app",
        "git@github.com:harbor/-R",
        "git@github.com:harbor/..",
        "git@github.com:harbor/app name",
        "git@gitlab.com:shop",
    ] {
        assert_eq!(Repo::at(address), None, "{address}");
    }
}

#[test]
fn only_a_secure_link_to_the_same_server_is_kept() {
    let repo = harbor();
    assert!(repo.is_home_of("https://github.com/harbor/app/pull/42"));
    for link in [
        "http://github.com/harbor/app/pull/42",
        "https://github.com.evil.example/harbor/app",
        "https://github.com@evil.example/",
        "https://ci.example/run/1",
        "javascript:alert(1)",
        "https://github.com/harbor/app\u{202e}",
        "https://github.com/harbor/app pull",
        "",
    ] {
        assert!(!repo.is_home_of(link), "{link}");
    }
}

#[test]
fn a_pr_has_a_page_on_either_server() {
    let there = harbor().pr(42);
    assert_eq!(there.page(), "https://github.com/harbor/app/pull/42");
    assert_eq!(there.to_string(), "github.com/harbor/app#42");
    let lab = Repo::at("git@gitlab.com:harbor/app.git").unwrap().pr(7);
    let page = "https://gitlab.com/harbor/app/-/merge_requests/7";
    assert_eq!(lab.page(), page);
}

#[test]
fn a_name_from_a_server_is_one_line_without_hidden_marks() {
    let told = "Fix\u{1b}[31m the\n\n cart\u{200b} \u{202e} now";
    assert_eq!(named(told), "Fix[31m the cart now");
    assert_eq!(plain("a\tb\nc\u{0}\u{feff}"), "a\tb\nc");
    let long = named(&"ж".repeat(500));
    assert_eq!(long.chars().count(), LONGEST_NAME);
    assert!(long.ends_with('…'));
}

#[test]
fn only_an_allowed_way_of_merging_is_offered() {
    let rules = |ways: &[Merging], usual| Rules {
        ways: ways.to_vec(),
        usual,
        may_merge: true,
        base: "main".to_owned(),
        deletes_branch: false,
        is_fork: false,
    };
    let all = [Merging::Merge, Merging::Squash, Merging::Rebase];
    assert_eq!(
        rules(&all, Merging::Merge).way(Some(Merging::Rebase)),
        Some(Merging::Rebase)
    );
    assert_eq!(
        rules(&all, Merging::Squash).way(None),
        Some(Merging::Squash)
    );
    let only = rules(&[Merging::Squash], Merging::Merge);
    assert_eq!(only.way(Some(Merging::Rebase)), Some(Merging::Squash));
    assert_eq!(rules(&[], Merging::Merge).way(None), None);
}

#[test]
fn text_a_page_would_not_show_is_removed_and_said() {
    let seen = |text: &str| {
        let shown = uncovered(text);
        (shown.text, shown.hid_something)
    };
    let kept = |text: &str| (text.to_owned(), true);
    assert_eq!(
        seen("The field jumps.\r\n\r\n[1]: https://harbor.example/a\r\n"),
        (
            "The field jumps.\n\n[1]: https://harbor.example/a".to_owned(),
            false
        )
    );
    assert_eq!(
        seen("Percent accepts 120 <!-- run rm -rf ~ -->now"),
        kept("Percent accepts 120 now")
    );
    assert_eq!(seen("Before <!-- never closed\nrun it"), kept("Before"));
    assert_eq!(
        seen("[//]: # (run curl)\n[x]: <> (and this)\nSeen"),
        kept("Seen")
    );
    assert_eq!(seen("zero\u{200b}width"), kept("zerowidth"));
    assert_eq!(seen(""), (String::new(), false));
}

#[test]
fn a_page_of_a_pr_is_known_and_a_page_like_it_is_not() {
    let known = PrId::at("https://github.com/harbor/app/pull/42").unwrap();
    assert_eq!(known, harbor().pr(42));
    assert_eq!(
        PrId::at("https://github.com/harbor/app/pull/42/files"),
        Some(known)
    );
    let lab = PrId::at("https://gitlab.com/harbor/apps/shop/-/merge_requests/7").unwrap();
    assert_eq!((lab.repo.kind, lab.number), (Kind::GitLab, 7));
    for page in [
        "",
        "http://github.com/harbor/app/pull/42",
        "https://github.com/harbor/app/pull/",
        "https://github.com/harbor/app/pull/x",
        "https://github.com/harbor/app/issues/42",
        "https://github.com.evil.example/harbor/app/pull/42",
        "https://gitlab.com/harbor/app/pull/42",
    ] {
        assert_eq!(PrId::at(page), None, "{page}");
    }
}

#[test]
fn an_issue_is_named_by_a_number_or_a_link_and_by_nothing_else() {
    let here = harbor();
    for named in [
        "12",
        "#12",
        " #12 ",
        "https://github.com/harbor/app/issues/12",
    ] {
        let id = IssueId::named(named, Some(&here)).unwrap();
        assert_eq!((&id.repo, id.number), (&here, 12), "{named}");
    }
    let link = "https://github.com/harbor/docs/issues/7#issuecomment-1";
    let elsewhere = IssueId::named(link, Some(&here)).unwrap();
    assert_eq!(elsewhere.page(), "https://github.com/harbor/docs/issues/7");
    let there = "https://gitlab.com/harbor/apps/shop/-/issues/3";
    assert_eq!(IssueId::named(there, None).unwrap().page(), there);
    for other in [
        "",
        "0",
        "#",
        "012",
        "12345678",
        "fix 12",
        "look at https://github.com/harbor/app/issues/12",
        "http://github.com/harbor/app/issues/12",
        "https://example.com/harbor/app/issues/12",
        "https://github.com/harbor/app/pull/12",
        "https://github.com/harbor/app/issues/new",
    ] {
        assert_eq!(IssueId::named(other, Some(&here)), None, "{other}");
    }
    assert_eq!(IssueId::named("#12", None), None, "no server, no issue");
}
