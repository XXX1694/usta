use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use miniz_oxide::inflate::decompress_to_vec_with_limit;

use super::{long, short};

const END: [u8; 4] = *b"PK\x05\x06";
const LISTED: [u8; 4] = *b"PK\x01\x02";
const LONGEST_END: u64 = 22 + 65_535;
const LARGEST_LIST: usize = 32 * 1024 * 1024;
const LARGEST_ENTRY: usize = 8 * 1024 * 1024;
const OF_AN_ENTRY: usize = 46;
const BEFORE_THE_BYTES: usize = 30;
const STORED: usize = 0;
const DEFLATED: usize = 8;

struct Entry {
    method: usize,
    packed: usize,
    at: usize,
}

fn read(file: &mut File, at: usize, length: usize) -> Option<Vec<u8>> {
    file.seek(SeekFrom::Start(at.try_into().ok()?)).ok()?;
    let mut read = vec![0; length];
    file.read_exact(&mut read).ok()?;
    Some(read)
}

fn find(list: &[u8], name: &str) -> Option<Entry> {
    let mut at = 0;
    while list.get(at..at + LISTED.len())? == LISTED {
        let of_the_name = short(list, at + 28)?;
        let begins = at + OF_AN_ENTRY;
        if list.get(begins..begins + of_the_name)? == name.as_bytes() {
            return Some(Entry {
                method: short(list, at + 10)?,
                packed: long(list, at + 20)?,
                at: long(list, at + 42)?,
            });
        }
        at = begins + of_the_name + short(list, at + 30)? + short(list, at + 32)?;
    }
    None
}

pub(super) fn entry_of(archive: &Path, name: &str) -> Option<Vec<u8>> {
    let mut file = File::open(archive).ok()?;
    let whole = file.metadata().ok()?.len();
    let tail = usize::try_from(whole.min(LONGEST_END)).ok()?;
    let end = read(&mut file, usize::try_from(whole).ok()? - tail, tail)?;
    let at = end.windows(END.len()).rposition(|it| it == END)?;
    let (length, begins) = (long(&end, at + 12)?, long(&end, at + 16)?);
    let list = (length <= LARGEST_LIST).then(|| read(&mut file, begins, length))??;
    let entry = find(&list, name).filter(|entry| entry.packed <= LARGEST_ENTRY)?;
    let before = read(&mut file, entry.at, BEFORE_THE_BYTES)?;
    let begins = entry.at + BEFORE_THE_BYTES + short(&before, 26)? + short(&before, 28)?;
    let packed = read(&mut file, begins, entry.packed)?;
    match entry.method {
        STORED => Some(packed),
        DEFLATED => decompress_to_vec_with_limit(&packed, LARGEST_ENTRY).ok(),
        _ => None,
    }
}
