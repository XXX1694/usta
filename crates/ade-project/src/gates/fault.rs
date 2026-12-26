use super::Outcome;
use crate::config::Check;

const NO_SUCH_PROGRAM: [i32; 2] = [126, 127];
const DOES_NOT_BUILD: [&str; 38] = [
    "error: could not compile",
    "error[E",
    "[build failed]",
    "[setup failed]",
    "no required module provides package",
    "error TS",
    "Cannot find module",
    "Module not found",
    "ERR_MODULE_NOT_FOUND",
    "Test suite failed to run",
    "Failed to resolve import",
    "Transform failed with",
    "npm ERR! missing script",
    "Compilation failed",
    "Failed to load \"",
    "Target of URI doesn't exist",
    "version solving failed",
    "** BUILD FAILED **",
    "** TEST BUILD FAILED **",
    "error: emit-module command failed",
    "Compilation error. See log",
    "COMPILATION ERROR",
    "Could not resolve all",
    "ModuleNotFoundError:",
    "ImportError while importing",
    "ERROR collecting",
    "errors during collection",
    "IndentationError:",
    "cannot load such file",
    "Bundler::GemNotFound",
    "PHP Parse error",
    "ninja: build stopped",
    "compilation terminated.",
    "Build FAILED.",
    "error CS",
    "== Compilation error in file",
    "undefined reference to",
    "ld: symbol(s) not found",
];

const MADE_ANEW: [&str; 14] = [
    "target",
    "build",
    "dist",
    "out",
    "coverage",
    ".next",
    ".nuxt",
    ".turbo",
    ".gradle",
    ".dart_tool",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    "DerivedData",
];

pub fn is_made_anew(path: &str) -> bool {
    let name = path.trim_end_matches('/').rsplit('/').next();
    name.is_some_and(|name| MADE_ANEW.contains(&name))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    NotStarted,
    TooLong,
    DoesNotBuild,
    Fails,
}

pub fn fault_in(output: &str) -> Fault {
    let is_said = |line: &str| DOES_NOT_BUILD.iter().any(|sign| line.contains(sign));
    match output.lines().any(is_said) {
        true => Fault::DoesNotBuild,
        false => Fault::Fails,
    }
}

impl Outcome {
    pub fn fault(&self, output: &str) -> Option<Fault> {
        Some(match self {
            Outcome::Passed => return None,
            Outcome::Failed(Some(code)) if NO_SUCH_PROGRAM.contains(code) => Fault::NotStarted,
            Outcome::Failed(_) => fault_in(output),
            Outcome::TimedOut => Fault::TooLong,
            Outcome::Skipped | Outcome::Unstartable(_) => Fault::NotStarted,
        })
    }
}

impl Check {
    #[must_use]
    pub fn in_the_background(&self) -> Self {
        let run = &self.run;
        Self {
            name: self.name.clone(),
            run: format!("renice -n 10 -p $$ >/dev/null 2>&1; {run}"),
        }
    }
}
