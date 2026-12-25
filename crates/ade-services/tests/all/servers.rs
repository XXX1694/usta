use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use ade_services::{Server, Servers};
use tempfile::TempDir;

struct Home {
    room: TempDir,
}

impl Home {
    fn with(files: &[(&str, &str)]) -> Self {
        let home = Self {
            room: TempDir::new().unwrap(),
        };
        for (name, text) in files {
            let path = home.path(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        home
    }

    fn path(&self, name: &str) -> PathBuf {
        self.room.path().join(name)
    }

    fn servers(&self) -> Servers {
        let config = self.path(".ssh/config");
        Servers::written_in(&config, self.room.path(), |name| {
            (name == "PLACE").then(|| "work".to_owned())
        })
    }
}

fn told(servers: &Servers) -> Vec<(String, String)> {
    let servers = servers.servers.iter();
    servers
        .map(|server| (server.name.clone(), server.place()))
        .collect()
}

fn one(servers: &Servers, name: &str) -> Server {
    let mut all = servers.servers.iter();
    all.find(|server| server.name == name).unwrap().clone()
}

#[test]
fn names_come_with_the_first_value_that_fits() {
    let home = Home::with(&[(
        ".ssh/config",
        "# my servers\n\
         Host shop-web shop-db *.internal !never\n\
         \tHostName=%h.example.com\n\
           port = 2222\n\
         host \"quoted\"\n  hostname 10.0.0.4 # by address\n\
         Host shop-*\n  User deploy\n  Port 22\n\
         Host a !a\n  User nobody\n\
         Host -oProxyCommand=evil \"two words\" \"$(id)\" `id`\n  User evil\n\
         Host *\n  User anya\n  IdentityFile ~/.ssh/secret_key\n  ProxyCommand nc %h\n",
    )]);
    let servers = home.servers();
    let wanted = [
        ("shop-web", "deploy@shop-web.example.com:2222"),
        ("shop-db", "deploy@shop-db.example.com:2222"),
        ("quoted", "anya@10.0.0.4"),
    ];
    let wanted = wanted.map(|(name, place)| (name.to_owned(), place.to_owned()));
    assert_eq!(told(&servers), wanted);
    assert_eq!(servers.unread, 0);
    let shown = format!("{servers:?}");
    assert!(!shown.contains("secret_key") && !shown.contains("nc "));
}

#[test]
fn a_match_that_runs_a_program_is_never_run() {
    let home = Home::with(&[]);
    let touched = home.path("touched");
    let config = format!(
        "Match exec \"touch {0}\"\n  User other\n\
         Match originalhost shop exec \"touch {0}\"\n  Port 9\n\
         Match originalhost shop,desk\n  User deploy\n\
         Match all\n  Port 2200\n\
         Host shop\n  HostName 10.0.0.1\n\
         Host desk\n",
        touched.display()
    );
    fs::create_dir_all(home.path(".ssh")).unwrap();
    fs::write(home.path(".ssh/config"), config).unwrap();
    let servers = home.servers();
    assert!(!touched.exists());
    let shop = one(&servers, "shop");
    assert_eq!(shop.place(), "deploy@10.0.0.1:2200");
    assert!(shop.depends_on_conditions);

    let plain = Home::with(&[(
        ".ssh/config",
        "Match originalhost other exec \"true\"\n  User x\nHost shop\n  User deploy\n",
    )]);
    let shop = one(&plain.servers(), "shop");
    assert!(!shop.depends_on_conditions, "it is about another server");
}

#[test]
fn included_files_come_in_their_order_and_under_their_host() {
    let home = Home::with(&[
        (
            ".ssh/config",
            "Include conf.d/*.conf ~/extra ${PLACE}/hosts ${NOBODY}/hosts missing\n\
             Host under\n  Include inner\n  Port 7\n\
             Host last\n",
        ),
        (".ssh/conf.d/20.conf", "Host second\n  Port 20\n"),
        (".ssh/conf.d/10.conf", "Host first second\n  Port 10\n"),
        (".ssh/conf.d/.hidden.conf", "Host hidden\n"),
        (".ssh/conf.d/note.txt", "Host note\n"),
        ("extra", "Host extra\n  Include ../.ssh/config\n"),
        (".ssh/work/hosts", "Host work\n  User w\n"),
        (
            ".ssh/inner",
            "User inner\nHost under other\n  HostName inner.example\n",
        ),
    ]);
    let servers = home.servers();
    let names: Vec<&str> = servers.servers.iter().map(|it| &*it.name).collect();
    assert_eq!(names, ["first", "second", "extra", "work", "under", "last"]);
    assert_eq!(one(&servers, "second").place(), "second:10");
    assert_eq!(one(&servers, "under").place(), "inner@inner.example:7");
    assert!(one(&servers, "first").file.ends_with("conf.d/10.conf"));
    assert_eq!(
        servers.unread, 2,
        "the unknown variable and the missing file"
    );
}

#[test]
fn a_file_without_permission_hides_nothing_else() {
    let home = Home::with(&[
        (".ssh/config", "Include shut\nHost shop\n"),
        (".ssh/shut", "Host shut\n"),
    ]);
    let shut = home.path(".ssh/shut");
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).unwrap();
    let servers = home.servers();
    assert_eq!(servers.unread, 1);
    assert_eq!(told(&servers), [("shop".to_owned(), "shop".to_owned())]);
    assert_eq!(Home::with(&[]).servers(), Servers::default());
}

#[test]
fn a_name_goes_to_the_shell_as_one_word() {
    let server = Server {
        name: "it's;here".to_owned(),
        user: None,
        host: None,
        port: None,
        depends_on_conditions: false,
        file: PathBuf::new(),
    };
    assert_eq!(server.line(), r"ssh -- 'it'\''s;here'");
}
