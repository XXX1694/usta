#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    Rust,
    Script,
    Swift,
    Kotlin,
    Go,
    Python,
    Dart,
    Shell,
    Json,
    Toml,
    Yaml,
    Css,
    Markup,
    Sql,
    C,
    Ruby,
    Diff,
}

pub(super) struct Spec {
    pub keywords: &'static str,
    pub constants: &'static str,
    pub line_comments: &'static [&'static str],
    pub block_comment: Option<(&'static str, &'static str)>,
    pub long_strings: &'static [(&'static str, &'static str)],
    pub quotes: &'static [char],
    pub at_attributes: bool,
    pub hash_attributes: bool,
    pub macros: bool,
    pub keys: bool,
    pub sections: bool,
    pub markup: bool,
    pub commands: bool,
    pub dash_words: bool,
}

const BASE: Spec = Spec {
    keywords: "",
    constants: "true false",
    line_comments: &["//"],
    block_comment: Some(("/*", "*/")),
    long_strings: &[],
    quotes: &['"', '\''],
    at_attributes: false,
    hash_attributes: false,
    macros: false,
    keys: false,
    sections: false,
    markup: false,
    commands: false,
    dash_words: false,
};

const RUST: Spec = Spec {
    keywords: "as async await break const continue crate dyn else enum extern fn for if impl in \
        let loop match mod move mut pub ref return self Self static struct super trait \
        type unsafe use where while",
    constants: "true false None Some Ok Err",
    quotes: &['"'],
    hash_attributes: true,
    macros: true,
    ..BASE
};

const SCRIPT: Spec = Spec {
    keywords: "abstract as async await break case catch class const continue default delete do \
        else enum export extends finally for from function if implements import in \
        instanceof interface let new of private protected public readonly return static \
        super switch this throw try type typeof var void while yield",
    constants: "true false null undefined NaN",
    long_strings: &[("`", "`")],
    at_attributes: true,
    ..BASE
};

const SWIFT: Spec = Spec {
    keywords: "actor as async await break case catch class continue default defer do else enum \
        extension fileprivate for func guard if import in init inout internal is let \
        mutating nonisolated open override private protocol public repeat return self \
        Self some static struct super switch throw throws try typealias var where while",
    constants: "true false nil",
    long_strings: &[("\"\"\"", "\"\"\"")],
    quotes: &['"'],
    at_attributes: true,
    ..BASE
};

const KOTLIN: Spec = Spec {
    keywords: "abstract as break by catch class companion const continue data do else enum \
        extends final finally for fun if implements import in interface internal is \
        lateinit new object open override package private protected public return sealed \
        static super suspend this throw try val var void when while",
    constants: "true false null",
    long_strings: &[("\"\"\"", "\"\"\"")],
    at_attributes: true,
    ..BASE
};

const GO: Spec = Spec {
    keywords: "break case chan const continue default defer else fallthrough for func go goto \
        if import interface map package range return select struct switch type var",
    constants: "true false nil iota",
    long_strings: &[("`", "`")],
    ..BASE
};

const PYTHON: Spec = Spec {
    keywords: "and as assert async await break class continue def del elif else except finally \
        for from global if import in is lambda match nonlocal not or pass raise return \
        self try while with yield",
    constants: "True False None",
    line_comments: &["#"],
    block_comment: None,
    long_strings: &[("\"\"\"", "\"\"\""), ("'''", "'''")],
    at_attributes: true,
    ..BASE
};

const DART: Spec = Spec {
    keywords: "abstract as async await break case catch class const continue default do else \
        enum extends extension factory final finally for if implements import in is late \
        library mixin new on part required return static super switch this throw try var \
        void while with yield",
    constants: "true false null",
    long_strings: &[("'''", "'''"), ("\"\"\"", "\"\"\"")],
    at_attributes: true,
    ..BASE
};

const SHELL: Spec = Spec {
    keywords: "case do done elif else esac export fi for function if in local return then until \
        while",
    line_comments: &["#"],
    block_comment: None,
    commands: true,
    dash_words: true,
    ..BASE
};

const JSON: Spec = Spec {
    constants: "true false null",
    keys: true,
    ..BASE
};

const TOML: Spec = Spec {
    line_comments: &["#"],
    block_comment: None,
    long_strings: &[("\"\"\"", "\"\"\""), ("'''", "'''")],
    keys: true,
    sections: true,
    dash_words: true,
    ..BASE
};

const YAML: Spec = Spec {
    constants: "true false null yes no on off",
    line_comments: &["#"],
    block_comment: None,
    keys: true,
    dash_words: true,
    ..BASE
};

const CSS: Spec = Spec {
    keywords: "important media import keyframes supports",
    line_comments: &[],
    keys: true,
    dash_words: true,
    ..BASE
};

const MARKUP: Spec = Spec {
    constants: "",
    line_comments: &[],
    block_comment: Some(("<!--", "-->")),
    markup: true,
    dash_words: true,
    ..BASE
};

const SQL: Spec = Spec {
    keywords: "add alter and as asc by case create delete desc distinct drop else end exists \
        from group having if in index inner insert into is join key left limit not on or \
        order outer primary references returning right select set table then union \
        unique update values when where with",
    constants: "true false null",
    line_comments: &["--"],
    ..BASE
};

const C: Spec = Spec {
    keywords: "auto break case class const constexpr continue default delete do else enum \
        extern for goto if inline namespace new nullptr private protected public return \
        sizeof static struct switch template this typedef typename union using virtual \
        void volatile while",
    constants: "true false NULL nullptr YES NO nil",
    at_attributes: true,
    ..BASE
};

const RUBY: Spec = Spec {
    keywords: "alias and begin break case class def do else elsif end ensure for if in module \
        next not or redo require rescue retry return self super then unless until when \
        while yield",
    constants: "true false nil",
    line_comments: &["#"],
    block_comment: None,
    ..BASE
};

impl Lang {
    pub fn line_comment(self) -> Option<&'static str> {
        match self {
            Lang::Json | Lang::Diff => None,
            lang => lang.spec().line_comments.first().copied(),
        }
    }

    pub fn block_comment(self) -> Option<(&'static str, &'static str)> {
        match self {
            Lang::Json | Lang::Diff => None,
            lang => lang.spec().block_comment,
        }
    }

    pub fn has_sections(self) -> bool {
        !matches!(
            self,
            Lang::Json | Lang::Toml | Lang::Yaml | Lang::Markup | Lang::Diff
        )
    }

    pub(super) fn spec(self) -> &'static Spec {
        match self {
            Lang::Rust => &RUST,
            Lang::Script => &SCRIPT,
            Lang::Swift => &SWIFT,
            Lang::Kotlin => &KOTLIN,
            Lang::Go => &GO,
            Lang::Python => &PYTHON,
            Lang::Dart => &DART,
            Lang::Shell => &SHELL,
            Lang::Json => &JSON,
            Lang::Toml => &TOML,
            Lang::Yaml => &YAML,
            Lang::Css => &CSS,
            Lang::Markup => &MARKUP,
            Lang::Sql => &SQL,
            Lang::C => &C,
            Lang::Ruby => &RUBY,
            Lang::Diff => &BASE,
        }
    }

    pub fn named(name: &str) -> Option<Lang> {
        let name = name.trim().to_ascii_lowercase();
        Some(match name.as_str() {
            "rust" | "rs" => Lang::Rust,
            "ts" | "tsx" | "typescript" | "js" | "jsx" | "javascript" | "mjs" | "cjs" | "vue"
            | "svelte" => Lang::Script,
            "swift" => Lang::Swift,
            "kotlin" | "kt" | "kts" | "java" | "gradle" | "groovy" | "scala" => Lang::Kotlin,
            "go" | "golang" => Lang::Go,
            "python" | "py" => Lang::Python,
            "dart" => Lang::Dart,
            "sh" | "bash" | "zsh" | "shell" | "console" | "fish" | "dockerfile" | "makefile" => {
                Lang::Shell
            }
            "json" | "jsonc" | "json5" => Lang::Json,
            "toml" | "lock" => Lang::Toml,
            "yaml" | "yml" => Lang::Yaml,
            "css" | "scss" | "sass" | "less" => Lang::Css,
            "html" | "htm" | "xml" | "svg" | "plist" | "xib" | "storyboard" => Lang::Markup,
            "sql" | "psql" | "sqlite" => Lang::Sql,
            "c" | "h" | "cpp" | "cc" | "cxx" | "hpp" | "c++" | "objc" | "m" | "mm" | "metal" => {
                Lang::C
            }
            "ruby" | "rb" | "podfile" | "gemfile" => Lang::Ruby,
            "diff" | "patch" => Lang::Diff,
            _ => return None,
        })
    }

    pub fn of_path(path: &str) -> Option<Lang> {
        let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
        match file.rsplit_once('.') {
            Some((stem, extension)) if !stem.is_empty() => Lang::named(extension),
            _ => Lang::named(file),
        }
    }
}
