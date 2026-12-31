use ade_words as say;
use serde::{Deserialize, Serialize};

use crate::toil::Toil;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weight {
    #[default]
    Usual,
    Noticeable,
    Final,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Consequence {
    Undone,
    PastTheTrash,
    LeavesTheMac,
    ChangesTheMac,
    Unchecked,
    ShowsSecrets,
    AsAdministrator,
    ReplacesAFile,
    LosesWork,
    SomewhereUnsaid,
    RunsByItself,
    BringsScripts,
    ChangesAServer,
    SeenAtOnce,
    ChangesThePhone,
    ShowsThePhone,
}

impl Consequence {
    pub fn is_quiet(self) -> bool {
        self == Consequence::BringsScripts
    }

    pub fn said(self) -> &'static str {
        match self {
            Consequence::Undone => say::wish::undone(),
            Consequence::PastTheTrash => say::wish::past_the_trash(),
            Consequence::LeavesTheMac => say::wish::leaves_the_mac(),
            Consequence::ChangesTheMac => say::wish::changes_the_mac(),
            Consequence::Unchecked => say::wish::unchecked(),
            Consequence::ShowsSecrets => say::wish::shows_secrets(),
            Consequence::AsAdministrator => say::wish::as_administrator(),
            Consequence::ReplacesAFile => say::wish::replaces_a_file(),
            Consequence::LosesWork => say::wish::loses_work(),
            Consequence::SomewhereUnsaid => say::wish::somewhere_unsaid(),
            Consequence::RunsByItself => say::wish::runs_by_itself(),
            Consequence::BringsScripts => say::wish::brings_scripts(),
            Consequence::ChangesAServer => say::wish::changes_a_server(),
            Consequence::SeenAtOnce => say::wish::seen_at_once(),
            Consequence::ChangesThePhone => say::wish::changes_the_phone(),
            Consequence::ShowsThePhone => say::wish::shows_the_phone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    ReadFiles,
    LookThroughFolders,
    SearchFiles,
    ReadGit,
    ReadSecrets,
    Test,
    CheckCode,
    Format,
    Build,
    ProjectScript(String),
    ScriptFile(String),
    Serve,
    RunOnDevice,
    AddPackage,
    AddPackages(usize),
    InstallDependencies,
    RemovePackage,
    UpdatePackages,
    InstallProgram,
    RemoveProgram,
    DownloadAndRun,
    CreateFolder,
    CopyFiles,
    MoveFiles,
    ChangeFiles,
    ChangeFilesOutside,
    AddToFilesOutside,
    EmptyFiles,
    LinkFile,
    ChangeRights,
    DeleteFiles,
    DeleteFolder,
    DeleteFilesAndFolders,
    DeleteOutside,
    PickForCommit,
    Commit,
    Push,
    OverwriteBranch,
    DeleteOnServer,
    FetchCommits,
    BringChanges,
    RewriteCommits,
    ThrowChangesAway,
    SwitchBranch,
    CreateBranch,
    DeleteBranch,
    DeleteTag,
    ReplaceBranch,
    PutAside,
    Tag,
    OpenPullRequest,
    MergePullRequest,
    ReadGithub,
    ChangeGithub,
    PublishRelease,
    ChangeRepository,
    ChangeSecret,
    StartWorkflow,
    Download,
    SendData,
    RunFromInternet,
    AnotherComputer,
    RunOn(String),
    RestartOn(String, String),
    CopyTo(String),
    StartContainers,
    DeleteContainers,
    AskDatabase,
    DeleteData,
    ChangeData,
    ChangeDatabase,
    StopPrograms,
    Publish,
    Deploy,
    DeployLive,
    ChangeOnAServer,
    DeleteOnAServer,
    OpenThing,
    ChangeMac,
    EraseDisk,
    InstallOnAPhone,
    RunOnAPhone,
    RemoveFromAPhone,
    ClearOnAPhone,
    ChangePermissionOnAPhone,
    PutFileOnAPhone,
    FilmAPhone,
    EditFile(String),
    CreateFile(String),
    ReplaceFile(String),
    OpenPage(String),
    SearchWeb,
    UseTool(String),
}

impl Act {
    pub const FINAL: [Act; 32] = [
        Act::DeleteFiles,
        Act::DeleteFolder,
        Act::DeleteFilesAndFolders,
        Act::DeleteOutside,
        Act::OverwriteBranch,
        Act::DeleteOnServer,
        Act::ThrowChangesAway,
        Act::DeleteBranch,
        Act::DeleteTag,
        Act::ReplaceBranch,
        Act::EmptyFiles,
        Act::ChangeData,
        Act::MergePullRequest,
        Act::PublishRelease,
        Act::ChangeRepository,
        Act::ChangeSecret,
        Act::StartWorkflow,
        Act::RunFromInternet,
        Act::DeleteContainers,
        Act::DeleteData,
        Act::Publish,
        Act::DeployLive,
        Act::ChangeOnAServer,
        Act::DeleteOnAServer,
        Act::EraseDisk,
        Act::InstallOnAPhone,
        Act::RunOnAPhone,
        Act::RemoveFromAPhone,
        Act::ClearOnAPhone,
        Act::ChangePermissionOnAPhone,
        Act::PutFileOnAPhone,
        Act::FilmAPhone,
    ];

    pub fn weight(&self) -> Weight {
        match self {
            act if Act::FINAL.contains(act) => Weight::Final,
            Act::RunOn(_) | Act::RestartOn(..) | Act::CopyTo(_) => Weight::Final,
            Act::ReadSecrets
            | Act::InstallProgram
            | Act::RemoveProgram
            | Act::DownloadAndRun
            | Act::ChangeFilesOutside
            | Act::AddToFilesOutside
            | Act::ChangeRights
            | Act::Push
            | Act::RewriteCommits
            | Act::OpenPullRequest
            | Act::ChangeGithub
            | Act::SendData
            | Act::AnotherComputer
            | Act::AskDatabase
            | Act::ChangeDatabase
            | Act::StopPrograms
            | Act::Deploy
            | Act::ChangeMac => Weight::Noticeable,
            _ => Weight::Usual,
        }
    }

    pub fn consequence(&self) -> Option<Consequence> {
        Some(match self {
            Act::DeleteFiles
            | Act::DeleteFolder
            | Act::DeleteFilesAndFolders
            | Act::DeleteOutside => Consequence::PastTheTrash,
            Act::OverwriteBranch
            | Act::DeleteOnServer
            | Act::ThrowChangesAway
            | Act::DeleteBranch
            | Act::DeleteTag
            | Act::ReplaceBranch
            | Act::EmptyFiles
            | Act::ChangeData
            | Act::MergePullRequest
            | Act::DeleteContainers
            | Act::DeleteData
            | Act::Publish
            | Act::DeleteOnAServer
            | Act::EraseDisk
            | Act::RemoveFromAPhone
            | Act::ClearOnAPhone => Consequence::Undone,
            Act::PublishRelease | Act::DeployLive => Consequence::SeenAtOnce,
            Act::RunOn(_) | Act::RestartOn(..) | Act::CopyTo(_) | Act::ChangeOnAServer => {
                Consequence::ChangesAServer
            }
            Act::RunFromInternet | Act::DownloadAndRun => Consequence::Unchecked,
            Act::ReadSecrets => Consequence::ShowsSecrets,
            Act::InstallProgram | Act::RemoveProgram | Act::ChangeMac => Consequence::ChangesTheMac,
            Act::Push
            | Act::OpenPullRequest
            | Act::ChangeGithub
            | Act::ChangeRepository
            | Act::ChangeSecret
            | Act::StartWorkflow
            | Act::SendData
            | Act::AnotherComputer
            | Act::Deploy => Consequence::LeavesTheMac,
            Act::CopyFiles | Act::MoveFiles | Act::ChangeFilesOutside | Act::ReplaceFile(_) => {
                Consequence::ReplacesAFile
            }
            Act::InstallOnAPhone
            | Act::RunOnAPhone
            | Act::ChangePermissionOnAPhone
            | Act::PutFileOnAPhone => Consequence::ChangesThePhone,
            Act::FilmAPhone => Consequence::ShowsThePhone,
            Act::StopPrograms => Consequence::LosesWork,
            _ => return None,
        })
    }

    pub fn only_looks(&self) -> bool {
        matches!(
            self,
            Act::ReadFiles | Act::LookThroughFolders | Act::SearchFiles | Act::ReadGit
        )
    }

    pub fn toil(&self) -> Toil {
        match self {
            Act::ReadFiles
            | Act::LookThroughFolders
            | Act::SearchFiles
            | Act::ReadGit
            | Act::ReadSecrets
            | Act::ReadGithub
            | Act::OpenPage(_)
            | Act::SearchWeb => Toil::Reads,
            Act::Format
            | Act::CreateFolder
            | Act::CopyFiles
            | Act::MoveFiles
            | Act::ChangeFiles
            | Act::ChangeFilesOutside
            | Act::AddToFilesOutside
            | Act::EmptyFiles
            | Act::LinkFile
            | Act::EditFile(_)
            | Act::CreateFile(_)
            | Act::ReplaceFile(_) => Toil::Writes,
            Act::Test | Act::CheckCode => Toil::Checks,
            _ => Toil::Thinks,
        }
    }
}
