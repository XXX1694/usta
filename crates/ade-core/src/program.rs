mod answer;
mod environment;
mod flow;
mod leash;
mod quiet;

use std::env;
use std::ffi::OsStr;
use std::io::{self, ErrorKind, Write};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub use answer::{Answer, ProgramError, SILENT};
pub use environment::Environment;
pub use flow::{Flow, Piece, end_all_flows};
pub use leash::{Leash, kill_group};
pub use quiet::leads_a_session;

use crate::child_output::ChildOutput;
use answer::last_lines;
use leash::end;

const POLL: Duration = Duration::from_millis(20);
const MOST: usize = 64 * 1024 * 1024;
const WORDS_TOLD: usize = 4;
const UTF8_LOCALE: &str = "en_US.UTF-8";
const USUAL_PLACES: [&str; 3] = ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"];

pub fn find_program(name: &str, also_in: &[PathBuf]) -> Option<PathBuf> {
    places_to_look(also_in, env::var_os("PATH").as_deref())
        .into_iter()
        .map(|folder| folder.join(name))
        .find(|candidate| is_runnable(candidate))
}

pub fn places_to_look(also_in: &[PathBuf], path: Option<&OsStr>) -> Vec<PathBuf> {
    let on_path = path.map(env::split_paths).into_iter().flatten();
    also_in
        .iter()
        .cloned()
        .chain(on_path.filter(|folder| folder.is_absolute()))
        .chain(USUAL_PLACES.iter().map(PathBuf::from))
        .collect()
}

fn is_runnable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.metadata()
        .is_ok_and(|file| file.is_file() && file.permissions().mode() & 0o111 != 0)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    path: PathBuf,
    leading: Vec<String>,
    folder: Option<PathBuf>,
    shell: Option<PathBuf>,
    environment: Option<Environment>,
    told: Vec<(&'static str, &'static str)>,
    most: usize,
    is_unattended: bool,
}

impl Program {
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            leading: Vec::new(),
            folder: None,
            shell: None,
            environment: None,
            told: Vec::new(),
            most: MOST,
            is_unattended: false,
        }
    }

    #[must_use]
    pub fn with(mut self, leading: &[&str]) -> Self {
        self.leading
            .extend(leading.iter().map(|part| (*part).to_owned()));
        self
    }

    #[must_use]
    pub fn in_folder(mut self, folder: impl Into<PathBuf>) -> Self {
        self.folder = Some(folder.into());
        self
    }

    #[must_use]
    pub fn at_most(mut self, bytes: usize) -> Self {
        self.most = bytes;
        self
    }

    #[must_use]
    pub fn unattended(mut self) -> Self {
        self.is_unattended = true;
        self
    }

    #[must_use]
    pub fn as_in_the_terminal(mut self, login_shell: impl Into<PathBuf>) -> Self {
        self.shell = Some(login_shell.into());
        self.unattended()
    }

    #[must_use]
    pub fn within(mut self, environment: Environment) -> Self {
        self.environment = Some(environment);
        self
    }

    #[must_use]
    pub fn told(mut self, name: &'static str, value: &'static str) -> Self {
        self.told.push((name, value));
        self
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn name(&self) -> String {
        self.path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = match &self.shell {
            Some(shell) => quiet::through_a_login_shell(shell, &self.words(args)),
            None => {
                let mut command = Command::new(&self.path);
                command.args(&self.leading).args(args);
                if let Some(environment) = &self.environment {
                    command.env_clear().envs(environment.all());
                }
                if self.is_unattended {
                    quiet::asks_nobody(&mut command);
                }
                command
            }
        };
        command.envs(self.told.iter().copied());
        if let Some(folder) = &self.folder {
            command.current_dir(folder);
        }
        command
    }

    pub fn ask(&self, args: &[&str], patience: Duration) -> Result<Answer, ProgramError> {
        self.ask_on(&Leash::default(), args, patience)
    }

    pub fn ask_on(
        &self,
        leash: &Leash,
        args: &[&str],
        patience: Duration,
    ) -> Result<Answer, ProgramError> {
        if leash.is_cut() {
            return Err(self.given_up(args));
        }
        let child = self.start(&mut self.command(args), Stdio::null())?;
        self.heard(child, args, patience, leash)
    }

    pub fn output(&self, args: &[&str], patience: Duration) -> Result<Vec<u8>, ProgramError> {
        self.judged(self.ask(args, patience)?, args)
    }

    pub fn text(&self, args: &[&str], patience: Duration) -> Result<String, ProgramError> {
        self.text_on(&Leash::default(), args, patience)
    }

    pub fn text_on(
        &self,
        leash: &Leash,
        args: &[&str],
        patience: Duration,
    ) -> Result<String, ProgramError> {
        let bytes = self.judged(self.ask_on(leash, args, patience)?, args)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub fn fed(
        &self,
        args: &[&str],
        input: &str,
        patience: Duration,
    ) -> Result<String, ProgramError> {
        let mut command = self.command(args);
        command.env("LC_ALL", UTF8_LOCALE);
        let mut child = self.start(&mut command, Stdio::piped())?;
        pour(child.stdin.take(), input.to_owned());
        let answer = self.heard(child, args, patience, &Leash::default())?;
        let bytes = self.judged(answer, args)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub fn fed_unwaited(&self, args: &[&str], input: &str) -> Result<(), ProgramError> {
        let mut child = self
            .command(args)
            .env("LC_ALL", UTF8_LOCALE)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        if let Some(mut pipe) = child.stdin.take() {
            pipe.write_all(input.as_bytes())?;
        }
        Ok(())
    }

    #[must_use]
    pub fn through(&self, shell: &Path, script: &str, words: &[&str]) -> Program {
        let mut leading = vec!["-c".to_owned(), script.to_owned(), self.name()];
        leading.extend(words.iter().map(|word| (*word).to_owned()));
        leading.push(self.path.to_string_lossy().into_owned());
        leading.extend(self.leading.iter().cloned());
        Program {
            path: shell.to_owned(),
            leading,
            ..self.clone()
        }
    }

    pub fn talked_to(&self, args: &[&str]) -> io::Result<Child> {
        self.start(&mut self.command(args), Stdio::piped())
    }

    fn start(&self, command: &mut Command, input: Stdio) -> io::Result<Child> {
        self.has_its_folder()?;
        if self.is_unattended {
            quiet::leads_a_session(command);
        } else {
            command.process_group(0);
        }
        command
            .stdin(input)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
    }

    fn has_its_folder(&self) -> io::Result<()> {
        match &self.folder {
            Some(folder) if !folder.is_dir() => Err(ErrorKind::NotADirectory.into()),
            _ => Ok(()),
        }
    }

    fn heard(
        &self,
        mut child: Child,
        args: &[&str],
        patience: Duration,
        leash: &Leash,
    ) -> Result<Answer, ProgramError> {
        leash.hold(child.id());
        let mut output = ChildOutput::of(&mut child).at_most(self.most);
        let deadline = Instant::now() + patience;
        let status = loop {
            if leash.is_cut() {
                end(&mut child)?;
                return Err(self.given_up(args));
            }
            if let Some(status) = child.try_wait()? {
                leash.let_go();
                break Some(status);
            }
            if output.is_too_much() {
                leash.let_go();
                end(&mut child)?;
                break None;
            }
            if Instant::now() >= deadline {
                leash.let_go();
                end(&mut child)?;
                return Err(ProgramError::TimedOut(self.spoken(args)));
            }
            output.listen(POLL);
        };
        let said = output.to_the_end();
        if said.is_held && self.is_unattended {
            kill_group(child.id());
        }
        let printed = match self.shell {
            Some(_) => quiet::after_the_greeting(said.printed),
            None => said.printed,
        };
        Ok(Answer {
            code: status.and_then(|status| status.code()),
            printed,
            complained: said.complained,
            is_cut: said.is_too_much,
        })
    }

    fn judged(&self, answer: Answer, args: &[&str]) -> Result<Vec<u8>, ProgramError> {
        if answer.is_cut {
            return Err(ProgramError::TooMuch(self.spoken(args)));
        }
        if answer.is_good() {
            return Ok(answer.printed);
        }
        Err(ProgramError::Failed {
            program: self.spoken(args),
            detail: last_lines(&answer.complaint()),
        })
    }

    fn given_up(&self, args: &[&str]) -> ProgramError {
        ProgramError::GivenUp(self.spoken(args))
    }

    fn words(&self, args: &[&str]) -> Vec<String> {
        let mut words = vec![self.path.to_string_lossy().into_owned()];
        words.extend(self.leading.iter().cloned());
        words.extend(args.iter().map(|part| (*part).to_owned()));
        words
    }

    fn spoken(&self, args: &[&str]) -> String {
        let mut words = vec![self.name()];
        words.extend(self.leading.iter().cloned());
        words.extend(args.iter().take(WORDS_TOLD).map(|part| (*part).to_owned()));
        words.join(" ")
    }
}

fn pour<W: Write + Send + 'static>(pipe: Option<W>, input: String) {
    thread::spawn(move || {
        if let Some(mut pipe) = pipe {
            let _ = pipe.write_all(input.as_bytes());
        }
    });
}
