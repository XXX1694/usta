pub struct Case {
    pub name: &'static str,
    pub files: &'static [(&'static str, &'static str)],
    pub main_at: &'static str,
    pub main: &'static str,
    pub other_at: &'static str,
    pub other: &'static str,
    pub one: &'static str,
    pub two: &'static str,
    pub before: &'static [&'static str],
    pub an_import_is_a_name_of_its_own: bool,
}

pub const RUST: Case = Case {
    name: "rust-analyzer",
    files: &[(
        "Cargo.toml",
        "[package]\nname = \"shop\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )],
    main_at: "src/main.rs",
    main: "mod cart;\n\nfn main() {\n    let sum: u32 = cart::total(1);\n    println!(\"{sum}\");\n}\n",
    other_at: "src/cart.rs",
    other: "pub fn total(count: u32) -> u32 {\n    count\n}\n",
    one: "total(count: u32)",
    two: "total(count: u32, _more: u32)",
    before: &[],
    an_import_is_a_name_of_its_own: false,
};

pub const GO: Case = Case {
    name: "gopls",
    files: &[("go.mod", "module shop\n\ngo 1.21\n")],
    main_at: "main.go",
    main: "package main\n\nfunc main() {\n\tprintln(total(1))\n}\n",
    other_at: "cart.go",
    other: "package main\n\nfunc total(count int) int {\n\treturn count\n}\n",
    one: "total(count int)",
    two: "total(count int, more int)",
    before: &[],
    an_import_is_a_name_of_its_own: false,
};

const TS_CONFIG: (&str, &str) = (
    "tsconfig.json",
    "{ \"compilerOptions\": { \"strict\": true, \"module\": \"nodenext\", \"types\": [] } }\n",
);

pub const TYPESCRIPT: Case = Case {
    name: "tsc",
    files: &[TS_CONFIG],
    main_at: "main.ts",
    main: "import { total } from \"./cart.js\";\n\nexport const sum: number = total(1);\n",
    other_at: "cart.ts",
    other: "export function total(count: number): number {\n  return count;\n}\n",
    one: "total(count: number)",
    two: "total(count: number, more: number)",
    before: &[],
    an_import_is_a_name_of_its_own: true,
};

pub const TYPESCRIPT_5: Case = Case {
    name: "typescript-language-server",
    files: &[TS_CONFIG, ("package.json", "{ \"private\": true }\n")],
    before: &["npm", "install", "--no-audit", "--no-fund", "typescript@5"],
    ..TYPESCRIPT
};

pub const DART: Case = Case {
    name: "dart",
    files: &[("pubspec.yaml", "name: shop\nenvironment:\n  sdk: ^3.0.0\n")],
    main_at: "lib/main.dart",
    main: "import 'cart.dart';\n\nvoid main() {\n  final int sum = total(1);\n  print(sum);\n}\n",
    other_at: "lib/cart.dart",
    other: "int total(int count) {\n  return count;\n}\n",
    one: "total(int count)",
    two: "total(int count, int more)",
    before: &["dart", "pub", "get"],
    an_import_is_a_name_of_its_own: false,
};

pub const SWIFT: Case = Case {
    name: "sourcekit-lsp",
    files: &[(
        "Package.swift",
        "// swift-tools-version:5.9\nimport PackageDescription\n\nlet package = Package(\n    name: \"shop\",\n    targets: [.executableTarget(name: \"shop\", path: \"Sources\")]\n)\n",
    )],
    main_at: "Sources/main.swift",
    main: "let sum: Int = total(1)\nprint(sum)\n",
    other_at: "Sources/Cart.swift",
    other: "func total(_ count: Int) -> Int {\n    return count\n}\n",
    one: "total(_ count: Int)",
    two: "total(_ count: Int, _ more: Int)",
    before: &["swift", "build"],
    an_import_is_a_name_of_its_own: false,
};
