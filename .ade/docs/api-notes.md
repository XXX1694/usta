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

- macOS stops the display link while the window's `occlusionState` is not `Visible` (`start_display_link`, `window_did_change_occlusion_state` in `gpui_platform_macos-0.3.0/src/window.rs`). A window opened with `show: true, focus: false` is only `orderFront:`-ed, so behind another app's window or on another Space it gets no platform frames and `on_next_frame` never fires.
- `Window::draw(&mut self, cx: &mut App) -> ArenaClearNeeded` builds a frame without presenting it; finish with `.clear(cx)`. `--smoke` waits 2 s for a presented frame and then draws one itself through the window handle, so it passes with the window hidden and never takes focus.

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

## Layout components

`GC` = `gpui-component-1.0.0/src`, `GB` = `gpui-base-1.0.0/src`. The pages on gpui-kit.com for virtual-list and scrollable show an older API (`Scrollbar::both(&state, &handle)`); the installed crate is the truth.

- Resizable: `h_resizable(id)` / `v_resizable(id) -> ResizablePanelGroup` (GC/resizable.rs:29), `resizable_panel() -> ResizablePanel` with `.size(px)`, `.size_range(px(a)..px(b))`, `.fixed()`, `.visible(bool)`, `.child(..)`. Default minimum is 100 px. The panel is a flex row with `size_full`; give its content `.size_full()`. A group converts into a panel, so groups nest. A bar that must not get a drag handle stays outside the group. Holding `Entity<ResizableState>` is optional.
- Tabs: `TabBar::new(id).underline()|pill()|outline()|segmented()` + `Sizable`, `.selected_index(usize)`, `.on_click(Fn(&usize, &mut Window, &mut App))`, `.child(Tab::new().label(..).icon(..))`, `.prefix(..)`, `.suffix(..)` (GC/tab/tab_bar.rs).
- Streaming list with rows of unknown height: gpui `list(state, cx.processor(|this, ix, window, cx| -> AnyElement))` with `ListState::new(count, ListAlignment::Top, overdraw)`. `splice(n..n, 1)` appends, `splice(0..k, 0)` drops from the top, `remeasure_items(range)` after a row changes height, `reset(count)` drops the scroll position, `set_follow_mode(FollowMode::Tail)` follows new rows until the user scrolls up, `is_following_tail()`, `scroll_to_end()`. `ListState` implements `ScrollbarHandle`. Never touch the same `ListState` inside the row closure. `v_virtual_list` needs exact heights up front and `uniform_list` is fixed-height, so neither fits expandable rows.
- Scrolling: `use gpui_kit::component::scroll::ScrollableElement;` then `.overflow_y_scrollbar()` on a `Div`, or `.vertical_scrollbar(&handle)` on a `relative()` container whose child is tracked by that handle.
- `Tag::new()|primary()|secondary()|danger()|success()|warning()|info()` + `.outline()`, `.small()`, `.child(..)` is the pill. `Badge` is a count / dot overlay on its children, not a pill.
- `Progress::new(id).value(0..=100)` with `Sizable` heights 4 / 6 / 8 / 10 px; `w_full` by default.
- `Label::new(text).secondary(text)`; no mono or muted builder, style it with `.text_color(..)` and `.font_family(cx.theme().mono_font_family.clone())`.
- `Separator::horizontal()|vertical()`, `Kbd::label(..)`, `Spinner::new()` + `Sizable` + `.color(Hsla)`, `Empty::new().header(EmptyHeader::new().title(..).description(..))`.
- Icons: `gpui_kit::component::IconName` has 107 variants and is served by `gpui_kit::assets::Assets`. `gpui_kit::assets::IconName` is the full Lucide set and needs `.with_assets(gpui_kit::assets::AllAssets)`; without the matching asset source an icon renders blank.
- Buttons: `Button::new(id)` + `ButtonVariants` (`primary secondary danger warning success info ghost link text`), `.outline()`, `.label(..)`, `.icon(..)`, `.tooltip(..)`, `.loading(bool)`, `.compact()`, `.on_click(Fn(&ClickEvent, &mut Window, &mut App))`, `.dropdown_caret(bool)`; traits `Selectable::selected`, `Disableable::disabled`, `Sizable`.
- A small fixed choice: `Button::dropdown_menu(|menu, window, cx| menu.item(PopupMenuItem::new(label).checked(bool).on_click(..)))` with `use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem}`. No state entity needed. `Select` needs `Entity<SelectState<D>>` plus a subscription.
- Multi-line input: `TextareaState::new(window, cx).auto_grow(min_rows, max_rows).placeholder(..).submit_on_enter(true)` and `Textarea::new(&entity)`. With `submit_on_enter`, Enter emits `InputEvent::PressEnter { secondary, shift }` and Shift+Enter inserts a newline. `state.value() -> SharedString`, `state.set_value(text, window, cx)`, `state.focus(window, cx)`. Subscribe with `cx.subscribe_in(&entity, window, |this, state, event: &InputEvent, window, cx| ..)` and keep the `Subscription`.
- Expandable row inside a `list`: a plain `div().id(..).on_click(..)` with `.when(expanded, ..)`; the animated `Collapsible::motion_id` reveal fights the height measurement.
- Imports: `gpui_kit::*` gives gpui (`div`, `px`, `list`, `ListState`, `Render`, …); `gpui_kit::component::{h_flex, v_flex, ActiveTheme, Icon, IconName, Sizable, Selectable, Disableable, StyledExt, h_resizable, v_resizable, resizable_panel}`; components in submodules `button`, `menu`, `tab`, `scroll`, `input`, `tag`, `progress`, `label`, `separator`, `spinner`, `empty`, `title_bar`, `tooltip`, `diff`.
- `gpui_kit::component::diff` is a full diff viewer (parser, document, review state, conflicts). Evaluate it for the Diff & Review tab in Phase 4 before writing one.

## Test queries

- `TestWindowExt` (K/src/test.rs:33): `find(id) -> ElementSnapshot`, `try_find(id) -> Option<..>`, `find_all(id)`, `within(id)`, `render_frame(cx)`, `click(id, cx)`, `hover`, `scroll`, `press(key, cx)`, `input(text, cx)`. Only elements that report to the test layer are found; a plain `div().id(..)` adds `.test_support()` (`gpui_kit::TestSupportExt`, a no-op without the `test-support` feature).

- `.test_support()` exists for `Div` and `Stateful<Div>` only and returns `Observed<Self>`, which is no longer `Styled`: call it last in the chain. `Observed<E>` still takes `.overflow_y_scrollbar()`.
- `ElementSnapshot`: `visible()`, `disabled()`, `checked()`, `selected()`, `expanded()`, `value()`, `label()`, `placeholder()`, `role()`, `bounds()`. Kit components (`Button`, `Switch`, `Checkbox`, `TabBar`) report by their own id without `test_support`.
- Scopes: `window.within(parent_id).click(child_id, cx)`. Tabs of a `TabBar` are addressed by index inside the bar: `window.within(PANEL_TABS).click(1usize, cx)`.
- Typing: `window.click(input_wrapper_id, cx)` then `window.input("text", cx)`; the input's subscription fires after `cx.run_until_parked()`.
- A click on a disabled `Button` is swallowed, so "nothing was published" is a valid assertion.
- After feeding an entity, `cx.run_until_parked()` then `cx.update(|window, cx| window.render_frame(cx))` before querying; queries read the last rendered frame.

## Inputs, motion, menus

`GB` state file is `gpui-base-1.0.0/src/input/base/state.rs`.

- Multi-line: `gpui_kit::component::input::{Textarea, TextareaState, InputEvent}`. `TextareaState::new(window, cx)` needs `&mut Window`; builders `.auto_grow(min_rows, max_rows)`, `.placeholder(..)`, `.submit_on_enter(bool)`; `value() -> SharedString`, `set_value(text, window, cx)` (no `Change` event), `clean(window, cx)`, `set_disabled(bool, cx)`, `focus(window, cx)`. Element: `Textarea::new(&entity).appearance(false)` drops background, border and focus ring so it can sit in an own container; `.disabled(bool)` is inherent.
- `InputEvent { Change, PressEnter { secondary, shift }, Focus, Blur }`. With `submit_on_enter(true)` plain Enter emits `PressEnter { shift: false, .. }` without a newline and Shift+Enter inserts a newline and also emits `PressEnter { shift: true, .. }`, so handlers check `!shift`. Subscribe with `cx.subscribe_in(&entity, window, |this, state, event: &InputEvent, window, cx| ..)` and keep the `Subscription`.
- Single line: `InputState::new(window, cx).placeholder(..)`, `Input::new(&entity)` with `.prefix(..)`, `.suffix(..)`, `.appearance(bool)`, `.bordered(bool)`, `.focus_bordered(bool)`, `.cleanable(bool)`, `Sizable`.
- `gpui_kit::component::checkbox::Checkbox::new(id).checked(bool).label(..).on_click(Fn(&bool, &mut Window, &mut App))` and `gpui_kit::component::switch::Switch::new(id)` with the same shape are controlled: the `&bool` is the requested value and the owner stores it. Switch `small` is a 28x16 track.
- Pulse: `gpui_kit::{Animation, AnimationExt, pulsating_between}`; `element.with_animation(id, Animation::new(duration).repeat().with_easing(pulsating_between(min, max)), |element, delta| element.opacity(delta))` returns `AnimationElement<E>`, usable as a child. The id is unique per animated instance. It honours `App::reduce_motion()` (static at delta 0) and repaints every frame while visible; `.with_max_fps(30.)` exists.
- `Icon` sizes through `Sizable`: `xsmall` 12 px, `small` 14 px, default 16 px, `large` 24 px, `.with_size(px(n))` exact. The bundled Lucide files use `stroke-width="2"` on a 24 px grid, so the effective stroke is about 1.33 px at 16 px and 1.17 px at 14 px; `Icon` cannot change it.
- Menu on a button: `use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem}`; `Button::new(id).dropdown_caret(true).dropdown_menu(move |menu, _, _| menu.item(PopupMenuItem::new(label).checked(bool).on_click(Fn(&ClickEvent, &mut Window, &mut App))))`. The closure runs on every open, so it captures clones. Nothing to register beyond `gpui_kit::init`.
- Tooltip on a plain element: `div().id(..).tooltip(|window, cx| gpui_kit::component::tooltip::Tooltip::new("Pin").build(window, cx))`; only after `.id(..)`, once per element.
- `gpui_kit::component::kbd::Kbd::label("⌘K")`, `gpui_kit::component::separator::Separator::horizontal()|vertical()` (give it `.w_full()` / `.h_4()`).
- Lucide names missing from the bundle: `message-circle-question` (use `MessageCircleQuestionMark`), `circle-help` (use `CircleQuestionMark`).
- Chat building blocks ship in the kit and are not used yet: `gpui_kit::component::{message, bubble, message_scroller, questionnaire, attachment}`. The session timeline is a plain `list` because its rows expand inline and merge.
- `TabBar::segmented()` draws the active tab with `tab_active` over a `tab_bar_segmented` track; give the two tokens different values or the selection is invisible.

## Terminal: alacritty_terminal 0.26.0

`AT` = `alacritty_terminal-0.26.0/src`. `vte` 0.15.0 is re-exported as `alacritty_terminal::vte`; use `vte::ansi::{Color, NamedColor, Rgb, CursorShape, Processor}` through it.

- PTY: `tty::new(&Options, WindowSize, window_id: u64) -> io::Result<Pty>` (AT/tty/unix.rs:195). `Options { shell: Option<Shell>, working_directory: Option<PathBuf>, drain_on_exit: bool, env: HashMap<String, String>, escape_args }`, `Shell::new(program: String, args: Vec<String>)`. `WindowSize { num_lines: u16, num_cols: u16, cell_width: u16, cell_height: u16 }`.
- With `shell: None` on macOS it runs `/usr/bin/login -flp <user> /bin/zsh -fc "exec -a -<shell> $SHELL"`: a real login shell. With `Some(Shell)` it is a plain `Command`; pass `-l` yourself.
- `tty::setup_env()` sets `TERM` and `COLORTERM` in the process env through `unsafe set_var`; not thread-safe. Do not call it; pass `TERM=xterm-256color` and `COLORTERM=truecolor` in `Options.env`. The child inherits the process env plus `Options.env`.
- `Pty::drop` sends SIGHUP and blocks on `wait()`; `Pty::on_resize` exits the process if the ioctl fails. Keep both off the main thread.
- Event loop: `EventLoop::new(Arc<FairMutex<Term<U>>>, listener: U, pty, drain_on_exit: bool, ref_test: false) -> io::Result<_>`, `.channel() -> EventLoopSender` (Clone, `send(Msg)`), `.spawn() -> JoinHandle<(EventLoop, State)>`. `Msg::{Input(Cow<'static, [u8]>), Resize(WindowSize), Shutdown}`. `Msg::Resize` only resizes the PTY; also call `term.lock().resize(size)`.
- `EventListener::send_event(&self, Event)`. `Event::{Wakeup, Title(String), ResetTitle, Bell, Exit, ChildExit(ExitStatus), PtyWrite(String), ClipboardStore(ClipboardType, String), ClipboardLoad(..), ColorRequest(usize, Arc<dyn Fn(Rgb) -> String>), TextAreaSizeRequest(Arc<dyn Fn(WindowSize) -> String>), CursorBlinkingChange, MouseCursorDirty}`. The listener must answer `PtyWrite`, `ColorRequest` and `TextAreaSizeRequest` by writing to the PTY, or shells and TUIs hang on their queries. On child exit: `ChildExit`, then `Exit`, then `Wakeup`.
- `Term::new(Config, &impl Dimensions, listener)`; `Config { scrolling_history: 10_000, kitty_keyboard: false, osc52: OnlyCopy, .. }: Default`. `grid::Dimensions` needs `total_lines`, `screen_lines`, `columns`; import the trait to call them on `Term`. `term::test::TermSize::new(columns, screen_lines)` is public.
- Reading: `term.renderable_content() -> RenderableContent { display_iter, selection: Option<SelectionRange>, cursor: RenderableCursor { shape, point }, display_offset, colors, mode }`. `display_iter` yields `Indexed<&Cell> { point, cell }` in viewport order; `point.line` is a grid line, negative in history. `Cell { c, fg, bg, flags, extra }`, `cell.zerowidth()`. `cell::Flags`: `INVERSE BOLD ITALIC UNDERLINE DIM HIDDEN STRIKEOUT WIDE_CHAR WIDE_CHAR_SPACER LEADING_WIDE_CHAR_SPACER WRAPLINE`, underline variants.
- Colors: the crate has no palette. `term.colors()[index] -> Option<Rgb>` holds only runtime overrides; map `Color::{Named, Indexed, Spec}` yourself. Index layout: 0..16 named, 16..232 cube, 232..256 gray, 256 fg, 257 bg, 258 cursor, 259..267 dim, 267 bright fg, 268 dim fg.
- Modes: `term.mode() -> &TermMode` with `SHOW_CURSOR APP_CURSOR APP_KEYPAD BRACKETED_PASTE FOCUS_IN_OUT ALT_SCREEN ALTERNATE_SCROLL MOUSE_REPORT_CLICK MOUSE_DRAG MOUSE_MOTION SGR_MOUSE UTF8_MOUSE`, `MOUSE_MODE`.
- Scrollback: `term.scroll_display(grid::Scroll::{Delta(i32), PageUp, PageDown, Top, Bottom})`, positive delta goes into history; `term.grid().display_offset()`, `history_size()`.
- Selection: `term.selection: Option<Selection>` is a public field. `Selection::new(SelectionType::{Simple, Semantic, Lines, Block}, Point, Side)`, `.update(Point, Side)`, `term.selection_to_string()`. Viewport to grid: `term::viewport_to_point(display_offset, Point::new(row, Column(col)))`. `index::{Point { line: Line(i32), column: Column(usize) }, Side::{Left, Right}}`.
- Without a PTY: `let mut parser: vte::ansi::Processor = vte::ansi::Processor::new(); parser.advance(&mut term, bytes);` with `event::VoidListener`. The type annotation is required.
- `sync::FairMutex`: UI side uses `lock()`, holds it briefly and copies cells out.

## Terminal view: painting, keys, IME, mouse (gpui 0.3.0)

`G` = `gpui-0.3.0/src`, `GB` = `gpui-base-1.0.0/src`, `GC` = `gpui-component-1.0.0/src`.

- `canvas(prepaint: FnOnce(Bounds<Pixels>, &mut Window, &mut App) -> T, paint: FnOnce(Bounds<Pixels>, T, &mut Window, &mut App)) -> Canvas<T>` (G/elements/canvas.rs:10). `Canvas` is `Styled`, has no id and no hitbox; handlers go on a wrapping `div().id(..)`. Closures are `'static`: move an owned snapshot in.
- `window.text_system().shape_line(text: SharedString, font_size: Pixels, runs: &[TextRun], force_width: Option<Pixels>) -> ShapedLine` (G/text_system.rs:784). No `\n` in the text; run `len`s are UTF-8 bytes and sum to `text.len()`. `force_width` snaps every glyph to the cell width.
- `ShapedLine::paint(origin, line_height, TextAlign::Left, None, window, cx) -> Result<()>` paints glyphs, underline and strikethrough, not `background_color`; paint background quads first.
- `TextRun { len, font, color: Hsla, background_color, underline: Option<UnderlineStyle { thickness, color, wavy }>, strikethrough: Option<StrikethroughStyle { thickness, color }> }`. `font(family) -> Font`, `.bold()`, `.italic()`.
- Cell size: `let id = window.text_system().resolve_font(&font); window.text_system().advance(id, font_size, 'm')?.width`; `ascent(id, size)`, `descent(id, size)`. Round cell sizes to whole pixels to avoid seams. `resolve_font` panics on an unknown family.
- `window.paint_quad(fill(bounds, color))`, `outline(bounds, color, BorderStyle::Solid)`, `Bounds::new(point(x, y), size(w, h))`. Colour from bytes: `Rgba { r: r as f32 / 255., .. , a: 1. }.into()`.
- Keys: `.on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| ..))`; `event.keystroke { modifiers: Modifiers { control, alt, shift, platform, function }, key: String, key_char: Option<String> }`. Names: `space tab enter backspace escape up down left right pageup pagedown home end delete insert f1..`. `key_char` is `None` with control or cmd held. `cx.stop_propagation()`.
- Key bindings win over `on_key_down`. The kit's `Root` binds `tab`, `shift-tab` and `cmd-c` in context `"Root"` (GB/root.rs:43), so a terminal needs `.key_context("Terminal")` plus `KeyBinding::new("tab", gpui_kit::NoAction, Some("Terminal"))` (same for `shift-tab`) and its own copy action on `cmd-c`. A binding with `None` context fires everywhere.
- IME: implement `EntityInputHandler` on the view (`text_for_range`, `selected_text_range`, `marked_text_range`, `unmark_text`, `replace_text_in_range`, `replace_and_mark_text_in_range`, `bounds_for_range`, `character_index_for_point`) and call `window.handle_input(&focus_handle, ElementInputHandler::new(bounds, entity), cx)` in every paint. On macOS a printable key reaches `on_key_down` first; leave it unhandled and it arrives as `replace_text_in_range`.
- Focus: `cx.focus_handle()`, `.track_focus(&handle)`, `handle.focus(window, cx)`, `handle.is_focused(window)`, `cx.on_focus(&handle, window, |this, window, cx| ..)` / `on_blur` return `Subscription`s to keep.
- Mouse: `.on_mouse_down(MouseButton::Left, ..&MouseDownEvent { position, modifiers, click_count, .. })`, `.on_mouse_move(..&MouseMoveEvent { position, pressed_button, modifiers })` (only while hovered), `.on_mouse_up`, `.on_mouse_up_out`, `.on_scroll(..&ScrollEvent { position, delta, modifiers, .. })`; `on_scroll_wheel` is deprecated. `delta.pixel_delta(line_height) -> Point<Pixels>`. Positions are window coordinates; keep the canvas bounds from paint to map them to cells.
- Clipboard: `cx.read_from_clipboard() -> Option<ClipboardItem>`, `.text() -> Option<String>`, `cx.write_to_clipboard(ClipboardItem::new_string(text))`.
- Folder picker: `cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: None })` returns a oneshot receiver; `rx.await` gives `Ok(Ok(Some(paths)))`.
- Actions: `gpui_kit::actions!(namespace, [Name])`, `cx.bind_keys([KeyBinding::new("ctrl-`", Name, None)])`, `.on_action(cx.listener(|this, _: &Name, window, cx| ..))` on an element in the focus path.
- Waking the UI from a thread: any runtime-agnostic receiver awaited in `cx.spawn(async move |this, cx| ..)`; `tokio::sync::mpsc::UnboundedReceiver::recv` works. No channel type is re-exported by the kit.
- Dialog: `use gpui_kit::component::WindowExt as _;` `window.open_dialog(cx, |dialog, window, cx| dialog.title(..).child(..).footer(DialogFooter::new().child(Button..)))`, `window.close_dialog(cx)`. The builder runs on every render: create entities before opening. `gpui_kit::open_window` already wraps the view in `Root`.
- `gpui_kit::component::radio::{Radio, RadioGroup}`: `RadioGroup::horizontal(id).selected_index(Some(ix)).on_click(Fn(&usize, &mut Window, &mut App)).child(Radio::new(id).label(..))`, controlled.
- `window.push_notification(Notification::error(message), cx)` (`gpui_kit::component::notification::Notification`).


## Phase 2 UI facts (gpui 0.3.0, gpui-component 1.0.0)

- Ligatures off for a grid: `Font { features: FontFeatures::disable_ligatures(), ..font(family) }`. `force_width` places glyphs by glyph index and handles combining marks.
- Key repeat and IME: implement the platform trait `gpui::InputHandler` directly (methods take `&mut Window, &mut App`) and return `false` from `apple_press_and_hold_enabled`; `EntityInputHandler` has no such hook, so a held key would open the accent popup. Register with `window.handle_input(&focus, handler, cx)` in paint.
- macOS key flow: a key with `key_char == None` and no ctrl / fn / cmd goes to the IME first; otherwise bindings and `on_key_down` run, and an unhandled key (no `cx.stop_propagation()`) reaches the input handler as text.
- `ScrollDelta::{Pixels(Point<Pixels>), Lines(Point<f32>)}`; positive y scrolls into history.
- `Window::spawn(&self, cx: &App, async move |cx: &mut AsyncWindowContext| ..) -> Task<R>`; `cx.update(|window, cx| ..)` inside it.
- `gpui_kit::component::WindowExt`: `open_dialog`, `open_alert_dialog(cx, |alert, window, cx| alert.confirm().title(..).description(..).ok_text(..).ok_variant(ButtonVariant::Danger).on_ok(|_, window, cx| -> bool))`, `close_dialog(cx)`, `push_notification(note, cx)`, `notifications(cx) -> Rc<Vec<Entity<Notification>>>`. `Dialog`: `.title()`, `.w(px)`, `.child()`, `.footer()`.
- `Notification::{info, warning, error}(message)`, `.title()`, `.autohide(bool)`.
- Menus: `Button::new(id).dropdown_menu(|menu, window, cx| menu.item(PopupMenuItem::new(label).checked(bool).disabled(bool).on_click(|_, window, cx| ..)).separator())` (`gpui_kit::component::menu::{DropdownMenu, PopupMenuItem}`), `.dropdown_caret(true)`. The builder runs on every open: read fresh state inside it.
- `ThemeConfigColors` has no public palette roles (`red`, `green`, ..): ANSI colours cannot come from the theme config.
- `Keystroke::parse(&'static str)`.
- Icons are generated from `gpui-kit-assets/assets/icons/*.svg`: `IconName::{FolderPlus, Ellipsis, Plus, X, Maximize2, Minimize2, SquarePen}` exist; there is no `Trash2`.
- A global shortcut that must work wherever focus is: bind with `None` context and handle with `cx.on_action(move |_: &Name, cx| window_handle.update(cx, |_, window, cx| ..))` registered while the window is built.
- Tests: `gpui_kit::test::TestWindowExt` has `find`, `try_find`, `find_all`, `click`, `press("enter")`, `input("text")` (goes through the input handler), `scroll`, `drag`. A window that opens dialogs or notifications must be rooted: `cx.add_window_view(|window, cx| { let view = cx.new(..); gpui_kit::base::Root::new(view, window, cx) })`.
- Tests with real threads: the test scheduler rejects wakeups from another thread (`Detected activity on thread .. Your test is not deterministic`) unless `cx.executor().allow_parking()` was called; then poll with `sleep` + `run_until_parked` + `render_frame`.

## Notifications, quit and menus (verified in gpui 0.3.0 and gpui-component 1.0.0 source)

- `gpui_kit::component::notification::{Notification, NotificationType, NotificationDelivery}`. `Notification::new()`, `info / success / warning / error(message)`, `.title(..)`, `.message(..)`, `.icon(..)`, `.id::<T>()`, `.id1::<T>(key: impl Into<ElementId>)` (the same id replaces the earlier one), `.autohide(bool)` (5 s, fixed), `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`, `.on_close(..)`, `.action(|note, window, cx| -> Button)`, `.delivery(..)`, `.system()`, `.in_app_and_system()`.
- `WindowExt`: `push_notification(note, cx)`, `remove_notification::<T>(cx)`, `remove_notification1::<T>(key, cx)`, `clear_notifications(cx)`, `notifications(cx) -> Rc<Vec<Entity<Notification>>>`, `has_active_dialog(cx)`, `close_dialog(cx)`, `close_all_dialogs(cx)`.
- A system-delivered notification needs a title or a message; clicking it activates the app and the window and calls `on_click`. `gpui_kit::init` registers the one global response handler: never call `App::on_system_notification_response` ourselves.
- macOS posts system notifications only from a bundled `.app`; under `cargo run` they are dropped with one log line. There is no public query for availability.
- Tests: the test platform records a system notification only after `cx.set_app_identity(id, name)`; then `TestAppContext::shown_system_notifications()` and `simulate_system_notification_response(SystemNotificationResponse { tag, action_id: None })`. A test window counts as active.
- `App::set_app_identity(identifier, name)` once, before windows; `cx.set_menus([Menu { name, items: vec![MenuItem::action("Quit", Quit)], disabled: false }])`. There is no default app menu and no default `cmd-q`.
- `Window::on_window_should_close(cx, |window, cx| -> bool)` (false keeps the window; a later call replaces the earlier one). `App::on_app_quit(|cx| -> Future)` runs at quit with a 200 ms budget and cannot cancel it. `App::quit()` is safe from a dialog callback. Quit from the Dock (`terminate:`) reaches neither.
- Global `cx.on_action` handlers run inside the update of the window that received the key: `handle.update(cx, ..)` fails there. Use `cx.defer(|cx| handle.update(cx, ..))`. Dispatch from a menu item does not have the problem, which is why it is easy to miss.
- `Context::subscribe_in(&entity, window, |this, entity, event, window, cx| ..)`; `InputState::set_value(value, window, cx)`; `InputEvent::PressEnter { shift, .. }`; `PopupMenuItem::new(label).checked(bool).disabled(bool).on_click(..)`.
- `TestWindowExt` snapshots: `disabled()` is `None` for an enabled control and `Some(true)` for a disabled one; `label()`, `visible()`, `value()`. `VisualTestContext::simulate_keystrokes("cmd-q")` goes through the key bindings. Timers from `background_executor().timer(..)` fire in tests only after `cx.executor().advance_clock(..)`.

## Images and live frames (gpui 0.3.0 through `gpui_kit::`, read from source, not yet compiled here)

- `gpui_kit::{img, Image, ImageFormat, RenderImage, ImageSource, ObjectFit, StyledImage}`; `StyledImage` is in `gpui_kit::prelude`. The `image` crate is not re-exported: a direct dependency pinned to the locked 0.25.10 (`default-features = false`, `jpeg`, `png`) is needed to build frames.
- `img(source)` accepts `Arc<RenderImage>`, `Arc<Image>`, `PathBuf` / `Arc<Path>` / `&Path` (a file), and `&str` / `String` / `SharedString` (a URL or an embedded asset key, never a file path).
- `ObjectFit::Contain` is the default and centres the picture; give the element both dimensions (`.size_full()`), otherwise it takes the picture's pixel size.
- Live stream: decode on a background thread into `Arc<RenderImage>` (`RenderImage::new(vec![image::Frame::new(rgba)])`, pixels BGRA: swap bytes 0 and 2 of every RGBA pixel), keep only the latest in the view, `cx.drop_image(old, Some(window))` when it is replaced. No async load, no flicker, the atlas tile is reaped when the `Arc` is dropped.
- `Arc<Image>` (encoded bytes, `Image::from_bytes(ImageFormat::Jpeg, bytes)`, id = hash of the bytes) decodes off the main thread but paints nothing while it loads and its decoded copy stays in `App::loading_assets` until `image.remove_asset(cx)`: unbounded growth for a stream, do not use it for frames.
- `img(PathBuf)` loads the file off the main thread (cap 128 MiB), keyed by path and never evicted: after the file changes call `ImageSource::from(path).remove_asset(cx)`. `with_fallback(|| element)` covers a failed load.
- No id is required on `img`; the headless test window paints images through a headless atlas.

## Phase 7: palette, settings controls, lists (compiled against gpui-kit 1.0.0)

- Command palette: `gpui_kit::component::command::{Command, CommandGroup, CommandItem, CommandState}`. `CommandState::new(window, cx)` owns the query input. `Command::new(&Entity<CommandState>)` with `.placeholder(..) .bordered(bool) .max_h(px) .group(CommandGroup) .on_confirm(Fn(IndexPath, &mut Window, &mut App))`. `CommandItem::new().label(..).icon(..).keywords(iter).action(Box<dyn Action>)`. Rows with `.action` show the key hint of that action by themselves and dispatch it on confirm (deferred), then `on_confirm` runs. `IndexPath` is `gpui_kit::base::IndexPath { section, row, .. }`; `section` is the position of the group and filtering never changes a path.
- Confirm does not close a hosting dialog: call `window.close_dialog(cx)` in `on_confirm`. Escape clears a query first and closes the dialog on an empty one. Filtering is a case-insensitive substring match on label and keywords.
- Dialogs: `use gpui_kit::component::WindowExt as _`; `window.open_dialog(cx, |dialog, _, _| dialog.w(px).close_button(false).p_0().child(..))`, `window.has_active_dialog(cx)`, `window.close_dialog(cx)` gives the focus back to where it was.
- The kit `Settings` component always draws its own page sidebar; Usta's Settings screen is built from plain rows instead.
- `gpui_kit::component::switch::Switch::new(id).checked(bool).small().on_click(Fn(&bool, &mut Window, &mut App))`.
- `gpui_kit::component::kbd::Kbd::binding_for_action(&dyn Action, None, &Window) -> Option<Kbd>` draws the keys bound to an action.
- A dropdown on a button: `Button::new(id).dropdown_caret(true).dropdown_menu(|menu, _, _| menu.item(PopupMenuItem::new(label).checked(bool).on_click(..)))` with `gpui_kit::component::menu::{DropdownMenu, PopupMenuItem}`.
- `TextareaState` is `InputBaseState<TextareaMode>`; it has `focus(window, cx)` and implements `Focusable` (`use gpui_kit::Focusable as _; entity.focus_handle(cx)`).
- gpui 0.3.0 `App`: `set_global`, `try_global`, `default_global`, `on_app_quit` (handlers get 200 ms), `on_action` (a global handler for an action), `defer`, `bind_keys`, `refresh_windows`.
- No key binding of the kit collides with `cmd-k`, `cmd-l`, `cmd-j`, `cmd-o`, `cmd-,`, `cmd-shift-a/g/v/h`, `ctrl-tab`, `ctrl-shift-tab`.
- Virtual lists: `gpui_kit::{list, ListState, ListAlignment}`; `ListState::new(count, ListAlignment::Top, overdraw)`, `reset(count)`, `splice(old_range, new_count)`, `remeasure_items(range)`. A row's height is measured once and kept, so every change of what a row draws needs `remeasure_items` for it. `list(state, cx.processor(|view, index: usize, window, cx| ..))` builds only the rows in view; `.vertical_scrollbar(&state)` from `gpui_kit::component::scroll::ScrollableElement` draws its scrollbar on a `relative()` parent.
- Tests: `gpui_kit::test::TestWindowExt` finds only elements marked with `.test_support()`; `ElementSnapshot` has `bounds()`, `visible()`, `checked()`, `disabled()` and no text. A timer of the background executor fires in a test only after `cx.executor().advance_clock(..)`. A wheel event is `gpui_kit::ScrollEvent { position, delta: ScrollDelta::Pixels(point(..)), ..ScrollEvent::default() }` through `cx.simulate_event(..)`; `ScrollWheelEvent` is deprecated. A test may take several `&mut TestAppContext` parameters; each is its own app.
- The offscreen driver (`--features driver`, `GPUI_KIT_DRIVER=socket:<path>`) works in debug builds only; a release build ignores it and opens a real window.
- Markdown: `gpui_kit::component::text::TextView::markdown(id, text)` is an element (`Styled`, selectable by default). It keeps its parsed document in the window under `"{id}/state"`; a text of up to 4 KiB is parsed at once on the main thread, a longer one and every appended piece on the background executor, and the view draws again when that is done. `.link(|link, cx| Option<Link>)` runs for every link before it is drawn, and `None` draws its text like the text around it (`link.url` is a `SharedString`, `Link` is `Clone`); without it a click opens any address through `App::open_url`, whatever its scheme. `.on_link_click(handler)` replaces the click. `.image_source(|uri: &SharedUri| ImageSource)` decides where every picture comes from; a loader that returns `Some(Err(ImageCacheError::Asset(..)))` loads nothing. Raw HTML inside Markdown is parsed too.
- A `list` row that is in view is laid out again on every frame, so a row whose content grows later (a parsed long message) gets its height; only rows outside the view keep the height they were measured with until `remeasure_items`.
- Markdown options: `.markdown_extensions(MarkdownExtensions::default().raw_html(false))` (`gpui_kit::component::text::MarkdownExtensions`) stops HTML blocks and inline tags from being parsed, so they show as written; building the same set on every frame does not parse the text again (the state compares the parser configuration, not the handle). `.link_tooltip(|url: &SharedString, window, cx| AnyView)` shows a tooltip while the pointer is over a link; `gpui_kit::component::tooltip::Tooltip::new(text).build(window, cx)` makes the view.
- Tests: `cx.quit()` runs the `on_app_quit` handlers and waits for their futures, but it also drops every window, and a test that still holds a `VisualTestContext` then crashes with SIGSEGV. A test of a quit handler runs on the plain `TestAppContext`, without a window. To deliver a click before the next frame is drawn (a click on what was on screen while newer data is already there), dispatch `PlatformInput::MouseDown` and `MouseUp` with `window.dispatch_event(..)` inside one `cx.update`; `window.click(id, cx)` draws a frame first.

## Design pass: tokens, icons, highlighting, motion (compiled against gpui-kit 1.0.0)

- The kit's rem is 13 px, so `gap_2`, `p_3` and the other numbered helpers land off a 4 px grid (6.5 px, 9.75 px). Usta uses the generic setters with pixel tokens from `crates/ade-ui/src/tokens.rs`: `.p/.px/.py/.pt/.pb/.pl/.pr/.gap/.h/.w/.min_h/.size/.top(px(..))`, `.rounded(px)`, `.border_l(px)`, `.text_size(impl Into<AbsoluteLength>)`, `.line_height(impl Into<DefiniteLength>)`.
- The kit `Icon` takes its colour from `window.text_style().color` while it is drawn and is not `InteractiveElement`, so `group_hover` cannot brighten it. `svg().path(icon.path())` (gpui `Svg`, `IconName::path()`) is `Styled` and `InteractiveElement`: `.text_color(..)` paints it and `.group_hover("row", |s| s.text_color(..))` brightens it with its row.
- Markdown code blocks: the component wrapper `gpui_kit::component::text::TextView` has no highlighter; `gpui_kit::base::TextView` has the same builders plus `code_block_highlighter(Fn(&CodeBlock) -> Vec<(Range<usize>, HighlightStyle)>)`, which is wrapped in a new `Arc` on every build and so highlights again on every frame, and `#[doc(hidden)] shared_code_block_highlighter(Arc<dyn Fn ..>)`, which keeps results per block while the same `Arc` is passed. `gpui_kit::base::text::{CodeBlock, Link}`; `CodeBlock::lang() -> Option<SharedString>`, `code() -> SharedString`; ranges are byte offsets and a highlight colour overrides the default. `gpui_kit::base::MarkdownExtensions` is the same type as the component one. Do not call base `.style(TextViewStyle)`: it replaces the theme defaults that `Theme::sync_base` writes.
- `StyledText::new(text).with_highlights(iter of (Range<usize>, HighlightStyle))`, `HighlightStyle { color: Some(hsla), ..Default::default() }`.
- Motion in `gpui_kit::base`: `transition(id, target, Transition::new(duration), window, cx) -> T` adopts the first value at once, animates later changes (ease-out cubic by default) and asks for frames only while it runs; `TransitionId` comes from `ElementId`, `&'static str`, `String`, `SharedString`, numbers and `(impl Into<ElementId>, impl Into<SharedString>)`. With reduced motion (`ReducedMotion::Finish`, the default) it jumps to the target.
- `MotionReveal::new(id, progress, child: AnyElement)` is an element whose height is the child's natural height times `progress`, clipped. A height animation inside a row of a gpui `list` reflows by itself: rows in view are laid out again every frame.
- `ElementId::NamedChild(Arc<ElementId>, SharedString)` derives a child id from a stable one.
- `window.use_keyed_state(key, cx, |window, cx| init) -> Entity<S>` keeps a small state per element id across frames; a hover flag kept there plus `transition` gives a colour fade on hover (`.on_hover(Fn(&bool, &mut Window, &mut App))`).
- `with_animation(id, Animation::new(d).repeat().with_max_fps(fps).with_easing(pulsating_between(a, b)), |el, t| ..)` (`gpui_kit::{Animation, AnimationExt, pulsating_between}`) works on `Div` and `Svg`; the cap on frames per second keeps a breathing mark at 30 wakeups a second.
- `BoxShadow { color, offset: point(px(0.), px(0.)), blur_radius, spread_radius, inset: false }` and `.shadow(Vec<BoxShadow>)` draw a halo; a zero-blur shadow with a 1 px spread is a ring. The kit `Button` is `Styled` and applies a caller's `.shadow(..)`.
- The segmented `TabBar` animates its indicator itself (`theme.motion_tokens().spring_move`, 280 ms, damping 0.85) and fades the tab text colour; it honours `App::reduce_motion()`.
- Reduced motion: `gpui_kit::base::{set_reduce_motion_preference, ReduceMotionPreference::{System, Reduce, Allow}, apply_system_reduce_motion}`; `App::reduce_motion()` and `App::set_reduce_motion(bool)` (which refreshes windows). `gpui_kit::init` applies the macOS value once; there is no public getter for the system value. Under the test scheduler the platform is never asked, so tests start with motion allowed.
- Tests: `TestWindowExt::find(id)` panics when the element is missing; `try_find(id) -> Option<ElementSnapshot>` checks absence. `window.simulate_next_frame(cx)` returns the frames asked for; an animation capped by `with_max_fps` wakes its view by a timer instead, so count view notifications with `cx.observe(entity, ..)` while `cx.executor().advance_clock(..)` moves time.
- Time for UI motion: `cx.background_executor().now()` follows the test clock (`advance_clock`), `Instant::now()` does not. A fade computed from a stored start time and `window.request_animation_frame()` while it runs costs one hash lookup a row, much less than a `transition` call on every row of a list on every frame; it starts from the stored value, so nothing has to be called while the row is at rest.
- `MotionReveal` lays its child out a second time in `prepaint` (`layout_as_root`) and keeps the measured height in element state, so its first frame after mounting has height 0 and a change of the child's height shows one frame late. For rows of a fixed height clip a plain `div` to `rows × height × progress` instead, and render the content without a clip once fully open.
- `TestWindowExt::find(..).bounds()` gives an element's laid-out bounds, enough to assert the order of sections on screen.
- One clock for every repeating animation: `Animation::new(d).repeat_synced().with_steps(n)` steps on `cx.synced_animation_epoch` and wakes at the next step boundary (G/elements/animation.rs ~455). With `d / n` equal for all of them (Usta: 40 ms, so durations are multiples of 40 ms) every animation wakes at the same instants and the window draws once. `with_max_fps` instead schedules each animation from its own last render, so two capped animations wake the view at two phases. `with_max_fps` has no effect on a stepped animation. `with_animation` already renders the start state and schedules nothing under `App::reduce_motion`.
- A mouse listener that does not need a hitbox: `window.on_mouse_event(move |event: &MouseMoveEvent, phase: DispatchPhase, window, cx| ..)` inside a `canvas` paint closure gets every mouse move in the window for that frame, above or below other elements; check `phase == DispatchPhase::Bubble` and `bounds.contains(&event.position)`. State it changes lives in `window.use_keyed_state(..)`; `cx.notify()` on that entity redraws the view that rendered it.
- `TestWindowExt::find` / `try_find` see only elements marked `.test_support()`; an id alone is not enough.
- `VisualTestContext::simulate_mouse_move(position, None, Modifiers::none())` dispatches a `MouseMoveEvent` at window coordinates.
- Colour SVG: `img(Arc<Image>)` with `Image::from_bytes(ImageFormat::Svg, bytes)` (G/platform.rs 3682) draws the SVG in its own colours; `svg()` draws a single-colour mask tinted by `text_color`. The image goes through `window.use_asset::<ImageDecoder>` (G/elements/img.rs 555), so decoding runs off the main thread and is cached by the image's id. `to_image_data` rasterises an SVG with `render_single_frame(bytes, 1.0)` (G/platform.rs 3761), which multiplies by `SMOOTH_SVG_SCALE_FACTOR` 2 (G/svg_renderer.rs 84, 261): the raster is the file's own `width`/`height` (or `viewBox`) times two, then scaled to the element. A file that declares 64 × 64 stays sharp in slots up to 64 logical px on a 2× screen.

## Live pictures, cached views (gpui 0.3.0, compiled and tested here)

- `window.paint_surface(bounds, CFRetained<CVPixelBuffer>)` (macOS) inside a `canvas` paint closure draws a buffer at exact bounds; quads painted later cover it. Only `420f` is drawn, any other format loses the whole window frame. The offscreen driver's `screenshot` and Usta's film show surfaces.
- Metal aborts the process (`_mtlValidateStrideTextureParameters`) when a linear texture's `bytesPerRow` is not a multiple of 16. Check the stride before `newTextureWithDescriptor_offset_bytesPerRow`. Memory given to `newBufferWithBytesNoCopy` must outlive the command buffer.
- `Entity::cached(StyleRefinement::default().size_full())` reuses a view until it is notified itself, its bounds, clip, text style or opacity change, or `window.refresh()` runs. Observe every entity the view reads, input fields included: the caret of an `InputState` or `TextareaState` blinks through its own `cx.notify()`, which a cached owner does not see. `window.focus` refreshes the window.
- `window.refresh()` does nothing while the window draws (prepaint, paint). From a `canvas` closure use `window.defer(cx, ..)` and notify or refresh there.
- The kit's `render_frame` refreshes first, so it never uses a cache. A test of a cached view changes a model, calls `run_until_parked` (the test platform draws dirty windows by itself) and compares `gpui_kit::base::test_support::registered_paths(window)` with the same after `render_frame`. `test_support::texts(window)` holds only text painted in the last frame, so it tells whether a cached view was drawn; `gpui_kit::base::TestTextExt::test_text` makes a text visible to it.
- `ScrollEvent::touch_phase` on macOS: `Started` when fingers touch the trackpad, `Ended` when they leave; the system's inertia after that and a mouse wheel both arrive as `Moved`.
- `WindowOptions::inactive_frame_interval` (33 ms by default) limits a window behind another app and can be set only when the window opens.
- `window.on_mouse_event` in a paint closure hears moves and lifts outside the element too; ask `Hitbox::is_hovered(window)` for "over it and not covered".
