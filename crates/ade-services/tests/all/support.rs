use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ade_core::Program;
use ade_services::{Docker, Place};
use tempfile::TempDir;

use crate::pretend::{Pretend, Says, Tool};

pub const SOON: Duration = Duration::from_secs(30);

pub struct Shop {
    pub root: PathBuf,
    pub pretend: Pretend,
    _room: TempDir,
}

pub struct Kept<'a> {
    pub service: &'a str,
    pub state: &'a str,
    pub status: &'a str,
    pub ports: &'a str,
    pub project: &'a str,
    pub dir: &'a Path,
}

impl Kept<'_> {
    pub fn line(&self) -> String {
        let dir = self.dir.to_string_lossy();
        format!(
            "{{\"id\":\"{0}1f\",\"name\":\"{1}-{0}-1\",\"state\":\"{2}\",\"status\":\"{3}\",\
             \"ports\":\"{4}\",\"project\":\"{1}\",\"service\":\"{0}\",\"dir\":{5},\
             \"print\":\"8965\",\"once\":\"False\"}}\n",
            self.service,
            self.project,
            self.state,
            self.status,
            self.ports,
            serde_json::to_string(&dir).unwrap(),
        )
    }
}

impl Shop {
    pub fn open() -> Self {
        let room = TempDir::new().unwrap();
        let root = room.path().join("harbor, the shop");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("compose.yaml"), "services: {}\n").unwrap();
        Self {
            root: root.canonicalize().unwrap(),
            pretend: Pretend::within(room.path()),
            _room: room,
        }
    }

    pub fn place(&self) -> Place {
        Place::new(&self.root, [])
    }

    pub fn keeps<'a>(&'a self, service: &'a str, state: &'a str, status: &'a str) -> Kept<'a> {
        Kept {
            service,
            state,
            status,
            ports: "",
            project: "harbor",
            dir: &self.root,
        }
    }

    pub fn docker(&self) -> Tool {
        self.pretend.tool("docker")
    }

    pub fn naming(&self, usual: &str, every: &str) -> Tool {
        self.docker()
            .on(&["compose", "config", "--services"], Says::printed(usual))
            .on(&["compose", "--profile", "*"], Says::printed(every))
    }
}

pub fn at(tool: Tool) -> Docker {
    Docker::at(Program::at(tool.ready()))
}

pub fn until(mut is_so: impl FnMut() -> bool) -> bool {
    let begun = Instant::now();
    while begun.elapsed() < SOON {
        if is_so() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}
