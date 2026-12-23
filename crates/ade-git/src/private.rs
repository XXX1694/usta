pub(crate) const SECRETS: [&str; 3] = [".env", ".env.*", "!.env.example"];
const ENVIRONMENT: &str = ".env";
const FOR_EVERYBODY: [&str; 5] = [".example", ".sample", ".template", ".dist", ".pub"];
const WHOLE_NAMES: [&str; 12] = [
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
const ENDS: [&str; 14] = [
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
const HOLDS_VALUES: [&str; 8] = ["json", "yml", "yaml", "toml", "ini", "txt", "csv", "xml"];

pub fn is_private(path: &str) -> bool {
    let path = path.to_lowercase();
    let (folders, name) = path.rsplit_once('/').unwrap_or(("", &path));
    if FOR_EVERYBODY.iter().any(|end| name.ends_with(end)) {
        return false;
    }
    let is_environment = name
        .strip_prefix(ENVIRONMENT)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'));
    is_environment
        || WHOLE_NAMES.contains(&name)
        || ENDS.iter().any(|end| name.ends_with(end))
        || KEYS_OF_SSH.iter().any(|key| name.starts_with(key))
        || folders.split('/').any(|folder| KEPT_IN.contains(&folder))
        || is_named_secret(name)
        || is_key_of_a_cloud(name)
}

fn is_key_of_a_cloud(name: &str) -> bool {
    name.ends_with(".json") && KEYS_OF_A_CLOUD.iter().any(|key| name.contains(key))
}

fn is_named_secret(name: &str) -> bool {
    let (stem, end) = name.rsplit_once('.').unwrap_or((name, ""));
    let says_so = NAMED_SECRET.iter().any(|word| stem.starts_with(word));
    says_so && (end.is_empty() || HOLDS_VALUES.contains(&end))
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
        ] {
            assert!(!is_private(path), "{path}");
        }
    }
}
