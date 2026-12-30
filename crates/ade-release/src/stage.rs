use std::fs;
use std::path::{Path, PathBuf};

use ade_core::disk;

use crate::bundle::{Info, is_a_folder, plist_value, weight};
use crate::fault::Fault;
use crate::fetch::Going;
use crate::hold::{Hold, is_held};
use crate::image::Image;
use crate::kept_apart::came_from_the_internet;
use crate::offer::Offer;
use crate::place::Place;
use crate::proof::Signer;
use crate::tool;
use crate::version::Release;

const DITTO: &str = "/usr/bin/ditto";
const SYSTEM: &str = "/System/Library/CoreServices/SystemVersion.plist";
const SPARE: u64 = 32 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Staged {
    pub bundle: PathBuf,
    pub place: PathBuf,
    pub release: Release,
    pub code_hash: String,
}

pub fn stage(
    image: &Path,
    offer: &Offer,
    place: &Place,
    signer: &Signer,
    room: &Path,
    going: &Going,
) -> Result<Staged, Fault> {
    going.shows(crate::fetch::Phase::Image);
    let opened = Image::open(image, room, signer)?;
    let app = opened.app()?;
    let beside = place.beside();
    let held = made_room(&app, &beside, place)?;
    going.shows(crate::fetch::Phase::Copy);
    let staged = copied(&app, &beside, place)
        .and_then(|()| going.goes_on())
        .and_then(|()| proven(&beside, offer, place, signer))
        .and_then(|staged| going.goes_on().map(|()| staged));
    if staged.is_err() {
        fs::remove_dir_all(&beside).ok();
    }
    drop(held);
    staged
}

pub fn examine(image: &Path, offer: &Offer, signer: &Signer, room: &Path) -> Result<(), Fault> {
    let opened = Image::open(image, room, signer)?;
    let app = opened.app()?;
    signer.proves(&app)?;
    match Info::of(&app)?.release == offer.release {
        true => came_from_the_internet(image),
        false => Err(Fault::AnotherVersion),
    }
}

pub(crate) fn clear(beside: &Path) -> bool {
    if !is_a_folder(beside) {
        fs::remove_file(beside).ok();
    } else if !is_held(beside) {
        fs::remove_dir_all(beside).ok();
    }
    fs::symlink_metadata(beside).is_err()
}

fn has_room(app: &Path, folder: &Path) -> Result<(), Fault> {
    let needs = weight(app).saturating_add(SPARE);
    match disk::free_space(folder) {
        Some(free) if free < needs => Err(Fault::NoRoom {
            needs,
            folder: folder.to_owned(),
        }),
        _ => Ok(()),
    }
}

fn made_room(app: &Path, beside: &Path, place: &Place) -> Result<Hold, Fault> {
    let folder = place.folder();
    let is_free = clear(beside);
    has_room(app, folder)?;
    if !is_free || fs::create_dir(beside).is_err() {
        return Err(Fault::Taken {
            folder: folder.to_owned(),
        });
    }
    Ok(Hold::on(&[beside]))
}

fn copied(app: &Path, beside: &Path, place: &Place) -> Result<(), Fault> {
    let folder = place.folder();
    let done = tool::succeeds("ditto", DITTO, &[], &[app, beside]);
    done.map_err(|_| match has_room(app, folder) {
        Ok(()) => Fault::NoRights {
            folder: folder.to_owned(),
        },
        Err(no_room) => no_room,
    })
}

fn proven(beside: &Path, offer: &Offer, place: &Place, signer: &Signer) -> Result<Staged, Fault> {
    let code_hash = signer.proves(beside)?;
    let inside = Info::of(beside)?;
    let is_newer = |here: &Info| inside.release.is_newer_than(&here.release);
    let stands = Info::of(place.bundle());
    if inside.release != offer.release || !stands.as_ref().is_ok_and(is_newer) {
        return Err(Fault::AnotherVersion);
    }
    if let Some(needs) = inside.least_macos.filter(|needs| !runs_on_this_mac(needs)) {
        return Err(Fault::OldMacos { needs });
    }
    Ok(Staged {
        bundle: beside.to_owned(),
        place: place.bundle().to_owned(),
        release: inside.release,
        code_hash,
    })
}

fn runs_on_this_mac(needs: &str) -> bool {
    let here = fs::read_to_string(SYSTEM).ok();
    let here = here.and_then(|text| plist_value(&text, "ProductVersion"));
    here.is_none_or(|here| parts(needs) <= parts(&here))
}

fn parts(version: &str) -> Vec<u32> {
    let parts = version.split('.').map(|part| part.parse().unwrap_or(0));
    let mut parts: Vec<u32> = parts.collect();
    while parts.last() == Some(&0) {
        parts.pop();
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_of_macos_is_compared_by_its_numbers() {
        assert!(parts("13.0") <= parts("13"));
        assert!(parts("9.9") <= parts("13.0"));
        assert!(parts("15.10") > parts("15.9.1"));
        assert!(runs_on_this_mac("13.0"));
        assert!(!runs_on_this_mac("99.0"));
    }
}
