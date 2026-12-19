# Git, diff and file watching notes

Verified against the installed crate sources (`~/.cargo/registry/src/*/`) and compiled in a throwaway project on 2026-12-20. Never guess these APIs from older major versions.

## notify 9.0.1 (MSRV 1.91)

`notify = { version = "9.0.1", default-features = false, features = ["macos_fsevent"] }` (the default feature set is the same on macOS).

- `use notify::{Config, Event, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher};` The methods are trait methods, so `Watcher` must be imported.
- `RecommendedWatcher::new(handler, Config::default().with_event_kinds(EventKindMask::CORE))` then `watcher.watch(&root, RecursiveMode::Recursive)`. `EventKindMask::CORE` drops access events. `notify::recommended_watcher(handler)` uses the default config.
- A handler is any `FnMut(notify::Result<Event>) + Send + 'static` or a `std::sync::mpsc::Sender<notify::Result<Event>>`; the tokio sender needs the `tokio` feature.
- `Event { kind: EventKind, paths: Vec<PathBuf>, attrs }`; `EventKind::{Any, Access(_), Create(_), Modify(ModifyKind), Remove(_), Other}`; `ModifyKind::{Any, Data(_), Metadata(_), Name(_), Other}`; `event.need_rescan()` means "scan everything again".
- FSEvents never reports access events, reports every rename as `Modify(Name(RenameMode::Any))` without pairing old and new path, and coalesces flags per path: after a rename, `stat` the path.
- There is no path filter at the watcher level (no exclude, no ignore): filter in the consumer. `unwatch` only removes a path that was itself watched, so a subtree cannot be excluded that way.
- Event paths use the root exactly as passed to `watch`; `/tmp` is `/private/tmp` on macOS, so canonicalize the root first.
- The handler runs on notify's own run-loop thread. `watch`, `unwatch` and dropping the watcher (it joins that thread) are synchronous: never on the GPUI main thread. Dropping the watcher ends delivery; dropping the receiver does not.
- All FSEvents stream roots together are capped at `soft RLIMIT_NOFILE / 12`: one recursive watch per root.
- Debouncing: `notify-debouncer-full` 0.8.0 matches notify 9, but a filtered receiver plus a timer is enough and is what Usta does.

## similar 3.3.0 (MSRV 1.85)

`similar = { version = "3.3.0", features = ["inline"] }` (`inline` gives word-level pieces; `unicode` is not needed for it).

- `TextDiff::configure().algorithm(Algorithm::Myers).timeout(Duration).diff_lines(old, new)`; the builder methods take `&mut self`. A timeout makes the diff approximate, it never fails.
- `diff.grouped_ops(context) -> Vec<Vec<DiffOp>>` is one group per hunk. `DiffOp::old_range()` / `new_range()` are 0-based half-open ranges.
- `diff.iter_changes(&op)` yields `Change<&str>` with `tag() -> ChangeTag::{Equal, Delete, Insert}`, `old_index()`, `new_index()` (0-based), `value()` (keeps the trailing `\n`), `missing_newline()` (true only for a last line without `\n`).
- `diff.iter_inline_changes(&op)` (feature `inline`, fixed 500 ms deadline) yields `InlineChange` with the same accessors plus `iter_strings_lossy() -> (bool, Cow<str>)` pieces, `true` for the changed part; the line terminator is its own unemphasized piece.
- Hunk header for `git apply`: start is `range.start + 1`, except an empty range uses `range.start` (the line before), exactly as git writes `-3,0`. A patch needs `--- a/<path>` and `+++ b/<path>` before the hunk, and `\ No newline at end of file` after a line whose `missing_newline()` is true.
- Checked with real git: a single-hunk patch built this way passes `git apply --check`, `git apply --cached` stages one hunk alone, and git tolerates a new-side start that is off because earlier hunks were left out.
- Removed since 2.x: `old_slices` / `new_slices` (use `old_slice(i)`, `iter_old_slices`); `get_diff_ratio` is `diff_ratio`.

## gix 0.91.0 (MSRV 1.95)

`gix = { version = "0.91.0", default-features = false, features = ["status", "revision", "sha1", "parallel"] }` — about 107 crates, 8 s cold build. `sha1` is mandatory; `status` brings `dirwalk`, `index`, `blob-diff`, `excludes`; `revision` is needed for `ahead_behind_counts`; `parallel` makes `Repository` and `status::Iter` `Send`. `worktree-mutation` adds `add_worktree` / `remove_worktree` (Usta uses the `git` command line for those).

- `gix::discover(dir)` walks upwards, `gix::open(dir)` wants the exact worktree or git dir. `repo.workdir() -> Option<&Path>` (`work_dir` is the deprecated name), `repo.git_dir()` (for a linked worktree: `<main>/.git/worktrees/<id>`), `repo.common_dir()` (not normalized, may hold `..`), `repo.kind() == gix::repository::Kind::LinkedWorkTree`, `repo.main_repo()?.git_dir()` for a clean main git dir.
- HEAD: `repo.head()?` then `referent_name().map(|n| n.shorten().to_string())` (None when detached, Some when unborn), `is_detached()`, `is_unborn()`, `id().map(|id| id.detach())` (None when unborn). `repo.head_ref()?` is None when detached or unborn; `repo.head_commit()?.tree()?`.
- Status: `repo.status(gix::progress::Discard)?.untracked_files(gix::status::UntrackedFiles::Files).index_worktree_rewrites(None).into_iter(Vec::<BString>::new())?` (`into_iter` is an inherent method). Items are `Result<gix::status::Item>`: `Item::TreeIndex(change)` is staged (HEAD against index; `gix::diff::index::ChangeRef::{Addition, Deletion, Modification, Rewrite { copy, source_location, .. }}`, `change.location()`), `Item::IndexWorktree(item)` is unstaged (`item.rela_path()`, `item.summary() -> Option<Summary>` with `Summary::{Removed, Added (untracked), Modified, TypeChange, Renamed, Copied, IntentToAdd, Conflict}`; skip `None`). Conflicts come as `Summary::Conflict`, there is no separate unmerged item. The order is not deterministic: sort. `status.showUntrackedFiles` is honoured unless `untracked_files` is called.
- Ahead / behind: `head_ref.remote_tracking_ref_name(gix::remote::Direction::Fetch)` (None without an upstream), `repo.try_find_reference(name.as_ref())?`, `repo.ahead_behind_counts(tip, base)? -> Outcome { ahead, behind }`.
- Blobs: `tree.lookup_entry_by_path(path)?` then `repo.find_blob(entry.object_id())?.data`; staged content: `repo.index_or_empty()?.entry_by_path(path.as_bstr())` then `find_blob(entry.id)`.
- Linked worktrees: `repo.worktrees()?` gives proxies with `id()`, `base()`, `git_dir()`, `is_locked()`, `is_prunable()`.
- Not every error converts into `gix::Error` with `?` (`FullName::try_from` does not): map errors by hand.
- No usable high-level API in 0.91 for: `worktree prune`, fetch without the network features, hard reset or switching a branch in an existing worktree, staging a file, committing the index, merging into a worktree. Usta runs `git` for all writes.

The examples below were compiled and run against a fixture repository with staged, unstaged and untracked changes, a rename, linked worktrees and a branch one ahead and one behind.

```rust
use gix::bstr::{BStr, BString, ByteSlice};
use gix::status::index_worktree::iter::Summary;
use gix::status::{Item, UntrackedFiles};
use gix::worktree::Proxy;
use std::path::Path;

fn open_info(start: &Path) -> gix::Result<()> {
    let repo = gix::discover(start)?;
    let workdir: Option<&Path> = repo.workdir();
    let git_dir: &Path = repo.git_dir();
    let common: &Path = repo.common_dir();
    let linked = repo.kind() == gix::repository::Kind::LinkedWorkTree;
    let main_workdir = repo.main_repo()?.workdir().map(Path::to_path_buf);
    println!("workdir={workdir:?} git_dir={git_dir:?} common={common:?} linked={linked} main={main_workdir:?}");
    Ok(())
}

fn head_info(repo: &gix::Repository) -> gix::Result<()> {
    let head = repo.head()?;
    let branch: Option<String> = head.referent_name().map(|n| n.shorten().to_string());
    let detached = head.is_detached();
    let unborn = head.is_unborn();
    let id: Option<gix::ObjectId> = head.id().map(|id| id.detach());
    println!("branch={branch:?} detached={detached} unborn={unborn} id={id:?}");
    Ok(())
}

#[derive(Debug)]
struct Entry {
    path: BString,
    staged: bool,
    kind: &'static str,
}

fn tree_index_kind(change: &gix::diff::index::Change) -> &'static str {
    use gix::diff::index::ChangeRef::*;
    match change {
        Addition { .. } => "added",
        Deletion { .. } => "deleted",
        Modification { .. } => "modified",
        Rewrite { copy: true, .. } => "copied",
        Rewrite { .. } => "renamed",
    }
}

fn status(repo: &gix::Repository, mode: UntrackedFiles) -> gix::Result<Vec<Entry>> {
    let platform = repo
        .status(gix::progress::Discard)?
        .untracked_files(mode)
        .index_worktree_rewrites(None);
    let mut out = Vec::new();
    for item in platform.into_iter(Vec::<BString>::new())? {
        match item? {
            Item::TreeIndex(change) => out.push(Entry {
                path: change.location().to_owned(),
                staged: true,
                kind: tree_index_kind(&change),
            }),
            Item::IndexWorktree(item) => {
                let Some(summary) = item.summary() else { continue };
                out.push(Entry {
                    path: item.rela_path().to_owned(),
                    staged: false,
                    kind: match summary {
                        Summary::Removed => "deleted",
                        Summary::Added => "untracked",
                        Summary::Modified => "modified",
                        Summary::TypeChange => "typechange",
                        Summary::Renamed => "renamed",
                        Summary::Copied => "copied",
                        Summary::IntentToAdd => "intent-to-add",
                        Summary::Conflict => "conflict",
                    },
                });
            }
        }
    }
    Ok(out)
}

fn ahead_behind(repo: &gix::Repository) -> gix::Result<Option<(usize, usize)>> {
    let Some(head_ref) = repo.head_ref()? else { return Ok(None) };
    let Some(upstream) = head_ref.remote_tracking_ref_name(gix::remote::Direction::Fetch) else {
        return Ok(None);
    };
    let upstream = upstream?;
    let Some(mut upstream_ref) = repo.try_find_reference(upstream.as_ref())? else {
        return Ok(None);
    };
    let tip = head_ref.id().detach();
    let base = upstream_ref.peel_to_id()?.detach();
    let counts = repo.ahead_behind_counts(tip, base)?;
    Ok(Some((counts.ahead, counts.behind)))
}

fn head_blob(repo: &gix::Repository, path: &str) -> gix::Result<Option<Vec<u8>>> {
    let tree = repo.head_commit()?.tree()?;
    let Some(entry) = tree.lookup_entry_by_path(path)? else { return Ok(None) };
    let blob = repo.find_blob(entry.object_id())?;
    Ok(Some(blob.data.clone()))
}

fn staged_blob(repo: &gix::Repository, path: &BStr) -> gix::Result<Option<Vec<u8>>> {
    let index = repo.index_or_empty()?;
    let Some(entry) = index.entry_by_path(path) else { return Ok(None) };
    let blob = repo.find_blob(entry.id)?;
    Ok(Some(blob.data.clone()))
}

fn worktrees(repo: &gix::Repository) -> gix::Result<()> {
    for proxy in repo.worktrees()? {
        let proxy: Proxy<'_> = proxy;
        println!(
            "id={} base={:?} git_dir={:?} locked={} prunable={} reason={:?}",
            proxy.id()?,
            proxy.base()?,
            proxy.git_dir(),
            proxy.is_locked(),
            proxy.is_prunable(),
            proxy.lock_reason()
        );
    }
    Ok(())
}

fn assert_send<T: Send>() {}

fn main() -> gix::Result<()> {
    _run_wt();
    assert_send::<gix::status::Iter>();
    assert_send::<gix::ThreadSafeRepository>();
    let dir = std::env::args().nth(1).expect("dir");
    let path = Path::new(&dir);
    open_info(path)?;
    let repo = gix::open(path)?;
    head_info(&repo)?;
    for e in status(&repo, if std::env::var_os("COLLAPSE").is_some() { UntrackedFiles::Collapsed } else { UntrackedFiles::Files })? {
        println!("{e:?}");
    }
    println!("ahead_behind={:?}", ahead_behind(&repo)?);
    println!("head blob a.txt len={:?}", head_blob(&repo, "a.txt")?.map(|b| b.len()));
    println!("staged blob a.txt={:?}", staged_blob(&repo, b"a.txt".as_bstr())?.map(|b| String::from_utf8_lossy(&b).into_owned()));
    worktrees(&repo)?;
    Ok(())
}

#[allow(dead_code)]
fn worktree_mutation(repo: &gix::Repository, dest: &Path, branch: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use gix::worktree::{add::Head, remove::Force};
    use std::sync::atomic::AtomicBool;
    let interrupt = AtomicBool::new(false);
    let name = gix::refs::FullName::try_from(format!("refs/heads/{branch}"))?;
    let (_new_repo, _outcome) =
        repo.add_worktree(dest, Head::Attached(name), gix::progress::Discard, &interrupt)?;
    repo.remove_worktree(dest, Force::Never, gix::progress::Discard)?;
    Ok(())
}
#[allow(dead_code)]
fn _run_wt() {
    if let Some(d) = std::env::var_os("ADD_WT") {
        let repo = gix::open("/private/tmp/claude-502/s/158896556291/scratchpad/fixture/work").unwrap();
        let dest = Path::new(&d);
        worktree_mutation(&repo, dest, "feat2").map(|_| println!("added+removed ok")).unwrap_or_else(|e| println!("ERR {e}"));
    }
}
```
