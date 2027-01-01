use std::path::Path;
use std::sync::OnceLock;

use anyhow::{Context as _, Result, anyhow};

use crate::look::Look;
use crate::look::own::Own;

const KIND: &str = "toml";

static WORN: OnceLock<Look> = OnceLock::new();

pub fn read(asked: &str) -> Result<Option<Look>> {
    let file = Path::new(asked);
    if file.extension().is_none_or(|kind| kind != KIND) {
        return Ok(None);
    }
    let text =
        std::fs::read_to_string(file).with_context(|| format!("reading the theme {asked}"))?;
    let name = file.file_stem().unwrap_or_default().to_string_lossy();
    let own = Own::read(&name, &text);
    let own = own.map_err(|refused| anyhow!("the theme {asked} is refused: {refused:?}"))?;
    Ok(Some(own.look))
}

pub fn wear(asked: &str) -> Result<()> {
    if let Some(look) = read(asked)? {
        WORN.get_or_init(|| look);
    }
    Ok(())
}

pub fn worn() -> Option<&'static Look> {
    WORN.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_named_as_a_file_is_read_from_it_and_a_refused_one_stops_the_run() {
        let room = tempfile::tempdir().unwrap();
        let place = |name: &str| room.path().join(name).display().to_string();
        let kesh = place("kesh.toml");
        std::fs::write(&kesh, "name = \"Kesh\"\nbase = \"light\"\n").unwrap();
        let look = read(&kesh).unwrap().unwrap();
        assert_eq!((look.id.as_str(), look.is_dark), ("own:kesh", false));
        assert!(read("light").unwrap().is_none(), "a name is no file");
        let broken = place("broken.toml");
        std::fs::write(&broken, "name = \"x\"\n[ink]\ntext = \"red\"\n").unwrap();
        let said = read(&broken).err().unwrap().to_string();
        assert!(
            said.contains("is refused") && said.contains("red"),
            "{said}"
        );
        assert!(read(&place("gone.toml")).is_err());
        assert!(worn().is_none(), "reading wears nothing");
    }
}
