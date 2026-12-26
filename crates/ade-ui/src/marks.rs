use ade_core::RowKind;
use gpui_kit::assets::IconName;

pub const SHELL_ICON: IconName = IconName::SquareTerminal;

const APPLE: [&str; 3] = ["Xcode", "Swift", "SwiftUI"];
const MOBILE: [&str; 5] = ["Flutter", "Dart", "Android", "Expo", "React Native"];
const WEB: [&str; 9] = [
    "Next.js",
    "Nuxt",
    "SvelteKit",
    "Angular",
    "Astro",
    "Vue",
    "Svelte",
    "Vite",
    "React",
];

pub fn tool_icon(kind: RowKind) -> IconName {
    match kind {
        RowKind::Read => IconName::FileText,
        RowKind::Edit => IconName::Pencil,
        RowKind::Command => IconName::SquareTerminal,
        RowKind::Search => IconName::Search,
        RowKind::Git => IconName::GitBranch,
        RowKind::Subagent => IconName::Bot,
        RowKind::Device => IconName::Smartphone,
        RowKind::Board => IconName::Columns3,
        RowKind::Redrawn => IconName::Shapes,
        RowKind::Letter => IconName::Mail,
        RowKind::Return => IconName::Undo2,
        RowKind::Rule => IconName::Scale,
        RowKind::Tool => IconName::Wrench,
        RowKind::Work => IconName::Layers,
    }
}

pub fn stack_icon(stack: Option<&str>) -> IconName {
    let Some(first) = stack.and_then(|stack| stack.split(" + ").next()) else {
        return IconName::Folder;
    };
    if APPLE.contains(&first) {
        IconName::Apple
    } else if MOBILE.contains(&first) {
        IconName::TabletSmartphone
    } else if WEB.contains(&first) {
        IconName::AppWindow
    } else if first == "Rust" {
        IconName::Cog
    } else if first == "Node" {
        IconName::Hexagon
    } else {
        IconName::Server
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stack_shows_the_glyph_of_its_first_part() {
        assert_eq!(
            stack_icon(Some("Flutter + Rust")),
            IconName::TabletSmartphone
        );
        assert_eq!(stack_icon(Some("SwiftUI")), IconName::Apple);
        assert_eq!(stack_icon(Some("Next.js")), IconName::AppWindow);
        assert_eq!(stack_icon(Some("Go")), IconName::Server);
        assert_eq!(stack_icon(Some("Rust")), IconName::Cog);
        assert_eq!(stack_icon(None), IconName::Folder);
    }

    #[test]
    fn every_kind_of_action_has_its_own_glyph() {
        let kinds = [
            RowKind::Read,
            RowKind::Edit,
            RowKind::Command,
            RowKind::Search,
            RowKind::Git,
            RowKind::Subagent,
            RowKind::Device,
            RowKind::Board,
            RowKind::Redrawn,
            RowKind::Letter,
            RowKind::Return,
            RowKind::Rule,
            RowKind::Tool,
            RowKind::Work,
        ];
        let glyphs: std::collections::HashSet<_> = kinds
            .iter()
            .map(|kind| format!("{:?}", tool_icon(*kind)))
            .collect();
        assert_eq!(glyphs.len(), kinds.len());
    }
}
