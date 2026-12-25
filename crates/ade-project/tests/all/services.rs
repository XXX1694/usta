use ade_core::ProjectId;
use ade_project::{Approvals, ApprovedServices};

#[test]
fn what_was_allowed_of_the_services_is_kept_for_each_project() {
    let home = tempfile::tempdir().unwrap();
    let approvals = Approvals::at(home.path());
    let (project, other) = (ProjectId::new(), ProjectId::new());
    assert_eq!(approvals.load_services(project).unwrap(), None);
    let allowed = ApprovedServices {
        print: "8965".to_owned(),
        services: [("db".to_owned(), "647d".to_owned())].into(),
    };
    approvals.approve_services(project, &allowed).unwrap();
    let kept = approvals.load_services(project).unwrap();
    assert_eq!(kept, Some(allowed));
    assert_eq!(approvals.load_services(other).unwrap(), None);
    assert_eq!(approvals.load(project).unwrap(), None);
}
