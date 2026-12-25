use std::fs;
use std::os::unix::fs::PermissionsExt;

use ade_core::ProjectId;
use ade_project::{LogSource, LogSources};
use tempfile::TempDir;

#[test]
fn a_source_of_logs_is_kept_beside_the_window_and_not_in_the_project() {
    let home = TempDir::new().unwrap();
    let sources = LogSources::at(home.path());
    let (project, other) = (ProjectId::new(), ProjectId::new());
    assert!(sources.load(project).unwrap().is_empty());
    let command = "ssh shop-web 'journalctl -fu \"shop\"'";
    let mut web = LogSource::new("  shop \n web ", &format!(" {command}\n")).unwrap();
    assert_eq!(
        (web.name.as_str(), web.command.as_str()),
        ("shop web", command)
    );
    web.was_on = true;
    sources.save(project, std::slice::from_ref(&web)).unwrap();
    assert_eq!(sources.load(project).unwrap(), [web]);
    assert!(sources.load(other).unwrap().is_empty());
    let kept = home.path().join(format!("log-sources/{project}.toml"));
    let mode = fs::metadata(&kept).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    fs::write(&kept, "sources = 3").unwrap();
    assert!(sources.load(project).is_err());
    assert_eq!(LogSource::new("web", "  "), None);
    assert_eq!(LogSource::new(" ", "tail -f a"), None);
}
