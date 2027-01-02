use std::sync::Arc;

use ade_git::{CommitDetail, CommitId, FileDiff};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, FocusHandle, KeyDownEvent, ListAlignment, ListState,
    SharedString, Subscription, TestSupportExt, Window, div, list, transparent_black,
};

use super::acts;
use super::chronicle::Chronicle;
use super::words;
use crate::code::{
    HunkPlace, Numbering, Opens, code_column, diff_cell, gutter, quiet_line, source_text_after,
};
use crate::column_head::{self, Rule};
use crate::fault::Notice;
use crate::panel::changes::{file_place, hidden_lines, side_of, story, sunk};
use crate::syntax::Lang;
use crate::text_size;
use crate::theme::layout;
use crate::tokens::{Type, commits as token, radius, size, space};
use crate::widgets::{diff_stat, empty_state};
use crate::words::Words as _;
use crate::{fill, ids};

const PAGE: f32 = 0.85;

pub struct Reader {
    chronicle: Entity<Chronicle>,
    rows: ListState,
    shown: Option<CommitId>,
    files: usize,
    focus: FocusHandle,
    _chronicle: Subscription,
}

fn lines_of_all(files: &[FileDiff], left_out: usize) -> Option<(u32, u32)> {
    let sum = |count: fn(&FileDiff) -> u32| files.iter().map(count).sum();
    (left_out == 0).then(|| (sum(|file| file.added), sum(|file| file.removed)))
}

impl Reader {
    pub fn new(chronicle: Entity<Chronicle>, cx: &mut Context<Self>) -> Self {
        let follows = cx.observe(&chronicle, |_, _, cx| cx.notify());
        let rows = ListState::new(0, ListAlignment::Top, layout::LIST_OVERDRAW);
        text_size::keeps_its_rows_whole(&rows, cx);
        Self {
            chronicle,
            rows,
            shown: None,
            files: 0,
            focus: cx.focus_handle(),
            _chronicle: follows,
        }
    }

    fn detail(&self, cx: &App) -> Option<Arc<CommitDetail>> {
        let opened = self.chronicle.read(cx).opened()?;
        opened.detail.as_ref()?.as_ref().ok().cloned()
    }

    fn follow(&mut self, detail: &CommitDetail) {
        if self.shown != Some(detail.id) || self.files != detail.files.len() {
            self.shown = Some(detail.id);
            self.files = detail.files.len();
            self.rows.reset(detail.files.len() + 1);
        }
    }

    fn act(
        &self,
        id: &'static str,
        icon: IconName,
        hint: &'static str,
        run: fn(&Entity<Chronicle>, CommitId, &mut Window, &mut App),
        commit: CommitId,
        cx: &App,
    ) -> Button {
        let chronicle = self.chronicle.clone();
        Button::new(id)
            .ghost()
            .icon(icon)
            .text_color(cx.theme().muted_foreground)
            .tooltip(hint)
            .on_click(move |_, window, cx| run(&chronicle, commit, window, cx))
    }

    fn head(&self, id: CommitId, cx: &Context<Self>) -> impl IntoElement {
        let cockpit = self.chronicle.read(cx).cockpit().clone();
        let theme = cx.theme();
        let page = acts::is_on_the_server(&self.chronicle, id, cx);
        let hash = h_flex()
            .flex_1()
            .min_w_0()
            .gap(space::S1)
            .child(
                div()
                    .font_family(theme.mono_font_family.clone())
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(id.short())),
            )
            .child(self.act(
                ids::COMMIT_COPY,
                IconName::Copy,
                say::commits::copy_hash(),
                acts::copy_hash,
                id,
                cx,
            ));
        let row = column_head::row(space::S5)
            .gap(space::S1)
            .child(hash)
            .when(page, |row| {
                let icon = IconName::ExternalLink;
                let hint = say::commits::open_on_github();
                row.child(self.act(ids::COMMIT_ON_GITHUB, icon, hint, acts::open_page, id, cx))
            })
            .child(self.act(
                ids::COMMIT_BRANCH,
                IconName::GitBranchPlus,
                say::commits::new_branch_here_dots(),
                acts::name_a_branch,
                id,
                cx,
            ))
            .child(self.act(
                ids::COMMIT_SESSION,
                IconName::SquarePen,
                say::commits::new_session_from_here_dots(),
                acts::begin_a_session,
                id,
                cx,
            ))
            .child(
                Button::new(ids::COMMIT_CLOSE)
                    .ghost()
                    .icon(IconName::X)
                    .text_color(theme.muted_foreground)
                    .tooltip(say::commits::close())
                    .on_click(move |_, _, cx| {
                        cockpit.update(cx, |cockpit, cx| {
                            cockpit.leave_commit(cx);
                        });
                    }),
            );
        column_head::column_head(ids::COMMIT_HEAD, Rule::Open, row, cx)
    }

    fn told(&self, detail: &CommitDetail, cx: &Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let who = format!("{}, {}", detail.author, words::on_the_day(detail.at));
        let files = say::count::files(detail.files.len() + detail.left_out);
        v_flex()
            .id(ids::COMMIT_WORDS)
            .w_full()
            .px(space::S5)
            .pt(space::S2)
            .pb(space::S5)
            .gap(space::S3)
            .child(
                div()
                    .type_title()
                    .child(SharedString::from(detail.subject.clone())),
            )
            .when(!detail.body.is_empty(), |words| {
                words.child(
                    div()
                        .type_body()
                        .text_color(fill::control(cx))
                        .child(SharedString::from(detail.body.clone())),
                )
            })
            .child(
                h_flex()
                    .flex_wrap()
                    .gap(space::S3)
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(who))
                    .child(SharedString::from(files))
                    .children(
                        lines_of_all(&detail.files, detail.left_out)
                            .map(|(added, removed)| diff_stat(added, removed, true, cx)),
                    ),
            )
            .children(self.maker(detail.id, cx))
            .test_support()
            .into_any_element()
    }

    fn maker(&self, id: CommitId, cx: &Context<Self>) -> Option<Div> {
        let chronicle = self.chronicle.read(cx);
        let maker = chronicle.maker_of(id)?;
        let known = chronicle.cockpit().read(cx).known_session(maker);
        let title = known.map(|known| known.shown_title().to_owned());
        let theme = cx.theme();
        let lead = div()
            .type_meta()
            .text_color(theme.muted_foreground)
            .child(say::commits::made_in());
        let chronicle = self.chronicle.clone();
        Some(
            h_flex().children(title.is_some().then_some(lead)).child(
                Button::new(ids::COMMIT_MAKER)
                    .label(title.unwrap_or_else(|| say::commits::go_to_its_session().to_owned()))
                    .word(theme.foreground, cx)
                    .tooltip(say::commits::go_to_its_session())
                    .on_click(move |_, window, cx| {
                        acts::go_to_maker(&chronicle, id, window, cx);
                    }),
            ),
        )
    }

    fn row(&mut self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(detail) = self.detail(cx) else {
            return div().into_any_element();
        };
        let Some(file) = at.checked_sub(1).and_then(|at| detail.files.get(at)) else {
            return self.told(&detail, cx);
        };
        let left_out = (at == detail.files.len()).then_some(detail.left_out);
        v_flex()
            .w_full()
            .child(changed(file, cx))
            .children(left_out.filter(|left_out| *left_out > 0).map(|left_out| {
                let told = say::commits::files_not_shown(left_out);
                quiet_line(told, space::S5, cx)
            }))
            .into_any_element()
    }

    fn key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let page = self.rows.viewport_bounds().size.height * PAGE;
        match event.keystroke.key.as_str() {
            "escape" => {
                let cockpit = self.chronicle.read(cx).cockpit().clone();
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.leave_commit(cx);
                });
            }
            "down" => self.rows.scroll_by((token::ROW * 2.).px()),
            "up" => self.rows.scroll_by((-token::ROW * 2.).px()),
            "pagedown" | "space" => self.rows.scroll_by(page),
            "pageup" => self.rows.scroll_by(-page),
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

pub(crate) fn changed(file: &FileDiff, cx: &App) -> AnyElement {
    let line = cx.theme().border;
    let id = ids::commit_file_name(&file.path);
    v_flex()
        .id(ids::commit_file(&file.path))
        .w_full()
        .border_t_1()
        .border_color(line)
        .child(
            h_flex()
                .h(size::ROW_XL)
                .pl(space::S5)
                .pr(space::S5)
                .gap(space::S3)
                .child(file_place(id, &file.path, false, cx))
                .child(diff_stat(file.added, file.removed, true, cx)),
        )
        .child(hunks(file, cx))
        .test_support()
        .into_any_element()
}

fn hunks(file: &FileDiff, cx: &App) -> Div {
    let lang = Lang::of_path(&file.path);
    let lines = || file.hunks.iter().flat_map(|hunk| &hunk.lines);
    let gutter = gutter(lines().flat_map(|line| [line.old_line, line.new_line]));
    let numbering = Numbering::of(lines().map(|line| line.new_line));
    let mut body = sunk(cx).children(story(file).map(|told| quiet_line(told, space::S5, cx)));
    let mut left = layout::REVIEW_LINES;
    let mut shown_to = None;
    for hunk in &file.hunks {
        let shown = hunk.lines.len().min(left);
        if shown == 0 {
            break;
        }
        left -= shown;
        let place = HunkPlace {
            old_start: hunk.old_start,
            new_start: hunk.new_start,
            section: hunk
                .section
                .as_deref()
                .filter(|_| lang.is_some_and(Lang::has_sections)),
            shown_to,
        };
        let title = place.title().unwrap_or_default();
        shown_to = hunk.lines.iter().rev().find_map(|line| line.new_line);
        let opens = Opens::of(lang, hunk, shown);
        body = body
            .child(quiet_line(title, code_column(Some(gutter)), cx))
            .children(hunk.lines[..shown].iter().map(|line| {
                let number = numbering.number(line.old_line, line.new_line);
                let text = source_text_after(&line.text, lang, opens.before(line), cx);
                diff_cell(side_of(line.kind), number, Some(gutter), text, cx)
                    .border_color(transparent_black())
                    .w_full()
            }));
    }
    let hidden = lines().count() - (layout::REVIEW_LINES - left);
    body.when(hidden > 0, |body| {
        body.child(hidden_lines(hidden, gutter, cx))
    })
}

impl Render for Reader {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let opened = self.chronicle.read(cx).opened();
        let Some(id) = opened.map(|opened| opened.read.id) else {
            return div().into_any_element();
        };
        let failed = opened.and_then(|opened| opened.detail.as_ref()?.as_ref().err().cloned());
        let detail = self.detail(cx).filter(|detail| detail.id == id);
        let body = if let Some(fault) = failed {
            let cockpit = self.chronicle.read(cx).cockpit();
            let is_beside = cockpit.read(cx).fit().panel;
            let notice = Notice::new(ids::COMMIT_PAGE, *fault, cockpit);
            div()
                .p(space::S5)
                .child(notice.yields_when(is_beside))
                .into_any_element()
        } else if let Some(detail) = detail {
            self.follow(&detail);
            let rows = self.rows.clone();
            let nothing = detail
                .files
                .is_empty()
                .then(|| empty_state(say::commits::no_files_changed(), None, cx));
            v_flex()
                .size_full()
                .child(
                    div()
                        .id(ids::COMMIT_FILES)
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .overflow_hidden()
                        .rounded_b(radius::PANE)
                        .child(
                            list(
                                rows.clone(),
                                cx.processor(|this: &mut Self, at: usize, _, cx| this.row(at, cx)),
                            )
                            .size_full(),
                        )
                        .test_support()
                        .vertical_scrollbar(&rows),
                )
                .children(nothing.map(|nothing| nothing.flex_1()))
                .into_any_element()
        } else {
            div().size_full().into_any_element()
        };
        v_flex()
            .id(ids::COMMIT_PAGE)
            .size_full()
            .overflow_hidden()
            .rounded(radius::PANE)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event, _, cx| this.key(event, cx)))
            .child(self.head(id, cx))
            .child(div().flex_1().min_h_0().overflow_hidden().child(body))
            .test_support()
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commits::show::project_at_work;
    use crate::commits::show::told_in_the_demo;

    #[test]
    fn a_sum_of_a_part_is_not_told_as_the_sum() {
        let log = project_at_work();
        let files = log.commit(0).map(|commit| told_in_the_demo(commit).files);
        let files = files.unwrap_or_default();
        assert_eq!(lines_of_all(&files, 0), Some((1, 1)));
        assert_eq!(lines_of_all(&files, 5_700), None);
    }
}
