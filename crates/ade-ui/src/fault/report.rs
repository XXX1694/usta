use crate::trouble::report::{Versions, scrubbed};

pub(super) fn report(name: &str, raw: &str, versions: &Versions) -> String {
    let mut lines = vec![versions.line(), format!("Trouble: {name}")];
    lines.extend(raw.lines().map(|line| format!("> {}", scrubbed(line))));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_copied_names_no_path_and_no_person() {
        let versions = Versions {
            usta: "0.2.0".to_owned(),
            ..Versions::default()
        };
        let raw =
            "To github.com:dev/shop.git\nremote: denied to dev@example.com in /Users/dev/shop";
        let told = report("push-refused", raw, &versions);
        assert!(told.contains("Usta 0.2.0"), "{told}");
        assert!(told.contains("Trouble: push-refused"), "{told}");
        assert!(!told.contains("dev"), "{told}");
    }
}
