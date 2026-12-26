use ade_core::wish::{Fetched, fetched};

fn names(all: &[&str]) -> Vec<String> {
    all.iter().map(|name| (*name).to_owned()).collect()
}

fn into_project(all: &[&str]) -> Option<Fetched> {
    Some(Fetched::IntoProject(names(all)))
}

fn onto_mac(all: &[&str]) -> Option<Fetched> {
    Some(Fetched::OntoMac(names(all)))
}

#[test]
fn a_package_is_named_from_the_command_that_asks_for_it() {
    let project = [
        ("npm install -D prettier", "prettier"),
        ("pnpm add @types/node@22", "@types/node"),
        ("yarn add zod", "zod"),
        ("cd web && bun add vite@latest", "vite"),
        ("cargo add serde --features derive", "serde"),
        ("uv add 'requests>=2.0'", "requests"),
        (
            "go get github.com/fatih/color@v1.16.0",
            "github.com/fatih/color",
        ),
    ];
    for (command, name) in project {
        assert_eq!(fetched(command), into_project(&[name]), "{command}");
    }
    let mac = [
        ("brew install python@3.12", "python@3.12"),
        ("npm i -g typescript", "typescript"),
        ("yarn global add serve", "serve"),
        ("cargo install ripgrep", "ripgrep"),
        ("gem install bundler", "bundler"),
    ];
    for (command, name) in mac {
        assert_eq!(fetched(command), onto_mac(&[name]), "{command}");
    }
}

#[test]
fn what_is_not_named_by_a_command_is_said_as_it_is() {
    for command in ["npm ci", "npm install", "pip install -r requirements.txt"] {
        assert_eq!(fetched(command), Some(Fetched::Listed), "{command}");
    }
    let run = Some(Fetched::RunOnce("prettier".to_owned()));
    assert_eq!(fetched("npx prettier --write ."), run);
    let python = Some(Fetched::ForPython(names(&["flask", "rich"])));
    assert_eq!(fetched("python3 -m pip install flask==3.0 rich"), python);
}

#[test]
fn a_command_that_is_not_surely_read_is_not_explained() {
    let unsaid = [
        "ls -la",
        "npm run build",
        "npm install $PACKAGE",
        "npm install --registry-like something prettier",
        "cargo add --git https://example.com/demo.git demo",
        "pip install https://example.com/demo.tar.gz",
        "npx -p typescript tsc",
        "npm i prettier && brew install jq",
        "make install",
    ];
    for command in unsaid {
        assert_eq!(fetched(command), None, "{command}");
    }
}
