use crate::wish::Act;
use crate::wish::call::Call;

const VALUED_IN_KUBECTL: [&str; 14] = [
    "-n",
    "--namespace",
    "--context",
    "--cluster",
    "--kubeconfig",
    "--user",
    "-s",
    "--server",
    "--as",
    "--token",
    "-l",
    "--selector",
    "-f",
    "--filename",
];
const VALUED_IN_HELM: [&str; 6] = [
    "-n",
    "--namespace",
    "--kube-context",
    "--kubeconfig",
    "-f",
    "--values",
];
const ONLY_TRIES: [&str; 6] = [
    "--check",
    "--syntax-check",
    "--list-hosts",
    "--list-tasks",
    "--list-tags",
    "--version",
];

pub(crate) fn act(call: Call<'_>) -> Option<Act> {
    in_a_cluster(call).or_else(|| goes_live(call).then_some(Act::DeployLive))
}

fn in_a_cluster(call: Call<'_>) -> Option<Act> {
    let rest = match call.program {
        "kubectl" => call.without_values_of(&VALUED_IN_KUBECTL),
        "helm" => call.without_values_of(&VALUED_IN_HELM),
        _ => call.rest(),
    };
    let tries = call.has(&["--dry-run"]) && !call.words().any(|word| word == "--dry-run=none");
    let does = rest.first().copied().unwrap_or_default();
    let act = match (call.program, does) {
        ("kubectl" | "helm", _) if tries => return None,
        ("kubectl", "rollout") if matches!(rest.get(1), Some(&("status" | "history"))) => {
            return None;
        }
        ("kubectl", "delete") | ("helm", "uninstall" | "delete") => Act::DeleteOnAServer,
        ("kubectl", "apply" | "edit" | "patch" | "scale" | "rollout" | "exec")
        | ("helm", "install" | "upgrade" | "rollback") => Act::ChangeOnAServer,
        ("terraform" | "tofu", "destroy") => Act::DeleteOnAServer,
        ("terraform" | "tofu", "apply") if call.has(&["-destroy", "--destroy"]) => {
            Act::DeleteOnAServer
        }
        ("terraform" | "tofu", "apply") => Act::ChangeOnAServer,
        ("ansible-playbook", _) if !does.is_empty() && !call.has(&ONLY_TRIES) => {
            Act::ChangeOnAServer
        }
        _ => return None,
    };
    Some(act)
}

fn goes_live(call: Call<'_>) -> bool {
    let rest = call.rest();
    let does = rest.first().copied().unwrap_or_default();
    match call.program {
        "vercel" => {
            let target = call.value_of(None, &["--target"]);
            call.has(&["--prod", "--production"]) || target == Some("production")
        }
        "netlify" => does == "deploy" && (call.has(&["--prod"]) || call.has_letter('p')),
        "fly" | "flyctl" | "firebase" | "eb" => does == "deploy",
        "wrangler" => {
            let deploys = matches!(does, "deploy" | "publish")
                || matches!(rest.as_slice(), ["pages", "deploy", ..]);
            deploys && !call.has(&["--dry-run"])
        }
        "gcloud" => rest.contains(&"deploy"),
        _ => false,
    }
}
