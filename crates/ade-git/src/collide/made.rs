const LOCKS: [&str; 17] = [
    "bun.lock",
    "Cargo.lock",
    "composer.lock",
    "flake.lock",
    "Gemfile.lock",
    "go.sum",
    "gradle.lockfile",
    "npm-shrinkwrap.json",
    "package-lock.json",
    "Package.resolved",
    "packages.lock.json",
    "pnpm-lock.yaml",
    "Podfile.lock",
    "poetry.lock",
    "pubspec.lock",
    "uv.lock",
    "yarn.lock",
];

const GENERATED: [&str; 16] = [
    ".config.dart",
    ".designer.cs",
    ".freezed.dart",
    ".g.cs",
    ".g.dart",
    ".gen.go",
    ".generated.ts",
    ".gr.dart",
    ".min.css",
    ".min.js",
    ".mocks.dart",
    ".pb.dart",
    ".pb.go",
    ".pbenum.dart",
    "_pb2.py",
    ".snap",
];

pub(super) fn is_made_by_a_tool(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    LOCKS.contains(&name) || GENERATED.iter().any(|end| name.ends_with(end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lock_and_what_a_tool_wrote_are_known_by_their_names() {
        for path in [
            "Cargo.lock",
            "app/pubspec.lock",
            "lib/models/cart.g.dart",
            "lib/cart.freezed.dart",
            "api/v1/cart_pb2.py",
        ] {
            assert!(is_made_by_a_tool(path), "{path}");
        }
        for path in [
            "lib/theme.dart",
            "src/lock.rs",
            "g.dart.md",
            "my-Cargo.lock",
        ] {
            assert!(!is_made_by_a_tool(path), "{path}");
        }
    }
}
