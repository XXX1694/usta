const ENVIRONMENT: &str = ".env";
const FOR_EVERYBODY: [&str; 5] = ["example", "sample", "template", "dist", "pub"];
const WHOLE_NAMES: [&str; 17] = [
    "key.properties",
    "keystore.properties",
    ".vault-token",
    ".my.cnf",
    ".mylogin.cnf",
    ".netrc",
    ".pgpass",
    ".pypirc",
    ".htpasswd",
    ".git-credentials",
    ".dockercfg",
    "service-account.json",
    ".envrc",
    ".npmrc",
    "kubeconfig",
    "token",
    "token.txt",
];
const KEYS_OF_A_CLOUD: [&str; 4] = [
    "firebase-adminsdk",
    "serviceaccount",
    "service-account",
    "service_account",
];
const KEPT_IN: [&str; 4] = [".ssh", ".aws", ".gnupg", ".kube"];
const BEGINS: [&str; 1] = [".dev.vars"];
const IN_THEIR_FOLDER: [&str; 4] = [
    ".docker/config.json",
    ".config/gh/hosts.yml",
    ".config/gcloud/credentials.db",
    ".config/gcloud/access_tokens.db",
];
const HISTORY: &str = "_history";
const SETTINGS_OF_DOTNET: &str = "appsettings.";
const ENDS: [&str; 15] = [
    ".tfvars.json",
    ".env",
    ".pem",
    ".key",
    ".p8",
    ".p12",
    ".pfx",
    ".jks",
    ".keystore",
    ".kdbx",
    ".ppk",
    ".tfvars",
    ".tfstate",
    ".tfstate.backup",
    ".ovpn",
];
const KEYS_OF_SSH: [&str; 4] = ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"];
const NAMED_SECRET: [&str; 4] = ["secret", "credential", "password", "client_secret"];
const ENDS_AS_SECRET: [&str; 4] = ["secret", "secrets", "credential", "credentials"];
const HOLDS_VALUES: [&str; 8] = ["json", "yml", "yaml", "toml", "ini", "txt", "csv", "xml"];
const KEYS_BY_ANY_NAME: [&str; 3] = ["id_rsa", "id_ed25519", "credentials"];
const FOLDERS_OF_PROGRAMS: [&str; 3] = [".config/gh", ".config/gcloud", "~/Library"];
const WHOLE_FOLDERS: [&str; 5] = [".ssh", ".aws", ".kube", ".gnupg", ".docker"];
const LIVE: [&str; 2] = ["production", "prod"];
const GLOBS: [char; 3] = ['*', '?', '['];

pub fn is_private(path: &str) -> bool {
    let path = path.to_lowercase();
    let (folders, name) = path.rsplit_once('/').unwrap_or(("", &path));
    if is_for_everybody(name) {
        return false;
    }
    let is_environment = name
        .strip_prefix(ENVIRONMENT)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '-', '_']));
    is_environment
        || WHOLE_NAMES.contains(&name)
        || ENDS.iter().any(|end| name.ends_with(end))
        || KEYS_OF_SSH.iter().any(|key| name.starts_with(key))
        || folders.split('/').any(|folder| KEPT_IN.contains(&folder))
        || is_named_secret(name)
        || is_key_of_a_cloud(name)
        || BEGINS.iter().any(|begin| name.starts_with(begin))
        || IN_THEIR_FOLDER.iter().any(|place| path.ends_with(place))
        || name.starts_with('.') && name.ends_with(HISTORY)
        || is_of_dotnet(name)
}

fn is_for_everybody(name: &str) -> bool {
    FOR_EVERYBODY.iter().any(|end| {
        let before = name.strip_suffix(end);
        before.is_some_and(|before| before.ends_with(['.', '-', '_']))
    })
}

fn is_of_dotnet(name: &str) -> bool {
    let rest = name.strip_prefix(SETTINGS_OF_DOTNET);
    rest.is_some_and(|rest| rest.ends_with(".json"))
}

fn is_key_of_a_cloud(name: &str) -> bool {
    name.ends_with(".json") && KEYS_OF_A_CLOUD.iter().any(|key| name.contains(key))
}

fn is_named_secret(name: &str) -> bool {
    let (stem, end) = name.rsplit_once('.').unwrap_or((name, ""));
    let says_so = NAMED_SECRET.iter().any(|word| stem.starts_with(word));
    let ends_so = ENDS_AS_SECRET.iter().any(|word| {
        let before = stem.strip_suffix(word);
        before.is_some_and(|before| before.ends_with(['.', '-', '_']))
    });
    let holds_values = HOLDS_VALUES.contains(&end);
    says_so && (end.is_empty() || holds_values) || ends_so && holds_values
}

pub(crate) fn may_hold_a_secret(word: &str) -> bool {
    word.split(['=', ':', '@', ',', '{', '}']).any(|path| {
        let name = path.rsplit('/').next().unwrap_or(path);
        is_private(path)
            || may_mean_the_environment(name)
            || is_of_a_live_server(name)
            || KEYS_BY_ANY_NAME.iter().any(|key| name.contains(key))
            || FOLDERS_OF_PROGRAMS.iter().any(|place| path.contains(place))
            || path.split('/').any(|part| WHOLE_FOLDERS.contains(&part))
    })
}

fn may_mean_the_environment(name: &str) -> bool {
    let start = name.find(GLOBS).map(|at| &name[..at]);
    start.is_some_and(|start| {
        start.starts_with('.') && (ENVIRONMENT.starts_with(start) || start.starts_with(ENVIRONMENT))
    })
}

fn is_of_a_live_server(name: &str) -> bool {
    let (stem, end) = name.split_once('.').unwrap_or((name, ""));
    LIVE.contains(&stem) && HOLDS_VALUES.contains(&end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_with_secrets_is_known_by_its_name() {
        for path in [
            ".env",
            "web/.env.local",
            "web/.ENV.Production",
            "deploy/prod.env",
            "certs/server.pem",
            "certs/server.key",
            "AuthKey_AB12.p8",
            "id_ed25519",
            "keys/id_rsa_work",
            ".aws/config",
            "secrets.yaml",
            "config/credentials.json",
            "credentials",
            "serviceAccountKey.json",
            "shop-1a2b-firebase-adminsdk-x9.json",
            ".envrc",
            "web/.npmrc",
            "infra/prod.tfvars",
            "infra/terraform.tfstate",
            "kubeconfig",
            ".kube/config",
            "token.txt",
            ".dev.vars",
            "worker/.dev.vars.production",
            "android/key.properties",
            "deploy/prod-secrets.yaml",
            "deploy/shop-secret.yaml",
            "application_default_credentials.json",
            "api/appsettings.Production.json",
            ".env-prod",
            ".env_staging",
            ".vault-token",
            "home/.my.cnf",
            "infra/prod.auto.tfvars.json",
            "home/.docker/config.json",
            "home/.config/gh/hosts.yml",
            "home/.zsh_history",
            "config/master.key",
        ] {
            assert!(is_private(path), "{path}");
        }
    }

    #[test]
    fn a_file_for_everybody_stays_one() {
        for path in [
            ".env.example",
            "web/.env.sample",
            "id_ed25519.pub",
            "src/environment.ts",
            "src/env.rs",
            "src/secrets.rs",
            "src/credentials_form.tsx",
            "docs/keys.md",
            "id_card.svg",
            "src/token.rs",
            "src/service_account.rs",
            "infra/main.tf",
            "infra/prod.tfvars.example",
            "README.md",
            ".env-example",
            ".env_sample",
            "web/appsettings.json",
            ".docker/nginx/default.conf",
            ".docker/config.json.dist",
            "locales/en/forgot-password.json",
            "docs/our-secret.md",
            "src/client-secret.ts",
            "gradle.properties",
            "db/schema_history",
            ".config/gh/config.yml",
        ] {
            assert!(!is_private(path), "{path}");
        }
    }

    #[test]
    fn a_file_with_passwords_is_known_by_its_name() {
        for word in [
            ".env",
            "HEAD:.env",
            "app/.env.local",
            ".env*",
            ".e*",
            ".en?",
            ".*",
            "a.pem",
            "~/.ssh/config",
            "~/.aws/credentials",
            "--file=.env",
            "id_ed25519.pub",
            ".npmrc",
            "~/.kube/config",
            "~/.config/gh/hosts.yml",
            "~/.docker/config.json",
            "~/.zsh_history",
            "~/Library",
            "credentials.json",
            ".git-credentials",
            "{README.md,.env}",
            "config/production.json",
            "config/prod.yml",
        ] {
            assert!(may_hold_a_secret(word), "{word}");
        }
        for word in [
            ".env.example",
            "environment.rs",
            ".eslintrc.json",
            ".github/*",
            "*.md",
            "README.md",
            "ssh.md",
            "src/keys.rs",
            "--env=production",
            "docs/production.md",
        ] {
            assert!(!may_hold_a_secret(word), "{word}");
        }
    }
}
