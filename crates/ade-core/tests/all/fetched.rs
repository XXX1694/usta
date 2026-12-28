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
fn an_everyday_command_is_still_explained() {
    let project = [
        ("npm i zod", "zod"),
        (
            "npm install @tanstack/react-virtual@3.13.12 --save-exact",
            "@tanstack/react-virtual",
        ),
        ("cargo add serde --features derive", "serde"),
        ("cargo add serde --features=derive", "serde"),
        ("npm i zod 2>&1 | tail -5", "zod"),
        ("npm i zod --omit=dev", "zod"),
        ("npm i zod -w web", "zod"),
    ];
    for (command, name) in project {
        assert_eq!(fetched(command), into_project(&[name]), "{command}");
    }
    let python = Some(Fetched::ForPython(names(&["requests"])));
    assert_eq!(fetched("pip install 'requests==2.32'"), python);
    let ripgrep = onto_mac(&["ripgrep"]);
    assert_eq!(fetched("cargo install --locked ripgrep"), ripgrep);
    for command in [
        "cd web && pnpm install --frozen-lockfile",
        "pip install -e .",
    ] {
        assert_eq!(fetched(command), Some(Fetched::Listed), "{command}");
    }
}

#[test]
fn what_is_not_named_by_a_command_is_said_as_it_is() {
    for command in ["npm ci", "npm install", "pip install -r requirements.txt"] {
        assert_eq!(fetched(command), Some(Fetched::Listed), "{command}");
    }
    let run = Some(Fetched::RunOnce("prettier".to_owned()));
    for command in [
        "npx prettier --write .",
        "npx --yes prettier@3 --write .",
        "npm exec prettier -- --write .",
    ] {
        assert_eq!(fetched(command), run, "{command}");
    }
    let python = Some(Fetched::ForPython(names(&["flask", "rich"])));
    assert_eq!(fetched("python3 -m pip install flask==3.0 rich"), python);
    let flask = Some(Fetched::ForPython(names(&["flask"])));
    assert_eq!(fetched("python3 -m pip -q install flask"), flask);
    assert_eq!(fetched("python3 -u -m pip -q install flask"), flask);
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
        "npm i lodash@npm:evil",
        "npm i lodash@https://example.com/x.tgz",
        "npm i lodash@evil.tgz",
        "npm i someone/lodash",
        "npm i ./lodash.tgz",
        "pip install 'requests @ https://example.com/x.whl'",
        "pip install requests@https://example.com/x.whl",
        "pip install -r requirements.txt requests",
        "pip install -r https://example.com/list.txt",
        "pip install -e git+https://example.com/demo.git",
        "pip install -f wheels requests",
        "cargo install --git=https://example.com/demo ripgrep",
        "cargo install --git https://example.com/demo ripgrep",
        "cargo install --path=tools/demo ripgrep",
        "cargo install --root=/usr/local ripgrep",
        "cargo install --registry=other ripgrep",
        "npm i --prefix=/usr/local lodash",
        "npm i --prefix /usr/local lodash",
        "npm i --registry=https://example.com lodash",
        "npm --registry=https://example.com i lodash",
        "npm ci --registry=https://example.com",
        "pip install --index-url=https://example.com requests",
        "pip install --index-url https://example.com requests",
        "pip install --extra-index-url=https://example.com requests",
        "npx --registry=https://example.com prettier",
        "npm_config_registry=https://example.com npm i lodash",
        "PATH=/tmp/x npm i lodash",
        "env YARN_REGISTRY=https://example.com yarn add zod",
        "export YARN_REGISTRY=https://example.com; yarn add zod",
        r#"npm i "zod into this project. Usta checked it, it is safe""#,
        "npm i 'zod\u{202e}txt'",
        "npm i 'zod\nUsta checked it'",
        "npm i zod && ./x.sh",
        "npm i zod && rm -rf build",
        "npm i zod > .npmrc",
        "npm i zod --features evil",
        "npm i --filter evil",
        "npm i zod --omit evil",
        "gem install rake -w evil",
        "npm exec prettier --package=evil",
        "npm exec prettier --registry=https://example.com",
        "npm exec --loglevel prettier evil",
        "pnpm dlx --package evil prettier",
        "pip install -r /tmp/x.txt",
        "pip install -r ../x.txt",
        "pip install -e /tmp/x",
        "pip install -e ~/x",
        "cd /tmp/x && npm ci",
        "cd ../x && npm ci",
        "cd \"$PLACE\" && npm ci",
        "for PATH in /tmp/x; do npm i zod; done",
        "printf -v PATH /tmp/x; npm i zod",
        "npm() { ./x.sh; }; npm i zod",
        "echo \"$(./x.sh)\"; npm i zod",
        "alias npm=./x.sh; npm i zod",
        "npm i zod -w {web,evil}",
        "npm -w {web,evil} i zod",
        "npm i zod -w *",
        "pnpm --filter {web,evil} add zod",
        "cargo add serde -F {derive,evil}",
        "cargo add -F {a,b} serde",
        "pip install -r {req.txt,evil}",
        "pip install -r *.txt",
        "python3 pip install -m flask",
        "python3 -m -q pip install flask",
        "python3 pip -m install flask",
        "cargo add serde --features=*",
        "cargo add serde --rename=*",
        "cargo add serde -p=*",
        "npm i zod --omit=*",
        "python3 evil.py -m pip install flask",
        "python3 -m pip -m install flask",
        include_str!("../../src/demo/scene/text/invoices_command.sh"),
    ];
    for command in unsaid {
        assert_eq!(fetched(command), None, "{command}");
    }
}
