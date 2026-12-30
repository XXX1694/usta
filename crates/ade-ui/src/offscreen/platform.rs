use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use anyhow::{Result, bail};
use futures_channel::oneshot;
use gpui_kit::{
    Action, ActivationPolicy, ActivityGuard, AnyWindowHandle, BackgroundExecutor, ClipboardItem,
    CursorStyle, ForegroundExecutor, Keymap, Menu, MenuItem, PathPromptOptions, Platform,
    PlatformDisplay, PlatformInfo, PlatformKeyboardLayout, PlatformKeyboardMapper,
    PlatformTextSystem, PlatformWindow, Task, ThermalState, WindowAppearance, WindowParams,
};

use super::clock::Clock;
use super::spacious::Spacious;

const FOLDER: &str = "USTA_DRIVER_FOLDER";

const NO_KEYCHAIN: &str = "a driven run keeps no credentials";

pub struct Unseen {
    real: Rc<dyn Platform>,
    background: BackgroundExecutor,
    foreground: ForegroundExecutor,
    clipboard: RefCell<Option<ClipboardItem>>,
}

impl Unseen {
    pub fn over(real: Rc<dyn Platform>) -> Rc<Self> {
        Rc::new(Self {
            background: real.background_executor(),
            foreground: real.foreground_executor(),
            real,
            clipboard: RefCell::default(),
        })
    }

    pub fn by_the_clock(real: Rc<dyn Platform>) -> (Rc<Self>, Arc<Clock>) {
        let clock = Clock::stopped(Arc::clone(real.background_executor().dispatcher()));
        let platform = Self {
            real,
            background: BackgroundExecutor::new(clock.clone()),
            foreground: ForegroundExecutor::new(clock.clone()),
            clipboard: RefCell::default(),
        };
        (Rc::new(platform), clock)
    }
}

pub fn unseen(params: WindowParams) -> WindowParams {
    WindowParams {
        show: false,
        focus: false,
        ..params
    }
}

fn nobody_answers<T>() -> oneshot::Receiver<Result<Option<T>>> {
    let (answer, answered) = oneshot::channel();
    let _ = answer.send(Ok(None));
    answered
}

macro_rules! forwarded {
    ($(fn $name:ident($($given:ident: $kind:ty),*) $(-> $out:ty)?;)*) => {
        $(fn $name(&self, $($given: $kind),*) $(-> $out)? {
            self.real.$name($($given),*)
        })*
    };
}

impl Platform for Unseen {
    forwarded! {
        fn platform_info() -> PlatformInfo;
        fn text_system() -> Arc<dyn PlatformTextSystem>;
        fn quit();
        fn restart(program: Option<PathBuf>, arguments: Vec<OsString>);
        fn on_displays_changed(callback: Box<dyn FnMut()>);
        fn active_window() -> Option<AnyWindowHandle>;
        fn window_stack() -> Option<Vec<AnyWindowHandle>>;
        fn window_appearance() -> WindowAppearance;
        fn set_window_appearance(appearance: Option<WindowAppearance>);
        fn text_scale_factor() -> f32;
        fn on_text_scale_factor_change(callback: Box<dyn FnMut()>);
        fn can_select_mixed_files_and_dirs() -> bool;
        fn on_quit(callback: Box<dyn FnMut() -> bool>);
        fn on_reopen(callback: Box<dyn FnMut()>);
        fn on_system_sleep(callback: Box<dyn FnMut()>);
        fn on_system_wake(callback: Box<dyn FnMut()>);
        fn set_menus(menus: Vec<Menu>, keymap: &Keymap);
        fn set_dock_menu(menu: Vec<MenuItem>, keymap: &Keymap);
        fn on_app_menu_action(callback: Box<dyn FnMut(&dyn Action)>);
        fn on_will_open_app_menu(callback: Box<dyn FnMut()>);
        fn on_validate_app_menu_command(callback: Box<dyn FnMut(&dyn Action) -> bool>);
        fn thermal_state() -> ThermalState;
        fn on_thermal_state_change(callback: Box<dyn FnMut()>);
        fn prevent_idle_sleep(reason: &str) -> Task<Result<ActivityGuard>>;
        fn app_path() -> Result<PathBuf>;
        fn path_for_auxiliary_executable(name: &str) -> Result<PathBuf>;
        fn is_cursor_visible() -> bool;
        fn keyboard_layout() -> Box<dyn PlatformKeyboardLayout>;
        fn keyboard_mapper() -> Rc<dyn PlatformKeyboardMapper>;
        fn on_keyboard_layout_change(callback: Box<dyn FnMut()>);
    }

    fn displays(&self) -> Vec<Rc<dyn PlatformDisplay>> {
        self.real
            .displays()
            .into_iter()
            .map(Spacious::over)
            .collect()
    }

    fn primary_display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        self.real.primary_display().map(Spacious::over)
    }

    fn run(&self, launched: Box<dyn FnOnce()>) {
        self.real.set_activation_policy(ActivationPolicy::Accessory);
        self.real.run(launched);
    }

    fn open_window(
        &self,
        handle: AnyWindowHandle,
        params: WindowParams,
    ) -> Result<Box<dyn PlatformWindow>> {
        let window = self.real.open_window(handle, unseen(params))?;
        super::veil();
        Ok(window)
    }

    fn activate(&self, _: bool) {}

    fn hide(&self) {}

    fn hide_other_apps(&self) {}

    fn unhide_other_apps(&self) {}

    fn background_executor(&self) -> BackgroundExecutor {
        self.background.clone()
    }

    fn foreground_executor(&self) -> ForegroundExecutor {
        self.foreground.clone()
    }

    fn open_url(&self, url: &str) {
        tracing::info!(url, "a driven run opens no pages");
    }

    fn on_open_urls(&self, _: Box<dyn FnMut(Vec<String>)>) {}

    fn register_url_scheme(&self, _: &str) -> Task<Result<()>> {
        Task::ready(Ok(()))
    }

    fn prompt_for_paths(
        &self,
        options: PathPromptOptions,
    ) -> oneshot::Receiver<Result<Option<Vec<PathBuf>>>> {
        let Some(folder) = std::env::var_os(FOLDER) else {
            return nobody_answers();
        };
        let path = PathBuf::from(folder);
        if !options.directories && !path.is_file() {
            return nobody_answers();
        }
        let (answer, answered) = oneshot::channel();
        let _ = answer.send(Ok(Some(vec![path])));
        answered
    }

    fn prompt_for_new_path(
        &self,
        _: &Path,
        _: Option<&str>,
    ) -> oneshot::Receiver<Result<Option<PathBuf>>> {
        nobody_answers()
    }

    fn reveal_path(&self, _: &Path) {}

    fn open_with_system(&self, _: &Path) {}

    fn set_cursor_style(&self, _: CursorStyle) {}

    fn hide_cursor_until_mouse_moves(&self) {}

    fn should_auto_hide_scrollbars(&self) -> bool {
        true
    }

    fn read_from_clipboard(&self) -> Option<ClipboardItem> {
        self.clipboard.borrow().clone()
    }

    fn write_to_clipboard(&self, item: ClipboardItem) {
        *self.clipboard.borrow_mut() = Some(item);
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    fn read_from_primary(&self) -> Option<ClipboardItem> {
        None
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    fn write_to_primary(&self, _: ClipboardItem) {}

    #[cfg(target_os = "macos")]
    fn read_from_find_pasteboard(&self) -> Option<ClipboardItem> {
        None
    }

    #[cfg(target_os = "macos")]
    fn write_to_find_pasteboard(&self, _: ClipboardItem) {}

    fn write_credentials(&self, _: &str, _: &str, _: &[u8]) -> Task<Result<()>> {
        Task::ready(refused())
    }

    fn read_credentials(&self, _: &str) -> Task<Result<Option<(String, Vec<u8>)>>> {
        Task::ready(Ok(None))
    }

    fn delete_credentials(&self, _: &str) -> Task<Result<()>> {
        Task::ready(refused())
    }
}

fn refused() -> Result<()> {
    bail!(NO_KEYCHAIN)
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Bounds, WindowKind, point, px, size};

    use super::*;

    #[test]
    fn a_driven_window_asks_not_to_be_shown() {
        for kind in [WindowKind::Normal, WindowKind::PopUp, WindowKind::Floating] {
            let asked = unseen(WindowParams {
                bounds: Bounds::new(point(px(0.), px(0.)), size(px(1440.), px(900.))),
                titlebar: None,
                kind,
                is_movable: true,
                app_owns_titlebar_drag: false,
                is_resizable: true,
                is_minimizable: true,
                focus: true,
                show: true,
                icon: None,
                display_id: None,
                app_id: None,
                window_min_size: None,
                #[cfg(target_os = "macos")]
                tabbing_identifier: None,
                #[cfg(target_os = "macos")]
                use_display_p3: false,
            });
            assert!(!asked.show && !asked.focus);
            assert_eq!(asked.bounds.size.width, px(1440.));
        }
    }
}
