mod address;
mod brought;
mod env;
mod file;
mod found;
mod give;
mod meets;
mod record;
mod server;
mod volumes;
mod written;

use std::io;

use ade_core::{Base, Lack};

pub use self::env::{Env, NotKnown, bases_named_in, env_of_a_copy};
pub use self::found::Found;
pub use self::give::{Bases, Work, given_in};
pub use self::meets::{Met, bases_met_in};
use self::record::Record;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unsure {
    IsElsewhere { variable: String },
    IsNobodys { variable: String, port: u16 },
    IsBuilt { variable: String },
    HasTwoAnswers { variable: String },
    ComposeUnread { variable: String },
    IsInParts { variable: String },
}

impl Unsure {
    pub fn variable(&self) -> &str {
        match self {
            Unsure::IsElsewhere { variable }
            | Unsure::IsNobodys { variable, .. }
            | Unsure::IsBuilt { variable }
            | Unsure::HasTwoAnswers { variable }
            | Unsure::ComposeUnread { variable }
            | Unsure::IsInParts { variable } => variable,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    Docker(Lack),
    ServiceSleeps { service: String },
    Strange { name: String },
    WasThere { path: String },
    NotWritten { name: String, why: io::ErrorKind },
    IsAnother { variable: String },
    IsUnread { variable: String },
    ListIsUnread,
    IsTooBig { name: String, size: u64, most: u64 },
    Said { name: String, why: String },
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Given {
    pub env: Vec<(String, String)>,
    pub names: Vec<String>,
    pub files: Vec<String>,
    pub troubles: Vec<Trouble>,
}

impl std::fmt::Debug for Given {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let variables: Vec<&str> = self.env.iter().map(|(name, _)| name.as_str()).collect();
        formatter
            .debug_struct(stringify!(Given))
            .field("variables", &variables)
            .field("names", &self.names)
            .field("files", &self.files)
            .field("troubles", &self.troubles)
            .finish()
    }
}

impl Given {
    pub fn not_written(&self) -> Option<io::Error> {
        self.troubles.iter().find_map(|trouble| match trouble {
            Trouble::NotWritten { why, .. } => Some((*why).into()),
            _ => None,
        })
    }

    pub fn lacks_a_base(&self) -> bool {
        let has_one = !self.names.is_empty() || !self.files.is_empty();
        self.troubles.iter().any(|trouble| match trouble {
            Trouble::WasThere { .. } => false,
            Trouble::ListIsUnread => !has_one,
            _ => true,
        })
    }

    fn leads_to_its_own(&self, variable: &str) -> bool {
        let mut known = self.env.iter().filter(|(name, _)| name == variable);
        known.any(|(_, address)| !env::leads_nowhere(address))
    }

    fn tells(&mut self, record: &Record) {
        for own in record.bases.iter().filter(|own| own.is_made) {
            match &own.base {
                Base::File { path } => self.files.push(path.clone()),
                Base::Server { variables, .. } => {
                    if variables.iter().any(|it| self.leads_to_its_own(it)) {
                        self.names.push(own.name.clone());
                    }
                }
            }
        }
    }
}
