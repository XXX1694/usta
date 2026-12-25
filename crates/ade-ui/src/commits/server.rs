use ade_words as say;

const HOSTS: [(&str, &str); 6] = [
    ("github.com", "GitHub"),
    ("gitlab.com", "GitLab"),
    ("bitbucket.org", "Bitbucket"),
    ("codeberg.org", "Codeberg"),
    ("dev.azure.com", "Azure"),
    ("ssh.dev.azure.com", "Azure"),
];
const OWN_GITLAB: &str = "gitlab.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Server(&'static str);

impl Default for Server {
    fn default() -> Self {
        Self(say::commits::server())
    }
}

fn host_of(address: &str) -> Option<&str> {
    let address = address.trim();
    let place = match address.split_once("://") {
        Some((_, rest)) => rest.split('/').next()?,
        None => address.split_once(':')?.0,
    };
    let host = place.rsplit_once('@').map_or(place, |(_, host)| host);
    Some(host.split_once(':').map_or(host, |(host, _)| host))
}

impl Server {
    pub(super) const GITHUB: Self = Self("GitHub");

    pub(crate) fn name(self) -> Option<&'static str> {
        let is_known = HOSTS.iter().any(|(_, name)| *name == self.0);
        is_known.then_some(self.0)
    }

    pub(crate) fn at(address: &str) -> Self {
        let host = host_of(address).unwrap_or_default().to_ascii_lowercase();
        let known = HOSTS.iter().find(|(known, _)| *known == host);
        match known {
            Some((_, name)) => Self(name),
            None if host.starts_with(OWN_GITLAB) => Self("GitLab"),
            None => Self::default(),
        }
    }

    pub(super) fn on(self) -> String {
        say::commits::on_a_server(self.0)
    }

    pub(super) fn not_yet(self) -> String {
        say::commits::not_on_a_server(self.0)
    }

    pub(super) fn is_only_here(self) -> String {
        say::commits::only_here(self.0)
    }

    pub(super) fn is_only_there(self) -> String {
        say::commits::only_there(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_is_called_by_its_name_or_not_at_all() {
        for (address, name) in [
            ("https://github.com/ada/engine.git", "GitHub"),
            ("git@github.com:ada/engine.git", "GitHub"),
            ("ssh://git@GitHub.com:22/ada/engine", "GitHub"),
            ("https://token@gitlab.com/ada/engine.git", "GitLab"),
            ("git@gitlab.firm.example:team/engine.git", "GitLab"),
            ("git@bitbucket.org:ada/engine.git", "Bitbucket"),
            ("https://github.com.evil.example/a/b.git", "the server"),
            ("git@work:ada/engine.git", "the server"),
            ("../engine.git", "the server"),
            ("", "the server"),
        ] {
            assert_eq!(Server::at(address), Server(name), "{address}");
        }
        assert_eq!(Server::GITHUB.not_yet(), "not on GitHub");
        assert_eq!(Server::default().on(), "on the server");
    }
}
