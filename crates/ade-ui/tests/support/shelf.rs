use std::path::PathBuf;

use ade_core::SessionId;
use ade_ui::carried::{Came, offer, taken};
use ade_ui::{Shell, ids};
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use super::agent::ready;
use super::pointer::drop_on;
use super::wakeups::{UNTIL_IT_STANDS, pass};
use super::{open, use_fake_agent, wait_until};

pub struct Chat<'a> {
    pub folder: tempfile::TempDir,
    pub shell: Entity<Shell>,
    pub id: SessionId,
    pub cx: &'a mut VisualTestContext,
}

pub fn chat(cx: &mut TestAppContext) -> Chat<'_> {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    Chat {
        folder,
        shell,
        id,
        cx,
    }
}

pub fn dot() -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(8, 4, image::Rgb([200, 40, 40]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    png.into_inner()
}

pub fn attached(shell: &Entity<Shell>, id: SessionId, cx: &mut VisualTestContext) -> Vec<PathBuf> {
    shell.read_with(cx, |shell, cx| shell.session().read(cx).attached(id))
}

impl Chat<'_> {
    pub fn attached(&mut self) -> Vec<PathBuf> {
        attached(&self.shell, self.id, self.cx)
    }

    pub fn picture(&self, name: &str) -> PathBuf {
        let path = self.folder.path().join(name);
        std::fs::write(&path, dot()).unwrap();
        path
    }

    pub fn drops(&mut self, files: Vec<PathBuf>) {
        drop_on(self.cx, ids::COMPOSER, files);
        pass(UNTIL_IT_STANDS, self.cx);
    }

    pub fn comes(&mut self) -> PathBuf {
        let (shell, id) = (self.shell.clone(), self.id);
        wait_until(self.cx, "the picture to come", |cx| {
            !attached(&shell, id, cx).is_empty()
        });
        self.attached().remove(0)
    }
}

pub fn gift(chat: &mut Chat<'_>) -> (PathBuf, tokio::sync::mpsc::UnboundedSender<Came>) {
    let folder = chat.folder.path().join("inbox");
    std::fs::create_dir_all(&folder).unwrap();
    offer(folder.clone());
    chat.drops(vec![folder.clone()]);
    let (known, sender) = taken().expect("the chat takes it");
    assert_eq!(known, folder);
    (folder, sender)
}
