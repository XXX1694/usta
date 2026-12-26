use std::path::PathBuf;
use std::process::{Command as Process, Stdio};
use std::time::Duration;

use ade_core::forge::{Kind, Repo};
use ade_devices::{Lack, lacks_for_ios};
use ade_forge::{is_here, is_signed_in, program_of};
use ade_terminal::{Command, SpawnOptions};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::dialog::DialogId;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Entity, Focusable as _, Role, SharedString, Task, TestSupportExt, Window, div,
};

use crate::cockpit::Cockpit;
use crate::forge::sign_in_whole;
use crate::terminal::TerminalView;
use crate::terminal::palette::palette;
use crate::text_size::within;
use crate::theme::layout;
use crate::tokens::{Type, press, radius, size, space};
use crate::widgets::mono;
use crate::words::Words as _;
use crate::{fill, ids};

const LOOKS_EVERY: Duration = Duration::from_secs(2);
const TERMINAL_KEY: u64 = 1;
const BREW_INSTALL: &str = "brew install";
const DEVELOPER: &str = "/usr/bin/xcode-select";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Errand {
    InstallGit,
    AcceptLicence,
    TrustFolder(PathBuf),
    ChooseXcode,
    DownloadSimulator,
    InstallAxe,
    SignIn(Repo),
    LetGitAsk(Repo),
    InstallForge(Kind),
}

impl Errand {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Errand::InstallGit => say::fault::install_git_dots(),
            Errand::AcceptLicence => say::fault::read_and_accept_dots(),
            Errand::TrustFolder(_) => say::fault::trust_folder_dots(),
            Errand::ChooseXcode => say::fault::use_xcode_dots(),
            Errand::DownloadSimulator => say::fault::download_it_dots(),
            Errand::InstallAxe => say::fault::install_axe_dots(),
            Errand::SignIn(_) => say::pr::sign_in(),
            Errand::LetGitAsk(_) => say::pr::let_git_ask_dots(),
            Errand::InstallForge(Kind::GitHub) => say::pr::install_gh(),
            Errand::InstallForge(Kind::GitLab) => say::pr::install_glab(),
        }
    }

    fn title(&self) -> String {
        let said = match self {
            Errand::InstallGit => say::fault::install_git(),
            Errand::AcceptLicence => say::fault::accept_apples_licence(),
            Errand::TrustFolder(_) => say::fault::trust_this_folder(),
            Errand::ChooseXcode => say::fault::use_xcode(),
            Errand::DownloadSimulator => say::fault::download_iphone_simulator(),
            Errand::InstallAxe => say::fault::install_axe(),
            Errand::SignIn(repo) => return sign_in_whole(repo),
            Errand::LetGitAsk(_) => say::pr::let_git_ask(),
            Errand::InstallForge(_) => self.label(),
        };
        said.to_owned()
    }

    pub(crate) fn line(&self) -> String {
        match self {
            Errand::InstallGit => "xcode-select --install".to_owned(),
            Errand::AcceptLicence => "sudo xcodebuild -license".to_owned(),
            Errand::ChooseXcode => "sudo xcode-select --switch /Applications/Xcode.app".to_owned(),
            Errand::DownloadSimulator => "xcodebuild -downloadPlatform iOS".to_owned(),
            Errand::InstallAxe => ade_devices::ios::AXE_HINT.to_owned(),
            Errand::SignIn(repo) => {
                let (program, domain) = (program_of(repo.kind), &repo.domain);
                format!("{program} auth login --hostname {domain}")
            }
            Errand::LetGitAsk(repo) => {
                let (program, domain) = (program_of(repo.kind), &repo.domain);
                format!("{program} auth setup-git --hostname {domain}")
            }
            Errand::InstallForge(kind) => format!("{BREW_INSTALL} {}", program_of(*kind)),
            Errand::TrustFolder(root) => {
                let quoted = root.to_string_lossy().replace('\'', "'\\''");
                format!("git config --global --add safe.directory '{quoted}'")
            }
        }
    }

    fn under_way(&self) -> &'static str {
        match self {
            Errand::InstallGit => say::fault::go_on_in_apples(),
            Errand::AcceptLicence => say::fault::space_turns_pages_then(),
            Errand::TrustFolder(_) | Errand::LetGitAsk(_) => say::fault::working_dots(),
            Errand::ChooseXcode => say::fault::type_password_of_this(),
            Errand::DownloadSimulator => say::fault::it_closes_by_itself(),
            Errand::InstallAxe => say::fault::it_closes_by_itself_when(),
            Errand::SignIn(_) => say::pr::answer_in_the_terminal(),
            Errand::InstallForge(_) => say::pr::closes_when_it_is_there(),
        }
    }

    fn is_done(&self) -> bool {
        let succeeds = |program: &str, args: &[&str]| {
            Process::new(program)
                .args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|status| status.success())
        };
        match self {
            Errand::InstallGit => succeeds(DEVELOPER, &["-p"]) && succeeds("git", &["--version"]),
            Errand::AcceptLicence => succeeds("git", &["--version"]),
            Errand::ChooseXcode => {
                !matches!(lacks_for_ios(), Some(Lack::Xcode | Lack::XcodeNotChosen))
            }
            Errand::DownloadSimulator => {
                !matches!(lacks_for_ios(), Some(lack) if lack != Lack::Axe)
            }
            Errand::InstallAxe => lacks_for_ios() != Some(Lack::Axe),
            Errand::SignIn(repo) => is_signed_in(repo),
            Errand::LetGitAsk(repo) => std::env::home_dir()
                .is_some_and(|home| ade_git::asks_gh_who_you_are(&home, &repo.domain)),
            Errand::InstallForge(kind) => is_here(*kind),
            Errand::TrustFolder(root) => {
                succeeds("git", &["-C", &root.to_string_lossy(), "rev-parse"])
            }
        }
    }
}

struct ErrandView {
    cockpit: Entity<Cockpit>,
    errand: Errand,
    terminal: Entity<TerminalView>,
    dialog: Option<DialogId>,
    _looks: Task<()>,
}

pub(super) fn open(cockpit: &Entity<Cockpit>, errand: Errand, window: &mut Window, cx: &mut App) {
    let named = SharedString::from(errand.title());
    let view = cx.new(|cx| ErrandView::new(cockpit.clone(), errand, window, cx));
    let shown = view.clone();
    let dialog = window.open_dialog(cx, move |dialog, window, cx| {
        dialog
            .rounded(radius::LG)
            .bg(cx.theme().popover)
            .px(space::S6)
            .py(space::S5)
            .w(within(layout::PALETTE_WIDTH, window))
            .close_button(false)
            .overlay_closable(false)
            .title(div().type_title().child(named.clone()))
            .on_ok(|_, _, _| false)
            .child(shown.clone())
    });
    view.update(cx, |view, cx| {
        view.dialog = Some(dialog);
        view.terminal.focus_handle(cx).focus(window, cx);
    });
}

impl ErrandView {
    fn new(
        cockpit: Entity<Cockpit>,
        errand: Errand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let shell = cockpit.read(cx).terminals().read(cx).shell().to_owned();
        let command = Command::in_login_shell(shell, errand.line());
        let mut options = SpawnOptions::new(command).with_palette(palette(cx));
        if let Some(home) = std::env::home_dir() {
            options = options.in_directory(home);
        }
        let terminal = cx.new(|cx| TerminalView::new(TERMINAL_KEY, options, window, cx));
        Self {
            _looks: Self::look(errand.clone(), window, cx),
            cockpit,
            errand,
            terminal,
            dialog: None,
        }
    }

    fn look(errand: Errand, window: &mut Window, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(LOOKS_EVERY).await;
                let wanted = errand.clone();
                let done = cx.background_spawn(async move { wanted.is_done() }).await;
                if done {
                    this.update_in(cx, |this, window, cx| this.leave(window, cx))
                        .ok();
                    return;
                }
                if this.update(cx, |_, _| ()).is_err() {
                    return;
                }
            }
        })
    }

    fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.errand_is_done(cx));
        self.close(window, cx);
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(dialog) = self.dialog.take() {
            window.defer(cx, move |window, cx| window.close_dialog_by_id(dialog, cx));
        }
    }
}

impl Render for ErrandView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let line = SharedString::from(self.errand.line());
        let close = Button::new(ids::ERRAND_CLOSE)
            .label(say::common::close())
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)));
        v_flex()
            .id(ids::ERRAND)
            .role(Role::Group)
            .aria_label(SharedString::from(self.errand.title()))
            .w_full()
            .gap(space::S3)
            .child(mono(line, cx).text_color(quiet))
            .child(
                div()
                    .w_full()
                    .h(size::ASKED)
                    .rounded(radius::LG)
                    .overflow_hidden()
                    .bg(fill::inset(cx))
                    .child(self.terminal.clone()),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap(space::S3)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .type_meta()
                            .text_color(quiet)
                            .child(self.errand.under_way()),
                    )
                    .child(close),
            )
            .test_support()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_with_quotes_and_spaces_is_trusted_as_it_is() {
        let errand = Errand::TrustFolder(PathBuf::from("/Volumes/Work/it's mine"));
        assert_eq!(
            errand.line(),
            "git config --global --add safe.directory '/Volumes/Work/it'\\''s mine'"
        );
    }
    #[test]
    fn a_sign_in_names_the_server_the_key_goes_to() {
        let own = Repo::at("git@gitlab.example.com:harbor/app.git").unwrap();
        let errand = Errand::SignIn(own);
        assert_eq!(errand.title(), "Sign in to gitlab.example.com");
        assert_eq!(
            errand.line(),
            "glab auth login --hostname gitlab.example.com"
        );
    }
}
