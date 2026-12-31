mod manifest;
mod plist;
mod zip;

use std::fs;
use std::path::Path;

const LONGEST_NAME: usize = 255;
const LONGEST_PLIST: u64 = 4 * 1024 * 1024;
const MANIFEST: &str = "AndroidManifest.xml";
const PLIST: &str = "Info.plist";

pub fn app_in(build: &Path) -> Option<String> {
    let name = match build.is_dir() {
        true => {
            let plist = build.join(PLIST);
            let is_small = fs::metadata(&plist).ok()?.len() <= LONGEST_PLIST;
            plist::bundle_in(&is_small.then(|| fs::read(&plist).ok())??)?
        }
        false => manifest::package_in(&zip::entry_of(build, MANIFEST)?)?,
    };
    is_a_name(&name).then_some(name)
}

fn is_a_name(name: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '_' | '-');
    !name.is_empty() && name.len() <= LONGEST_NAME && name.chars().all(plain)
}

fn bytes<const N: usize>(from: &[u8], at: usize) -> Option<[u8; N]> {
    from.get(at..at.checked_add(N)?)?.try_into().ok()
}

fn short(from: &[u8], at: usize) -> Option<usize> {
    bytes(from, at).map(|it| usize::from(u16::from_le_bytes(it)))
}

fn long(from: &[u8], at: usize) -> Option<usize> {
    usize::try_from(u32::from_le_bytes(bytes(from, at)?)).ok()
}
