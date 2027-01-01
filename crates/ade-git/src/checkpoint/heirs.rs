use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::oldest;
use super::shadow::Shadow;
use crate::error::GitError;

pub(super) const OBJECTS: &str = "objects";
const TOLD_AS: &str = "--format=update %(refname) %(objectname)";

pub(crate) fn hand_over(
    (slot, own): (&Path, &Path),
    (project, common): (&Path, &Path),
) -> Result<(), GitError> {
    let left = || Shadow::existing(slot, slot, own, common);
    let Some(shadow) = left()? else {
        return Ok(());
    };
    shadow.sweep(None, oldest())?;
    let Some(shadow) = left()? else {
        return Ok(());
    };
    let points = shadow.run(&["for-each-ref", TOLD_AS], &[])?;
    if points.is_empty() {
        return Ok(());
    }
    let heir = Shadow::open(project, project, common, common)?;
    move_over(&shadow.own(OBJECTS), &heir.own(OBJECTS))?;
    heir.inherits_what_was_saved_by_hand(&shadow)?;
    heir.run(&["update-ref", "--stdin"], &points)?;
    Ok(())
}

pub(super) fn move_over(from: &Path, to: &Path) -> Result<(), GitError> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let (place, target) = (entry.path(), to.join(entry.file_name()));
        if entry.file_type()?.is_dir() {
            move_over(&place, &target)?;
            continue;
        }
        match fs::hard_link(&place, &target) {
            Err(error) if error.kind() != ErrorKind::AlreadyExists => return Err(error.into()),
            _ => {}
        }
    }
    Ok(())
}
