use ade_words as say;

use super::{Act, Wish};

impl Act {
    pub fn asked(&self) -> String {
        match self {
            Act::ReadFiles => say::wish::to_read_files().to_owned(),
            Act::LookThroughFolders => say::wish::to_look_through_folders().to_owned(),
            Act::SearchFiles => say::wish::to_search_files().to_owned(),
            Act::ReadGit => say::wish::to_read_git().to_owned(),
            Act::ReadSecrets => say::wish::to_read_secrets().to_owned(),
            Act::Test => say::wish::to_run_tests().to_owned(),
            Act::CheckCode => say::wish::to_check_code().to_owned(),
            Act::Format => say::wish::to_format().to_owned(),
            Act::Build => say::wish::to_build().to_owned(),
            Act::ProjectScript(name) => say::wish::to_project_script(name),
            Act::ScriptFile(name) => say::wish::to_script_file(name),
            Act::Serve => say::wish::to_serve().to_owned(),
            Act::RunOnDevice => say::wish::to_run_on_device().to_owned(),
            Act::AddPackage => say::wish::to_add_package().to_owned(),
            Act::AddPackages(n) => say::wish::to_add_packages(*n),
            Act::InstallDependencies => say::wish::to_install_dependencies().to_owned(),
            Act::RemovePackage => say::wish::to_remove_package().to_owned(),
            Act::UpdatePackages => say::wish::to_update_packages().to_owned(),
            Act::InstallProgram => say::wish::to_install_program().to_owned(),
            Act::RemoveProgram => say::wish::to_remove_program().to_owned(),
            Act::DownloadAndRun => say::wish::to_download_and_run().to_owned(),
            Act::CreateFolder => say::wish::to_create_folder().to_owned(),
            Act::CopyFiles => say::wish::to_copy_files().to_owned(),
            Act::MoveFiles => say::wish::to_move_files().to_owned(),
            Act::ChangeFiles => say::wish::to_change_files().to_owned(),
            Act::ChangeFilesOutside => say::wish::to_change_files_outside().to_owned(),
            Act::EmptyFiles => say::wish::to_empty_files().to_owned(),
            Act::LinkFile => say::wish::to_link_file().to_owned(),
            Act::ChangeRights => say::wish::to_change_rights().to_owned(),
            Act::DeleteFiles => say::wish::to_delete_files().to_owned(),
            Act::DeleteFolder => say::wish::to_delete_folder().to_owned(),
            Act::DeleteOutside => say::wish::to_delete_outside().to_owned(),
            Act::PickForCommit => say::wish::to_pick_for_commit().to_owned(),
            Act::Commit => say::wish::to_commit().to_owned(),
            Act::Push => say::wish::to_push().to_owned(),
            Act::OverwriteBranch => say::wish::to_overwrite_branch().to_owned(),
            Act::DeleteOnServer => say::wish::to_delete_on_server().to_owned(),
            Act::FetchCommits => say::wish::to_fetch_commits().to_owned(),
            Act::BringChanges => say::wish::to_bring_changes().to_owned(),
            Act::RewriteCommits => say::wish::to_rewrite_commits().to_owned(),
            Act::ThrowChangesAway => say::wish::to_throw_changes_away().to_owned(),
            Act::SwitchBranch => say::wish::to_switch_branch().to_owned(),
            Act::DeleteBranch => say::wish::to_delete_branch().to_owned(),
            Act::ReplaceBranch => say::wish::to_replace_branch().to_owned(),
            Act::PutAside => say::wish::to_put_aside().to_owned(),
            Act::Tag => say::wish::to_tag().to_owned(),
            Act::OpenPullRequest => say::wish::to_open_pull_request().to_owned(),
            Act::MergePullRequest => say::wish::to_merge_pull_request().to_owned(),
            Act::ReadGithub => say::wish::to_read_github().to_owned(),
            Act::ChangeGithub => say::wish::to_change_github().to_owned(),
            Act::Download => say::wish::to_download().to_owned(),
            Act::SendData => say::wish::to_send_data().to_owned(),
            Act::RunFromInternet => say::wish::to_run_from_internet().to_owned(),
            Act::AnotherComputer => say::wish::to_another_computer().to_owned(),
            Act::StartContainers => say::wish::to_start_containers().to_owned(),
            Act::DeleteContainers => say::wish::to_delete_containers().to_owned(),
            Act::AskDatabase => say::wish::to_ask_database().to_owned(),
            Act::DeleteData => say::wish::to_delete_data().to_owned(),
            Act::ChangeData => say::wish::to_change_data().to_owned(),
            Act::ChangeDatabase => say::wish::to_change_database().to_owned(),
            Act::StopPrograms => say::wish::to_stop_programs().to_owned(),
            Act::Publish => say::wish::to_publish().to_owned(),
            Act::Deploy => say::wish::to_deploy().to_owned(),
            Act::DeleteOnAServer => say::wish::to_delete_on_a_server().to_owned(),
            Act::OpenThing => say::wish::to_open_thing().to_owned(),
            Act::ChangeMac => say::wish::to_change_mac().to_owned(),
            Act::EraseDisk => say::wish::to_erase_disk().to_owned(),
            Act::EditFile(file) => say::wish::to_edit_file(file),
            Act::CreateFile(file) => say::wish::to_create_file(file),
            Act::ReplaceFile(file) => say::wish::to_replace_file(file),
            Act::OpenPage(place) => say::wish::to_open_page(place),
            Act::SearchWeb => say::wish::to_search_web().to_owned(),
            Act::UseTool(tool) => say::wish::to_use_tool(tool),
        }
    }

    pub fn doing(&self) -> String {
        match self {
            Act::ReadFiles => say::wish::now_read_files().to_owned(),
            Act::LookThroughFolders => say::wish::now_look_through_folders().to_owned(),
            Act::SearchFiles => say::wish::now_search_files().to_owned(),
            Act::ReadGit => say::wish::now_read_git().to_owned(),
            Act::ReadSecrets => say::wish::now_read_secrets().to_owned(),
            Act::Test => say::wish::now_run_tests().to_owned(),
            Act::CheckCode => say::wish::now_check_code().to_owned(),
            Act::Format => say::wish::now_format().to_owned(),
            Act::Build => say::wish::now_build().to_owned(),
            Act::ProjectScript(name) => say::wish::now_project_script(name),
            Act::ScriptFile(name) => say::wish::now_script_file(name),
            Act::Serve => say::wish::now_serve().to_owned(),
            Act::RunOnDevice => say::wish::now_run_on_device().to_owned(),
            Act::AddPackage => say::wish::now_add_package().to_owned(),
            Act::AddPackages(n) => say::wish::now_add_packages(*n),
            Act::InstallDependencies => say::wish::now_install_dependencies().to_owned(),
            Act::RemovePackage => say::wish::now_remove_package().to_owned(),
            Act::UpdatePackages => say::wish::now_update_packages().to_owned(),
            Act::InstallProgram => say::wish::now_install_program().to_owned(),
            Act::RemoveProgram => say::wish::now_remove_program().to_owned(),
            Act::DownloadAndRun => say::wish::now_download_and_run().to_owned(),
            Act::CreateFolder => say::wish::now_create_folder().to_owned(),
            Act::CopyFiles => say::wish::now_copy_files().to_owned(),
            Act::MoveFiles => say::wish::now_move_files().to_owned(),
            Act::ChangeFiles => say::wish::now_change_files().to_owned(),
            Act::ChangeFilesOutside => say::wish::now_change_files_outside().to_owned(),
            Act::EmptyFiles => say::wish::now_empty_files().to_owned(),
            Act::LinkFile => say::wish::now_link_file().to_owned(),
            Act::ChangeRights => say::wish::now_change_rights().to_owned(),
            Act::DeleteFiles => say::wish::now_delete_files().to_owned(),
            Act::DeleteFolder => say::wish::now_delete_folder().to_owned(),
            Act::DeleteOutside => say::wish::now_delete_outside().to_owned(),
            Act::PickForCommit => say::wish::now_pick_for_commit().to_owned(),
            Act::Commit => say::wish::now_commit().to_owned(),
            Act::Push => say::wish::now_push().to_owned(),
            Act::OverwriteBranch => say::wish::now_overwrite_branch().to_owned(),
            Act::DeleteOnServer => say::wish::now_delete_on_server().to_owned(),
            Act::FetchCommits => say::wish::now_fetch_commits().to_owned(),
            Act::BringChanges => say::wish::now_bring_changes().to_owned(),
            Act::RewriteCommits => say::wish::now_rewrite_commits().to_owned(),
            Act::ThrowChangesAway => say::wish::now_throw_changes_away().to_owned(),
            Act::SwitchBranch => say::wish::now_switch_branch().to_owned(),
            Act::DeleteBranch => say::wish::now_delete_branch().to_owned(),
            Act::ReplaceBranch => say::wish::now_replace_branch().to_owned(),
            Act::PutAside => say::wish::now_put_aside().to_owned(),
            Act::Tag => say::wish::now_tag().to_owned(),
            Act::OpenPullRequest => say::wish::now_open_pull_request().to_owned(),
            Act::MergePullRequest => say::wish::now_merge_pull_request().to_owned(),
            Act::ReadGithub => say::wish::now_read_github().to_owned(),
            Act::ChangeGithub => say::wish::now_change_github().to_owned(),
            Act::Download => say::wish::now_download().to_owned(),
            Act::SendData => say::wish::now_send_data().to_owned(),
            Act::RunFromInternet => say::wish::now_run_from_internet().to_owned(),
            Act::AnotherComputer => say::wish::now_another_computer().to_owned(),
            Act::StartContainers => say::wish::now_start_containers().to_owned(),
            Act::DeleteContainers => say::wish::now_delete_containers().to_owned(),
            Act::AskDatabase => say::wish::now_ask_database().to_owned(),
            Act::DeleteData => say::wish::now_delete_data().to_owned(),
            Act::ChangeData => say::wish::now_change_data().to_owned(),
            Act::ChangeDatabase => say::wish::now_change_database().to_owned(),
            Act::StopPrograms => say::wish::now_stop_programs().to_owned(),
            Act::Publish => say::wish::now_publish().to_owned(),
            Act::Deploy => say::wish::now_deploy().to_owned(),
            Act::DeleteOnAServer => say::wish::now_delete_on_a_server().to_owned(),
            Act::OpenThing => say::wish::now_open_thing().to_owned(),
            Act::ChangeMac => say::wish::now_change_mac().to_owned(),
            Act::EraseDisk => say::wish::now_erase_disk().to_owned(),
            Act::EditFile(file) => say::wish::now_edit_file(file),
            Act::CreateFile(file) => say::wish::now_create_file(file),
            Act::ReplaceFile(file) => say::wish::now_replace_file(file),
            Act::OpenPage(place) => say::wish::now_open_page(place),
            Act::SearchWeb => say::wish::now_search_web().to_owned(),
            Act::UseTool(tool) => say::wish::now_use_tool(tool),
        }
    }
}

fn beside(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(char::to_lowercase);
    first.into_iter().flatten().chain(letters).collect()
}

impl Wish {
    fn deed(&self) -> String {
        let deed = match (self.acts.as_slice(), self.and_others) {
            ([], _) => say::wish::run_a_command().to_owned(),
            ([only], false) => only.asked(),
            ([first, second], false) => say::wish::both(first.asked(), second.asked()),
            ([first, ..], _) => say::wish::and_others(first.asked()),
        };
        match self.as_admin {
            true => say::wish::with_rights(deed),
            false => deed,
        }
    }

    pub fn wants(&self) -> String {
        say::wish::wants(self.deed())
    }

    pub fn who_wants(&self, who: &str) -> String {
        say::wish::who_wants(who, self.deed())
    }

    pub fn doing(&self) -> String {
        match (self.acts.as_slice(), self.and_others) {
            ([], _) => say::wish::runs_a_command().to_owned(),
            ([only], false) => only.doing(),
            ([first, second], false) => say::wish::both(first.doing(), beside(&second.doing())),
            ([first, ..], _) => say::wish::and_more(first.doing()),
        }
    }
}
