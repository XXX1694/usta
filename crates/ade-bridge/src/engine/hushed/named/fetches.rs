use ade_core::veil::names_a_secret;

const FETCH: [&[&str]; 21] = [
    &["aws", "secretsmanager", "get-secret-value"],
    &["aws", "ssm", "get-parameter", "--with-decryption"],
    &["aws", "ssm", "get-parameters", "--with-decryption"],
    &["aws", "ssm", "get-parameters-by-path", "--with-decryption"],
    &["aws", "configure", "get"],
    &["aws", "ecr", "get-login-password"],
    &["aws", "sts", "assume-role"],
    &["gcloud", "secrets", "versions", "access"],
    &["gcloud", "auth", "print-access-token"],
    &["gcloud", "auth", "print-identity-token"],
    &["az", "keyvault", "secret", "show"],
    &["az", "account", "get-access-token"],
    &["vault", "kv", "get"],
    &["vault", "read"],
    &["op", "read"],
    &["op", "item", "get"],
    &["bw", "get"],
    &["pass", "show"],
    &["gh", "auth", "token"],
    &["heroku", "config:get"],
    &["doppler", "secrets"],
];
const KEYCHAIN: [&str; 2] = ["find-generic-password", "find-internet-password"];
const SHOWS_IT: [&str; 2] = ["-w", "-g"];
const OF_KUBERNETES: [&str; 2] = ["secret", "secrets"];
const WHOLE: [&str; 2] = ["-o", "--output"];
const PRINTS: [&str; 2] = ["echo", "printf"];
const PRINTS_BY_NAME: &str = "printenv";

fn has_in_order(words: &[&str], wanted: &[&str]) -> bool {
    let mut words = words.iter();
    wanted.iter().all(|wanted| words.any(|word| word == wanted))
}

fn shows_a_secret_of_kubernetes(words: &[&str]) -> bool {
    let is_one = |word: &&str| {
        let kind = word.split('/').next().unwrap_or(word);
        OF_KUBERNETES.contains(&kind)
    };
    let is_whole = |word: &&str| WHOLE.iter().any(|flag| word.starts_with(flag));
    has_in_order(words, &["kubectl", "get"])
        && words.iter().any(is_one)
        && words.iter().any(is_whole)
}

fn prints_a_variable(words: &[&str]) -> bool {
    let Some((at, program)) = words
        .iter()
        .enumerate()
        .find(|(_, word)| PRINTS.contains(word) || **word == PRINTS_BY_NAME)
    else {
        return false;
    };
    let by_name = *program == PRINTS_BY_NAME;
    let told = words[at..].windows(2);
    told.map(|pair| (pair[0], pair[1])).any(|(before, word)| {
        let name = word.strip_prefix('$');
        let name = name.or_else(|| (by_name || before.ends_with('$')).then_some(word));
        name.is_some_and(names_a_secret)
    })
}

pub(in crate::engine::hushed) fn fetches_a_secret(words: &[&str]) -> bool {
    let has = |known: &[&str]| words.iter().any(|word| known.contains(word));
    FETCH.iter().any(|wanted| has_in_order(words, wanted))
        || has(&KEYCHAIN) && has(&SHOWS_IT)
        || shows_a_secret_of_kubernetes(words)
        || prints_a_variable(words)
}

#[cfg(test)]
mod tests {
    use super::super::words;
    use super::*;

    fn fetches(command: &str) -> bool {
        fetches_a_secret(&words(command).collect::<Vec<_>>())
    }

    #[test]
    fn a_command_that_brings_a_secret_is_known() {
        for command in [
            "aws secretsmanager get-secret-value --secret-id shop --query SecretString",
            "aws --profile dev ssm get-parameter --name /shop/db --with-decryption",
            "gcloud secrets versions access latest --secret=shop",
            "vault kv get -field=password secret/shop",
            "op read op://dev/shop/password",
            "security find-generic-password -s shop -w",
            "kubectl get secret shop -o yaml",
            "kubectl -n web get secret/shop -ojson",
            "echo $JIRA_TOKEN",
            "echo \"${DB_PASSWORD}\"",
            "docker exec web printenv DB_PASSWORD",
        ] {
            assert!(fetches(command), "{command}");
        }
    }

    #[test]
    fn a_command_that_only_speaks_of_secrets_is_not() {
        for command in [
            "aws secretsmanager list-secrets",
            "kubectl get secrets",
            "kubectl describe secret shop",
            "security find-generic-password -s shop",
            "echo $HOME",
            "echo secret",
            "printenv HOME",
            "gh auth status",
            "go test ./pass",
        ] {
            assert!(!fetches(command), "{command}");
        }
    }
}
