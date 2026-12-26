use std::path::Path;

use crate::run::Git;

const HELPER: [&str; 3] = ["config", "--get-urlmatch", "credential.helper"];
const GH_ANSWERS: &str = "auth git-credential";

pub fn asks_gh_who_you_are(folder: &Path, domain: &str) -> bool {
    let address = format!("https://{domain}");
    let [config, matching, helper] = HELPER;
    let told = Git::at(folder).text(&[config, matching, helper, &address]);
    told.is_ok_and(|helper| helper.trim_end().ends_with(GH_ANSWERS))
}
