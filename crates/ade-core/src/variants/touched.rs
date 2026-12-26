use serde::{Deserialize, Serialize};

const RULES_OF_THE_PROJECT: &str = ".ade/config.toml";
const PIPELINES: [&str; 5] = [
    ".github/workflows/",
    ".gitlab-ci.yml",
    ".gitlab/",
    ".circleci/",
    "jenkinsfile",
];
const LIKENESSES: [&str; 5] = [
    "__snapshots__/",
    "__image_snapshots__/",
    "goldens/",
    "golden/",
    "snapshots/",
];
const LIKENESS_ENDS: [&str; 2] = [".snap", ".golden"];
const TEST_FOLDERS: [&str; 9] = [
    "test/",
    "tests/",
    "__tests__/",
    "spec/",
    "specs/",
    "e2e/",
    "integration_test/",
    "test_driver/",
    "androidtest/",
];
const TEST_STEMS: [&str; 4] = [".test", ".spec", "_test", "_spec"];
const TEST_BEGINS: &str = "test_";
const TEST_ENDS: [&str; 3] = ["Test", "Tests", "Spec"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Touched {
    #[serde(default)]
    pub tests: u32,
    #[serde(default)]
    pub rules: u32,
    #[serde(default)]
    pub pipelines: u32,
    #[serde(default)]
    pub likenesses: u32,
}

fn is_in_one_of(folders: &[&str], low: &str) -> bool {
    let is_in = |folder: &&str| low.starts_with(*folder) || low.contains(&format!("/{folder}"));
    folders.iter().any(is_in)
}

fn is_of_a_test(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.split_once('.').map_or(name, |(stem, _)| stem);
    let whole = name.rsplit_once('.').map_or(name, |(whole, _)| whole);
    let low = whole.to_lowercase();
    is_in_one_of(&TEST_FOLDERS, &path.to_lowercase())
        || TEST_STEMS.iter().any(|end| low.ends_with(end))
        || low.starts_with(TEST_BEGINS)
        || TEST_ENDS.iter().any(|end| stem.ends_with(end))
}

impl Touched {
    pub fn by<'a>(paths: impl IntoIterator<Item = &'a str>) -> Self {
        let mut touched = Self::default();
        for path in paths {
            let low = path.to_lowercase();
            if low == RULES_OF_THE_PROJECT {
                touched.rules += 1;
            } else if PIPELINES.iter().any(|place| low.starts_with(place)) {
                touched.pipelines += 1;
            } else if is_in_one_of(&LIKENESSES, &low)
                || LIKENESS_ENDS.iter().any(|end| low.ends_with(end))
            {
                touched.likenesses += 1;
            } else if is_of_a_test(path) {
                touched.tests += 1;
            }
        }
        touched
    }

    pub fn is_nothing(&self) -> bool {
        *self == Self::default()
    }
}
