use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError, RwLock};

type Knows = Arc<dyn Fn(&Path) -> bool + Send + Sync>;

static WHO_KNOWS: RwLock<Vec<(PathBuf, Knows)>> = RwLock::new(Vec::new());

pub fn keeps_no_points_where(
    noted_in: &Path,
    usta_was_taken_out_of: impl Fn(&Path) -> bool + Send + Sync + 'static,
) {
    let is_known = |known: &Vec<(PathBuf, Knows)>| known.iter().any(|(place, _)| place == noted_in);
    if is_known(&WHO_KNOWS.read().unwrap_or_else(PoisonError::into_inner)) {
        return;
    }
    let mut known = WHO_KNOWS.write().unwrap_or_else(PoisonError::into_inner);
    if !is_known(&known) {
        known.push((noted_in.to_path_buf(), Arc::new(usta_was_taken_out_of)));
    }
}

pub(super) fn usta_was_taken_out_of(asked: &Path, root: &Path) -> bool {
    let asked = asked.canonicalize();
    let asked = asked.as_deref().unwrap_or(root);
    let inside = asked.ancestors();
    let mut folders: Vec<&Path> = inside
        .take_while(|folder| folder.starts_with(root))
        .collect();
    if folders.last() != Some(&root) {
        folders.push(root);
    }
    let known = WHO_KNOWS.read().unwrap_or_else(PoisonError::into_inner);
    known
        .iter()
        .any(|(_, knows)| folders.iter().any(|folder| knows(folder)))
}
