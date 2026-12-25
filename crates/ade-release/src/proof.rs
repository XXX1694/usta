use std::path::Path;

use crate::bundle::IDENTITY;
use crate::fault::Fault;
use crate::tool;

const CODESIGN: &str = "/usr/bin/codesign";
const TOOL: &str = "codesign";
const TEAM: &str = "PLMP6KGXR8";
const DEVELOPER_ID: &str = "anchor apple generic \
     and certificate 1[field.1.2.840.113635.100.6.2.6] exists \
     and certificate leaf[field.1.2.840.113635.100.6.1.13] exists";
const CODE_HASH: &str = "CDHash=";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signer {
    requirement: String,
    of_the_image: Option<String>,
    asks_apple: bool,
}

impl Signer {
    pub fn usta() -> Self {
        Self::team(TEAM)
    }

    fn team(team: &str) -> Self {
        Self {
            requirement: format!(
                "{DEVELOPER_ID} and identifier \"{IDENTITY}\" \
                 and certificate leaf[subject.OU] = \"{team}\""
            ),
            of_the_image: Some(format!(
                "anchor apple generic and certificate leaf[subject.OU] = \"{team}\""
            )),
            asks_apple: true,
        }
    }

    pub fn on_trial(team: Option<&str>) -> Self {
        let Some(team) = team else {
            return Self::nobody();
        };
        Self {
            requirement: format!(
                "identifier \"{IDENTITY}\" and certificate leaf[subject.OU] = \"{team}\""
            ),
            of_the_image: Some(format!("certificate leaf[subject.OU] = \"{team}\"")),
            asks_apple: false,
        }
    }

    pub fn nobody() -> Self {
        Self {
            requirement: format!("identifier \"{IDENTITY}\""),
            of_the_image: None,
            asks_apple: false,
        }
    }

    pub fn has_signed(&self, bundle: &Path) -> bool {
        self.holds(&self.requirement, bundle).is_ok()
    }

    pub(crate) fn proves_the_image(&self, image: &Path) -> Result<(), Fault> {
        let Some(requirement) = &self.of_the_image else {
            return Ok(());
        };
        let requirement = format!("={requirement}");
        passes(&["--verify", "--strict", "-R", &requirement], image)?;
        self.apple_has_seen(image)
    }

    pub(crate) fn proves(&self, bundle: &Path) -> Result<String, Fault> {
        self.holds(&self.requirement, bundle)?;
        self.apple_has_seen(bundle)?;
        code_hash(bundle)
    }

    pub(crate) fn knows(&self, bundle: &Path) -> Result<String, Fault> {
        self.holds(&self.requirement, bundle)?;
        code_hash(bundle)
    }

    fn apple_has_seen(&self, file: &Path) -> Result<(), Fault> {
        if !self.asks_apple {
            return Ok(());
        }
        let with = ["--verify", "--check-notarization", "-R", "=notarized"];
        passes(&with, file)
    }

    pub(crate) fn proves_again(&self, bundle: &Path, code_hash: &str) -> Result<(), Fault> {
        let is_hash = !code_hash.is_empty() && code_hash.bytes().all(|it| it.is_ascii_hexdigit());
        if !is_hash {
            return Err(Fault::WrongSignature);
        }
        let same = format!("{} and cdhash H\"{code_hash}\"", self.requirement);
        self.holds(&same, bundle)
    }

    fn holds(&self, requirement: &str, bundle: &Path) -> Result<(), Fault> {
        let requirement = format!("={requirement}");
        passes(
            &["--verify", "--strict", "--deep", "-R", &requirement],
            bundle,
        )
    }
}

fn passes(with: &[&str], bundle: &Path) -> Result<(), Fault> {
    match tool::runs(TOOL, CODESIGN, with, &[bundle])?
        .status
        .success()
    {
        true => Ok(()),
        false => Err(Fault::WrongSignature),
    }
}

fn code_hash(bundle: &Path) -> Result<String, Fault> {
    let told = tool::runs(TOOL, CODESIGN, &["-dvvv"], &[bundle])?;
    let told = String::from_utf8_lossy(&told.stderr).into_owned();
    let hash = told.lines().find_map(|line| line.strip_prefix(CODE_HASH));
    hash.map(str::to_owned).ok_or(Fault::WrongSignature)
}
