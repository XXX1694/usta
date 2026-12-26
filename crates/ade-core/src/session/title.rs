const LONGEST_TITLE: usize = 72;

pub fn title_of(task: &str) -> Option<String> {
    let mut lines = task.lines().map(str::trim);
    let line = lines.find(|line| !line.is_empty())?;
    let mut title: String = line.chars().take(LONGEST_TITLE).collect();
    if title.len() < line.len() {
        title.pop();
        title.push('…');
    }
    Some(title)
}
