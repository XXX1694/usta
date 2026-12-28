use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    NoPicture, Project, Surface, VariantGroupId, VariantPicture, disk, is_of_a_screen, time,
};
use ade_devices::web::{WebDevice, locate};
use ade_devices::{Device as _, DeviceError};
use ade_git::Ports;
use ade_project::Config;
use tokio::task::spawn_blocking;

use super::judge::env_of;
use super::server::Server;

const SIZE: (u32, u32) = (1440, 900);
const STARTS_WITHIN: Duration = Duration::from_secs(60);
const PORT_IS_FREED_WITHIN: Duration = Duration::from_secs(2);
const LONGEST_REASON: usize = 160;

pub(super) trait Camera: Send + Sync {
    fn takes(&self, address: &str) -> Result<Vec<u8>, NoPicture>;
}

pub(super) struct Chrome;

fn did_not_open(error: &DeviceError) -> NoPicture {
    let told = error.to_string();
    let line = told.lines().next().unwrap_or_default();
    NoPicture::PageDidNotOpen(line.chars().take(LONGEST_REASON).collect())
}

impl Camera for Chrome {
    fn takes(&self, address: &str) -> Result<Vec<u8>, NoPicture> {
        let program = locate().map_err(|_| NoPicture::NoBrowser)?;
        let mut page = WebDevice::launch(&program).map_err(|error| did_not_open(&error))?;
        let snapped = page.snaps(address, SIZE);
        let _ = page.stop();
        match snapped {
            Ok(snapped) if snapped.asks_to_sign_in => Err(NoPicture::AsksToSignIn),
            Ok(snapped) => Ok(snapped.png),
            Err(error) => Err(did_not_open(&error)),
        }
    }
}

#[derive(Clone)]
pub(super) struct Scene {
    pub(super) shell: String,
    pub(super) dev: Option<String>,
    pub(super) preview: Option<String>,
    pub(super) is_native: bool,
    pub(super) base: String,
    pub(super) page: Option<String>,
    pub(super) album: PathBuf,
    pub(super) ports: Arc<dyn Ports>,
    pub(super) camera: Arc<dyn Camera>,
}

pub(super) fn is_native(project: &Project) -> bool {
    let has = |surface| project.surfaces.contains(&surface);
    (has(Surface::IosSim) || has(Surface::Android)) && !has(Surface::Web)
}

pub(super) fn preview_of(root: &Path) -> Option<String> {
    Config::load(root).ok().flatten()?.run.preview
}

pub(super) fn album_of(outfit: &Path, group: VariantGroupId) -> PathBuf {
    outfit.with_file_name("variants").join(group.to_string())
}

fn changed_a_screen(folder: &Path, base: &str) -> bool {
    let weighed = ade_git::weighed_since(folder, base).unwrap_or_default();
    weighed.iter().any(|file| is_of_a_screen(&file.path))
}

fn is_kept(album: &Path, no: u8, png: &[u8]) -> std::io::Result<String> {
    if let Some(above) = album.parent() {
        disk::own_folder(above)?;
    }
    disk::own_folder(album)?;
    let own = format!("variant-{no}-");
    for entry in std::fs::read_dir(album)?.flatten() {
        if entry.file_name().to_string_lossy().starts_with(&own) {
            std::fs::remove_file(entry.path())?;
        }
    }
    let file = album.join(format!("{own}{}.png", time::now().timestamp_millis()));
    disk::create_own_file(&file)?;
    std::fs::write(&file, png)?;
    Ok(file.to_string_lossy().into_owned())
}

impl Scene {
    fn address_on(&self, port: u16) -> String {
        let planned = self.preview.as_deref();
        let planned = planned.and_then(|planned| ade_project::on_port(planned, port));
        planned.unwrap_or_else(|| format!("http://localhost:{port}/"))
    }

    fn with_the_page(&self, address: String) -> String {
        let Some(page) = self.page.as_deref().map(str::trim) else {
            return address;
        };
        let Some((scheme, rest)) = address.split_once("://") else {
            return address;
        };
        let door = rest.split(['/', '?', '#']).next().unwrap_or_default();
        format!("{scheme}://{door}/{}", page.trim_start_matches('/'))
    }

    async fn port_for(&self, folder: &Path) -> Option<u16> {
        let (ports, folder) = (Arc::clone(&self.ports), folder.to_path_buf());
        let lent =
            spawn_blocking(move || ade_git::port_to_run(&*ports, &folder, PORT_IS_FREED_WITHIN));
        let lent = lent.await.ok()?.ok()??;
        Some(lent.first)
    }

    async fn takes(&self, no: u8, folder: &Path) -> Result<VariantPicture, NoPicture> {
        let (place, base) = (folder.to_path_buf(), self.base.clone());
        let changed = spawn_blocking(move || changed_a_screen(&place, &base));
        if !changed.await.unwrap_or_default() {
            return Err(NoPicture::ScreensDidNotChange);
        }
        if self.is_native {
            return Err(NoPicture::SnapInPreview);
        }
        let dev = self.dev.as_deref().ok_or(NoPicture::NoDevCommand)?;
        let env = env_of(folder).await.ok_or(NoPicture::BaseNotKnown)?;
        let did_not_start = |why: String| NoPicture::ServerDidNotStart(why);
        let port = self.port_for(folder).await;
        let port = port.ok_or_else(|| did_not_start(String::new()))?;
        let of_the_port = ade_git::port_env(port).into_iter();
        let of_the_port = of_the_port.map(|(name, value)| (name.to_owned(), value));
        let env = env.into_iter().chain(of_the_port);
        let server = Server::starts(&self.shell, folder, dev, env);
        let mut server = server.map_err(|error| did_not_start(error.to_string()))?;
        let stands = server
            .stands_at(&self.address_on(port), STARTS_WITHIN)
            .await;
        let address = self.with_the_page(stands.map_err(did_not_start)?);
        let (camera, album) = (Arc::clone(&self.camera), self.album.clone());
        let taken = spawn_blocking(move || {
            let png = camera.takes(&address)?;
            is_kept(&album, no, &png).map_err(|error| NoPicture::PageDidNotOpen(error.to_string()))
        });
        let file = taken
            .await
            .unwrap_or_else(|error| Err(NoPicture::PageDidNotOpen(error.to_string())))?;
        drop(server);
        Ok(VariantPicture::Taken {
            file,
            at: time::now(),
        })
    }

    pub(super) async fn picture_of(&self, no: u8, folder: Option<&Path>) -> VariantPicture {
        let taken = match folder {
            Some(folder) if folder.is_dir() => self.takes(no, folder).await,
            _ => Err(NoPicture::FolderGone),
        };
        taken.unwrap_or_else(VariantPicture::Missing)
    }
}
