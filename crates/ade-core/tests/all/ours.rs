use ade_core::deeds::{self, Namesake};
use ade_core::guard::foreign::is_quiet;
use ade_core::guard::{self, Kind};
use ade_core::wish::{Act, Wish};
use ade_words::{Tongue, here};

const OURS: &str = "mcp__usta__draw_picture";
const OF_OTHERS: [(&str, &str, &str); 6] = [
    ("mcp__usta__x__draw_picture", "usta__x", "draw_picture"),
    ("mcp__usta___draw_picture", "usta_", "draw_picture"),
    ("mcp__usta__no_such_tool", "usta", "no_such_tool"),
    ("mcp__Usta__draw_picture", "Usta", "draw_picture"),
    (
        "mcp__ust\u{430}__draw_picture",
        "ust\u{430}",
        "draw_picture",
    ),
    (
        "mcp__usta__draw_picture__extra",
        "usta__draw_picture",
        "extra",
    ),
];

#[test]
fn only_a_tool_of_the_catalogue_under_our_name_is_ours() {
    assert!(deeds::is_ours(OURS));
    assert!(is_quiet(OURS));
    assert!(deeds::of(OURS).is_some());
    assert!(deeds::is_silent(OURS));
    assert_eq!(deeds::other_server(OURS), None);
    assert_eq!(deeds::of_a_server(OURS), Some(("usta", "draw_picture")));
    assert_eq!(Wish::of_request(OURS, "").abroad(), None);
    for (tool, server, name) in OF_OTHERS {
        assert!(!deeds::is_ours(tool), "{tool}");
        assert!(!is_quiet(tool), "{tool} is asked about");
        assert!(deeds::of(tool).is_none(), "{tool} has none of our words");
        assert!(!deeds::is_silent(tool), "{tool} is shown");
        assert!(deeds::other_server(tool).is_some(), "{tool} has a server");
        assert_eq!(deeds::of_a_server(tool), Some((server, name)), "{tool}");
        let wish = Wish::of_request(tool, "");
        let abroad = wish.abroad().unwrap_or_else(|| panic!("{tool}"));
        assert!(abroad.looks_like_ours(), "{tool} says that it is not ours");
    }
}

#[test]
fn every_tool_of_the_catalogue_is_ours_by_its_whole_name_and_no_other_way() {
    let mut tools = deeds::own_tools().peekable();
    assert!(tools.peek().is_some());
    for tool in tools {
        let spoken = deeds::spoken(tool);
        assert_eq!(spoken, format!("mcp__usta__{tool}"));
        assert!(deeds::is_ours(&spoken), "{spoken}");
        for other in [
            format!("{spoken}_"),
            format!("{spoken}__x"),
            format!("mcp__usta__x__{tool}"),
            format!("mcp__usta___{tool}"),
            format!("mcp__usta_{tool}"),
            format!("mcp__USTA__{tool}"),
            format!("usta: {tool}"),
            tool.to_owned(),
            spoken.to_uppercase(),
        ] {
            assert!(!deeds::is_ours(&other), "{other}");
        }
    }
}

#[test]
fn a_name_that_carries_ours_or_looks_like_it_is_known() {
    for same in [
        "usta",
        "Usta",
        "USTA",
        "usta_",
        "_usta",
        "u.s.t.a",
        "usta\u{200b}",
    ] {
        assert_eq!(deeds::namesake(same), Some(Namesake::Same), "{same:?}");
    }
    for alike in [
        "usta__x",
        "usta_2",
        "usta-tools",
        "Usta_x",
        "usta tools",
        "usta.docs",
        "usta2",
        "usta\u{200b}x",
        "ust\u{430}",
        "u\u{455}ta",
        "\u{3c5}sta",
        "UST\u{410}",
        "ust\u{430}__x",
        "\u{fc}sta",
        "\u{ff55}\u{ff53}\u{ff54}\u{ff41}",
    ] {
        assert_eq!(deeds::namesake(alike), Some(Namesake::Alike), "{alike:?}");
    }
    for other in [
        "",
        "github",
        "ustack",
        "sustain",
        "my-usta",
        "ust",
        "\u{442}\u{435}\u{441}\u{442}",
        "us_ta_x",
    ] {
        assert_eq!(deeds::namesake(other), None, "{other:?}");
    }
    for (server, looks) in [
        ("claude_ai_Usta", true),
        ("plugin_usta_tools", true),
        ("usta__x", true),
        ("plugin_figma_figma", false),
        ("claude_ai_Linear", false),
    ] {
        assert_eq!(deeds::looks_like_ours(server), looks, "{server}");
    }
}

#[test]
fn a_server_named_like_ours_is_shown_as_it_is_written() {
    for (tool, label) in [
        ("mcp__usta__x__draw_picture", "usta__x: draw picture"),
        ("mcp__usta___draw_picture", "usta_: draw picture"),
        ("mcp__usta__no_such_tool", "Usta: no such tool"),
        ("mcp__Usta__draw_picture", "Usta: draw picture"),
        ("mcp__ust\u{430}__draw_picture", "ust⟨U+0430⟩: draw picture"),
        (
            "mcp__claude_ai_Usta__get_notes",
            "claude_ai_Usta: get notes",
        ),
        ("mcp__github__a__b", "GitHub: a b"),
    ] {
        assert_eq!(deeds::label(tool), label);
    }
    assert_eq!(deeds::spelled_out("usta\u{200b}"), "usta⟨U+200B⟩");
    for (tongue, told) in [
        (
            Tongue::English,
            "May change data on the MCP server usta__x. This is not Usta’s own server.",
        ),
        (
            Tongue::Russian,
            "Может изменить данные на MCP-сервере usta__x. Это не сервер самой Usta.",
        ),
        (
            Tongue::Kazakh,
            "usta__x MCP серверіндегі деректерді өзгертуі мүмкін. Бұл Usta-ның өз сервері емес.",
        ),
    ] {
        let _here = here(tongue);
        let wish = Wish::of_request("mcp__usta__x__draw_picture", "");
        assert_eq!(wish.abroad().unwrap().said(), told);
    }
    let _here = here(Tongue::English);
    let said = |tool: &str| Wish::of_request(tool, "").abroad().unwrap().said();
    assert_eq!(
        said("mcp__usta___get_notes"),
        "By its name it reads from the MCP server usta_. This is not Usta’s own server."
    );
    assert_eq!(
        said("mcp__ust\u{430}__create_note"),
        "Changes data on the MCP server ust⟨U+0430⟩. This is not Usta’s own server."
    );
    assert_eq!(
        said("mcp__usta__no_such_tool"),
        "May change data on the MCP server Usta. This is not Usta’s own server."
    );
    assert_eq!(
        said("mcp__linear__get_issue"),
        "By its name it reads from the MCP server Linear."
    );
}

#[test]
fn a_look_alike_is_judged_like_any_server_of_others() {
    let _here = here(Tongue::English);
    for (tool, quiet) in [
        ("mcp__usta__x__get_notes", true),
        ("mcp__usta___list_notes", true),
        ("mcp__usta__x__create_note", false),
        ("mcp__usta___send_notes", false),
        ("mcp__usta__send_notes", false),
    ] {
        assert_eq!(is_quiet(tool), quiet, "{tool}");
    }
    for tool in [
        "mcp__usta__x__delete_notes",
        "mcp__usta___purge_notes",
        "mcp__usta__delete_notes",
        "mcp__Usta__deploy_site",
    ] {
        let guard = guard::by_name(tool).unwrap_or_else(|| panic!("{tool}"));
        assert_eq!(guard.kind, Kind::Final, "{tool}");
    }
    let merges = guard::by_name("mcp__usta__x__merge_pull_request").unwrap();
    assert_eq!(merges.act, Act::MergePullRequest);
    assert_eq!(guard::by_name("mcp__usta__scenario_stop"), None);
}
