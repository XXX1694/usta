use std::path::PathBuf;

use super::Fault;
use crate::trouble::report::Versions;
use ade_core::veil::{Values, scrubbed, scrubbed_lines};

const LEFT_OUT: &str = "What the project itself printed is left out, it may hold your work.";
const BRANCH: &str = "<branch>";
const ARROW: &str = " -> ";

pub(super) fn hiding(mut fault: Fault, folders: &[PathBuf]) -> Fault {
    let secrets = folders.iter().map(|folder| ade_git::secrets_of(folder));
    let secrets: Vec<Values> = secrets.collect();
    let secrets = Values::together(&secrets);
    let veiled = fault.raw.as_deref().and_then(|raw| secrets.veiled(raw));
    fault.raw = veiled.or(fault.raw);
    fault
}

pub(super) fn report(fault: &Fault, versions: &Versions) -> String {
    let mut lines = vec![versions.line(), format!("Trouble: {}", fault.name)];
    match &fault.raw {
        Some(_) if fault.is_private => lines.push(LEFT_OUT.to_owned()),
        Some(raw) => {
            let clean = raw.lines().zip(scrubbed_lines(raw));
            lines.extend(clean.map(|(line, clean)| format!("> {}", without_names(line, clean))));
        }
        None => {}
    }
    lines.join("\n")
}

fn without_names(line: &str, clean: String) -> String {
    let Some((before, after)) = line.split_once(ARROW) else {
        return clean;
    };
    let kept = before.trim_end().rsplit_once(char::is_whitespace);
    let rest = after.trim_start().split_once(char::is_whitespace);
    let (kept, rest) = (
        kept.map_or("", |found| found.0),
        rest.map_or("", |found| found.1),
    );
    format!(
        "{} {BRANCH}{ARROW}{BRANCH} {}",
        scrubbed(kept),
        scrubbed(rest)
    )
}

#[cfg(test)]
mod tests {
    use gpui_kit::assets::IconName;

    use super::*;

    fn told(fault: Fault) -> String {
        let versions = Versions {
            usta: "0.2.0".to_owned(),
            ..Versions::default()
        };
        report(&fault, &versions)
    }

    fn refused(raw: &str) -> Fault {
        Fault::new("push-refused", IconName::Ban, "No", "No.").said(raw)
    }

    #[test]
    fn the_report_never_holds_the_mark() {
        const MARK: &str = "usta-leak-of-words";
        let project = tempfile::tempdir().unwrap();
        let env = format!("SHOP_PASSWORD={MARK}\n");
        std::fs::write(project.path().join(".env"), env).unwrap();
        let raw = format!("remote: the hook printed {MARK} and stopped");
        let bare = told(refused(&raw));
        assert!(bare.contains(MARK), "no form of a key tells it: {bare}");
        let folders = [project.path().to_path_buf()];
        let veiled = told(hiding(refused(&raw), &folders));
        assert!(!veiled.contains("usta-leak"), "{veiled}");
        assert!(veiled.contains("the hook printed"), "{veiled}");
    }

    #[test]
    fn what_is_copied_names_no_path_no_person_no_project_and_no_key() {
        let told = told(refused(
            "To https://ghp_abcdef0123456789abcd@github.com/anna-co/secret-shop.git\n\
             To github.com:anna-co/secret-shop.git\n\
             \x20! [rejected]        anna/pay -> anna/pay (fetch first)\n\
             \x20! [rejected]        payroll -> payroll (fetch first)\n\
             remote: denied to anna@example.com in /Users/anna/secret-shop\n\
             fatal: unable to access 'https://git.anna-co.internal/shop.git/': timed out",
        ));
        assert!(told.contains("Usta 0.2.0"), "{told}");
        assert!(told.contains("Trouble: push-refused"), "{told}");
        for word in ["anna", "secret", "shop", "payroll", "ghp_"] {
            assert!(!told.contains(word), "{word} in {told}");
        }
        assert!(
            told.contains("fetch first") && told.contains("github.com"),
            "{told}"
        );
    }

    #[test]
    fn what_the_project_printed_is_not_copied() {
        let fault = refused("let total_of_anna = 42;").shows_the_work();
        assert!(fault.details().is_some(), "it is still on the screen");
        let told = told(fault);
        assert!(!told.contains("anna"), "{told}");
        assert!(told.ends_with(LEFT_OUT), "{told}");
    }

    #[test]
    fn a_key_in_an_address_is_not_even_on_the_screen() {
        let fault = refused(
            "fatal: unable to access 'https://glpat-x1:secret@gitlab.com/a/b.git/': 403, see https://dev@host.com/x",
        );
        let shown = fault.details().unwrap();
        assert!(
            !shown.contains("glpat") && !shown.contains("secret"),
            "{shown}"
        );
        assert!(shown.contains("https://gitlab.com/a/b.git/"), "{shown}");
        assert!(shown.contains("https://host.com/x"), "{shown}");
    }
}
