use std::cell::RefCell;
use std::path::{Path, PathBuf};

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

#[derive(Debug)]
pub enum Came {
    Promised(usize),
    File(PathBuf),
    Picture {
        folder: PathBuf,
        kind: &'static str,
        bytes: Vec<u8>,
    },
    Nothing,
}

struct Offer {
    folder: PathBuf,
    sender: Option<UnboundedSender<Came>>,
}

thread_local! {
    static OFFERED: RefCell<Option<Offer>> = const { RefCell::new(None) };
}

pub fn offer(folder: PathBuf) {
    OFFERED.set(Some(Offer {
        folder,
        sender: None,
    }));
}

pub(crate) fn is_offered(path: &Path) -> bool {
    OFFERED.with_borrow(|offered| offered.as_ref().is_some_and(|offer| offer.is(path)))
}

pub(crate) fn claim(paths: &[PathBuf]) -> Option<(PathBuf, UnboundedReceiver<Came>)> {
    let [path] = paths else {
        return None;
    };
    OFFERED.with_borrow_mut(|offered| {
        let offer = offered.as_mut().filter(|offer| offer.is(path))?;
        let (sender, coming) = unbounded_channel();
        offer.sender = Some(sender);
        Some((offer.folder.clone(), coming))
    })
}

pub fn taken() -> Option<(PathBuf, UnboundedSender<Came>)> {
    let Offer { folder, sender } = OFFERED.take()?;
    Some((folder, sender?))
}

impl Offer {
    fn is(&self, path: &Path) -> bool {
        self.sender.is_none() && self.folder == path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_nobody_claims_is_not_taken() {
        let folder = PathBuf::from("/inbox/1");
        offer(folder.clone());
        assert!(claim(&[PathBuf::from("/work/cart.js")]).is_none());
        assert!(taken().is_none());
        assert!(claim(&[folder]).is_none(), "the drag is over");
    }

    #[test]
    fn what_is_claimed_comes_through() {
        let folder = PathBuf::from("/inbox/2");
        offer(folder.clone());
        let (_, mut coming) = claim(std::slice::from_ref(&folder)).unwrap();
        assert!(claim(std::slice::from_ref(&folder)).is_none(), "once");
        let (whose, sender) = taken().unwrap();
        assert_eq!(whose, folder);
        sender.send(Came::File(folder.join("photo.png"))).unwrap();
        drop(sender);
        assert!(matches!(coming.try_recv(), Ok(Came::File(_))));
        assert!(coming.try_recv().is_err());
    }
}
