use ade_core::{Base, Engine, ProjectId};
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

#[test]
fn the_bases_a_person_allowed_are_kept_and_taken_back() {
    let home = tempfile::tempdir().unwrap();
    let approvals = Approvals::at(home.path());
    let (project, other) = (ProjectId::new(), ProjectId::new());
    assert_eq!(approvals.load_bases(project).unwrap(), []);
    let bases = [
        Base::File {
            path: "db/dev.sqlite3".to_owned(),
        },
        Base::Server {
            engine: Engine::Postgres,
            service: "db".to_owned(),
            name: "harbor_dev".to_owned(),
            variables: vec!["DATABASE_URL".to_owned()],
        },
    ];
    approvals.approve_bases(project, &bases).unwrap();
    assert_eq!(approvals.load_bases(project).unwrap(), bases);
    assert_eq!(approvals.load_bases(other).unwrap(), []);
    approvals.approve_bases(project, &[]).unwrap();
    assert_eq!(approvals.load_bases(project).unwrap(), []);
}
