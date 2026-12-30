use std::fs;
use std::path::{Path, PathBuf};

use super::{Aim, RunsOn, is_plain, within};
use crate::suggest::quote;

const SCHEMES: &str = "xcshareddata/xcschemes";
const BUNDLE: &str = "PRODUCT_BUNDLE_IDENTIFIER";
const NOT_THE_APP: [&str; 3] = ["tests", "extension", "widget"];
const PRODUCTS: &str = "build/Build/Products";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppleApp {
    before: String,
    workspace: Option<String>,
    scheme: String,
    pub bundle: Option<String>,
}

impl AppleApp {
    pub(super) fn read(root: &Path, folder: &Path) -> Option<Self> {
        let project = with_extension(folder, "xcodeproj")
            .into_iter()
            .find(|project| stem(project) != "Pods")?;
        let workspace = with_extension(folder, "xcworkspace").into_iter().next();
        let name = stem(&project);
        let shared = [Some(&project), workspace.as_ref()]
            .into_iter()
            .flatten()
            .flat_map(|place| with_extension(&place.join(SCHEMES), "xcscheme"))
            .map(|scheme| stem(&scheme));
        let mut schemes: Vec<String> = shared.collect();
        schemes.sort_by_key(|scheme| (*scheme != name, scheme.clone()));
        let settings = fs::read_to_string(project.join("project.pbxproj")).unwrap_or_default();
        Some(Self {
            before: within(root, folder, String::new()),
            workspace: workspace
                .as_deref()
                .and_then(Path::file_name)
                .map(|name| name.to_string_lossy().into_owned()),
            scheme: schemes.into_iter().next().unwrap_or(name),
            bundle: bundle_in(&settings),
        })
    }

    pub fn name(&self) -> &str {
        &self.scheme
    }

    pub(super) fn line(&self, aim: Aim<'_>) -> String {
        let (scheme, serial) = (quote(&self.scheme), quote(aim.serial));
        let is_a_phone = aim.on != RunsOn::Simulator;
        let made_for = match is_a_phone {
            true => "iphoneos",
            false => "iphonesimulator",
        };
        let app = format!("{PRODUCTS}/Debug-{made_for}/{}.app", self.scheme);
        let app = quote(&app);
        let of = self.workspace.as_deref().map(|workspace| {
            let workspace = quote(workspace);
            format!("-workspace {workspace} ")
        });
        let bundle = match &self.bundle {
            Some(bundle) => bundle.clone(),
            None => format!(
                "\"$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' {app}/Info.plist)\""
            ),
        };
        let builds = format!(
            "{}xcodebuild {}-scheme {scheme} -destination 'id={}' -derivedDataPath build build",
            self.before,
            of.unwrap_or_default(),
            aim.serial
        );
        match is_a_phone {
            true => format!(
                "{builds} && xcrun devicectl device install app --device {serial} {app} && xcrun \
                 devicectl device process launch --device {serial} --terminate-existing --console \
                 {bundle}"
            ),
            false => format!(
                "{builds} && xcrun simctl install {serial} {app} && xcrun simctl launch \
                 --console --terminate-running-process {serial} {bundle}"
            ),
        }
    }
}

fn stem(path: &Path) -> String {
    let stem = path.file_stem().unwrap_or_default();
    stem.to_string_lossy().into_owned()
}

fn with_extension(folder: &Path, extension: &str) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut found: Vec<PathBuf> = entries
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|known| known == extension))
        .collect();
    found.sort();
    found
}

fn bundle_in(settings: &str) -> Option<String> {
    let written = settings.lines().filter_map(|line| {
        let value = line.trim().strip_prefix(BUNDLE)?.trim_start();
        let value = value.strip_prefix('=')?.trim();
        Some(value.trim_end_matches(';').trim_matches('"'))
    });
    let is_of_the_app = |bundle: &&str| {
        let lowered = bundle.to_lowercase();
        is_plain(bundle) && !NOT_THE_APP.iter().any(|word| lowered.contains(word))
    };
    written
        .filter(is_of_the_app)
        .min_by_key(|bundle| bundle.len())
        .map(str::to_owned)
}
