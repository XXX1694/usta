# GPUI Kit 1.0.0 — verified API notes

Facts checked in the installed sources (`~/.cargo/registry/src/index.crates.io-*/`) by `gpui-researcher` runs. `K` = `gpui-kit-1.0.0`, `G` = `gpui-0.3.0/src`, `C` = `gpui-component-1.0.0/src`. Extend this file when a new fact is verified; do not write guesses here.

## Bootstrap

- `gpui_kit::application() -> gpui::Application`; `.with_assets(impl AssetSource) -> Self` (G/app.rs:271); `.run(impl FnOnce(&mut App) + 'static)` (G/app.rs:317).
- Order inside `run`: `gpui_kit::init(cx)`, fonts, theme, then `gpui_kit::open_window`.
- `open_window<V: Render>(options: WindowOptions, cx: &mut App, build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static) -> Task<Result<(AnyWindowHandle, Entity<V>)>>` (K/src/lib.rs:195). It wraps the view in `Root`; never wrap again. The task must be `.detach_and_log_err(cx)` or awaited.
- `AssetSource` (G/assets.rs:13): `fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>>`, `fn list(&self, path: &str) -> Result<Vec<SharedString>>`. `gpui_kit::assets::Assets.load` returns `Err` for a missing path, so an application source checks its own files first and then delegates.

## Fonts

- `cx.text_system().add_fonts(Vec<Cow<'static, [u8]>>) -> Result<()>` (G/text_system.rs:304).
- `Theme` fields: `font_family: SharedString`, `font_size: Pixels` (default 16), `mono_font_family: SharedString`, `mono_font_size: Pixels` (default 13) (C/theme/mod.rs:181-198).
- `Root` applies `font_family` and calls `set_rem_size(theme.font_size)`. The mono family is not applied automatically: code views call `.font_family(cx.theme().mono_font_family.clone())`.
- An explicit family that is not registered panics in text layout, so fonts are added before the theme names them.

## Theme

- `gpui_kit::init` forces light mode. Dark: `Theme::change(ThemeMode::Dark, None, cx)` (C/theme/mod.rs:419).
- Safe write path: `Theme::update(cx, |theme| ...)` (mod.rs:308). `Theme::global_mut` skips token sync.
- Custom theme: `ThemeConfig::default()` then assign fields (`#[non_exhaustive]`), `config.colors.<role> = Some("#rrggbb".into())`, then `Theme::update(cx, |theme| theme.apply_config(&Rc::new(config)))` (C/theme/schema.rs:1087). Do the mode change and colour edits in separate updates.
- Colour roles on `cx.theme()` (all `Hsla`): `background foreground border input ring caret selection overlay`, `accent(_foreground)`, `primary(_hover/_active/_foreground)`, `secondary(...)`, `muted muted_foreground`, `popover(_foreground)`, `danger success warning info` each with `_hover _active _foreground`, `link`, `sidebar sidebar_foreground sidebar_border sidebar_accent(_foreground) sidebar_primary(_foreground)`, `title_bar title_bar_border status_bar status_bar_border`, `list list_even list_head list_hover list_active list_active_border`, `table*`, `tab tab_active tab_active_foreground tab_bar tab_bar_segmented tab_foreground`, `button*`, `group_box progress_bar scrollbar scrollbar_thumb skeleton`, `chart_1..chart_5`, palette `red green blue yellow magenta cyan` each with `_light`.
- There are no terminal / ANSI colour roles. The terminal palette is defined in `ade-ui` from the six palette colours plus foreground and muted.

## Window

- `WindowOptions` is a plain struct: `window_bounds`, `titlebar`, `focus`, `show`, `kind`, `is_movable`, `is_resizable`, `is_minimizable`, `window_min_size`, `window_background`, `app_id`, … (G/platform.rs:2829).
- `TitleBar::window_options() -> WindowOptions` (C/title_bar.rs:101) gives a transparent title bar with native traffic lights and `app_owns_titlebar_drag: true`. `TitleBar::new()` is `RenderOnce` with `ParentElement` and reserves the traffic-light inset; height is 34 px.
- Size: `WindowBounds::Windowed(Bounds::centered(None, size(px(w), px(h)), cx))`; minimum: `window_min_size: Some(size(..))`.
- `focus: false, show: true` shows the window without making it key. `show: false` may deliver no frames.

## Frames, quit, tasks

- `Window::on_next_frame(&self, impl FnOnce(&mut Window, &mut App) + 'static)` (G/window.rs:3369) runs right before the next draw. "First frame presented" needs two nested calls.
- `App::quit(&self)` (G/app.rs:1456).
- `App::spawn(async move |cx: &mut AsyncApp| ..) -> Task<R>` (G/app.rs:2712); `Context<T>::spawn(async move |this: WeakEntity<T>, cx: &mut AsyncApp| ..)` (G/app/context.rs:225); `Context<T>::spawn_in(&window, async move |this, cx: &mut AsyncWindowContext| ..)`.
- `AsyncApp::update(|cx| ..) -> R` returns the value directly; `AsyncWindowContext::update` returns `Result<R>`.
- `cx.background_executor().timer(Duration) -> Task<()>`.

## Driver (visual checks without taking focus)

- Cargo feature only: `[features] driver = ["gpui-kit/driver"]`. Needs a debug build and `GPUI_KIT_DRIVER=stdin` or `socket:<path>`. Optional `GPUI_KIT_DRIVER_SIZE=1200x800`, `GPUI_KIT_DRIVER_FOREGROUND=1`.
- By default it sets the macOS activation policy to prohibited: no focus steal, screenshots rendered offscreen.
- Commands: `windows`, `target`, `find <selector>`, `move`, `click <target> [button] [count=N] [mods=..]`, `down`, `up`, `drag`, `scroll <target> <dx> <dy> [pixel|line]`, `key <keystroke>…`, `type [delay=ms] <text>`, `wait <ms>`, `frame [n]`, `screenshot <file.png>`, `record start|stop`, `resize <w> <h>`, `appearance light|dark`, `foreground on|off`, `quit`. Selectors: `id:…`, `label:…`, `role:…`, `within=…`, `nth=N`, or `x y`.
- Run: `GPUI_KIT_DRIVER=stdin cargo run -p ade-ui --features driver < script.txt`. With `stdin` the app quits at EOF; exit code 1 if a command failed.
- `find` only sees elements that report to `gpui_kit::test`; custom elements add `.test_support()`.

## Entities and async

- `cx.spawn(async move |this, cx| { .. })` in a view: `this: WeakEntity<T>`, `cx: &mut AsyncApp`. `this.update(cx, |view, cx| ..) -> anyhow::Result<R>`; `Err` means the entity is gone, so the loop breaks.
- `Task<T>` is `#[must_use]`; dropping cancels it. `.detach()` is inherent; `.detach_and_log_err(cx: &App)` comes from `TaskExt` for `Task<Result<..>>`.
- `cx.background_spawn(future)` needs `Send`; `cx.spawn` does not.
- The foreground executor accepts any runtime-agnostic future: `tokio::sync::{mpsc, broadcast}` `recv()`, `JoinHandle`. Anything that needs the tokio reactor (`tokio::time::sleep`, `tokio::spawn`, tokio I/O) does not work inside a GPUI task; use `cx.background_executor().timer(..)`.
- Bridge pattern: one `cx.spawn` per view, await one message, drain with `try_recv` / `recv_many`, then one `update` + one `notify`. `gpui_kit` re-exports no channel crate.
- `pub trait Global: 'static {}`; `cx.set_global(value)`, `cx.global::<T>()` (panics if missing), `cx.try_global::<T>()`, `cx.update_global(|global, cx| ..)`. A `tokio::runtime::Handle` in a `Global` is fine; `Handle::spawn` never blocks. The `Runtime` itself lives in `main`.
- `Context::listener(|this, event, window, cx| ..)`, `cx.notify()`, `cx.emit(event)` with `impl EventEmitter<E> for T`, `cx.subscribe(&entity, |this, entity, event, cx| ..) -> Subscription`, `cx.observe(&entity, |this, entity, cx| ..)`.

## ElementId

- Variants include `Integer(u64)`, `Name(SharedString)`, `Uuid(Uuid)`, `NamedInteger(SharedString, u64)`, `NamedChild(Arc<ElementId>, SharedString)`.
- `From` impls: `u64`, `usize`, `i32`, `SharedString`, `String`, `&'static str`, `(&'static str, usize | u64 | u32)`, `(SharedString, usize)`, `Uuid`, `(ElementId, impl Into<SharedString>)`.
- A row keyed by a `uuid::Uuid`: `.id(ElementId::from(uuid))`; a child inside it: `.id((ElementId::from(uuid), "expand"))`. gpui's `Uuid` is `uuid` 1.x, same as the workspace.

## Actions and keys

- `gpui_kit::actions!(usta, [TogglePalette, Submit]);`
- `KeyBinding::new("cmd-k", TogglePalette, Some("Context"))`; `cx.bind_keys([..])`. `secondary-` panics in `KeyBinding::new`; write `cmd-`.
- `.key_context("Context").track_focus(&focus_handle).on_action(cx.listener(|this, _: &Submit, window, cx| ..))` on the same element; actions only reach handlers on the focused element's ancestor chain.
- `window.dispatch_action(Box::new(Submit), cx)`; `cx.focus_handle()`; `focus_handle.focus(window, cx)`.
- Bind keys before `cx.set_menus`.

## Tests

- Dev-dependency: `gpui-kit = { workspace = true, features = ["test-support"] }`.
- `#[gpui_kit::test] fn name(cx: &mut TestAppContext)`; headless, no display, parallel-safe. Start each test with `cx.update(|cx| gpui_kit::init(cx))` plus the app's own key bindings.
- `let (view, cx) = cx.add_window_view(|window, cx| View::new(window, cx));` then `cx.update(|window, cx| window.click("element-id", cx))` with `use gpui_kit::test::TestWindowExt;`, `cx.simulate_keystrokes("cmd-k escape")`, `cx.simulate_input("text")`, `cx.run_until_parked()`, `view.read_with(cx, |view, _| ..)`.
- In test files import types by name; `use gpui_kit::*` also imports the gpui `test` macro and can shadow `#[test]`.
- Work finished on a real tokio worker thread does not wake the test scheduler. Tests feed the channel directly instead of going through a runtime. Timers use a fake clock: `cx.executor().advance_clock(..)`.
