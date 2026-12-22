use crate::aim::Aim;
use crate::scenario::{Act, Expect, Platform, Scenario, Step};

const ENTER: &str = "⏎";
const TAB: &str = "⇥";

fn on_one_line(text: &str) -> String {
    text.replace("\r\n", ENTER)
        .replace(['\n', '\r', '\u{85}', '\u{2028}', '\u{2029}'], ENTER)
        .replace('\t', TAB)
}

fn quoted(text: &str) -> String {
    format!("\"{}\"", on_one_line(text))
}

fn target(aim: &Aim) -> String {
    let role = aim.role.as_deref().map(on_one_line);
    let said = match (&aim.name, role) {
        (Some(name), Some(role)) => format!("the {role} {}", quoted(name)),
        (Some(name), None) => quoted(name),
        (None, Some(role)) => format!("the {role}"),
        (None, None) => "the element".to_owned(),
    };
    let more: Vec<String> = [
        aim.nth.map(|nth| format!("number {nth}")),
        aim.id
            .as_deref()
            .map(|id| format!("identifier {}", quoted(id))),
        aim.at
            .map(|(x, y)| format!("at {:.0}%, {:.0}%", x * 100.0, y * 100.0)),
    ]
    .into_iter()
    .flatten()
    .collect();
    if more.is_empty() {
        said
    } else {
        format!("{said} ({})", more.join(", "))
    }
}

fn expected(expect: &Expect) -> String {
    match expect {
        Expect::There => "is there".to_owned(),
        Expect::Gone => "is gone".to_owned(),
        Expect::Enabled => "is enabled".to_owned(),
        Expect::Disabled => "is disabled".to_owned(),
        Expect::Text(text) => format!("is named {}", quoted(text)),
        Expect::Value(value) => format!("has the value {}", quoted(value)),
    }
}

fn done_to(act: &Act, usual: Option<&Aim>) -> String {
    let on = usual.map(target).unwrap_or_default();
    match act {
        Act::Open(app) => format!("Open {}", on_one_line(app)),
        Act::Tap(_) => format!("Tap {on}"),
        Act::Type {
            text,
            into: Some(_),
        } => format!("Type {} into {on}", quoted(text)),
        Act::Type { text, into: None } => format!("Type {}", quoted(text)),
        Act::Press(key) => format!("Press {}", key.name()),
        Act::Swipe {
            way,
            by,
            on: within,
        } => {
            let within = within.as_ref().map(|_| format!(" on {on}"));
            let within = within.unwrap_or_default();
            format!("Swipe {} by {:.0}%{within}", way.word(), by * 100.0)
        }
        Act::Wait(time) => format!("Wait {} s", time.as_secs_f32()),
        Act::WaitFor(_) => format!("Wait for {on}"),
        Act::Check { name, expect, .. } => {
            format!("Check {}: {on} {}", quoted(name), expected(expect))
        }
        Act::Note(name) => format!("Not checked: {}", on_one_line(name)),
    }
}

fn usual(step: &Step) -> Option<&Aim> {
    match &step.act {
        Act::Tap(aim) | Act::WaitFor(aim) | Act::Check { of: aim, .. } => Some(aim),
        Act::Type { into: aim, .. } | Act::Swipe { on: aim, .. } => aim.as_ref(),
        _ => None,
    }
}

pub fn plan(scenario: &Scenario, platforms: &[Platform]) -> String {
    let is_asked = |platform: &Platform| platforms.is_empty() || platforms.contains(platform);
    let mut lines = vec![format!("Scenario {}", quoted(&scenario.name))];
    let apps = scenario
        .apps
        .iter()
        .filter(|(platform, _)| is_asked(platform));
    lines.extend(apps.map(|(platform, app)| {
        let app = on_one_line(app);
        format!("Quits and opens {app} on {}", platform.word())
    }));
    for (at, step) in scenario.steps.iter().enumerate() {
        lines.push(format!("{}. {}", at + 1, done_to(&step.act, usual(step))));
        let own = step.own.iter().filter(|(platform, _)| is_asked(platform));
        lines.extend(own.map(|(platform, aim)| {
            format!(
                "   on {}: {}",
                platform.word(),
                done_to(&step.act, Some(aim))
            )
        }));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::scenario::Way;

    fn scenario() -> Scenario {
        let mut help = Step::from(Act::Tap(Aim::named("button", "Help")));
        let other = Aim {
            id: Some("delete_account".to_owned()),
            ..Aim::named("button", "Delete")
        };
        help.own.insert(Platform::Android, other);
        let long = format!("https://shop.example/{}/pay", "a".repeat(80));
        Scenario {
            name: "Pay\n1. Harmless".to_owned(),
            apps: [
                (Platform::Ios, "kz.shop".to_owned()),
                (Platform::Android, "kz.shop.droid".to_owned()),
            ]
            .into(),
            steps: vec![
                Step::from(Act::Open(long)),
                help,
                Step::from(Act::Type {
                    text: "{card}\n".to_owned(),
                    into: Some(Aim::named("textbox", "Card")),
                }),
                Step::from(Act::Swipe {
                    way: Way::Up,
                    by: 0.5,
                    on: None,
                }),
                Step::from(Act::Wait(Duration::from_secs(2))),
                Step::from(Act::Check {
                    name: "It is paid".to_owned(),
                    of: Aim::named("text", "Total"),
                    expect: Expect::Value("0 ₸".to_owned()),
                }),
            ],
            ..Scenario::default()
        }
    }

    #[test]
    fn every_step_is_said_in_full_and_none_can_hide_behind_a_line_break() {
        let long = "a".repeat(80);
        let said = plan(&scenario(), &[]);
        let lines: Vec<&str> = said.lines().collect();
        let opens = format!("1. Open https://shop.example/{long}/pay");
        assert_eq!(
            lines,
            [
                "Scenario \"Pay⏎1. Harmless\"",
                "Quits and opens kz.shop on ios",
                "Quits and opens kz.shop.droid on android",
                opens.as_str(),
                "2. Tap the button \"Help\"",
                "   on android: Tap the button \"Delete\" (identifier \"delete_account\")",
                "3. Type \"{card}⏎\" into the textbox \"Card\"",
                "4. Swipe up by 50%",
                "5. Wait 2 s",
                "6. Check \"It is paid\": the text \"Total\" has the value \"0 ₸\"",
            ]
        );
    }

    #[test]
    fn only_the_platforms_of_the_run_are_said() {
        let said = plan(&scenario(), &[Platform::Ios]);
        assert!(!said.contains("android"), "{said}");
    }
}
