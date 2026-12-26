use std::fs;
use std::time::{Duration, Instant};

use ade_bridge::Forwarder;
use ade_core::{
    BusEvent, Notice, PREFS_FILE, PermissionDecision, PhoneLack, PhoneLink, PhoneNews, QueueDraft,
    QueueStep, SessionId, Settled, Store, TaskSession, TraceEvent, TracePayload, UserReply, time,
};
use ade_host::launch::NightPhone;
use ade_host::wire::{Outfit, ToHost, ToWindow};

use crate::window::PATIENCE;
use crate::yard::{Yard, a_folder_with_a_shop, executable, outfit};

const LINK: &str = "https://claude.ai/code/session_1";
const FIRST: u64 = 2;
const SECOND: u64 = 3;
const AGENT: &str = r#"#!/bin/sh
talk="@ROOT@/talk-$USTA_SESSION.jsonl"
rule='────────────────────────────────────────'
hook() {
  printf '{"hook_event_name":"%s","session_id":"c0de-%s","cwd":"%s","transcript_path":"%s","permission_mode":"default"%s}' "$2" "$USTA_SESSION" "$PWD" "$talk" "$3" |
    '@HOOK@' "$1" "$2"
}
rests() {
  printf '\033[2J\033[H%s\r\n%s\r\n> %s\r\n%s\r\n' "$2" "$rule" "$1" "$rule"
}
menu() {
  printf '\033[2J\033[H%s\r\n Bash command\r\n   make world\r\n Do you want to proceed?\r\n ❯ 1. Yes\r\n   2. No\r\n\r\n Esc to cancel\r\n' "$rule"
}
links() {
  rests
  if [ -e '@ROOT@/refuses' ]; then
    sed 's/$/\r/' '@ROOT@/refuses'
    return
  fi
  export CLAUDE_CODE_BRIDGE_SESSION_ID=cse_1
  at="$(date -u -v+1S +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"type":"system","subtype":"bridge_status","timestamp":"%s","url":"@LINK@"}\n' "$at" >> "$talk"
}
leaves() {
  menu
  while [ ! -e '@ROOT@/disconnects' ]; do sleep 0.05; done
  unset CLAUDE_CODE_BRIDGE_SESSION_ID
  rests '' '> /remote-control   Remote Control disconnected.'
}
stty -echo
printf '\033[?2004h'
for word in "$@"; do printf '%s|' "$word"; done >> '@ROOT@/started'
echo >> '@ROOT@/started'
rests
hook notify SessionStart ',"source":"startup"'
case " $* " in *' --remote-control '*) links ;; esac
[ ! -e '@ROOT@/every-session' ] || links
while IFS= read -r line; do
  text="$(printf '%s' "$line" | sed 's/.*200~//; s/.\[201~.*//')"
  echo "$text" >> '@ROOT@/heard'
  if [ "$text" = /remote-control ]; then
    if [ -n "$CLAUDE_CODE_BRIDGE_SESSION_ID" ]; then leaves; else links; fi
    continue
  fi
  case "$text" in *drops*) unset CLAUDE_CODE_BRIDGE_SESSION_ID ;; esac
  hook notify UserPromptSubmit ",\"prompt\":\"$text\""
  call=',"tool_name":"Bash","tool_use_id":"t1","tool_input":{"command":"make world"}'
  case "$text" in
  *holds*) while [ ! -e '@ROOT@/let-go' ]; do sleep 0.05; done ;;
  *asks*)
    hook notify PreToolUse "$call"
    hook ask PermissionRequest "$call" > '@ROOT@/answer'
    menu
    while [ ! -e '@ROOT@/allowed-there' ]; do sleep 0.05; done
    rests
    while [ ! -e '@ROOT@/let-go' ]; do sleep 0.05; done
    hook notify PostToolUse "$call,\"tool_response\":{\"stdout\":\"\",\"stderr\":\"\"}"
    ;;
  esac
  echo "$text" >> result.txt
  case "$text" in *drafts*) rests 'half a thought' ;; esac
  hook ask Stop ',"last_assistant_message":"It is done"' > /dev/null
  case "$text" in *drafts*)
    while [ ! -e '@ROOT@/clears' ]; do sleep 0.05; done
    rests
    ;;
  esac
done
"#;

async fn opens() -> Yard {
    let (folder, shop) = a_folder_with_a_shop();
    let root = folder.path().canonicalize().unwrap();
    let hook = Forwarder::at(folder.path()).script.display().to_string();
    let agent = AGENT.replace("@HOOK@", &hook).replace("@LINK@", LINK);
    let agent = agent.replace("@ROOT@", &root.display().to_string());
    executable(&root.join("claude"), &agent);
    Yard::over(folder, shop).await
}

async fn session_is(
    yard: &mut Yard,
    what: &str,
    is_so: impl Fn(&TaskSession) -> bool,
) -> TaskSession {
    let begun = Instant::now();
    loop {
        assert!(begun.elapsed() < PATIENCE, "{what}");
        let ToWindow::Event(written) = yard.window.hears().await else {
            continue;
        };
        if let BusEvent::Session(session) = ade_core::wire::read(&written).unwrap()
            && is_so(&session)
        {
            return TaskSession::clone(&session);
        }
    }
}

async fn types(yard: &mut Yard, text: &str) {
    let terminal = yard.terminal.unwrap();
    let bytes = format!("{text}\r").into_bytes();
    yard.window.says(ToHost::Input(terminal, bytes)).await;
}

async fn says(yard: &mut Yard, letter: u64, session: SessionId, news: PhoneNews) {
    let reply = UserReply::Phone {
        session_id: session,
        news,
    };
    let written = ade_core::wire::write(&BusEvent::Reply(reply.into())).unwrap();
    yard.window.says(ToHost::Publish(letter, written)).await;
}

async fn wears(yard: &mut Yard, phone: NightPhone) {
    let outfit = Outfit {
        phone,
        ..outfit(yard.house.folder.path())
    };
    yard.window.says(ToHost::Outfit(outfit)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_chat_goes_to_the_phone_once_and_only_after_its_turn() {
    let mut yard = opens().await;
    let chat = yard.begins_a_chat().await.id;
    session_is(&mut yard, "the agent to stand", |it| it.heard_at.is_some()).await;
    types(&mut yard, "one holds").await;
    session_is(&mut yard, "a turn", |it| it.main_agent_works()).await;
    says(&mut yard, FIRST, chat, PhoneNews::Wanted).await;
    let waits = |it: &TaskSession| it.phone.link == PhoneLink::AfterTheTurn;
    session_is(&mut yard, "the wish to wait", waits).await;
    tokio::time::sleep(Duration::from_millis(1_500)).await;
    assert_eq!(
        yard.read("heard"),
        "one holds\n",
        "the turn is not disturbed"
    );
    fs::write(yard.at("let-go"), "").unwrap();
    let is_linked = |it: &TaskSession| it.phone.link.url() == Some(LINK);
    let linked = session_is(&mut yard, "the link", is_linked).await;
    assert_eq!(linked.phone.wanted, Some(true));
    tokio::time::sleep(Duration::from_millis(1_500)).await;
    assert_eq!(yard.read("heard"), "one holds\n/remote-control\n", "once");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_chat_that_went_to_the_phone_by_itself_is_shown_and_not_sent_again() {
    let mut yard = opens().await;
    fs::write(yard.at("every-session"), "").unwrap();
    let chat = yard.begins_a_chat().await.id;
    let is_linked = |it: &TaskSession| it.phone.link.url() == Some(LINK);
    let linked = session_is(&mut yard, "the link", is_linked).await;
    assert_eq!(linked.phone.wanted, None, "nobody asked for it");
    says(&mut yard, FIRST, chat, PhoneNews::Wanted).await;
    let is_wanted = |it: &TaskSession| it.phone.wanted == Some(true);
    session_is(&mut yard, "the wish", is_wanted).await;
    tokio::time::sleep(Duration::from_millis(1_500)).await;
    assert_eq!(yard.read("heard"), "", "it is there, nothing is typed");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refusal_is_told_by_its_reason_and_the_chat_goes_on() {
    let mut yard = opens().await;
    let said = "  ⎿  Remote Control requires a claude.ai subscription. Run `claude auth login`\n     \
        to sign in with your claude.ai account.\n";
    fs::write(yard.at("refuses"), said).unwrap();
    let chat = yard.begins_a_chat().await.id;
    session_is(&mut yard, "the agent to stand", |it| it.heard_at.is_some()).await;
    says(&mut yard, FIRST, chat, PhoneNews::Wanted).await;
    let is_refused = |it: &TaskSession| matches!(it.phone.link, PhoneLink::Refused { .. });
    let refused = session_is(&mut yard, "the refusal", is_refused).await;
    let lack = PhoneLack::NoPlan;
    assert_eq!(refused.phone.link, PhoneLink::Refused { lack });
    types(&mut yard, "plain work").await;
    session_is(&mut yard, "the next turn", |it| it.main_agent_works()).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_long_command_allowed_on_the_phone_closes_its_card_at_once() {
    let mut yard = opens().await;
    fs::write(yard.at(PREFS_FILE), "{\"phone_asks\": \"shown\"}").unwrap();
    let chat = yard.begins_a_chat().await.id;
    session_is(&mut yard, "the agent to stand", |it| it.heard_at.is_some()).await;
    says(&mut yard, FIRST, chat, PhoneNews::Wanted).await;
    session_is(&mut yard, "the link", |it| it.phone.link.is_on()).await;
    types(&mut yard, "it asks").await;
    let card = yard.shows_a_card().await;
    assert!(card.is_shown_elsewhere());
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert_eq!(yard.read("answer"), "", "the hook let it go");
    fs::write(yard.at("allowed-there"), "").unwrap();
    let begun = Instant::now();
    let closed = is_decided(&mut yard, &card).await;
    let took = begun.elapsed();
    let elsewhere = Some(Settled::Elsewhere);
    assert_eq!(closed, (PermissionDecision::Cancelled, elsewhere));
    assert!(took < Duration::from_secs(10), "{took:?}");
    assert!(!yard.at("let-go").exists(), "the command still runs");
    fs::write(yard.at("let-go"), "").unwrap();
    let known = is_decided(&mut yard, &card).await;
    assert_eq!(known, (PermissionDecision::AllowOnce, elsewhere));
}

async fn is_decided(yard: &mut Yard, card: &TraceEvent) -> (PermissionDecision, Option<Settled>) {
    let begun = Instant::now();
    loop {
        assert!(begun.elapsed() < PATIENCE, "the card is not decided");
        let ToWindow::Event(written) = yard.window.hears().await else {
            continue;
        };
        if let BusEvent::Trace(row) = ade_core::wire::read(&written).unwrap()
            && row.id == card.id
            && let TracePayload::Permission {
                decision: Some(decision),
                settled,
                ..
            } = &row.payload
        {
            return (*decision, *settled);
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_night_on_the_phone_takes_every_task_along_but_the_one_that_stays() {
    let mut yard = opens().await;
    let always = NightPhone {
        always: true,
        lack: None,
    };
    wears(&mut yard, always).await;
    let goes = yard.adds(yard.draft("fix the total")).await;
    yard.is_in(goes, QueueStep::Done).await;
    let stays = QueueDraft {
        phone: Some(false),
        ..yard.draft("tidy the shop")
    };
    let stays = yard.adds(stays).await;
    yard.is_in(stays, QueueStep::Done).await;
    let started = yard.read("started");
    let lines: Vec<&str> = started.lines().collect();
    assert_eq!(lines.len(), 2, "{started}");
    assert!(
        lines[0].contains("|--remote-control|fix the total|"),
        "{started}"
    );
    assert!(!lines[1].contains("--remote-control"), "{started}");
    assert!(
        lines[1].contains("\"disableRemoteControl\":true"),
        "{started}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_night_without_a_sign_in_for_the_phone_works_all_the_same_and_says_so() {
    let mut yard = opens().await;
    let key = PhoneLack::Key(Some("ANTHROPIC_API_KEY".to_owned()));
    let lacking = NightPhone {
        always: true,
        lack: Some(key.clone()),
    };
    wears(&mut yard, lacking).await;
    let id = yard.adds(yard.draft("fix the total")).await;
    yard.is_in(id, QueueStep::Done).await;
    assert!(!yard.read("started").contains("--remote-control"));
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let begun = Instant::now();
    let morning = loop {
        if let Some(morning) = store.mornings().unwrap().pop() {
            break morning;
        }
        assert!(begun.elapsed() < PATIENCE, "nothing is told in the morning");
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert!(morning.notices.contains(&Notice::WithoutAPhone(key)));
}

async fn is_linked(yard: &mut Yard, letter: u64, chat: SessionId) -> TaskSession {
    says(yard, letter, chat, PhoneNews::Wanted).await;
    let is_linked = |it: &TaskSession| it.phone.link.url() == Some(LINK);
    session_is(yard, "the link", is_linked).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lost_phone_is_connected_again_by_a_new_command() {
    let mut yard = opens().await;
    let chat = yard.begins_a_chat().await.id;
    session_is(&mut yard, "the agent to stand", |it| it.heard_at.is_some()).await;
    is_linked(&mut yard, FIRST, chat).await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    types(&mut yard, "it drops").await;
    let is_lost = |it: &TaskSession| matches!(it.phone.link, PhoneLink::Lost { .. });
    session_is(&mut yard, "the phone to be lost", is_lost).await;
    types(&mut yard, "it goes on").await;
    session_is(&mut yard, "another turn", |it| it.main_agent_works()).await;
    let has_rested = |it: &TaskSession| !it.main_agent_works();
    let rested = session_is(&mut yard, "its end", has_rested).await;
    assert!(is_lost(&rested), "the old line of the talk revives nothing");
    is_linked(&mut yard, SECOND, chat).await;
    let heard = yard.read("heard");
    let all = "/remote-control\nit drops\nit goes on\n/remote-control\n";
    assert_eq!(heard, all);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_draft_in_the_terminal_is_waited_out_and_never_sent_along() {
    let mut yard = opens().await;
    let chat = yard.begins_a_chat().await.id;
    session_is(&mut yard, "the agent to stand", |it| it.heard_at.is_some()).await;
    types(&mut yard, "one drafts").await;
    session_is(&mut yard, "a turn", |it| it.main_agent_works()).await;
    says(&mut yard, FIRST, chat, PhoneNews::Wanted).await;
    let is_over = |it: &TaskSession| !it.main_agent_works() && it.phone.link.is_awaited();
    session_is(&mut yard, "the turn to end", is_over).await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    let cleared_at = time::now();
    fs::write(yard.at("clears"), "").unwrap();
    let is_asked = |it: &TaskSession| matches!(it.phone.link, PhoneLink::Asked { .. });
    let asked = session_is(&mut yard, "the command", is_asked).await;
    let PhoneLink::Asked { since } = asked.phone.link else {
        unreachable!();
    };
    assert!(since >= cleared_at, "typed into the words of the person");
    let is_linked = |it: &TaskSession| it.phone.link.url() == Some(LINK);
    session_is(&mut yard, "the link", is_linked).await;
    assert_eq!(yard.read("heard"), "one drafts\n/remote-control\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_the_person_disconnected_is_seen_to_leave() {
    let mut yard = opens().await;
    let chat = yard.begins_a_chat().await.id;
    session_is(&mut yard, "the agent to stand", |it| it.heard_at.is_some()).await;
    is_linked(&mut yard, FIRST, chat).await;
    says(&mut yard, SECOND, chat, PhoneNews::NotWanted).await;
    types(&mut yard, "/remote-control").await;
    let is_unwanted = |it: &TaskSession| it.phone.wanted == Some(false);
    let asked = session_is(&mut yard, "the wish", is_unwanted).await;
    assert!(asked.phone.link.is_on(), "nothing is pressed yet");
    fs::write(yard.at("disconnects"), "").unwrap();
    let has_left = |it: &TaskSession| it.phone.link == PhoneLink::Off;
    let gone = session_is(&mut yard, "the phone to leave", has_left).await;
    assert_eq!(gone.phone.wanted, Some(false), "nothing was lost");
}
