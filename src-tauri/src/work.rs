//! What you do in a repo on this computer: changes, commits, branches, stashes, tags and remotes.
//! Nothing here asks a host, and a commit that is on one only changes with `Act::Anyway`. What could cost you work gives back
//! an `Act` that undoes it, or puts the files in the trash.

use crate::{
    around::{self, Module, Tree, Was},
    begin, clash, editors,
    fix::{busy, feed, halfway, pipe},
    hunt, lfs, parcel, rules, sign,
    store::{command, git, git_dirs, output, parse_remote, text, Res},
    sync::{self, apart, covered, has_commit, names, on_branch, stopped, tag, taken},
    trash,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Component, Path, PathBuf},
    thread,
};

/// A file that isn't as it was in the last commit.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item {
    pub path: String,
    /// Its old name, for one that was renamed or copied.
    pub from: Option<String>,
    /// As git says it: M, A, D, R, C, T, or ? for one git doesn't know yet. Two letters for one that clashes, as UU.
    pub kind: String,
    /// It is a repo of its own, a submodule or one that just lies there.
    pub repo: bool,
}

#[derive(Serialize)]
pub struct Last {
    subject: String,
    body: String,
    /// It is on a host, so it stays as it is.
    pushed: bool,
}

/// What is going on in a repo right now.
#[derive(Default, Serialize)]
pub struct Work {
    /// Empty when you are on a commit and not on a branch.
    pub branch: String,
    /// The commit you are on, empty before the first one.
    pub head: String,
    /// The branch it follows, as origin/main.
    pub upstream: String,
    pub staged: Vec<Item>,
    pub changed: Vec<Item>,
    pub clash: Vec<Item>,
    /// What git waits for the end of.
    pub halfway: Option<clash::Halfway>,
    pub last: Option<Last>,
    /// Which files go into Git LFS, as patterns.
    pub lfs: Vec<String>,
    /// There are some, and this computer doesn't have Git LFS.
    pub no_lfs: bool,
}

pub fn read(repo: &str) -> Res<Work> {
    // Without locks, as this runs again and again next to what you do in a terminal.
    let args = ["--no-optional-locks", "status", "--porcelain=v2", "-z", "--branch", "--untracked-files=all", "--renames", "--ignore-submodules=dirty"];
    let all = git(Some(repo), &args)?;
    let mut work = Work::default();
    let mut entries = all.split('\0');
    while let Some((sort, rest)) = entries.next().and_then(|entry| entry.split_once(' ')) {
        let last = |n: usize| rest.splitn(n, ' ').last().unwrap_or_default().to_string();
        let mut item = Item { path: String::new(), from: None, kind: String::new(), repo: rest.split(' ').nth(1).is_some_and(|sub| sub.starts_with('S')) };
        match sort {
            "#" => match rest.split_once(' ').unwrap_or_default() {
                ("branch.oid", id) if id != "(initial)" => work.head = id.into(),
                ("branch.head", name) if name != "(detached)" => work.branch = name.into(),
                ("branch.upstream", name) => work.upstream = name.into(),
                _ => {}
            },
            "?" => {
                item = Item { path: rest.into(), kind: "?".into(), repo: rest.ends_with('/'), from: None };
                work.changed.push(item);
            }
            "u" => {
                (item.path, item.kind) = (last(10), rest[..2].into());
                work.clash.push(item);
            }
            _ => {
                item.path = last(if sort == "2" { 9 } else { 8 });
                let from = if sort == "2" { entries.next().map(String::from) } else { None };
                for (letter, list) in rest.chars().zip([&mut work.staged, &mut work.changed]).filter(|(letter, _)| *letter != '.') {
                    let from = from.clone().filter(|_| matches!(letter, 'R' | 'C'));
                    list.push(Item { kind: letter.into(), from, ..item.clone() });
                }
            }
        }
    }
    work.halfway = clash::halfway(repo, &work);
    work.lfs = lfs::kinds(repo);
    work.no_lfs = !work.lfs.is_empty() && !lfs::installed();
    if !work.head.is_empty() {
        let message = git(Some(repo), &["log", "-1", "--no-show-signature", "--format=%s%x1f%b"])?;
        let (subject, body) = message.split_once('\u{1f}').unwrap_or((&message, ""));
        work.last = Some(Last { subject: subject.into(), body: body.trim().into(), pushed: loose(repo, &["-n1", "HEAD"])? == 0 });
    }
    Ok(work)
}

/// How many commits of a range aren't on any host.
fn loose(repo: &str, range: &[&str]) -> Res<usize> {
    let there = sync::noted(repo);
    let args = [&["rev-list", "--count", "--ignore-missing"], range, &["--not", "--remotes"], &there.iter().map(|id| &**id).collect::<Vec<_>>()].concat();
    git(Some(repo), &args)?.trim().parse().map_err(text)
}

/// How many commits are in a range, and how many of those are on a host.
fn count(repo: &str, range: &[&str]) -> Res<(usize, usize)> {
    let all: usize = git(Some(repo), &[&["rev-list", "--count"], range].concat())?.trim().parse().map_err(text)?;
    Ok((all, all - loose(repo, range)?.min(all)))
}

/// The same for what a reset to this commit takes off the branch.
pub fn after(repo: &str, id: &str) -> Res<(usize, usize)> {
    count(repo, &["HEAD", &format!("^{}", hex(id)?)])
}

/// Fails when a commit that would be made again, or go, is on a host already.
/// Not with `sure`, when somebody read that and wants it anyway.
fn only_here(repo: &str, range: &[&str], instead: &str, sure: bool) -> Res<()> {
    if sure {
        return Ok(());
    }
    let (_, pushed) = count(repo, range)?;
    if pushed == 0 { Ok(()) } else { Err(tag("pushed", format!("Commits that are already on the host would change ({pushed}). {instead}"))) }
}

// ---- What changed in a file

/// Which change of a file: one that isn't in a commit yet, or that of a commit.
#[derive(Deserialize)]
pub struct Of {
    pub file: String,
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub staged: bool,
    /// Git doesn't know it yet.
    #[serde(default)]
    pub new: bool,
    #[serde(default)]
    pub commit: Option<String>,
    /// Then it is all that changed from this commit to that one.
    #[serde(default)]
    pub base: Option<String>,
    /// What only changed in spaces is left out. Then nothing can be staged from it, as it isn't all there.
    #[serde(default)]
    pub blind: bool,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Hunk {
    /// Another one as soon as anything in it changed.
    pub id: String,
    /// The first line there was, and there is.
    pub old: u32,
    pub new: u32,
    /// The function it is in.
    pub title: String,
    /// Lines that start with a space, + or -, as git writes them.
    pub text: String,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Diff {
    /// `text`, `binary`, `image`, `big`, `repo` or `lfs`.
    pub kind: &'static str,
    pub hunks: Vec<Hunk>,
    /// Another mode, as 100755.
    pub mode: Option<String>,
    /// Its hunks can be staged one by one.
    pub parts: bool,
    /// The size before and after, for a file in Git LFS.
    pub lfs: Option<[Option<u64>; 2]>,
}

/// More than this nobody reads, and the window would have to hold it.
pub const MOST: usize = 6 << 20;
const PATCH: [&str; 9] =
    ["--no-ext-diff", "--no-textconv", "--no-color", "--find-renames", "-U3", "--inter-hunk-context=0", "--src-prefix=a/", "--dst-prefix=b/", "--submodule=short"];

pub fn is_image(file: &str) -> bool {
    let end = file.rsplit('.').next().unwrap_or_default().to_lowercase();
    ["png", "jpg", "jpeg", "gif", "webp", "avif", "bmp", "ico", "svg"].contains(&&*end)
}

/// The path of a file in the repo. Names from outside never lead out of it.
pub fn inside(repo: &str, file: &str) -> Res<PathBuf> {
    let path = Path::new(file);
    if file.is_empty() || !path.components().all(|part| matches!(part, Component::Normal(_))) {
        return Err(format!("{file} isn't a file of this repo."));
    }
    Ok(Path::new(repo).join(path))
}

pub fn hex(id: &str) -> Res<&str> {
    if !id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit()) { Ok(id) } else { Err("That isn't a commit ID.".into()) }
}

/// What is on the disk. A link is where it points to.
fn on_disk(path: &Path) -> Res<Vec<u8>> {
    if fs::symlink_metadata(path).map_err(text)?.is_symlink() {
        return Ok(fs::read_link(path).map_err(text)?.to_string_lossy().into_owned().into_bytes());
    }
    fs::read(path).map_err(text)
}

/// The patch git writes for it.
fn patch(repo: &str, of: &Of) -> Res<Vec<u8>> {
    let files: Vec<&str> = of.from.iter().map(|from| &**from).chain([&*of.file]).collect();
    let args = match (&of.commit, &of.base) {
        (Some(id), Some(base)) => vec!["diff", hex(base)?, hex(id)?],
        (Some(id), _) => vec!["show", "--format=", "--no-show-signature", "-m", "--first-parent", hex(id)?],
        _ if of.staged => vec!["--no-optional-locks", "diff", "--cached"],
        _ => vec!["--no-optional-locks", "diff"],
    };
    let show = ["--literal-pathspecs", "-c", "log.showRoot=true", "-c", "diff.suppressBlankEmpty=false"];
    let (options, revision) = args.split_at(args.len() - usize::from(of.commit.is_some()) - usize::from(of.base.is_some()));
    let blind: &[&str] = if of.blind { &["-w"] } else { &[] };
    feed(repo, &[&show, options, &PATCH, blind, revision, &["--"], &files].concat(), b"")
}

/// The lines before the first hunk, and every hunk.
fn cut(patch: &[u8]) -> (&[u8], Vec<&[u8]>) {
    let mut starts: Vec<usize> = if patch.starts_with(b"@@ ") { vec![0] } else { vec![] };
    starts.extend(patch.windows(4).enumerate().filter(|(_, four)| *four == b"\n@@ ").map(|(at, _)| at + 1));
    let head = &patch[..starts.first().copied().unwrap_or(patch.len())];
    let ends = starts.iter().skip(1).copied().chain([patch.len()]);
    (head, starts.iter().zip(ends).map(|(start, end)| &patch[*start..end]).collect())
}

fn id_of(bytes: &[u8]) -> String {
    let mut hash = DefaultHasher::new();
    bytes.hash(&mut hash);
    format!("{:x}", hash.finish())
}

/// "@@ -12,5 +14,7 @@ fn main() {", then its lines.
fn hunk(raw: &[u8]) -> Option<Hunk> {
    let whole = String::from_utf8_lossy(raw);
    let (first, lines) = whole.split_once('\n')?;
    let mut parts = first.strip_prefix("@@ -")?.splitn(2, " @@");
    let (old, new) = parts.next()?.split_once(" +")?;
    let start = |at: &str| at.split(',').next().and_then(|n| n.parse().ok()).unwrap_or(0);
    Some(Hunk { id: id_of(raw), old: start(old), new: start(new), title: parts.next().unwrap_or_default().trim().into(), text: lines.into() })
}

pub fn diff(repo: &str, of: &Of) -> Res<Diff> {
    let path = inside(repo, of.file.trim_end_matches('/'))?;
    let only = |kind| Ok(Diff { kind, ..Default::default() });
    if of.new {
        if path.is_dir() {
            return only("repo");
        }
        let size = fs::symlink_metadata(&path).map_err(text)?.len();
        if lfs::keeps(repo, &of.file) {
            return Ok(Diff { kind: if is_image(&of.file) { "image" } else { "lfs" }, lfs: Some([None, Some(size)]), ..Default::default() });
        }
        if size > MOST as u64 {
            return only("big");
        }
        let bytes = on_disk(&path)?;
        if is_image(&of.file) || bytes.contains(&0) {
            return only(if is_image(&of.file) { "image" } else { "binary" });
        }
        let all = String::from_utf8_lossy(&bytes);
        let mut lines: String = all.split_inclusive('\n').map(|line| format!("+{line}")).collect();
        if !all.is_empty() && !all.ends_with('\n') {
            lines += "\n\\ No newline at end of file\n";
        }
        let hunks = if all.is_empty() { vec![] } else { vec![Hunk { id: String::new(), old: 0, new: 1, title: String::new(), text: lines }] };
        return Ok(Diff { kind: "text", hunks, ..Default::default() });
    }
    let raw = patch(repo, of)?;
    let (head, hunks) = cut(&raw);
    let head = String::from_utf8_lossy(head);
    let line = |start: &str| head.lines().find_map(|line| line.strip_prefix(start)).map(String::from);
    let mode = line("new mode ");
    if head.lines().any(|line| line.ends_with(" 160000")) {
        return only("repo");
    }
    if raw.len() < 4096 {
        let sizes = lfs::sizes(&hunks.iter().filter_map(|raw| Some(hunk(raw)?.text)).collect::<String>());
        if sizes.is_some() {
            return Ok(Diff { kind: if is_image(&of.file) { "image" } else { "lfs" }, lfs: sizes, ..Default::default() });
        }
    }
    if is_image(&of.file) && !of.file.to_lowercase().ends_with(".svg") || head.lines().any(|line| line.starts_with("Binary files ")) {
        return only(if is_image(&of.file) { "image" } else { "binary" });
    }
    if raw.len() > MOST {
        return only("big");
    }
    let parts = of.commit.is_none() && !of.blind && !["new file mode ", "deleted file mode ", "rename from ", "copy from "].iter().any(|start| line(start).is_some());
    Ok(Diff { kind: "text", hunks: hunks.into_iter().filter_map(hunk).collect(), mode, parts, lfs: None })
}

/// A picture as it was, or with `after` as it is.
pub fn picture(repo: &str, of: &Of, after: bool) -> Res<Vec<u8>> {
    let path = inside(repo, &of.file)?;
    let file = of.from.as_ref().filter(|_| !after).unwrap_or(&of.file);
    let from = match (&of.commit, after) {
        (Some(id), true) => format!("{}:{file}", hex(id)?),
        (Some(id), false) => format!("{}:{file}", of.base.as_deref().map_or(Ok(format!("{}^", hex(id)?)), |base| hex(base).map(Into::into))?),
        (None, true) if of.staged => format!(":{file}"),
        (None, false) if of.staged => format!("HEAD:{file}"),
        (None, false) => format!(":{file}"),
        (None, true) => return on_disk(&path),
    };
    lfs::whole(repo, feed(repo, &["cat-file", "blob", &from], b"")?)
}

// ---- What you do

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum How {
    Stage,
    Unstage,
    Discard,
}

/// Everything there is to do without a host.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "act", rename_all = "kebab-case")]
pub enum Act {
    Stage { files: Vec<String> },
    Unstage { files: Vec<String> },
    /// What isn't staged goes back to how it was. The files as they are go to the trash.
    Discard { files: Vec<String> },
    /// Only some hunks of a file, by their IDs.
    Hunks { file: String, ids: Vec<String>, how: How },
    /// Only some lines of a file: by the ID of their hunk, which ones of it.
    Lines { file: String, picks: BTreeMap<String, Vec<usize>>, how: How },
    /// Undoes a `Hunks` or `Lines` that discarded. The patch is kept in git. With `back` it takes one out that came in.
    Patch {
        id: String,
        #[serde(default)]
        back: bool,
    },
    /// Takes in a patch from a file.
    Receive { file: String },
    Commit { message: String, amend: bool },
    /// Without files it takes all of them.
    Stash {
        message: String,
        #[serde(default)]
        files: Vec<String>,
    },
    /// Puts a stash back in the files, and with `pop` takes it out of the list after that.
    Unstash { id: String, pop: bool },
    DropStash { id: String },
    KeepStash { id: String, message: String },
    Switch { name: String },
    /// To a commit, without a branch.
    Detach { id: String },
    /// A new branch at a commit or at the full name of another one. From one of a remote with the same name, it follows that.
    Branch { name: String, at: String, switch: bool },
    Rename { name: String, to: String },
    /// Removes a branch or tag, by its full name.
    DropRef { name: String },
    KeepRef {
        name: String,
        id: String,
        upstream: String,
        /// What else was set for a branch.
        #[serde(default)]
        set: Vec<(String, String)>,
    },
    /// Many branches at once, by their short names.
    DropBranches { names: Vec<String> },
    KeepBranches { all: Vec<Was> },
    /// Which branch of a remote a branch follows, none for an empty one.
    Follow { name: String, upstream: String },
    /// What a pull does when both sides have new commits.
    Pulls { rebase: bool },
    /// Another folder of this repo on a branch. With `at` that is a new one, which starts there.
    Tree {
        path: String,
        branch: String,
        #[serde(default)]
        at: Option<String>,
    },
    DropTree { path: String },
    /// Leaves only these folders on the disk, or all of them.
    Only { folders: Option<Vec<String>> },
    /// By its full name. The message is only for a squash.
    Merge {
        name: String,
        #[serde(default)]
        how: Join,
        #[serde(default)]
        message: String,
    },
    Rebase { name: String },
    /// Copies of these commits, from old to new.
    Pick { ids: Vec<String> },
    Revert { id: String },
    /// A file as it was in a commit, or before it. It is a change then.
    Restore { file: String, id: String, before: bool },
    /// Undoes that. Without a blob there was no such file.
    Put {
        file: String,
        blob: Option<String>,
        #[serde(default)]
        exec: bool,
    },
    /// Takes the commits after this one back.
    Reset { id: String, how: Reset },
    /// The branch goes to a commit you were on before. What you changed since the last commit stays.
    Return { id: String },
    /// Looks for the commit that broke something, between one that works and a broken one.
    Bisect { good: String, bad: String },
    /// Whether the commit it is at works: `good`, `bad`, or `skip` when you can't tell.
    Verdict { how: String },
    /// Undoes a reset. `kept` has what was in no commit yet.
    Back {
        id: String,
        #[serde(default)]
        kept: Option<String>,
        /// What was staged since then stays that.
        #[serde(default)]
        soft: bool,
    },
    /// Only while you are on this branch. An undo that moves one goes in here.
    On { branch: String, deed: Box<Act> },
    /// New versions of the last commits, all of them from old to new in the order they get.
    Rewrite { steps: Vec<Step> },
    /// What is staged goes into an older commit, as if it had been there from the start.
    Into { id: String },
    /// The branch goes from one commit to another. Undoes a `Rewrite`. With `staged` it undoes an `Into`: no file changes, and
    /// what went into the commit is staged again.
    Rewind {
        from: String,
        to: String,
        #[serde(default)]
        staged: bool,
    },
    /// Also when commits on the host change. After that only a force push gets them there.
    Anyway { deed: Box<Act> },
    /// Also when a hook of the repo says no to the commit.
    Unchecked { deed: Box<Act> },
    Tag { name: String, at: String, message: String },
    /// Adds a remote, or changes the one named `name`.
    Remote { name: String, to: String, url: String },
    DropRemote { name: String },
    /// One side of a file that clashes, `ours` or `theirs`.
    Take { file: String, side: String },
    /// A choice for each clash in a file: `ours`, `theirs`, `both` or `none`, or = and what you wrote yourself.
    Settle { file: String, picks: Vec<String>, seen: String },
    /// They have no clashes left.
    Resolve { files: Vec<String> },
    Continue,
    Abort,
    /// Goes in .gitignore. With `untrack` git also lets go of what it has of it, which stays on the disk.
    Ignore { what: Vec<Out>, untrack: bool },
    /// Undoes that: these lines go out of .gitignore again, and these files are back in git.
    Heed { lines: Vec<String>, files: Vec<String> },
    /// All of .gitignore, see `rules::write`.
    Rules { text: Option<String>, seen: Option<String>, out: Vec<String>, back: Vec<String> },
    /// Git LFS keeps this file from the next commit on, or with `kind` every file that ends like it.
    Big { file: String, kind: bool },
    /// Undoes that: these lines go out of .gitattributes again. That one with `staged`, and these files, are staged once more.
    Small { lines: Vec<String>, files: Vec<String>, staged: bool },
}

/// How another branch comes in.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Join {
    /// Your branch only moves ahead when it has no commits of its own.
    #[default]
    Plain,
    /// Always with a commit that brings the two together.
    Commit,
    /// All of it as one new commit. The branch isn't part of the history then.
    Squash,
}

/// What becomes of what the commits changed: it stays staged, it stays in the files, or it goes.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reset {
    Soft,
    Mixed,
    Hard,
}

/// What git doesn't have to look at.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Out {
    File(String),
    Folder(String),
    /// Every file that ends in a dot and this.
    Kind(String),
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fate {
    Keep,
    /// Goes into the one before it.
    Join,
    Drop,
}

/// What becomes of a commit.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Step {
    pub id: String,
    pub how: Fate,
    /// Only for one that is kept: what it says from now on.
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Done {
    /// Takes it back.
    pub undo: Option<Act>,
    /// It stopped halfway, because both sides changed the same lines.
    pub clash: bool,
    /// The commit you were on when no branch has it, and how many there are like that.
    pub left: Option<(String, usize)>,
}

/// Git with nobody there to write in an editor. In English, because `stopped` reads what it says.
pub fn run(repo: &str, args: &[&str]) -> Res<String> {
    planned(repo, args, "true")
}

/// The same, with a line for a shell that writes what a rebase does.
fn planned(repo: &str, args: &[&str], plan: &str) -> Res<String> {
    let mut git = command("git");
    git.args(["-C", repo]).args(args);
    output(git.env("LC_ALL", "C").env("GIT_EDITOR", "true").env("GIT_SEQUENCE_EDITOR", plan).env("GIT_TERMINAL_PROMPT", "0"))
}

/// The same for many files, whatever is in their names.
pub fn on_files(repo: &str, args: &[&str], files: &[String]) -> Res<()> {
    if files.is_empty() {
        return Ok(());
    }
    let args = [&["--literal-pathspecs"], args, &["--pathspec-from-file=-", "--pathspec-file-nul"]].concat();
    feed(repo, &args, files.join("\0").as_bytes()).map(drop)
}

/// Files both sides changed.
pub fn clashing(repo: &str) -> Vec<String> {
    names(repo, &["diff", "--name-only", "--diff-filter=U", "-z"]).unwrap_or_default()
}

/// For what can stop halfway. When it does for another reason than a clash, the repo is as it was.
pub fn try_to(repo: &str, args: &[&str]) -> Res<Done> {
    ended(repo, run(repo, args))
}

pub fn ended(repo: &str, result: Res<String>) -> Res<Done> {
    match result {
        Ok(_) => Ok(Done::default()),
        Err(_) if !clashing(repo).is_empty() => Ok(Done { clash: true, ..Default::default() }),
        Err(e) if e.contains("is now empty") || e.contains("nothing to commit") => {
            stopped(repo, String::new());
            Err("Those changes are here already.".into())
        }
        Err(e) => Err(stopped(repo, e).into()),
    }
}

pub fn act(repo: &str, act: Act) -> Res<Done> {
    let mut done = do_it(repo, act, false, false)?;
    if matches!(done.undo, Some(Act::Back { .. } | Act::Rewind { .. })) {
        if let Ok(branch) = on_branch(repo) {
            done.undo = done.undo.map(|deed| Act::On { branch, deed: Box::new(deed) });
        }
    }
    Ok(done)
}

/// `sure` is for commits on the host that change, `free` leaves out the hooks that check a commit.
fn do_it(repo: &str, act: Act, sure: bool, free: bool) -> Res<Done> {
    let done = |result: Res<String>| result.map(|_| Done::default());
    let undo = |act| Ok(Done { undo: Some(act), ..Default::default() });
    match act {
        Act::Stage { files } => {
            if let Some(file) = files.iter().find(|file| file.ends_with('/')) {
                return Err(format!("{file} is a repo of its own, so its files can't be added here."));
            }
            on_files(repo, &["add", "-A"], &files).map(|_| Done::default())
        }
        Act::Unstage { files } => on_files(repo, &["reset", "-q"], &files).map(|_| Done::default()),
        Act::Discard { files } => discard(repo, &files).map(|_| Done::default()),
        Act::Hunks { file, ids, how } => hunks(repo, file, &ids.into_iter().map(|id| (id, None)).collect(), how),
        Act::Lines { file, picks, how } => hunks(repo, file, &picks.into_iter().map(|(id, lines)| (id, Some(lines))).collect(), how),
        Act::Patch { id, back } => {
            let patch = feed(repo, &["cat-file", "blob", hex(&id)?], b"")?;
            let args = ["apply", "--recount", "--whitespace=nowarn", "-", "-R"];
            feed(repo, &args[..if back { 5 } else { 4 }], &patch).map(|_| Done::default())
        }
        Act::Commit { message, amend } => commit(repo, &message, amend, sure, free),
        Act::Receive { file } => parcel::receive(repo, &file),
        Act::Bisect { good, bad } => hunt::begin(repo, &good, &bad),
        Act::Verdict { how } => hunt::say(repo, &how),
        Act::Stash { message, files } => {
            busy(&git_dirs(repo).0)?;
            if git(Some(repo), &["status", "--porcelain", "--ignore-submodules=all"])?.trim().is_empty() {
                return Err("There's nothing to stash.".into());
            }
            let args = ["stash", "push", "-q", "--include-untracked", "-m", message.trim()];
            let args = &args[..if message.trim().is_empty() { 4 } else { 6 }];
            if files.is_empty() { done(run(repo, args)) } else { on_files(repo, args, &files).map(|_| Done::default()) }
        }
        Act::Unstash { id, pop } => unstash(repo, &id, pop),
        Act::DropStash { id } => {
            let (name, message) = stash(repo, &id)?;
            run(repo, &["stash", "drop", "-q", &name])?;
            undo(Act::KeepStash { id, message })
        }
        Act::KeepStash { id, message } => done(run(repo, &["stash", "store", "-m", &message, hex(&id)?])),
        Act::Switch { name } => {
            let there = known(repo, &format!("refs/heads/{name}"))?;
            go(repo, &there, &["switch", "-q", &name])
        }
        Act::Detach { id } => go(repo, hex(&id)?, &["switch", "-q", "--detach", &id]),
        Act::Branch { name, at, switch } => {
            named(repo, &name)?;
            let there = known(repo, &at)?;
            let track = track(&name, &at);
            if switch {
                let start = if track == "--track" { at.trim_start_matches("refs/remotes/") } else { &there };
                go(repo, &there, &["switch", "-q", "-c", &name, track, start])
            } else {
                done(run(repo, &["branch", "-q", track, &name, if track == "--track" { &at } else { &there }]))
            }
        }
        Act::Rename { name, to } => {
            named(repo, &to)?;
            known(repo, &format!("refs/heads/{name}"))?;
            done(run(repo, &["branch", "-m", &name, &to]))
        }
        Act::DropRef { name } => drop_ref(repo, name),
        Act::KeepRef { name, id, upstream, set } => {
            if !name.starts_with("refs/heads/") && !name.starts_with("refs/tags/") {
                return Err(format!("{name} isn't a branch or tag."));
            }
            keep(repo, &name, &id, &upstream, &set).map(|_| Done::default())
        }
        Act::DropBranches { names } => around::drop_branches(repo, &names),
        Act::KeepBranches { all } => around::keep_branches(repo, &all),
        Act::Pulls { rebase } => sync::set_rebases(repo, rebase).map(|_| Done::default()),
        Act::Tree { path, branch, at } => around::add_tree(repo, &path, &branch, at.as_deref()),
        Act::DropTree { path } => around::drop_tree(repo, &path),
        Act::Only { folders } => around::keep_only(repo, folders.as_deref()),
        Act::Follow { name, upstream } => {
            known(repo, &format!("refs/heads/{name}"))?;
            let how = if upstream.is_empty() { "--unset-upstream".to_string() } else { format!("--set-upstream-to={upstream}") };
            done(run(repo, &["branch", "-q", &how, &name]))
        }
        Act::Merge { name, how, message } => merge(repo, &name, how, &message, free),
        Act::Rebase { name } => {
            halfway([git_dirs(repo).0])?;
            on_branch(repo)?;
            let there = known(repo, &name)?;
            only_here(repo, &["HEAD", &format!("^{there}")], "It is safer to merge.", sure)?;
            covered(repo, &there, None).map_err(String::from)?;
            let merges = git(Some(repo), &["rev-list", "-n1", "--merges", &format!("{there}..HEAD")])?;
            try_to(repo, &["rebase", "-q", if merges.trim().is_empty() { "--no-rebase-merges" } else { "--rebase-merges" }, &there])
        }
        Act::Pick { ids } => {
            halfway([git_dirs(repo).0])?;
            let mut args = vec!["cherry-pick"];
            for id in &ids {
                let parents = parents(repo, hex(id)?)?;
                if git(Some(repo), &["merge-base", "--is-ancestor", id, "HEAD"]).is_ok() {
                    return Err(if ids.len() > 1 { "Some of these commits are already in the branch you are on." } else { "This commit is already in the branch you are on." }.into());
                }
                covered(repo, id, parents.first().map(|p| &**p)).map_err(String::from)?;
                if parents.len() > 1 && args.len() == 1 {
                    args.push("-m1"); // the others don't mind
                }
            }
            args.extend(ids.iter().map(|id| &**id));
            let head = known(repo, "HEAD")?;
            let mut done = try_to(repo, &args)?;
            if !done.clash && on_branch(repo).is_ok() {
                done.undo = Some(Act::Rewind { from: known(repo, "HEAD")?, to: head, staged: false });
            }
            Ok(done)
        }
        Act::Restore { file, id, before } => restore(repo, file, &id, before),
        Act::Put { file, blob, exec } => {
            let path = inside(repo, &file)?;
            match blob {
                Some(id) => {
                    let bytes = feed(repo, &["cat-file", "blob", hex(&id)?], b"")?;
                    // A link would be followed, and another file written over.
                    if fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_symlink()) {
                        fs::remove_file(&path).map_err(text)?;
                    }
                    fs::write(&path, bytes).map_err(text)?;
                    set_runs(&path, exec)?;
                }
                None => trash::put(&path)?,
            }
            Ok(Done::default())
        }
        Act::Revert { id } => {
            halfway([git_dirs(repo).0])?;
            let parents = parents(repo, hex(&id)?)?;
            if let Some(parent) = parents.first() {
                covered(repo, parent, Some(&id)).map_err(String::from)?;
            }
            if parents.len() > 1 { try_to(repo, &["revert", "--no-edit", "-m1", &id]) } else { try_to(repo, &["revert", "--no-edit", &id]) }
        }
        Act::Reset { id, how } => {
            halfway([git_dirs(repo).0])?;
            on_branch(repo)?;
            let head = known(repo, "HEAD")?;
            if git(Some(repo), &["merge-base", "--is-ancestor", hex(&id)?, "HEAD"]).is_err() {
                return Err("This commit isn't in the branch you are on.".into());
            }
            only_here(repo, &["HEAD", &format!("^{id}")], "It is safer to revert them.", sure)?;
            if how == Reset::Hard {
                return reset_hard(repo, known(repo, &id)?, head);
            }
            run(repo, &["reset", "-q", if how == Reset::Soft { "--soft" } else { "--mixed" }, &id])?;
            undo(Act::Back { id: head, kept: None, soft: how == Reset::Soft })
        }
        Act::Return { id } => {
            halfway([git_dirs(repo).0])?;
            on_branch(repo)?;
            let (head, there) = (known(repo, "HEAD")?, known(repo, hex(&id)?)?);
            if head == there {
                return Err("You are on that commit already.".into());
            }
            only_here(repo, &["HEAD", &format!("^{there}")], "Make a branch at that commit instead.", sure)?;
            step_to(repo, &there)?;
            undo(Act::Rewind { from: there, to: head, staged: false })
        }
        Act::On { branch, deed } => {
            if on_branch(repo)? != branch {
                return Err(format!("You are on another branch now. Go back to {branch} first."));
            }
            do_it(repo, *deed, sure, free)
        }
        Act::Back { id, kept, soft } => {
            if git(Some(repo), &["merge-base", "--is-ancestor", "HEAD", hex(&id)?]).is_err() {
                return Err("There are new commits here since then.".into());
            }
            if let Some(kept) = kept {
                step_to(repo, &id)?;
                // In the list first, so it is still there when it can't come back by itself.
                run(repo, &["stash", "store", "-m", "Before the reset", hex(&kept)?])?;
                return unstash(repo, &kept, true);
            }
            done(run(repo, &["reset", "-q", if soft { "--soft" } else { "--mixed" }, &id]))
        }
        Act::Rewrite { steps } => rewrite(repo, &steps, sure, None),
        Act::Into { id } => into(repo, hex(&id)?, sure, free),
        Act::Rewind { from, to, staged } => {
            halfway([git_dirs(repo).0])?;
            on_branch(repo)?;
            if known(repo, "HEAD")? != from {
                return Err("There are new commits here since then.".into());
            }
            let to = known(repo, &to)?;
            if staged {
                run(repo, &["reset", "-q", "--soft", &to])?;
            } else {
                step_to(repo, &to)?;
            }
            Ok(Done::default())
        }
        Act::Anyway { deed } => do_it(repo, *deed, true, free),
        Act::Unchecked { deed } => do_it(repo, *deed, sure, true),
        Act::Tag { name, at, message } => {
            named(repo, &name)?;
            let at = known(repo, &at)?;
            let message = message.trim();
            // With -a git leaves out the signature, see `sign::settings`.
            done(if message.is_empty() { run(repo, &["tag", "--no-sign", &name, &at]) } else { run(repo, &["tag", "-m", message, &name, &at]) })
        }
        Act::Remote { name, to, url } => remote(repo, &name, to.trim(), url.trim()),
        Act::DropRemote { name } => {
            is_remote(repo, &name)?;
            done(run(repo, &["remote", "remove", &name]))
        }
        Act::Take { file, side } => clash::take(repo, &file, &side).map(|_| Done::default()),
        Act::Settle { file, picks, seen } => clash::settle(repo, &file, &picks, &seen).map(|_| Done::default()),
        Act::Resolve { files } => clash::resolve(repo, &files).map(|_| Done::default()),
        Act::Continue => clash::go_on(repo, free),
        Act::Abort => clash::abort(repo).map(|_| Done::default()),
        Act::Ignore { what, untrack } => ignore(repo, &what, untrack),
        Act::Heed { lines, files } => heed(repo, &lines, &files).map(|_| Done::default()),
        Act::Rules { text, seen, out, back } => rules::write(repo, text, seen, out, &back),
        Act::Big { file, kind } => lfs::track(repo, &file, kind).map(|undo| Done { undo: Some(undo), ..Default::default() }),
        small @ Act::Small { .. } => lfs::untrack(repo, &small).map(|_| Done::default()),
    }
}

/// The commit behind a name, which has to be there.
pub fn known(repo: &str, name: &str) -> Res<String> {
    let missing = |_| format!("{} isn't there any more.", name.trim_start_matches("refs/heads/").trim_start_matches("refs/remotes/"));
    git(Some(repo), &["rev-parse", "-q", "--verify", "--end-of-options", &format!("{name}^{{commit}}")]).map(|id| id.trim().into()).map_err(missing)
}

/// What is set for a branch, but not the one it follows. Git forgets it with the branch.
pub fn settings(repo: &str, branch: &str) -> Vec<(String, String)> {
    let all = git(Some(repo), &["config", "--local", "-z", "--get-regexp", r"^branch\."]).unwrap_or_default();
    let own = |entry: &str| {
        let (key, value) = entry.split_once('\n')?;
        let key = key.strip_prefix(&format!("branch.{branch}."))?;
        (!key.contains('.') && !["remote", "merge"].contains(&key)).then(|| (key.into(), value.into()))
    };
    all.split('\0').filter_map(own).collect()
}

/// A branch or tag as it was, by its full name.
pub fn keep(repo: &str, name: &str, id: &str, upstream: &str, set: &[(String, String)]) -> Res<()> {
    // The zeros make git refuse when there is one with that name again.
    run(repo, &["update-ref", name, hex(id)?, &"0".repeat(id.len())])?;
    for (key, value) in set {
        run(repo, &["config", "--add", &format!("{}.{key}", name.replacen("refs/heads/", "branch.", 1)), value])?;
    }
    let Some(branch) = name.strip_prefix("refs/heads/").filter(|_| !upstream.is_empty()) else { return Ok(()) };
    if known(repo, &format!("refs/remotes/{upstream}")).is_ok() || known(repo, &format!("refs/heads/{upstream}")).is_ok() {
        return run(repo, &["branch", "-q", &format!("--set-upstream-to={upstream}"), branch]).map(drop);
    }
    // Its branch on the host is gone, and git only follows what is there.
    let Some((remote, there)) = upstream.split_once('/') else { return Ok(()) };
    run(repo, &["config", &format!("branch.{branch}.remote"), remote])?;
    run(repo, &["config", &format!("branch.{branch}.merge"), &format!("refs/heads/{there}")]).map(drop)
}

/// Whether a new branch follows the one it starts from: only one of a remote with the same name.
pub fn track(name: &str, at: &str) -> &'static str {
    let same = at.strip_prefix("refs/remotes/").and_then(|far| far.split_once('/')).is_some_and(|(_, far)| far == name);
    if same { "--track" } else { "--no-track" }
}

pub fn named(repo: &str, name: &str) -> Res<()> {
    let fine = !name.starts_with('-') && name != "HEAD" && git(Some(repo), &["check-ref-format", &format!("refs/heads/{name}")]).is_ok();
    if fine { Ok(()) } else { Err(format!("{name} can't be a name in git. Leave out spaces and signs like ~ ^ : ? * [ and two dots.")) }
}

fn parents(repo: &str, id: &str) -> Res<Vec<String>> {
    let line = git(Some(repo), &["rev-list", "--no-walk", "--parents", id])?;
    Ok(line.split_whitespace().skip(1).map(Into::into).collect())
}

/// Goes to another commit. What you changed comes along, and git refuses when that can't be.
fn go(repo: &str, there: &str, args: &[&str]) -> Res<Done> {
    halfway([git_dirs(repo).0])?;
    let mut done = Done::default();
    if has_commit(repo) {
        // Only the commit you are on knows these.
        let left = git(Some(repo), &["rev-list", "HEAD", "--not", "--branches", "--remotes", "--tags", there])?;
        done.left = left.lines().next().map(|head| (head.into(), left.lines().count()));
        covered(repo, there, None).map_err(String::from)?;
    }
    run(repo, args).map(|_| done).map_err(|e| around::taken_there(&e, args[args.len() - 1]).unwrap_or_else(|| stopped(repo, e).into()))
}

/// Fails when a file has the name of a folder this one was in. Git would take that away without a word.
fn free(repo: &str, file: &str) -> Res<()> {
    let other = sync::taken(repo, file).filter(|path| *path != file);
    other.map_or(Ok(()), |other| Err(format!("{file} was in a folder, and {other} is a file now. Give that another name first, then try again.")))
}

fn discard(repo: &str, files: &[String]) -> Res<()> {
    let wanted: HashSet<&String> = files.iter().collect();
    let items: Vec<Item> = read(repo)?.changed.into_iter().filter(|item| wanted.contains(&item.path)).collect();
    if let Some(item) = items.iter().find(|item| item.repo) {
        return Err(format!("{} is a repo of its own. Discard its changes there.", item.path));
    }
    items.iter().filter(|item| item.kind != "?").try_for_each(|item| free(repo, &item.path))?;
    let mut back = Vec::new();
    let mut failed = Ok(());
    for item in items {
        let path = inside(repo, &item.path)?;
        if fs::symlink_metadata(&path).is_ok() {
            if let Err(e) = trash::put(&path) {
                failed = Err(format!("Can't move {} to the trash: {e}. It stays as it is.", item.path));
                break;
            }
        }
        if item.kind != "?" {
            back.push(item.path);
        }
    }
    on_files(repo, &["restore", "--worktree"], &back)?;
    failed
}

/// The files are as in that commit after this. What was in no commit goes to the trash, and the undo has it too.
fn reset_hard(repo: &str, id: String, head: String) -> Res<Done> {
    let work = read(repo)?;
    if !work.clash.is_empty() {
        return Err(tag("marks", "Some files still clash. Choose what stays in them first."));
    }
    // One with a new name can be there under the old name again.
    let mine: BTreeSet<String> = work.staged.into_iter().chain(work.changed).filter(|item| item.kind != "?" && !item.repo).flat_map(|item| item.from.into_iter().chain([item.path])).collect();
    covered(repo, &id, None).map_err(String::from)?;
    // Git writes over these without a word.
    let new = names(repo, &["diff", "--name-only", "-z", "--no-renames", "--diff-filter=A", "HEAD", &id])?;
    let in_the_way: Vec<String> = new.into_iter().filter(|file| !mine.contains(file) && taken(repo, file).is_some()).collect();
    if !in_the_way.is_empty() {
        return Err(sync::Stopped::Dirty(in_the_way).into());
    }
    let kept = if mine.is_empty() { String::new() } else { run(repo, &["stash", "create"])?.trim().to_string() };
    let mut gone = Vec::new();
    let mut go = || {
        for file in &mine {
            let path = inside(repo, file)?;
            if fs::symlink_metadata(&path).is_ok() {
                trash::put(&path).map_err(|e| format!("Can't move {file} to the trash: {e}. Nothing was reset."))?;
                gone.push(file.clone());
            }
        }
        run(repo, &["-c", "submodule.recurse=false", "reset", "-q", "--hard", &id])
    };
    if let Err(e) = go() {
        on_files(repo, &["restore", "--worktree", &format!("--source={kept}")], &gone)?;
        return Err(e);
    }
    let undo = if kept.is_empty() { Act::Rewind { from: id, to: head, staged: false } } else { Act::Back { id: head, kept: Some(kept), soft: false } };
    Ok(Done { undo: Some(undo), ..Default::default() })
}

/// Whether it is a program. Windows keeps that nowhere.
#[cfg(unix)]
fn runs(meta: &fs::Metadata) -> bool {
    std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o100 != 0
}
#[cfg(not(unix))]
fn runs(_: &fs::Metadata) -> bool {
    false
}

#[cfg(unix)]
fn set_runs(path: &Path, on: bool) -> Res<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut now = fs::metadata(path).map_err(text)?.permissions();
    let mode = now.mode();
    now.set_mode(if on { mode | (mode & 0o444) >> 2 } else { mode & !0o111 });
    fs::set_permissions(path, now).map_err(text)
}
#[cfg(not(unix))]
fn set_runs(_: &Path, _: bool) -> Res<()> {
    Ok(())
}

fn restore(repo: &str, file: String, id: &str, before: bool) -> Res<Done> {
    let path = inside(repo, &file)?;
    let from = format!("{}{}", hex(id)?, if before { "^" } else { "" });
    let blob = |from: &str| git(Some(repo), &["rev-parse", "-q", "--verify", "--end-of-options", &format!("{from}:{file}")]).ok();
    if blob(&from).is_none() {
        return Err(if before { "This file wasn't there before that commit." } else { "This file isn't there any more in that commit." }.into());
    }
    free(repo, &file)?;
    let mut undo = Some(Act::Put { file: file.clone(), blob: None, exec: false });
    if let Ok(meta) = fs::symlink_metadata(&path) {
        let id = |args: &[&str], input: &[u8]| feed(repo, &[&["hash-object"], args].concat(), input).map(|id| String::from_utf8_lossy(&id).trim().to_string());
        undo = if meta.is_file() { Some(Act::Put { file: file.clone(), blob: Some(id(&["-w", "--stdin"], &on_disk(&path)?)?), exec: runs(&meta) }) } else { None };
        // Only the disk has it like this.
        if meta.is_dir() || blob("HEAD").map(|id| id.trim().to_string()) != id(&["--", &file], b"").ok() {
            trash::put(&path).map_err(|e| format!("Can't move {file} to the trash: {e}. It stays as it is."))?;
        }
    }
    run(repo, &["--literal-pathspecs", "restore", &format!("--source={from}"), "--worktree", "--", &file])?;
    Ok(Done { undo, ..Default::default() })
}

fn ignore(repo: &str, what: &[Out], untrack: bool) -> Res<Done> {
    let (mut lines, mut known) = (Vec::new(), Vec::new());
    for out in what {
        let (line, files) = match out {
            Out::Kind(end) if !end.is_empty() && end.chars().all(|c| c.is_alphanumeric() || "-_".contains(c)) => (format!("*.{end}"), format!(":(top,glob)**/*.{end}")),
            Out::Kind(end) => return Err(format!("{end} isn't the end of a file name.")),
            Out::File(path) | Out::Folder(path) => {
                inside(repo, path.trim_end_matches('/'))?;
                (begin::rule(path) + if matches!(out, Out::Folder(_)) { "/" } else { "" }, format!(":(top,literal){path}"))
            }
        };
        if line.contains(['\n', '\r']) {
            return Err("A name with a line break in it can't be in .gitignore.".into());
        }
        lines.push(line);
        known.push(files);
    }
    let file = Path::new(repo).join(".gitignore");
    let before = if file.exists() { fs::read(&file).map_err(text)? } else { vec![] };
    // A new one that is only staged would still go in the next commit, so that goes either way.
    let list: &[&str] = if untrack { &["ls-files", "-z", "--"] } else { &["diff", "--cached", "--name-only", "--no-renames", "--diff-filter=A", "-z", "--"] };
    let files = names(repo, &[list, &known.iter().map(|k| &**k).collect::<Vec<_>>()].concat())?;
    on_files(repo, if untrack { &["rm", "-q", "--cached"] } else { &["reset", "-q"] }, &files)?;
    let end = if before.windows(2).any(|two| two == b"\r\n") { "\r\n" } else { "\n" };
    let open = if before.is_empty() || before.ends_with(b"\n") { "" } else { end };
    let all = [&before, open.as_bytes(), (lines.join(end) + end).as_bytes()].concat();
    fs::write(&file, all).map_err(|e| {
        let _ = on_files(repo, &["reset", "-q"], &files);
        format!("Can't write .gitignore: {e}")
    })?;
    Ok(Done { undo: Some(Act::Heed { lines, files }), ..Default::default() })
}

fn heed(repo: &str, lines: &[String], files: &[String]) -> Res<()> {
    strike(&Path::new(repo).join(".gitignore"), lines)?;
    put_back(repo, files)
}

/// Git has these again, which were taken out of it.
pub fn put_back(repo: &str, files: &[String]) -> Res<()> {
    if files.is_empty() {
        return Ok(());
    }
    on_files(repo, &["reset", "-q"], files)?;
    // No commit had these, so they were staged as new ones.
    let new: HashSet<String> = names(repo, &["ls-files", "-o", "--exclude-standard", "-z"])?.into_iter().collect();
    on_files(repo, &["add"], &files.iter().filter(|file| new.contains(*file)).cloned().collect::<Vec<_>>())
}

/// Takes these lines out of a file again, and the file too when nothing else is in it.
pub fn strike(file: &Path, lines: &[String]) -> Res<()> {
    let all = fs::read(file).map_err(text)?;
    let mut rows: Vec<&[u8]> = all.split_inclusive(|b| *b == b'\n').collect();
    for line in lines {
        if let Some(at) = rows.iter().rposition(|row| row.trim_ascii_end() == line.as_bytes()) {
            rows.remove(at);
        }
    }
    if rows.is_empty() { fs::remove_file(file) } else { fs::write(file, rows.concat()) }.map_err(text)
}

/// A hunk with only some of its changes, for the side that has the old lines or, with `back`, the one that has the new ones.
/// `delta` is how many lines the hunks before it add there. It also gives how many this one adds.
fn some(raw: &[u8], lines: Option<&[usize]>, back: bool, delta: i64) -> Res<(Vec<u8>, i64)> {
    let end = raw.iter().position(|b| *b == b'\n').map_or(raw.len(), |at| at + 1);
    let whole = hunk(raw).ok_or("Git wrote a change PushAs can't read.")?;
    let (mut body, mut adds, mut kept) = (Vec::new(), 0, true);
    let mut open = false; // a line without a line break that both sides have
    for (at, line) in raw[end..].split_inclusive(|b| *b == b'\n').enumerate() {
        let sign = line[0];
        let chosen = lines.is_none_or(|lines| lines.contains(&at));
        let same = !chosen && matches!((sign, back), (b'+', true) | (b'-', false));
        if sign != b'\\' {
            kept = chosen || same || sign == b' ';
        }
        if !kept {
            continue;
        }
        if open {
            return Err("The last line of this file has no line break, so these can't go one by one. Choose the lines around it too.".into());
        }
        match sign {
            b'\\' => open = body.iter().rposition(|b| *b == b'\n').is_some_and(|last| body[..last].iter().rposition(|b| *b == b'\n').map_or(body[0], |before| body[before + 1]) == b' '),
            b'+' if !same => adds += 1,
            b'-' if !same => adds -= 1,
            _ => {}
        }
        body.push(if same { b' ' } else { sign });
        body.extend_from_slice(&line[1..]);
    }
    // Git looks for the place around this line, and in a file that repeats itself the nearest one can be the wrong one.
    let (old, new) = (i64::from(whole.old), i64::from(whole.new));
    let (old, new) = if back { ((new - delta).max(0), new) } else { (old, (old + delta).max(0)) };
    Ok(([format!("@@ -{old} +{new} @@\n").as_bytes(), &body].concat(), adds))
}

fn hunks(repo: &str, file: String, picks: &BTreeMap<String, Option<Vec<usize>>>, how: How) -> Res<Done> {
    let whole = patch(repo, &Of { file, from: None, staged: how == How::Unstage, new: false, commit: None, base: None, blind: false })?;
    let (head, all) = cut(&whole);
    let chosen: Vec<_> = all.into_iter().filter_map(|raw| Some((raw, picks.get(&id_of(raw))?))).collect();
    if chosen.is_empty() || chosen.len() != picks.len() {
        return Err("This file changed in the meantime. Look at it again, then choose.".into());
    }
    let (mut parts, mut delta) = (head.to_vec(), 0);
    for (raw, lines) in chosen {
        let (part, adds) = some(raw, lines.as_deref(), how != How::Stage, delta)?;
        parts.extend(part);
        delta += adds;
    }
    let some = parts;
    let args: &[&str] = match how {
        How::Stage => &["--cached"],
        How::Unstage => &["--cached", "-R"],
        How::Discard => &["-R"],
    };
    let undo = if how == How::Discard {
        let id = feed(repo, &["hash-object", "-w", "--stdin"], &some)?;
        Some(Act::Patch { id: String::from_utf8_lossy(&id).trim().into(), back: false })
    } else {
        None
    };
    feed(repo, &[&["apply", "--recount", "--whitespace=nowarn"], args, &["-"]].concat(), &some)?;
    Ok(Done { undo, ..Default::default() })
}

fn commit(repo: &str, message: &str, amend: bool, sure: bool, free: bool) -> Res<Done> {
    if message.trim().is_empty() {
        return Err("Write what this commit does first.".into());
    }
    if !clashing(repo).is_empty() {
        return Err(tag("halfway", "Some files still clash. Choose what stays in them first."));
    }
    if amend {
        whole(repo, &known(repo, "HEAD")?)?;
        only_here(repo, &["-n1", "HEAD"], "It is safer to make a new commit.", sure)?;
    }
    let args = [&["commit", "-q", "-F", "-"][..], if amend { &["--amend"] } else { &[] }, unchecked(free)].concat();
    feed(repo, &args, message.trim().as_bytes()).map(|_| Done::default()).map_err(refused)
}

/// What leaves out the hooks that can say no.
pub fn unchecked(free: bool) -> &'static [&'static str] {
    if free { &["--no-verify"] } else { &[] }
}

/// How every message in a repo should begin, from `commit.template`.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Template {
    pub text: String,
    /// What it tells the one who writes. Git leaves that out of the commit.
    pub hint: String,
}

pub fn template(repo: &str) -> Template {
    let get = |args: &[&str]| git(Some(repo), args).map(|said| said.trim_end_matches('\n').to_string()).ok().filter(|said| !said.is_empty());
    let Some(file) = get(&["config", "--path", "commit.template"]) else { return Template::default() };
    let Ok(said) = fs::read(Path::new(repo).join(file)) else { return Template::default() };
    let sign = get(&["config", "core.commentString"]).or_else(|| get(&["config", "core.commentChar"])).filter(|sign| sign != "auto").unwrap_or("#".into());
    let said = String::from_utf8_lossy(&said).replace("\r\n", "\n");
    let (hint, text): (Vec<_>, Vec<_>) = said.lines().partition(|line| line.starts_with(&sign));
    let hint: Vec<_> = hint.iter().map(|line| line.trim_start_matches(&sign).trim()).collect();
    Template { text: text.join("\n").trim_matches('\n').into(), hint: hint.join("\n").trim().into() }
}

/// Why git made no commit. What a hook says is all there is to go by, so it stays whole.
pub fn refused(e: String) -> String {
    let said = plain(e.trim_start_matches("git failed: "));
    if ["empty ident name", "tell me who you are", "no email was given"].iter().any(|words| said.contains(words)) {
        return "Choose an account for this repo first.".into();
    }
    if let Some(why) = said.contains("gpg failed").then(|| sign::why(&said)).flatten() {
        return why;
    }
    if said.contains("gpg failed") || said.contains("Couldn't load public key") || said.contains("failed to write commit object") {
        return tag("sign", format!("Your git signs commits, and that didn't work:\n{said}"));
    }
    if said.lines().any(|line| ["fatal: ", "error: "].iter().any(|start| line.starts_with(start))) {
        return format!("git failed: {said}");
    }
    let lines: Vec<&str> = said.lines().collect();
    tag("check", format!("A check of this repo stopped the commit:\n{}", lines[lines.len().saturating_sub(14)..].join("\n")))
}

/// Without the colors programs write for a terminal.
fn plain(said: &str) -> String {
    let mut parts = said.split("\u{1b}[");
    let first = parts.next().unwrap_or_default().to_string();
    parts.fold(first, |all, part| all + part.trim_start_matches(|c: char| c.is_ascii_digit() || c == ';').get(1..).unwrap_or_default())
}

/// The name of a stash now, and its message. Others can have moved it down the list.
fn stash(repo: &str, id: &str) -> Res<(String, String)> {
    let all = git(Some(repo), &["stash", "list", "--format=%H %gs"])?;
    let found = all.lines().enumerate().find_map(|(n, line)| Some((format!("stash@{{{n}}}"), line.strip_prefix(id)?.trim().to_string())));
    found.filter(|_| id.len() >= 40).ok_or("This stash isn't there any more.".into())
}

fn unstash(repo: &str, id: &str, pop: bool) -> Res<Done> {
    busy(&git_dirs(repo).0)?;
    let (name, _) = stash(repo, id)?;
    let parents = parents(repo, id)?;
    // Git would stop halfway for these, with the rest already in your files.
    let new = parents.get(2).map(|new| names(repo, &["ls-tree", "-r", "--name-only", "-z", new])).transpose()?.unwrap_or_default();
    let in_the_way: Vec<String> = new.iter().filter(|file| taken(repo, file).is_some()).cloned().collect();
    if !in_the_way.is_empty() {
        return Err(tag("dirty", format!("{} would be written over, and what you changed isn't in a commit yet. Commit or stash it first, then try again.", sync::list(&in_the_way))));
    }
    covered(repo, id, parents.first().map(|p| &**p)).map_err(String::from)?;
    let clean = git(Some(repo), &["status", "--porcelain", "--untracked-files=no", "--ignore-submodules=all"])?.trim().is_empty();
    let apply = |args: &[&str]| run(repo, &[&["stash", "apply", "-q"], args, &[&*name]].concat());
    let mut done = apply(&["--index"]);
    if done.is_err() && clashing(repo).is_empty() {
        done = apply(&[]); // what was staged can't be staged again, but the changes can come back
    }
    match done {
        Ok(_) if pop => run(repo, &["stash", "drop", "-q", &name]).map(|_| Done::default()),
        Ok(_) => Ok(Done::default()),
        Err(_) if !clashing(repo).is_empty() => {
            // Only then taking it back leaves nothing of yours behind.
            if clean {
                fs::write(clash::marker(repo), id).map_err(text)?;
            }
            Ok(Done { clash: true, ..Default::default() })
        }
        Err(e) => Err(stopped(repo, e).into()),
    }
}

fn drop_ref(repo: &str, name: String) -> Res<Done> {
    let id = git(Some(repo), &["rev-parse", "-q", "--verify", "--end-of-options", &name]).map_err(|_| format!("{name} isn't there any more."))?;
    let (mut upstream, mut set) = (String::new(), vec![]);
    if let Some(branch) = name.strip_prefix("refs/heads/") {
        set = settings(repo, branch);
        upstream = git(Some(repo), &["for-each-ref", "--format=%(upstream:short)", &name])?.trim().into();
        run(repo, &["branch", "-q", "-D", "--", branch])?;
    } else if let Some(tag) = name.strip_prefix("refs/tags/") {
        run(repo, &["tag", "-d", "--", tag])?;
    } else {
        return Err(format!("{name} isn't a branch or tag."));
    }
    Ok(Done { undo: Some(Act::KeepRef { name, id: id.trim().into(), upstream, set }), ..Default::default() })
}

/// What a merge would bring.
#[derive(Debug, Serialize)]
pub struct Coming {
    /// How many commits you have that the other one doesn't. With none a merge can just move ahead.
    pub own: usize,
    /// How many come.
    pub count: usize,
    /// Your git makes a merge commit every time.
    pub always: bool,
    /// The first ones of them, old to new.
    pub commits: Vec<Came>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Came {
    pub subject: String,
    pub body: String,
    pub name: String,
    pub email: String,
}

const COMING: usize = 100;

pub fn coming(repo: &str, name: &str) -> Res<Coming> {
    let there = known(repo, name)?;
    let (own, count) = apart(repo, "HEAD", &there)?;
    if count == 0 {
        return Err(HERE.into());
    }
    let all = git(Some(repo), &["log", "--reverse", "--no-merges", "--no-show-signature", "--format=%s%x1f%b%x1f%an%x1f%ae%x1e", &format!("HEAD..{there}")])?;
    let read = |entry: &str| {
        let mut parts = entry.trim_start().split('\u{1f}').map(|part| part.trim().to_string());
        Some(Came { subject: parts.next().filter(|subject| !subject.is_empty())?, body: parts.next()?, name: parts.next()?, email: parts.next()?.to_lowercase() })
    };
    let always = git(Some(repo), &["config", "--type=bool", "merge.ff"]).is_ok_and(|ff| ff.trim() == "false");
    Ok(Coming { own, count, always, commits: all.split('\u{1e}').filter_map(read).take(COMING).collect() })
}

const HERE: &str = "Everything in that branch is here already.";

fn merge(repo: &str, name: &str, how: Join, message: &str, free: bool) -> Res<Done> {
    halfway([git_dirs(repo).0])?;
    let branch = on_branch(repo)?;
    let there = known(repo, name)?;
    if apart(repo, "HEAD", &there)?.1 == 0 {
        return Err(HERE.into());
    }
    let head = known(repo, "HEAD")?;
    let base = git(Some(repo), &["merge-base", "HEAD", &there]).ok();
    covered(repo, &there, base.as_deref().map(str::trim)).map_err(String::from)?;
    let from = match name.strip_prefix("refs/remotes/") {
        Some(name) => format!("remote-tracking branch '{name}'"),
        None => format!("branch '{}'", name.trim_start_matches("refs/heads/")),
    };
    let into = if ["main", "master"].contains(&&*branch) { String::new() } else { format!(" into {branch}") };
    let mut done = if how == Join::Squash {
        squash(repo, &there, name, message, free)?
    } else {
        let said = format!("Merge {from}{into}");
        let args = [&["merge", "-q", "--no-edit"][..], unchecked(free), &[if how == Join::Commit { "--no-ff" } else { "--ff" }, "-m", &said, &there]].concat();
        ended(repo, run(repo, &args)).map_err(|e| match e.split_once("Not committing merge") {
            Some((said, _)) => refused(said.trim_end_matches("error: ").into()),
            None => e,
        })?
    };
    if !done.clash {
        done.undo = Some(Act::Rewind { from: known(repo, "HEAD")?, to: head, staged: false });
    }
    Ok(done)
}

fn squash(repo: &str, there: &str, name: &str, message: &str, free: bool) -> Res<Done> {
    if message.trim().is_empty() {
        return Err("Write what this commit does first.".into());
    }
    let staged = || names(repo, &["diff", "--cached", "--name-only", "-z"]);
    // They would all go in that one commit.
    let mine = staged()?;
    if !mine.is_empty() {
        return Err(sync::Stopped::Dirty(mine).into());
    }
    let done = try_to(repo, &["merge", "-q", "--squash", "--ff", there])?;
    if done.clash {
        clash::squashing(repo, name, message.trim())?;
        return Ok(done);
    }
    let made = if staged()?.is_empty() { Err("Those changes are here already.".into()) } else { commit(repo, message, false, false, free) };
    made.inspect_err(|_| drop(run(repo, &["reset", "-q", "--merge"])))
}

pub fn is_remote(repo: &str, name: &str) -> Res<()> {
    if git(Some(repo), &["remote"])?.lines().any(|remote| remote == name) { Ok(()) } else { Err(format!("This repo has no remote named {name}.")) }
}

fn remote(repo: &str, name: &str, to: &str, url: &str) -> Res<Done> {
    if named(repo, to).is_err() || to.contains('/') {
        return Err(format!("{to} can't be the name of a remote."));
    }
    // Git runs what follows ext::, and an option would be one.
    if url.is_empty() || url.starts_with('-') || url.contains("::") {
        return Err("That isn't the link of a repo.".into());
    }
    if name.is_empty() {
        return run(repo, &["remote", "add", to, url]).map(|_| Done::default());
    }
    is_remote(repo, name)?;
    if name != to {
        run(repo, &["remote", "rename", name, to])?;
    }
    // The list shows it without a password in it. Left as it was, it stays as it is.
    if remotes(repo)?.iter().any(|(known, shown)| known == to && shown != url) {
        run(repo, &["remote", "set-url", to, url])?;
    }
    Ok(Done::default())
}

/// The remotes and their links, without the password some have in them.
fn remotes(repo: &str) -> Res<Vec<(String, String)>> {
    let urls = git(Some(repo), &["config", "-z", "--get-regexp", r"^remote\..*\.url$"]).unwrap_or_default();
    let url = |name: &str| urls.split('\0').filter_map(|entry| entry.split_once('\n')).find(|(key, _)| *key == format!("remote.{name}.url")).map_or("", |(_, url)| url);
    let shown = |url: &str| match url.split_once("://") {
        Some((scheme, rest)) if scheme.starts_with("http") && parse_remote(url).is_some() => {
            let host = rest.split('/').next().unwrap_or_default();
            format!("{scheme}://{}{}", host.rsplit('@').next().unwrap_or_default(), &rest[host.len()..])
        }
        _ => url.to_string(),
    };
    Ok(git(Some(repo), &["remote"])?.lines().map(|name| (name.to_string(), shown(url(name)))).collect())
}

// ---- Tidying up commits

/// A commit as it can still change.
#[derive(Debug, Serialize)]
pub struct Draft {
    pub id: String,
    pub subject: String,
    pub body: String,
    pub name: String,
    pub email: String,
    /// When it was written, in seconds.
    pub at: u64,
    /// It is on a host.
    pub pushed: bool,
    /// The very first one, which has to stay that.
    pub root: bool,
    /// It changed a file that has changes now too: one that is staged, or any without those.
    pub near: bool,
}

struct Old {
    id: String,
    tree: String,
    parents: Vec<String>,
    name: String,
    email: String,
    /// Seconds and the time zone, as git writes them.
    date: String,
    message: String,
}

/// The last commits of the branch you are on, new to old, until two lines come together.
fn last(repo: &str, many: usize) -> Res<Vec<Old>> {
    let format = "--format=%H%x1f%T%x1f%P%x1f%an%x1f%ae%x1f%ad%x1f%B%x1e";
    let all = git(Some(repo), &["log", &format!("-n{many}"), "--no-show-signature", "--no-color", "--date=raw", format, "HEAD"])?;
    let read = |entry: &str| {
        let mut parts = entry.trim_start().splitn(7, '\u{1f}').map(String::from);
        let mut next = || parts.next();
        let (id, tree, parents) = (next()?, next()?, next()?.split_whitespace().map(Into::into).collect());
        Some(Old { id, tree, parents, name: next()?, email: next()?, date: next()?, message: next()?.trim_end().into() })
    };
    Ok(all.split('\u{1e}').filter_map(read).take_while(|old| old.parents.len() < 2).collect())
}

/// How many commits you can tidy up at a time, and how many of them can be on the host.
const DRAFTS: usize = 200;
const PUSHED: usize = 20;

pub fn drafts(repo: &str) -> Res<Vec<Draft>> {
    if !has_commit(repo) {
        return Ok(vec![]);
    }
    let mine = sync::noted(repo);
    let args = [&["rev-list", "--ignore-missing", "HEAD", "--not", "--remotes"][..], &mine.iter().map(|id| &**id).collect::<Vec<_>>()].concat();
    let loose = git(Some(repo), &args)?;
    let loose: HashSet<&str> = loose.lines().collect();
    let touched = |args: &[&str]| names(repo, &[&["diff", "--name-only", "--no-renames", "--ignore-submodules=all", "-z"], args].concat());
    let files = touched(&["--cached"]).and_then(|staged| if staged.is_empty() { touched(&[]) } else { Ok(staged) })?;
    let olds = last(repo, DRAFTS)?;
    // Not further back, or git goes through all there is.
    let end = olds.last().and_then(|old| old.parents.first()).map_or("--".into(), |id| format!("^{id}"));
    let near = if files.is_empty() || files.len() > 200 {
        String::new()
    } else {
        let args = ["--literal-pathspecs", "log", "--no-show-signature", "--format=%H", "HEAD", &end, "--"];
        git(Some(repo), &[&args[..if end == "--" { 6 } else { 7 }], &files.iter().map(|file| &**file).collect::<Vec<_>>()].concat())?
    };
    let near: HashSet<&str> = near.lines().collect();
    let all = olds.into_iter().map(|old| {
        let (subject, body) = old.message.split_once("\n\n").unwrap_or((&old.message, ""));
        Draft {
            subject: subject.replace('\n', " "),
            body: body.trim().into(),
            at: old.date.split(' ').next().and_then(|at| at.parse().ok()).unwrap_or(0),
            pushed: !loose.contains(&*old.id),
            near: near.contains(&*old.id),
            root: old.parents.is_empty(),
            id: old.id,
            name: old.name,
            email: old.email,
        }
    });
    let mut pushed = 0;
    Ok(all.take_while(|draft| { pushed += usize::from(draft.pushed); pushed <= PUSHED }).collect())
}

/// What a rebase that rewrites reads, in the folder of git. It has to stay until the last conflict is settled.
pub fn notes(repo: &str) -> PathBuf {
    git_dirs(repo).0.join("pushas-rewrite")
}

/// Makes one commit of all since `at`, with the message in the file $1 and the author of $2. Not when nothing came since.
const JOIN: &str = r#"here=$(dirname "$0") && at=$(cat "$here/at") && [ -n "$at" ] || exit 1
[ "$(git rev-parse HEAD)" = "$at" ] && exit 0
who() { git log -1 --no-show-signature --format="$1" "$2"; }
git reset -q --soft "$at" && git commit -q --no-verify --allow-empty --cleanup=whitespace -F "$here/$1" --author="$(who '%an <%ae>' "$2")" --date="$(who %aI "$2")"
"#;

/// Moves the branch to a commit. What you changed stays, and git refuses when that can't be.
fn step_to(repo: &str, to: &str) -> Res<()> {
    let tree = |id: &str| git(Some(repo), &["rev-parse", &format!("{id}^{{tree}}")]);
    // With the same files there is nothing to do in them, and what is staged stays that too.
    let how = if tree("HEAD")? == tree(to)? { "--soft" } else { "--keep" };
    if how == "--keep" {
        covered(repo, to, None).map_err(String::from)?;
        // Git forgets what is staged on the way. That is only somewhere else when the file is still like that.
        let list = |more: &[&str]| names(repo, &[&["diff", "--name-only", "-z", "--no-renames", "--ignore-submodules=all"], more].concat());
        let changed: HashSet<String> = list(&[])?.into_iter().collect();
        let both: Vec<String> = list(&["--cached"])?.into_iter().filter(|file| changed.contains(file)).collect();
        if !both.is_empty() {
            return Err(sync::Stopped::Dirty(both).into());
        }
    }
    run(repo, &["reset", "-q", how, to]).map(drop).map_err(|e| if e.contains("not uptodate") { sync::Stopped::Dirty(vec![]).into() } else { e })
}

/// Holds the commit an `Into` began at, so taking it back halfway gives what was staged back too.
const BEFORE: &str = "before";

/// After a rewrite was taken back: what an `Into` made a commit of is staged again.
pub fn unmade(repo: &str, before: &str) -> Res<()> {
    run(repo, &["reset", "-q", "--soft", hex(before.trim())?]).map(drop)
}

pub fn before(repo: &str) -> Option<String> {
    fs::read_to_string(notes(repo).join(BEFORE)).ok().filter(|_| noted(repo))
}

/// Whether the rebase that goes on is the one the notes are for. They can stay behind when it was ended in a terminal.
pub fn noted(repo: &str) -> bool {
    let read = |file: PathBuf| fs::read_to_string(file).ok().map(|id| id.trim().to_string());
    let began = read(notes(repo).join("from"));
    began.is_some() && began == read(git_dirs(repo).0.join("rebase-merge/orig-head"))
}

/// Fails for the oldest commit of a clone that only has the newest. A new version of it would have nothing before it.
fn whole(repo: &str, id: &str) -> Res<()> {
    let short = fs::read_to_string(git_dirs(repo).1.join("shallow")).unwrap_or_default();
    if short.lines().any(|line| line == id) { Err(tag("shallow", "This clone is missing its older commits, and to change this one git needs them.")) } else { Ok(()) }
}

fn into(repo: &str, id: &str, sure: bool, free: bool) -> Res<Done> {
    halfway([git_dirs(repo).0])?;
    on_branch(repo)?;
    if names(repo, &["diff", "--cached", "--name-only", "-z"])?.is_empty() {
        return Err("Stage what belongs in that commit first.".into());
    }
    let mut olds = last(repo, DRAFTS)?;
    let at = olds.iter().position(|old| old.id == id).ok_or("That commit can't change any more, because a merge came after it or it isn't in this branch.")?;
    olds.truncate(at + 1);
    olds.reverse();
    whole(repo, id)?;
    let since: Vec<String> = ["HEAD".to_string()].into_iter().chain(olds[0].parents.first().map(|id| format!("^{id}"))).collect();
    only_here(repo, &since.iter().map(|part| &**part).collect::<Vec<_>>(), "It is safer to make a new commit.", sure)?;

    // A commit of its own first, so the hooks see it and git has the changes.
    let head = known(repo, "HEAD")?;
    run(repo, &[&["commit", "-q", "--fixup", id], unchecked(free)].concat()).map_err(refused)?;
    let made = known(repo, "HEAD")?;
    let back = |e: String| {
        let _ = unmade(repo, &head);
        e
    };
    let new = match slipped(repo, &olds, &made).map_err(back)? {
        Some(new) => {
            run(repo, &["reset", "-q", "--soft", &new]).map_err(back)?;
            new
        }
        // Later commits changed the same lines, so git goes through them one by one, and you choose.
        None => {
            let step = |id: &String, how| Step { id: id.clone(), how, message: None };
            let steps: Vec<Step> = [step(&olds[0].id, Fate::Keep), step(&made, Fate::Join)].into_iter().chain(olds[1..].iter().map(|old| step(&old.id, Fate::Keep))).collect();
            if rewrite(repo, &steps, true, Some(&head)).map_err(back)?.clash {
                return Ok(Done { clash: true, ..Default::default() });
            }
            known(repo, "HEAD")?
        }
    };
    Ok(Done { undo: Some(Act::Rewind { from: new, to: head, staged: true }), ..Default::default() })
}

/// New versions of these commits, old to new, each with what `made` changed. No file is touched.
/// None when that doesn't fit in one of them.
fn slipped(repo: &str, olds: &[Old], made: &str) -> Res<Option<String>> {
    let (Some(first), Some(newest)) = (olds.first(), olds.last()) else { return Err("There is no commit to put it in.".into()) };
    let parent = first.parents.first().map(|id| &**id);
    let patch = feed(repo, &["diff-tree", "-p", "--binary", "--full-index", "--no-renames", "--no-ext-diff", "--no-textconv", "--no-color", &format!("{made}^"), made], b"")?;
    let files = names(repo, &["diff-tree", "-r", "-z", "--name-only", "--no-renames", &format!("{made}^"), made])?;
    // Where none of these files changed since the commit before, the patch gives the same again. Only names `fast-import` takes as they are.
    let plain = files.len() <= 200 && files.iter().all(|file| !file.contains(['"', '\\', '\n', '\u{fffd}']));
    let touch = if plain {
        let args = ["--literal-pathspecs", "rev-list", &newest.id, &format!("^{}", first.id), "--"];
        git(Some(repo), &[&args[..], &files.iter().map(|file| &**file).collect::<Vec<_>>()].concat())?
    } else {
        olds.iter().map(|old| format!("{}\n", old.id)).collect()
    };
    let mut touch: HashSet<&str> = touch.lines().collect();
    touch.insert(&first.id);
    let Some(mut news) = patched(repo, olds, &touch, &patch)? else { return Ok(None) };
    let last = git(Some(repo), &["rev-parse", &format!("{made}^{{tree}}")])?.trim().to_string();
    if let Some(new) = news.last_mut() {
        *new = (last, vec![]);
    }
    let mut new = chain(repo, olds, &news, parent)?;
    let trees = |new: &str| Ok::<_, String>(git(Some(repo), &["log", "--reverse", "--no-show-signature", &format!("-n{}", olds.len()), "--format=%T", new])?.lines().map(String::from).collect::<Vec<_>>());
    let mut all = trees(&new)?;
    // A new file can want the place of one that was there once. Then nothing may go by itself.
    let pairs: String = olds.iter().zip(&all).map(|(old, new)| format!("{} {new}\n", old.tree)).collect();
    let differ = feed(repo, &["diff-tree", "--stdin", "-r", "-z", "--name-only", "--no-renames"], pairs.as_bytes())?;
    let differ = String::from_utf8_lossy(&differ).into_owned();
    let known: HashSet<&str> = files.iter().map(|file| &**file).chain(pairs.lines()).collect();
    if plain && !differ.split(['\0', '\n']).all(|name| name.is_empty() || known.contains(name)) {
        let every = olds.iter().map(|old| &*old.id).collect();
        let Some(mut news) = patched(repo, olds, &every, &patch)? else { return Ok(None) };
        news[olds.len() - 1].0 = git(Some(repo), &["rev-parse", &format!("{made}^{{tree}}")])?.trim().into();
        new = chain(repo, olds, &news, parent)?;
        all = trees(&new)?;
    }
    let signs = signs(repo);
    if !signs && git(Some(repo), &["config", "i18n.commitEncoding"]).is_err() {
        return Ok(Some(new));
    }
    let mut parent = parent.map(String::from);
    for (old, tree) in olds.iter().zip(&all) {
        parent = Some(again(repo, &[old], tree, None, parent.as_deref(), signs)?);
    }
    Ok(parent)
}

/// The files a commit gets: a tree, and what is different on top of that, as `fast-import` reads it.
type Files = (String, Vec<String>);

/// The files of these commits with a patch on top. Git only works them out for those in `touch`, and the others get the same as the one before.
/// None when it doesn't fit in one of them.
fn patched(repo: &str, olds: &[Old], touch: &HashSet<&str>, patch: &[u8]) -> Res<Option<Vec<Files>>> {
    let dir = git_dirs(repo).0;
    let one = |index: &Path, old: &Old| -> Res<Option<Files>> {
        let on_side = |args: &[&str], input: &[u8]| pipe(command("git").args(["-C", repo]).args(args).env("GIT_INDEX_FILE", index), input);
        on_side(&["read-tree", &old.tree], b"")?;
        if on_side(&["apply", "--cached", "--3way", "--whitespace=nowarn", "-"], patch).is_err() {
            return Ok(None);
        }
        let tree = String::from_utf8_lossy(&on_side(&["write-tree"], b"")?).trim().to_string();
        // ":<mode> <mode> <id> <id> <how>", then the name.
        let raw = names(repo, &["diff-tree", "-r", "-z", "--raw", "--no-abbrev", "--no-renames", &old.tree, &tree])?;
        let differs = raw.chunks_exact(2).filter_map(|pair| {
            let parts: Vec<&str> = pair[0].split(' ').collect();
            Some(if *parts.get(4)? == "D" { format!("D {}\n", pair[1]) } else { format!("M {} {} {}\n", parts[1], parts[3], pair[1]) })
        });
        // What goes comes first, so nothing is in the way.
        let mut differs: Vec<String> = differs.collect();
        differs.sort();
        Ok(Some((tree, differs)))
    };
    let fresh: Vec<&Old> = olds.iter().filter(|old| touch.contains(&*old.id)).collect();
    // One doesn't need the other, so a few at a time.
    let each = fresh.len().div_ceil(thread::available_parallelism().map_or(4, |n| n.get()).min(8)).max(1);
    let parts: Vec<Res<Option<Vec<Files>>>> = thread::scope(|scope| {
        let all: Vec<_> = fresh.chunks(each).enumerate().map(|(n, part)| {
            let index = dir.join(format!("pushas-index-{n}"));
            scope.spawn(move || {
                let all = part.iter().map(|old| one(&index, old)).collect();
                let _ = fs::remove_file(&index);
                all
            })
        }).collect();
        all.into_iter().map(|part| part.join().unwrap_or_else(|_| Err("Can't put it in that commit.".into()))).collect()
    });
    let Some(parts) = parts.into_iter().collect::<Res<Option<Vec<_>>>>()? else { return Ok(None) };
    let mut fresh = parts.into_iter().flatten();
    let mut on_top = vec![];
    let all = olds.iter().map(|old| {
        if !touch.contains(&*old.id) {
            return Some((old.tree.clone(), on_top.clone()));
        }
        let (tree, differs) = fresh.next()?;
        on_top = differs;
        Some((tree, vec![]))
    });
    Ok(all.collect())
}

/// Like `again` for many commits in a row, each with files of its own, but git starts only once. Gives the last one.
fn chain(repo: &str, olds: &[Old], news: &[Files], parent: Option<&str>) -> Res<String> {
    const REF: &str = "refs/pushas/chain"; // it needs one, and at the end it was never there
    let me = git(Some(repo), &["var", "GIT_COMMITTER_IDENT"])?;
    let mut input = String::new();
    for (n, (old, (tree, on_top))) in olds.iter().zip(news).enumerate() {
        let message = lined(&old.message);
        let from = if n > 0 { format!("from :{n}\n") } else { parent.map(|id| format!("from {id}\n")).unwrap_or_default() };
        input += &format!("commit {REF}\nmark :{}\nauthor {} <{}> {}\ncommitter {}\ndata {}\n{message}{from}M 040000 {tree} \n{}\n", n + 1, old.name, old.email, old.date, me.trim(), message.len(), on_top.concat());
    }
    input += &format!("get-mark :{}\nreset {REF}\nfrom {}\n\n", olds.len(), "0".repeat(olds[0].id.len()));
    let id = feed(repo, &["-c", "core.ignoreCase=false", "fast-import", "--quiet", "--date-format=raw"], input.as_bytes())?;
    Ok(String::from_utf8_lossy(&id).trim().into())
}

fn signs(repo: &str) -> bool {
    git(Some(repo), &["config", "--type=bool", "commit.gpgsign"]).is_ok_and(|on| on.trim() == "true")
}

/// `before` is for an `Into`: what isn't staged waits meanwhile, and taking it back halfway goes to that commit.
fn rewrite(repo: &str, steps: &[Step], sure: bool, before: Option<&str>) -> Res<Done> {
    halfway([git_dirs(repo).0])?;
    on_branch(repo)?;
    let mut olds = last(repo, steps.len().min(DRAFTS))?;
    olds.reverse();
    let head = known(repo, "HEAD")?;
    let wanted: HashSet<&str> = steps.iter().map(|step| &*step.id).collect();
    if steps.is_empty() || olds.len() != steps.len() || wanted.len() != steps.len() || olds.last().map(|old| &old.id) != Some(&head) || !olds.iter().all(|old| wanted.contains(&*old.id)) {
        return Err("These commits changed in the meantime. Look at them again, then choose.".into());
    }
    // Every commit there will be, made of one or more old ones.
    let mut groups: Vec<(Vec<&Old>, Option<&str>)> = vec![];
    for step in steps {
        let old = olds.iter().find(|old| old.id == step.id).ok_or("These commits changed in the meantime. Look at them again, then choose.")?;
        match step.how {
            Fate::Keep => {
                let message = step.message.as_deref().map(str::trim);
                if message == Some("") {
                    return Err("Write what this commit does first.".into());
                }
                groups.push((vec![old], message.filter(|message| *message != old.message.trim())));
            }
            Fate::Join => groups.last_mut().ok_or("There is no commit before this one to put it in.")?.0.push(old),
            Fate::Drop => {}
        }
    }
    // Those that stay where they are only need a new note, no change of a file.
    let (mut at, mut still, mut first) = (0, 0, None);
    for (group, message) in &groups {
        if !group.iter().enumerate().all(|(i, old)| olds.get(at + i).is_some_and(|there| there.id == old.id)) {
            break;
        }
        if first.is_none() && (group.len() > 1 || message.is_some()) {
            first = Some(at);
        }
        at += group.len();
        still += 1;
    }
    let rest = &groups[still..];
    if first.is_none() && at == olds.len() {
        return Ok(Done::default());
    }
    if at == 0 && olds[0].parents.is_empty() {
        return Err("The first commit of a repo has to stay the first.".into());
    }
    let first = first.unwrap_or(at);
    whole(repo, &olds[first.min(olds.len() - 1)].id)?;
    let since: Vec<String> = ["HEAD".to_string()].into_iter().chain(olds[first].parents.first().map(|id| format!("^{id}"))).collect();
    only_here(repo, &since.iter().map(|part| &**part).collect::<Vec<_>>(), "It is safer to leave them as they are.", sure)?;

    let signs = signs(repo);
    let mut base = olds[0].parents.first().cloned();
    let mut done = 0;
    for (group, message) in &groups[..still] {
        done += group.len();
        let same = done <= first;
        base = Some(if same { group[0].id.clone() } else { again(repo, group, &group[group.len() - 1].tree, *message, base.as_deref(), signs)? });
    }
    let base = base.ok_or("The first commit of a repo has to stay the first.")?;
    let dir = notes(repo);
    let _ = fs::remove_dir_all(&dir);
    let mut result = Done::default();
    if rest.is_empty() {
        step_to(repo, &base)?;
    } else {
        for old in rest.iter().flat_map(|(group, _)| group) {
            covered(repo, &old.id, None).map_err(String::from)?;
        }
        covered(repo, &base, None).map_err(String::from)?;
        fs::create_dir_all(&dir).map_err(text)?;
        let mut todo = String::new();
        for (n, (group, message)) in rest.iter().enumerate() {
            let joins = group.len() > 1 || message.is_some();
            if joins {
                fs::write(dir.join(n.to_string()), message.unwrap_or(&group[0].message)).map_err(text)?;
                todo += "exec git rev-parse HEAD > \"$(git rev-parse --git-path pushas-rewrite/at)\"\n";
            }
            for old in group {
                todo += &format!("pick {}\n", old.id);
            }
            if joins {
                todo += &format!("exec sh \"$(git rev-parse --git-path pushas-rewrite/join)\" {n} {}\n", group[0].id);
            }
        }
        fs::write(dir.join("join"), JOIN).map_err(text)?;
        fs::write(dir.join("todo"), todo).map_err(text)?;
        fs::write(dir.join("from"), &head).map_err(text)?;
        if let Some(before) = before {
            fs::write(dir.join(BEFORE), before).map_err(text)?;
        }
        let from = if at > 0 { &olds[at - 1].id } else { &base };
        let settings = ["-c", "rebase.updateRefs=false", "-c", "rebase.missingCommitsCheck=ignore"];
        let args = ["rebase", "-q", "-i", "--no-autosquash", if before.is_some() { "--autostash" } else { "-q" }, "--no-rebase-merges", "--empty=keep", "--onto", &base, from];
        result = ended(repo, planned(repo, &[&settings[..], &args].concat(), "cp \"$(git rev-parse --git-path pushas-rewrite/todo)\"")).inspect_err(|_| drop(fs::remove_dir_all(&dir)))?;
        if result.clash {
            return Ok(result);
        }
        let _ = fs::remove_dir_all(&dir);
    }
    result.undo = Some(Act::Rewind { from: known(repo, "HEAD")?, to: head, staged: false });
    Ok(result)
}

/// A message as git keeps it, with the end of its last line.
fn lined(message: &str) -> String {
    if message.is_empty() { String::new() } else { format!("{message}\n") }
}

/// One commit with these files, and the author of the first.
fn again(repo: &str, group: &[&Old], tree: &str, message: Option<&str>, parent: Option<&str>, signs: bool) -> Res<String> {
    let first = group[0];
    let mut git = command("git");
    git.args(["-C", repo, "commit-tree", tree, "-F", "-"]).args(parent.iter().flat_map(|id| ["-p", id])).args(signs.then_some("-S"));
    git.env("LC_ALL", "C").env("GIT_AUTHOR_NAME", &first.name).env("GIT_AUTHOR_EMAIL", &first.email).env("GIT_AUTHOR_DATE", format!("@{}", first.date));
    let id = pipe(&mut git, lined(message.unwrap_or(&first.message)).as_bytes()).map_err(refused)?;
    Ok(String::from_utf8_lossy(&id).trim().into())
}

// ---- Branches, tags, stashes and remotes

#[derive(Serialize)]
pub struct Branch {
    pub name: String,
    pub id: String,
    pub upstream: String,
    pub ahead: u32,
    pub behind: u32,
    /// The branch it follows was removed on the host.
    pub gone: bool,
    /// When its last commit was made, in seconds.
    pub at: u64,
    pub subject: String,
    /// Another folder of this repo is on it.
    pub elsewhere: bool,
}

/// A branch of a remote, or a tag.
#[derive(Serialize)]
pub struct Point {
    pub name: String,
    pub id: String,
    pub at: u64,
}

#[derive(Serialize)]
pub struct Far {
    pub name: String,
    pub url: String,
    pub branches: Vec<Point>,
}

#[derive(Serialize)]
pub struct Kept {
    pub id: String,
    pub message: String,
    pub at: u64,
    /// A commit with the files git didn't know.
    pub new: Option<String>,
}

#[derive(Serialize)]
pub struct Refs {
    pub branches: Vec<Branch>,
    pub remotes: Vec<Far>,
    pub tags: Vec<Point>,
    pub stashes: Vec<Kept>,
    pub trees: Vec<Tree>,
    pub modules: Vec<Module>,
    /// A pull puts your commits on top of the new ones.
    pub rebases: bool,
    /// Older commits never came.
    pub short: bool,
    /// The folders that are here, when that isn't all of them.
    pub only: Option<Vec<String>>,
}

/// A tag with a message has the commit behind it.
const POINT: &str = "%(refname)%1f%(if)%(*objectname)%(then)%(*objectname)%(else)%(objectname)%(end)%1f%(creatordate:unix)%1f%(symref)";
const BRANCH: &str = "%1f%(upstream:short)%1f%(upstream:track,nobracket)%1f%(worktreepath)%1f%(HEAD)%1f%(subject)";

pub fn refs(repo: &str) -> Res<Refs> {
    let own = repo.to_string();
    let more = thread::spawn(move || Ok::<_, String>((around::trees(&own)?, around::modules(&own)?, sync::rebases(&own), around::only(&own)))); // while git lists the rest
    let list = |format: &str, which: &[&str]| -> Res<Vec<Vec<String>>> {
        let all = git(Some(repo), &[&["for-each-ref", "--sort=-creatordate", &format!("--format={format}")], which].concat())?;
        Ok(all.lines().map(|line| line.split('\u{1f}').map(Into::into).collect()).collect())
    };
    let point = |parts: &[String], start: &str| Point { name: parts[0][start.len()..].into(), id: parts[1].clone(), at: parts[2].parse().unwrap_or(0) };
    let branches = list(&format!("{POINT}{BRANCH}"), &["refs/heads"])?.into_iter().map(|parts| {
        let Point { name, id, at } = point(&parts, "refs/heads/");
        let count = |word: &str| parts[5].split(", ").find_map(|part| part.strip_prefix(word)?.trim().parse().ok()).unwrap_or(0);
        Branch {
            upstream: parts[4].clone(),
            ahead: count("ahead"),
            behind: count("behind"),
            gone: parts[5] == "gone",
            elsewhere: !parts[6].is_empty() && parts[7] != "*",
            subject: parts[8..].join(" "),
            name,
            id,
            at,
        }
    });
    let branches = branches.collect();
    let others = list(POINT, &["refs/remotes", "refs/tags"])?;
    let of = |start: String| {
        let start = &*start;
        others.iter().filter(|parts| parts[0].starts_with(start) && parts[3].is_empty()).map(|parts| point(parts, start)).collect()
    };
    let remotes = remotes(repo)?.into_iter().map(|(name, url)| Far { branches: of(format!("refs/remotes/{name}/")), name, url }).collect();
    let stashes = git(Some(repo), &["stash", "list", "--format=%H%x1f%P%x1f%ct%x1f%gs"])?;
    let stash = |line: &str| {
        let mut parts = line.splitn(4, '\u{1f}');
        let (id, parents, at, message) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        Some(Kept { id: id.into(), new: parents.split(' ').nth(2).map(Into::into), at: at.parse().unwrap_or(0), message: message.into() })
    };
    let (trees, modules, rebases, only) = more.join().unwrap()?;
    Ok(Refs { branches, remotes, tags: of("refs/tags/".into()), stashes: stashes.lines().filter_map(stash).collect(), trees, modules, rebases, short: sync::short(repo), only })
}

/// How many commits only this branch has, so they go with it.
pub fn alone(repo: &str, name: &str) -> Res<usize> {
    let exclude = format!("--exclude={name}");
    git(Some(repo), &["rev-list", "--count", &known(repo, &format!("refs/heads/{name}"))?, "--not", &exclude, "--branches", "--remotes", "--tags"])?.trim().parse().map_err(text)
}

/// Opens a file, or with an empty name the repo, where you write code.
pub fn edit(repo: &str, file: &str, chosen: Option<&str>) -> Res<()> {
    let path = if file.is_empty() { PathBuf::from(repo) } else { inside(repo, file)? };
    editors::open(&path, chosen, &git(Some(repo), &["config", "core.editor"]).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::{commit_file, fixture, merging, read as content, Fixture};

    /// A repo with one commit of these files.
    fn with(name: &str, files: &[(&str, &str)]) -> Fixture {
        let f = fixture(name);
        for (file, text) in files {
            fs::create_dir_all(Path::new(&f.repo).join(file).parent().unwrap()).unwrap();
            fs::write(Path::new(&f.repo).join(file), text).unwrap();
        }
        git(Some(&f.repo), &["add", "-A"]).unwrap();
        git(Some(&f.repo), &["commit", "-q", "-m", "first"]).unwrap();
        f
    }

    fn put(f: &Fixture, file: &str, text: &str) {
        fs::write(Path::new(&f.repo).join(file), text).unwrap();
    }

    /// As "M a.txt", and what is staged first.
    fn state(f: &Fixture) -> (Vec<String>, Vec<String>) {
        let work = read(&f.repo).unwrap();
        let show = |items: Vec<Item>| items.into_iter().map(|i| format!("{} {}", i.kind, i.path)).collect();
        (show(work.staged), show(work.changed))
    }

    fn one(f: &Fixture, act: Act) -> Done {
        super::act(&f.repo, act).unwrap()
    }

    fn refuses(f: &Fixture, act: Act) -> String {
        super::act(&f.repo, act).unwrap_err()
    }

    fn of(file: &str) -> Of {
        Of { file: file.into(), from: None, staged: false, new: false, commit: None, base: None, blind: false }
    }

    fn list(files: &[&str]) -> Vec<String> {
        files.iter().map(|f| f.to_string()).collect()
    }

    #[test]
    fn staging_and_taking_it_back_works_with_any_name() {
        let f = with("stage", &[("a.txt", "1\n"), ("old name.txt", "same\nsame\nsame\n"), ("gone.txt", "x\n")]);
        put(&f, "a.txt", "2\n");
        put(&f, "[a].txt", "a pattern\n");
        put(&f, "ร้าน กาแฟ.txt", "thai\n");
        fs::remove_file(Path::new(&f.repo).join("gone.txt")).unwrap();
        assert_eq!(state(&f), (vec![], list(&["M a.txt", "D gone.txt", "? [a].txt", "? ร้าน กาแฟ.txt"])));

        one(&f, Act::Stage { files: list(&["[a].txt", "gone.txt", "ร้าน กาแฟ.txt"]) });
        let (staged, changed) = state(&f);
        assert_eq!(changed, ["M a.txt"], "it is a name, not a pattern for a.txt");
        assert_eq!(staged.len(), 3);
        one(&f, Act::Unstage { files: list(&["[a].txt"]) });
        assert_eq!(state(&f).1, ["M a.txt", "? [a].txt"]);

        git(Some(&f.repo), &["mv", "old name.txt", "new name.txt"]).unwrap();
        let moved = read(&f.repo).unwrap().staged.into_iter().find(|i| i.kind == "R").unwrap();
        assert_eq!((moved.path.as_str(), moved.from.as_deref()), ("new name.txt", Some("old name.txt")));
        one(&f, Act::Unstage { files: list(&["old name.txt", "new name.txt"]) });
        assert!(state(&f).1.contains(&"? new name.txt".to_string()));
    }

    #[test]
    fn a_repo_without_commits_stages_and_unstages_too() {
        let f = fixture("unborn");
        put(&f, "a.txt", "1\n");
        one(&f, Act::Stage { files: list(&["a.txt"]) });
        assert_eq!(state(&f), (list(&["A a.txt"]), vec![]));
        assert_eq!(diff(&f.repo, &Of { staged: true, ..of("a.txt") }).unwrap().hunks[0].text, "+1\n");
        one(&f, Act::Unstage { files: list(&["a.txt"]) });
        assert_eq!(state(&f), (vec![], list(&["? a.txt"])));
        let work = read(&f.repo).unwrap();
        assert_eq!((work.head.as_str(), work.branch.as_str(), work.last.is_none()), ("", "main", true));
    }

    #[test]
    fn hunks_go_one_by_one_and_a_discarded_one_comes_back() {
        let lines = |changed: &[usize]| (1..=40).map(|n| if changed.contains(&n) { format!("new {n}\n") } else { format!("line {n}\n") }).collect::<String>();
        let f = with("hunks", &[("a.txt", &lines(&[]))]);
        put(&f, "a.txt", &lines(&[3, 20, 38]));
        let hunks = |staged| diff(&f.repo, &Of { staged, ..of("a.txt") }).unwrap().hunks;
        let all = hunks(false);
        assert_eq!(all.iter().map(|h| h.old).collect::<Vec<_>>(), [1, 17, 35]);
        assert!(all[1].text.contains("-line 20\n+new 20\n"));

        let act = |id: &str, how| Act::Hunks { file: "a.txt".into(), ids: vec![id.into()], how };
        one(&f, act(&all[1].id, How::Stage));
        assert_eq!((hunks(true).len(), hunks(false).len()), (1, 2));
        let undo = one(&f, act(&hunks(false)[0].id, How::Discard)).undo.unwrap();
        assert_eq!(content(&f.repo, "a.txt"), lines(&[20, 38]));
        one(&f, undo);
        assert_eq!(content(&f.repo, "a.txt"), lines(&[3, 20, 38]));
        one(&f, act(&hunks(true)[0].id, How::Unstage));
        assert_eq!((hunks(true).len(), hunks(false).len()), (0, 3));

        let old = hunks(false)[0].id.clone();
        put(&f, "a.txt", &lines(&[2, 3]));
        assert!(refuses(&f, act(&old, How::Discard)).contains("in the meantime"));
        assert_eq!(content(&f.repo, "a.txt"), lines(&[2, 3]));
    }

    #[test]
    fn hunks_keep_bytes_that_are_no_text() {
        let f = with("latin", &[("a.txt", "x")]);
        let path = Path::new(&f.repo).join("a.txt");
        fs::write(&path, b"caf\xe9\r\n1\n2\n3\n4\n5\n6\n7\n8\n9\n").unwrap();
        one(&f, Act::Commit { message: "x".into(), amend: false }.also(&f));
        let new = b"caf\xe9 \xe9\r\n1\n2\n3\n4\n5\n6\n7\n8\n9 \xff\n";
        fs::write(&path, new).unwrap();
        let hunks = diff(&f.repo, &of("a.txt")).unwrap().hunks;
        assert_eq!(hunks.len(), 2);
        one(&f, Act::Hunks { file: "a.txt".into(), ids: vec![hunks[0].id.clone()], how: How::Stage });
        assert_eq!(feed(&f.repo, &["show", ":a.txt"], b"").unwrap(), b"caf\xe9 \xe9\r\n1\n2\n3\n4\n5\n6\n7\n8\n9\n");
        assert_eq!(fs::read(&path).unwrap(), new);
    }

    #[test]
    fn a_template_is_what_a_message_begins_with() {
        let f = with("template", &[("a.txt", "1\n")]);
        assert_eq!(template(&f.repo), Template::default());
        git(Some(&f.repo), &["config", "commit.template", ".github/message"]).unwrap();
        assert_eq!(template(&f.repo), Template::default(), "it is gone");
        fs::create_dir(Path::new(&f.repo).join(".github")).unwrap();
        put(&f, ".github/message", "feat: \r\n\r\nWhy:\r\n# Say what was wrong.\r\n#\r\n# In one line.\r\n\r\n");
        assert_eq!(template(&f.repo), Template { text: "feat: \n\nWhy:".into(), hint: "Say what was wrong.\n\nIn one line.".into() });
        git(Some(&f.repo), &["config", "core.commentChar", ";"]).unwrap();
        assert!(template(&f.repo).text.ends_with("# In one line."), "that is no comment here");
    }

    impl Act {
        /// Everything staged before.
        fn also(self, f: &Fixture) -> Act {
            git(Some(&f.repo), &["add", "-A"]).unwrap();
            self
        }
    }

    #[test]
    fn discarded_files_go_to_the_trash_and_what_is_staged_stays() {
        let f = with("discard", &[("a.txt", "1\n"), ("b.txt", "1\n"), ("gone.txt", "1\n")]);
        put(&f, "a.txt", "2\n");
        one(&f, Act::Stage { files: list(&["a.txt"]) });
        put(&f, "a.txt", "3\n");
        put(&f, "b.txt", "2\n");
        put(&f, "new.txt", "n\n");
        fs::remove_file(Path::new(&f.repo).join("gone.txt")).unwrap();
        one(&f, Act::Discard { files: list(&["a.txt", "gone.txt", "new.txt"]) });
        assert_eq!(content(&f.repo, "a.txt"), "2\n", "back to what is staged");
        assert_eq!(content(&f.repo, "gone.txt"), "1\n");
        assert_eq!(content(&f.repo, "b.txt"), "2\n", "nobody asked for that one");
        assert!(!Path::new(&f.repo).join("new.txt").exists());
        for (file, was) in [("a.txt", "3\n"), ("new.txt", "n\n")] {
            assert_eq!(fs::read_to_string(trash::kept(&Path::new(&f.repo).join(file))).unwrap(), was);
        }
        // A repo in the repo isn't ours to throw away.
        git(None, &["init", "-q", &format!("{}/inner", f.repo)]).unwrap();
        fs::write(Path::new(&f.repo).join("inner/x"), "x").unwrap();
        let inner = read(&f.repo).unwrap().changed.into_iter().find(|i| i.repo).unwrap().path;
        assert!(refuses(&f, Act::Discard { files: vec![inner.clone()] }).contains("repo of its own"));
        assert!(refuses(&f, Act::Stage { files: vec![inner] }).contains("repo of its own"));
        assert!(Path::new(&f.repo).join("inner/x").exists());
    }

    #[test]
    fn ignoring_hides_a_file_and_only_lets_go_of_a_known_one_when_asked() {
        let f = with("ignore", &[("logs/old.log", "1\n"), ("notes [1] .txt", "x\n"), ("logs/keep.txt", "x\n")]);
        put(&f, "debug.log", "x\n");
        fs::create_dir_all(Path::new(&f.repo).join("tmp/deep")).unwrap();
        put(&f, "tmp/deep/a", "x\n");
        let undo = one(&f, Act::Ignore { what: vec![Out::Kind("log".into())], untrack: false }).undo.unwrap();
        assert_eq!(content(&f.repo, ".gitignore"), "*.log\n");
        assert_eq!(state(&f).1, ["? .gitignore", "? tmp/deep/a"]);
        put(&f, "logs/old.log", "2\n");
        assert!(state(&f).1.contains(&"M logs/old.log".to_string()), "git knew that one already");
        one(&f, undo);
        assert!(!Path::new(&f.repo).join(".gitignore").exists() && state(&f).1.contains(&"? debug.log".to_string()));

        put(&f, ".gitignore", "a\r\nb");
        let undo = one(&f, Act::Ignore { what: vec![Out::Folder("tmp".into()), Out::File("notes [1] .txt".into())], untrack: true }).undo.unwrap();
        assert_eq!(content(&f.repo, ".gitignore"), "a\r\nb\r\n/tmp/\r\n/notes\\ \\[1]\\ .txt\r\n");
        let (staged, changed) = state(&f);
        assert_eq!(staged, ["D notes [1] .txt"], "it is out of git and still on the disk");
        assert!(content(&f.repo, "notes [1] .txt") == "x\n" && !changed.iter().any(|c| c.contains("tmp") || c.contains("notes")), "{changed:?}");
        one(&f, undo);
        assert_eq!((state(&f).0.len(), content(&f.repo, ".gitignore").as_str()), (0, "a\r\nb\r\n"));
        for bad in [Out::File("../x".into()), Out::Kind("a/b".into()), Out::Kind(String::new())] {
            refuses(&f, Act::Ignore { what: vec![bad], untrack: false });
        }
    }

    #[test]
    fn a_file_goes_back_to_an_old_version_and_yours_is_kept() {
        let f = with("old version", &[("a.txt", "1\n"), ("sub/b.txt", "b\n")]);
        let first = known(&f.repo, "HEAD").unwrap();
        put(&f, "a.txt", "2\n");
        fs::remove_file(Path::new(&f.repo).join("sub/b.txt")).unwrap();
        one(&f, Act::Commit { message: "two".into(), amend: false }.also(&f));
        let second = known(&f.repo, "HEAD").unwrap();
        let get = |file: &str, id: &str, before| Act::Restore { file: file.into(), id: id.into(), before };

        let undo = one(&f, get("a.txt", &first, false)).undo.unwrap();
        assert_eq!((content(&f.repo, "a.txt").as_str(), state(&f).1), ("1\n", list(&["M a.txt"])));
        assert!(!trash::kept(&Path::new(&f.repo).join("a.txt")).exists(), "a commit has it");
        one(&f, undo);
        assert_eq!(state(&f), (vec![], vec![]));

        put(&f, "a.txt", "mine\n");
        one(&f, get("a.txt", &second, true));
        assert_eq!(content(&f.repo, "a.txt"), "1\n");
        assert_eq!(fs::read_to_string(trash::kept(&Path::new(&f.repo).join("a.txt"))).unwrap(), "mine\n");

        let undo = one(&f, get("sub/b.txt", &second, true)).undo.unwrap();
        assert_eq!(content(&f.repo, "sub/b.txt"), "b\n");
        one(&f, undo);
        assert!(!Path::new(&f.repo).join("sub/b.txt").exists());
        assert!(refuses(&f, get("sub/b.txt", &second, false)).contains("any more in that commit"));
        assert!(refuses(&f, get("a.txt", &first, true)).contains("wasn't there before"));
    }

    #[test]
    fn many_commits_are_picked_in_order_or_not_at_all() {
        let f = with("pick many", &[("a.txt", "1\n")]);
        git(Some(&f.repo), &["switch", "-qc", "side"]).unwrap();
        for text in ["2\n", "3\n"] {
            commit_file(&f.repo, "a.txt", text);
        }
        commit_file(&f.repo, "b.txt", "b\n");
        let ids: Vec<String> = git(Some(&f.repo), &["rev-list", "--reverse", "main..side"]).unwrap().lines().map(Into::into).collect();
        git(Some(&f.repo), &["switch", "-q", "main"]).unwrap();
        let before = known(&f.repo, "HEAD").unwrap();
        let undo = one(&f, Act::Pick { ids: ids.clone() }).undo.unwrap();
        assert_eq!((content(&f.repo, "a.txt").as_str(), content(&f.repo, "b.txt").as_str()), ("3\n", "b\n"));
        one(&f, undo);
        assert_eq!(known(&f.repo, "HEAD").unwrap(), before);
        assert!(refuses(&f, Act::Pick { ids: vec![before.clone(), ids[0].clone()] }).starts_with("Some of these"));
        commit_file(&f.repo, "a.txt", "main\n");
        assert!(one(&f, Act::Pick { ids: ids.clone() }).clash);
        one(&f, Act::Abort);
        assert_eq!(content(&f.repo, "a.txt"), "main\n");
    }

    #[test]
    fn a_diff_says_what_kind_of_file_it_is() {
        let f = with("kinds", &[("a.txt", "1\n"), ("run.sh", "x\n")]);
        fs::write(Path::new(&f.repo).join("data.bin"), [0, 1, 2]).unwrap();
        fs::write(Path::new(&f.repo).join("logo.png"), [0, 1, 2]).unwrap();
        put(&f, "end.txt", "no line break");
        put(&f, "empty.txt", "");
        let new = |file: &str| diff(&f.repo, &Of { new: true, ..of(file) }).unwrap();
        assert_eq!((new("data.bin").kind, new("logo.png").kind, new("empty.txt").hunks.len()), ("binary", "image", 0));
        assert_eq!(new("end.txt").hunks[0].text, "+no line break\n\\ No newline at end of file\n");
        assert_eq!(picture(&f.repo, &Of { new: true, ..of("logo.png") }, true).unwrap(), [0, 1, 2]);
        fs::write(Path::new(&f.repo).join("big.txt"), "x\n".repeat(MOST)).unwrap();
        assert_eq!(new("big.txt").kind, "big");
        assert!(diff(&f.repo, &Of { new: true, ..of("../secret") }).is_err());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(Path::new(&f.repo).join("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
            assert_eq!(diff(&f.repo, &of("run.sh")).unwrap().mode.as_deref(), Some("100755"));
            std::os::unix::fs::symlink("/etc/hosts", Path::new(&f.repo).join("link")).unwrap();
            assert!(new("link").hunks[0].text.starts_with("+/etc/hosts\n"), "a link is where it points to, not what is there");
        }
        // The first commit has nothing before it.
        let first = git(Some(&f.repo), &["rev-parse", "HEAD"]).unwrap().trim().to_string();
        assert_eq!(diff(&f.repo, &Of { commit: Some(first), ..of("a.txt") }).unwrap().hunks[0].text, "+1\n");
    }

    #[test]
    fn your_git_settings_dont_change_a_diff() {
        let f = with("settings", &[("a.txt", "1\n")]);
        for (key, value) in [("diff.noprefix", "true"), ("diff.external", "false"), ("color.ui", "always"), ("diff.context", "0"), ("core.pager", "false")] {
            git(Some(&f.repo), &["config", key, value]).unwrap();
        }
        put(&f, "a.txt", "2\n");
        let hunk = diff(&f.repo, &of("a.txt")).unwrap().hunks.remove(0);
        assert_eq!(hunk.text, "-1\n+2\n");
        one(&f, Act::Hunks { file: "a.txt".into(), ids: vec![hunk.id], how: How::Stage });
        assert_eq!(state(&f), (list(&["M a.txt"]), vec![]));
    }

    #[test]
    fn a_commit_can_change_until_it_is_pushed() {
        let f = with("amend", &[("a.txt", "1\n")]);
        put(&f, "a.txt", "2\n");
        assert!(refuses(&f, Act::Commit { message: " \n".into(), amend: false }).contains("Write"));
        one(&f, Act::Commit { message: "# second\n\nwhy".into(), amend: false }.also(&f));
        let last = read(&f.repo).unwrap().last.unwrap();
        assert_eq!((last.subject.as_str(), last.body.as_str(), last.pushed), ("# second", "why", false));
        one(&f, Act::Commit { message: "better".into(), amend: true });
        assert_eq!(git(Some(&f.repo), &["log", "--format=%s"]).unwrap(), "better\nfirst\n");
        git(Some(&f.repo), &["update-ref", "refs/remotes/origin/main", "HEAD"]).unwrap();
        assert!(read(&f.repo).unwrap().last.unwrap().pushed);
        assert!(refuses(&f, Act::Commit { message: "no".into(), amend: true }).starts_with("[pushed]"));
    }

    #[cfg(unix)]
    #[test]
    fn a_hook_that_says_no_is_heard() {
        use std::os::unix::fs::PermissionsExt;
        let f = with("hook", &[("a.txt", "1\n")]);
        let hook = Path::new(&f.repo).join(".git/hooks/pre-commit");
        fs::create_dir_all(hook.parent().unwrap()).unwrap();
        fs::write(&hook, "#!/bin/sh\nprintf '\\033[31m2 problems\\033[0m in a.txt\\n'\nexit 1\n").unwrap();
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
        put(&f, "a.txt", "2\n");
        let e = refuses(&f, Act::Commit { message: "x".into(), amend: false }.also(&f));
        let no = "[check] A check of this repo stopped the commit:\n2 problems in a.txt";
        assert_eq!(e, no);
        assert_eq!(state(&f).0, ["M a.txt"]);
        let free = |act| Act::Unchecked { deed: Box::new(act) };
        one(&f, free(Act::Commit { message: "x".into(), amend: false }));
        assert_eq!(state(&f), (vec![], vec![]));

        // A merge and a squash are as they were before, until you leave the check out.
        fs::copy(&hook, hook.with_file_name("pre-merge-commit")).unwrap();
        git(Some(&f.repo), &["branch", "side"]).unwrap();
        git(Some(&f.repo), &["switch", "-q", "side"]).unwrap();
        put(&f, "b.txt", "b\n");
        one(&f, Act::Stage { files: list(&["b.txt"]) });
        one(&f, free(Act::Commit { message: "b".into(), amend: false }));
        one(&f, Act::Switch { name: "main".into() });
        let head = read(&f.repo).unwrap().head;
        for how in [Join::Commit, Join::Squash] {
            let act = Act::Merge { name: "refs/heads/side".into(), how, message: "side".into() };
            assert_eq!(refuses(&f, act.clone()), no);
            let now = read(&f.repo).unwrap();
            assert_eq!((now.head, now.halfway, state(&f)), (head.clone(), None, (vec![], vec![])));
            let done = one(&f, free(act));
            assert_eq!(content(&f.repo, "b.txt"), "b\n");
            one(&f, done.undo.unwrap());
        }

        // The same after a clash.
        for act in [Act::Merge { name: "refs/heads/side".into(), how: Join::Plain, message: String::new() }, Act::Pick { ids: vec![known(&f.repo, "side").unwrap()] }] {
            put(&f, "b.txt", "mine\n");
            one(&f, Act::Stage { files: list(&["b.txt"]) });
            one(&f, free(Act::Commit { message: "mine".into(), amend: false }));
            assert!(one(&f, act).clash);
            one(&f, Act::Take { file: "b.txt".into(), side: "theirs".into() });
            assert_eq!(refuses(&f, Act::Continue), no);
            assert!(read(&f.repo).unwrap().halfway.is_some());
            one(&f, free(Act::Continue));
            assert_eq!(read(&f.repo).unwrap().halfway, None);
            one(&f, Act::Reset { id: head.clone(), how: Reset::Hard });
        }
    }

    #[test]
    fn a_stash_keeps_everything_and_comes_back() {
        let f = with("stash", &[("a.txt", "1\n"), ("b.txt", "1\n")]);
        assert!(refuses(&f, Act::Stash { message: String::new(), files: vec![] }).contains("nothing to stash"));
        put(&f, "a.txt", "2\n");
        one(&f, Act::Stage { files: list(&["a.txt"]) });
        put(&f, "b.txt", "2\n");
        put(&f, "new.txt", "n\n");
        let before = state(&f);
        one(&f, Act::Stash { message: "half done".into(), files: vec![] });
        assert_eq!(state(&f), (vec![], vec![]));
        let kept = || refs(&f.repo).unwrap().stashes;
        let (id, new) = (kept()[0].id.clone(), kept()[0].new.clone());
        assert_eq!(kept()[0].message, "On main: half done");
        assert_eq!(diff(&f.repo, &Of { commit: Some(id.clone()), ..of("b.txt") }).unwrap().hunks[0].text, "-1\n+2\n");
        assert_eq!(diff(&f.repo, &Of { commit: new, ..of("new.txt") }).unwrap().hunks[0].text, "+n\n");

        put(&f, "new.txt", "mine\n");
        assert!(refuses(&f, Act::Unstash { id: id.clone(), pop: true }).starts_with("[dirty] new.txt"));
        assert_eq!(state(&f).1, ["? new.txt"], "nothing came halfway");
        fs::remove_file(Path::new(&f.repo).join("new.txt")).unwrap();

        let undo = one(&f, Act::DropStash { id: id.clone() }).undo.unwrap();
        assert!(kept().is_empty());
        one(&f, undo);
        assert_eq!((kept()[0].id.clone(), kept()[0].message.as_str()), (id.clone(), "On main: half done"));
        one(&f, Act::Unstash { id: id.clone(), pop: true });
        assert_eq!(state(&f), before);
        assert!(kept().is_empty());
        assert!(refuses(&f, Act::DropStash { id }).contains("any more"));
    }

    #[test]
    fn a_stash_that_clashes_can_be_taken_back() {
        let f = with("stashclash", &[("a.txt", "1\n")]);
        put(&f, "a.txt", "stashed\n");
        put(&f, "new.txt", "n\n");
        one(&f, Act::Stash { message: String::new(), files: vec![] });
        commit_file(&f.repo, "a.txt", "committed\n");
        let id = refs(&f.repo).unwrap().stashes[0].id.clone();
        assert!(one(&f, Act::Unstash { id: id.clone(), pop: true }).clash);
        let work = read(&f.repo).unwrap();
        assert_eq!((work.clash.len(), work.halfway.map(|h| (h.what, h.abort))), (1, Some(("stash", true))));
        one(&f, Act::Abort);
        assert_eq!((state(&f), content(&f.repo, "a.txt").as_str()), ((vec![], vec![]), "committed\n"));
        assert_eq!(refs(&f.repo).unwrap().stashes.len(), 1, "it is still there");

        // With changes of yours around, taking it back would take those too.
        put(&f, "b.txt", "x\n");
        one(&f, Act::Stage { files: list(&["b.txt"]) });
        assert!(one(&f, Act::Unstash { id, pop: true }).clash);
        assert!(!read(&f.repo).unwrap().halfway.unwrap().abort);
        assert!(super::act(&f.repo, Act::Abort).is_err());
        one(&f, Act::Take { file: "a.txt".into(), side: "theirs".into() });
        assert_eq!(content(&f.repo, "a.txt"), "stashed\n");
        assert!(read(&f.repo).unwrap().halfway.is_none());
    }

    #[test]
    fn switching_takes_changes_along_or_says_what_is_in_the_way() {
        let f = with("switch", &[("a.txt", "1\n"), ("b.txt", "1\n")]);
        one(&f, Act::Branch { name: "feature/one".into(), at: "HEAD".into(), switch: true });
        commit_file(&f.repo, "a.txt", "2\n");
        put(&f, "b.txt", "mine\n");
        one(&f, Act::Switch { name: "main".into() });
        assert_eq!((content(&f.repo, "a.txt").as_str(), content(&f.repo, "b.txt").as_str()), ("1\n", "mine\n"));
        put(&f, "a.txt", "mine\n");
        assert!(refuses(&f, Act::Switch { name: "feature/one".into() }).starts_with("[dirty] a.txt"));
        assert_eq!(read(&f.repo).unwrap().branch, "main");
        assert!(refuses(&f, Act::Switch { name: "nope".into() }).contains("any more"));
        for bad in ["-f", "a b", "a..b", "HEAD", ""] {
            assert!(refuses(&f, Act::Branch { name: bad.into(), at: "HEAD".into(), switch: false }).contains("can't be a name"), "{bad}");
        }
    }

    #[test]
    fn switching_never_writes_over_what_git_ignores() {
        let f = with("covered", &[("a.txt", "1\n")]);
        one(&f, Act::Branch { name: "other".into(), at: "HEAD".into(), switch: true });
        commit_file(&f.repo, ".env", "theirs\n");
        one(&f, Act::Switch { name: "main".into() });
        put(&f, ".gitignore", ".env\n");
        git(Some(&f.repo), &["add", ".gitignore"]).unwrap();
        git(Some(&f.repo), &["commit", "-q", "-m", "ignore"]).unwrap();
        put(&f, ".env", "SECRET\n");
        let other = git(Some(&f.repo), &["rev-parse", "other"]).unwrap().trim().to_string();
        let name = "refs/heads/other".to_string();
        for act in [Act::Switch { name: "other".into() }, Act::Detach { id: other.clone() }, merging(&name), Act::Rebase { name }, Act::Pick { ids: vec![other] }] {
            assert!(refuses(&f, act).starts_with("[ignored] .env"));
            assert_eq!(content(&f.repo, ".env"), "SECRET\n");
        }
    }

    #[test]
    fn commits_you_leave_without_a_branch_are_told() {
        let f = with("detached", &[("a.txt", "1\n")]);
        let first = read(&f.repo).unwrap().head;
        one(&f, Act::Detach { id: first.clone() });
        assert_eq!(read(&f.repo).unwrap().branch, "");
        assert_eq!(one(&f, Act::Switch { name: "main".into() }).left, None);
        one(&f, Act::Detach { id: first });
        commit_file(&f.repo, "a.txt", "2\n");
        commit_file(&f.repo, "a.txt", "3\n");
        let mine = read(&f.repo).unwrap().head;
        // It goes there all the same, as git does, and says which ones nobody has now.
        assert_eq!(one(&f, Act::Switch { name: "main".into() }).left, Some((mine.clone(), 2)));
        assert_eq!(read(&f.repo).unwrap().branch, "main");
        one(&f, Act::Branch { name: "kept".into(), at: mine.clone(), switch: false });
        assert_eq!(alone(&f.repo, "kept").unwrap(), 2);
        one(&f, Act::Detach { id: mine });
        assert_eq!(one(&f, Act::Switch { name: "main".into() }).left, None, "a branch has them");
    }

    #[test]
    fn a_removed_branch_or_tag_comes_back_as_it_was() {
        let f = with("undo", &[("a.txt", "1\n")]);
        git(Some(&f.repo), &["update-ref", "refs/remotes/origin/work", "HEAD"]).unwrap();
        one(&f, Act::Branch { name: "work".into(), at: "refs/remotes/origin/work".into(), switch: false });
        let branch = || refs(&f.repo).unwrap().branches.into_iter().find(|b| b.name == "work").map(|b| (b.id, b.upstream));
        let before = branch().unwrap();
        assert_eq!(before.1, "origin/work", "it has the same name, so it follows that one");
        let undo = one(&f, Act::DropRef { name: "refs/heads/work".into() }).undo.unwrap();
        assert!(branch().is_none());
        one(&f, undo);
        assert_eq!(branch().unwrap(), before);
        assert!(super::act(&f.repo, Act::DropRef { name: "refs/heads/main".into() }).is_err(), "you are on it");

        one(&f, Act::Tag { name: "v1".into(), at: "HEAD".into(), message: "The first one".into() });
        let undo = one(&f, Act::DropRef { name: "refs/tags/v1".into() }).undo.unwrap();
        assert!(refs(&f.repo).unwrap().tags.is_empty());
        one(&f, undo);
        assert_eq!(refs(&f.repo).unwrap().tags[0].id, read(&f.repo).unwrap().head);
        assert!(git(Some(&f.repo), &["tag", "-n"]).unwrap().contains("The first one"));
        one(&f, Act::Rename { name: "work".into(), to: "job".into() });
        one(&f, Act::Follow { name: "job".into(), upstream: String::new() });
        assert_eq!(refs(&f.repo).unwrap().branches.iter().find(|b| b.name == "job").unwrap().upstream, "");
    }

    #[test]
    fn merging_and_rebasing_leave_pushed_commits_alone() {
        let f = with("merge", &[("a.txt", "1\n")]);
        one(&f, Act::Branch { name: "side".into(), at: "HEAD".into(), switch: true });
        commit_file(&f.repo, "b.txt", "b\n");
        one(&f, Act::Switch { name: "main".into() });
        commit_file(&f.repo, "c.txt", "c\n");
        let side = "refs/heads/side".to_string();
        one(&f, merging(&side));
        assert_eq!(git(Some(&f.repo), &["log", "-1", "--format=%s"]).unwrap(), "Merge branch 'side'\n");
        assert!(refuses(&f, merging(&side)).contains("already"));

        one(&f, Act::Switch { name: "side".into() });
        commit_file(&f.repo, "d.txt", "d\n");
        one(&f, Act::Rebase { name: "refs/heads/main".into() });
        assert_eq!(apart(&f.repo, "main", "side").unwrap(), (0, 1));
        git(Some(&f.repo), &["update-ref", "refs/remotes/origin/side", "side"]).unwrap();
        one(&f, Act::Switch { name: "main".into() });
        commit_file(&f.repo, "e.txt", "e\n");
        one(&f, Act::Switch { name: "side".into() });
        let head = read(&f.repo).unwrap().head;
        assert!(refuses(&f, Act::Rebase { name: "refs/heads/main".into() }).starts_with("[pushed]"));
        assert_eq!(read(&f.repo).unwrap().head, head);
    }

    #[test]
    fn a_branch_comes_in_the_way_you_choose() {
        let f = with("ways", &[("a.txt", "1\n")]);
        let log = |f: &Fixture| git(Some(&f.repo), &["log", "--format=%s %p"]).unwrap().lines().map(|line| (line.split(' ').next().unwrap().to_string(), line.split(' ').count())).collect::<Vec<_>>();
        one(&f, Act::Branch { name: "side".into(), at: "HEAD".into(), switch: true });
        commit_file(&f.repo, "b.txt", "b\n");
        git(Some(&f.repo), &["commit", "-q", "--amend", "-m", "b\n\nwhy"]).unwrap();
        commit_file(&f.repo, "c.txt", "c\n");
        one(&f, Act::Switch { name: "main".into() });
        let side = "refs/heads/side";
        let to = |how, message: &str| Act::Merge { name: side.into(), how, message: message.into() };
        let head = read(&f.repo).unwrap().head;

        let will = coming(&f.repo, side).unwrap();
        assert_eq!((will.own, will.count, will.always, will.commits.len()), (0, 2, false, 2));
        assert_eq!((will.commits[0].subject.as_str(), will.commits[0].body.as_str()), ("b", "why"));

        // It only moves ahead, unless you want the commit. Undo works for each of them.
        git(Some(&f.repo), &["config", "merge.ff", "false"]).unwrap();
        assert!(coming(&f.repo, side).unwrap().always);
        let done = one(&f, to(Join::Plain, ""));
        assert_eq!(read(&f.repo).unwrap().head, git(Some(&f.repo), &["rev-parse", side]).unwrap().trim());
        one(&f, done.undo.unwrap());
        let done = one(&f, to(Join::Commit, ""));
        assert_eq!(log(&f)[0], ("Merge".into(), 5));
        one(&f, done.undo.unwrap());
        assert_eq!((read(&f.repo).unwrap().head, state(&f)), (head.clone(), (vec![], vec![])));

        // One commit, and the branch isn't its parent. Not together with what is staged already.
        assert!(refuses(&f, to(Join::Squash, " ")).contains("Write"));
        put(&f, "a.txt", "2\n");
        one(&f, Act::Stage { files: list(&["a.txt"]) });
        assert!(refuses(&f, to(Join::Squash, "all")).starts_with("[dirty] a.txt"));
        one(&f, Act::Unstage { files: list(&["a.txt"]) });
        let done = one(&f, to(Join::Squash, "# all of it\n\n- b\n- c"));
        assert_eq!(git(Some(&f.repo), &["log", "-1", "--format=%B|%p"]).unwrap().trim(), format!("# all of it\n\n- b\n- c\n|{}", &head[..7]));
        assert_eq!((content(&f.repo, "c.txt"), state(&f)), ("c\n".into(), (vec![], list(&["M a.txt"]))));
        assert!(refuses(&f, to(Join::Squash, "again")).contains("already"));
        one(&f, done.undo.unwrap());
        assert_eq!((read(&f.repo).unwrap().head, state(&f)), (head, (vec![], list(&["M a.txt"]))));
    }

    #[test]
    fn a_squash_that_clashes_goes_on_or_back() {
        let f = with("squash", &[("a.txt", "1\n"), ("mine.txt", "1\n")]);
        one(&f, Act::Branch { name: "side".into(), at: "HEAD".into(), switch: true });
        commit_file(&f.repo, "a.txt", "side\n");
        commit_file(&f.repo, "new.txt", "new\n");
        one(&f, Act::Switch { name: "main".into() });
        commit_file(&f.repo, "a.txt", "main\n");
        put(&f, "mine.txt", "2\n");
        let squash = || Act::Merge { name: "refs/heads/side".into(), how: Join::Squash, message: "All of side".into() };
        let half = |f: &Fixture| read(&f.repo).unwrap().halfway.map(|h| (h.what, h.ours, h.theirs, h.abort));
        let head = read(&f.repo).unwrap().head;

        assert!(one(&f, squash()).clash);
        assert_eq!(half(&f), Some(("squash", "main".into(), "side".into(), true)));
        assert!(refuses(&f, merging("refs/heads/side")).starts_with("[halfway] A squash"));
        one(&f, Act::Abort);
        assert_eq!((half(&f), state(&f), read(&f.repo).unwrap().head), (None, (vec![], list(&["M mine.txt"])), head.clone()));
        assert!(!Path::new(&f.repo).join("new.txt").exists());

        one(&f, squash());
        assert!(refuses(&f, Act::Continue).starts_with("[marks]"));
        one(&f, Act::Take { file: "a.txt".into(), side: "theirs".into() });
        // It waits for you, also when nothing clashes any more.
        assert!(half(&f).is_some());
        assert_eq!(one(&f, Act::Continue), Done::default());
        assert_eq!((half(&f), content(&f.repo, "a.txt")), (None, "side\n".into()));
        assert_eq!(git(Some(&f.repo), &["log", "-1", "--format=%B%P"]).unwrap().trim(), format!("All of side\n{head}"));

        // Somebody ends it in a terminal.
        one(&f, Act::Reset { id: head, how: Reset::Hard });
        one(&f, squash());
        git(Some(&f.repo), &["reset", "-q", "--merge"]).unwrap();
        assert_eq!(half(&f), None);
    }

    #[test]
    fn picking_reverting_and_going_back() {
        let f = with("pick", &[("a.txt", "1\n")]);
        one(&f, Act::Branch { name: "side".into(), at: "HEAD".into(), switch: true });
        commit_file(&f.repo, "b.txt", "b\n");
        let picked = read(&f.repo).unwrap().head;
        one(&f, Act::Switch { name: "main".into() });
        commit_file(&f.repo, "c.txt", "c\n");
        one(&f, Act::Pick { ids: vec![picked.clone()] });
        assert_eq!(content(&f.repo, "b.txt"), "b\n");
        assert_eq!(refuses(&f, Act::Pick { ids: vec![picked] }), "Those changes are here already.");
        assert!(read(&f.repo).unwrap().halfway.is_none());
        let head = read(&f.repo).unwrap().head;
        assert!(refuses(&f, Act::Pick { ids: vec![head.clone()] }).contains("already in the branch"));
        one(&f, Act::Revert { id: head });
        assert!(!Path::new(&f.repo).join("b.txt").exists());

        let head = read(&f.repo).unwrap().head;
        let first = git(Some(&f.repo), &["rev-parse", "HEAD~2"]).unwrap().trim().to_string();
        let undo = one(&f, Act::Reset { id: first.clone(), how: Reset::Mixed }).undo.unwrap();
        assert_eq!((read(&f.repo).unwrap().head, state(&f)), (first.clone(), (vec![], vec![])), "one took the other back");
        one(&f, undo);
        assert_eq!((read(&f.repo).unwrap().head, state(&f)), (head, (vec![], vec![])));
        git(Some(&f.repo), &["update-ref", "refs/remotes/origin/main", "HEAD~1"]).unwrap();
        assert!(refuses(&f, Act::Reset { id: first, how: Reset::Soft }).starts_with("[pushed]"));
    }

    #[test]
    fn a_reset_keeps_what_the_commits_changed() {
        let f = with("reset", &[("a.txt", "1\n")]);
        let first = read(&f.repo).unwrap().head;
        commit_file(&f.repo, "a.txt", "2\n");
        one(&f, Act::Reset { id: first.clone(), how: Reset::Soft });
        assert_eq!(state(&f), (list(&["M a.txt"]), vec![]));
        one(&f, Act::Commit { message: "again".into(), amend: false });
        one(&f, Act::Reset { id: first, how: Reset::Mixed });
        assert_eq!((state(&f), content(&f.repo, "a.txt").as_str()), ((vec![], list(&["M a.txt"])), "2\n"));
    }

    #[test]
    fn a_hard_reset_loses_nothing() {
        let f = with("reset hard", &[("a.txt", "1\n"), ("b.txt", "1\n"), ("old.txt", "x\n")]);
        let first = read(&f.repo).unwrap().head;
        commit_file(&f.repo, "a.txt", "2\n");
        git(Some(&f.repo), &["rm", "-q", "old.txt"]).unwrap();
        git(Some(&f.repo), &["commit", "-q", "-m", "without it"]).unwrap();
        let head = read(&f.repo).unwrap().head;
        let hard = || Act::Reset { id: first.clone(), how: Reset::Hard };
        assert_eq!(after(&f.repo, &first).unwrap(), (2, 0));

        let undo = one(&f, hard()).undo.unwrap();
        assert_eq!((read(&f.repo).unwrap().head, state(&f), content(&f.repo, "a.txt").as_str()), (first.clone(), (vec![], vec![]), "1\n"));
        one(&f, undo);
        assert_eq!((read(&f.repo).unwrap().head, content(&f.repo, "a.txt").as_str()), (head.clone(), "2\n"));

        // What is in no commit yet: staged, changed after that, new, and one git doesn't know.
        put(&f, "a.txt", "3\n");
        put(&f, "added.txt", "n\n");
        one(&f, Act::Stage { files: list(&["a.txt", "added.txt"]) });
        put(&f, "a.txt", "4\n");
        fs::remove_file(Path::new(&f.repo).join("b.txt")).unwrap();
        put(&f, "notes.txt", "mine\n");
        let before = state(&f);
        let undo = one(&f, hard()).undo.unwrap();
        assert_eq!((state(&f).0, content(&f.repo, "a.txt").as_str(), content(&f.repo, "b.txt").as_str()), (vec![], "1\n", "1\n"));
        assert_eq!(content(&f.repo, "notes.txt"), "mine\n");
        assert!(!Path::new(&f.repo).join("added.txt").exists());
        for (file, was) in [("a.txt", "4\n"), ("added.txt", "n\n")] {
            let kept = trash::kept(&Path::new(&f.repo).join(file));
            assert_eq!(fs::read_to_string(&kept).unwrap(), was);
            fs::remove_file(kept).unwrap();
        }
        one(&f, undo);
        assert_eq!((read(&f.repo).unwrap().head, state(&f), content(&f.repo, "a.txt").as_str()), (head.clone(), before, "4\n"));
        assert!(refs(&f.repo).unwrap().stashes.is_empty());

        // Git would write over this one, and has no copy of it.
        put(&f, "old.txt", "mine too\n");
        assert!(refuses(&f, hard()).starts_with("[dirty] old.txt"));
        assert_eq!((read(&f.repo).unwrap().head, content(&f.repo, "old.txt").as_str(), content(&f.repo, "a.txt").as_str()), (head, "mine too\n", "4\n"));

        git(Some(&f.repo), &["update-ref", "refs/remotes/origin/main", "HEAD~1"]).unwrap();
        assert_eq!(after(&f.repo, &first).unwrap(), (2, 1));
    }

    #[test]
    fn remotes_hide_passwords_and_keep_them() {
        let f = with("remotes", &[("a.txt", "1\n")]);
        let secret = "https://ann:ghp_secret@github.com/acme/api.git";
        one(&f, Act::Remote { name: String::new(), to: "fork".into(), url: secret.into() });
        let shown = || refs(&f.repo).unwrap().remotes.into_iter().find(|r| r.name != "origin").map(|r| (r.name, r.url)).unwrap();
        assert_eq!(shown(), ("fork".into(), "https://github.com/acme/api.git".into()));
        one(&f, Act::Remote { name: "fork".into(), to: "mine".into(), url: shown().1 });
        assert_eq!(git(Some(&f.repo), &["config", "remote.mine.url"]).unwrap().trim(), secret);
        one(&f, Act::Remote { name: "mine".into(), to: "mine".into(), url: "git@github.com:ann/api.git".into() });
        assert_eq!(shown().1, "git@github.com:ann/api.git");
        for bad in ["ext::sh -c x", "--upload-pack=x", ""] {
            assert!(super::act(&f.repo, Act::Remote { name: String::new(), to: "bad".into(), url: bad.into() }).is_err(), "{bad}");
        }
        one(&f, Act::DropRemote { name: "mine".into() });
        assert_eq!(refs(&f.repo).unwrap().remotes.len(), 1);
    }

    /// Their first letters say what happens: "k" keep, "j" join, "d" drop. A word after that is the new message.
    fn plan(f: &Fixture, order: &[(&str, &str)]) -> Act {
        let all = drafts(&f.repo).unwrap();
        let step = |(subject, how): &(&str, &str)| {
            let (how, message) = how.split_once(' ').map_or((*how, None), |(how, message)| (how, Some(message.to_string())));
            let how = match how { "k" => Fate::Keep, "j" => Fate::Join, _ => Fate::Drop };
            Step { id: all.iter().find(|d| d.subject == *subject).unwrap().id.clone(), how, message }
        };
        Act::Rewrite { steps: order.iter().map(step).collect() }
    }

    fn log(f: &Fixture) -> Vec<String> {
        git(Some(&f.repo), &["log", "--format=%s"]).unwrap().lines().map(Into::into).collect()
    }

    #[test]
    fn commits_get_another_message_order_and_number() {
        let f = with("tidy", &[("z.txt", "1\n")]);
        for file in ["a.txt", "b.txt", "c.txt"] {
            commit_file(&f.repo, file, "1\n");
        }
        let all = drafts(&f.repo).unwrap();
        assert_eq!(all.iter().map(|d| (&*d.subject, d.pushed, d.root)).collect::<Vec<_>>(), [("c.txt", false, false), ("b.txt", false, false), ("a.txt", false, false), ("first", false, true)]);
        let (head, first) = (all[0].id.clone(), all[3].id.clone());

        // Nothing asked, nothing done.
        assert_eq!(one(&f, plan(&f, &[("first", "k"), ("a.txt", "k"), ("b.txt", "k b.txt"), ("c.txt", "k")])), Done::default());
        // Only messages: what you are working on isn't touched, and what is staged stays so.
        put(&f, "a.txt", "mine\n");
        put(&f, "b.txt", "mine\n");
        one(&f, Act::Stage { files: list(&["b.txt"]) });
        let undo = one(&f, plan(&f, &[("first", "k"), ("a.txt", "k Better\n\n# why\n"), ("b.txt", "j"), ("c.txt", "k")])).undo.unwrap();
        assert_eq!(log(&f), ["c.txt", "Better", "first"]);
        assert_eq!(git(Some(&f.repo), &["log", "-1", "--format=%b", "HEAD~1"]).unwrap().trim(), "# why");
        assert_eq!(git(Some(&f.repo), &["rev-parse", "HEAD~2"]).unwrap().trim(), first, "those before it keep their ID");
        assert_eq!(state(&f), (list(&["M b.txt"]), list(&["M a.txt"])));
        one(&f, undo);
        assert_eq!((read(&f.repo).unwrap().head, state(&f)), (head.clone(), (list(&["M b.txt"]), list(&["M a.txt"]))));

        // Another order needs the files, so changes are in the way.
        let deed = plan(&f, &[("first", "k"), ("c.txt", "k"), ("b.txt", "d"), ("a.txt", "k Last")]);
        assert!(refuses(&f, deed.clone()).starts_with("[dirty]"));
        git(Some(&f.repo), &["reset", "-q", "--hard"]).unwrap();
        let undo = one(&f, deed.clone()).undo.unwrap();
        assert_eq!((log(&f), state(&f)), (list(&["Last", "c.txt", "first"]), (vec![], vec![])));
        assert!(!Path::new(&f.repo).join("b.txt").exists());
        assert!(!notes(&f.repo).exists());
        assert!(refuses(&f, deed).contains("in the meantime"));
        one(&f, undo.clone());
        assert_eq!((read(&f.repo).unwrap().head, content(&f.repo, "b.txt").as_str()), (head, "1\n"));
        assert!(refuses(&f, undo).contains("new commits"));

        // All of it in one, the first one too. It stays the first.
        one(&f, plan(&f, &[("first", "k"), ("c.txt", "k"), ("a.txt", "j"), ("b.txt", "d")]));
        assert_eq!(log(&f), ["c.txt", "first"]);
        assert_eq!(git(Some(&f.repo), &["show", "--format=", "--name-only", "HEAD"]).unwrap(), "a.txt\nc.txt\n");
        assert!(refuses(&f, plan(&f, &[("c.txt", "k"), ("first", "k")])).contains("stay the first"));
        assert!(refuses(&f, plan(&f, &[("first", "d"), ("c.txt", "k")])).contains("stay the first"));
        assert!(refuses(&f, plan(&f, &[("first", "j"), ("c.txt", "k")])).contains("no commit before"));
        assert!(refuses(&f, plan(&f, &[("first", "k "), ("c.txt", "k")])).contains("Write what"));
        one(&f, plan(&f, &[("first", "k"), ("c.txt", "j")]));
        assert_eq!((log(&f), state(&f)), (list(&["first"]), (vec![], vec![])));
    }

    #[test]
    fn a_rewrite_keeps_who_wrote_it_and_goes_on_after_a_clash() {
        let f = with("tidyclash", &[("a.txt", "1\n")]);
        commit_file(&f.repo, "a.txt", "2\n");
        git(Some(&f.repo), &["commit", "-q", "--amend", "-m", "two", "--author=Bo <bo@x.dev>", "--date=@1700000000 +0700"]).unwrap();
        commit_file(&f.repo, "b.txt", "b\n");
        commit_file(&f.repo, "a.txt", "3\n");
        let head = read(&f.repo).unwrap().head;
        let order = [("first", "k"), ("a.txt", "k"), ("b.txt", "k"), ("two", "k New words")];
        assert!(one(&f, plan(&f, &order)).clash);
        let half = read(&f.repo).unwrap().halfway.unwrap();
        assert_eq!((half.what, half.ours.as_str(), half.theirs.as_str(), half.abort), ("tidy", "main", "a.txt", true));
        one(&f, Act::Abort);
        assert_eq!((read(&f.repo).unwrap().head, notes(&f.repo).exists()), (head, false));

        assert!(one(&f, plan(&f, &order)).clash);
        one(&f, Act::Take { file: "a.txt".into(), side: "theirs".into() });
        assert!(one(&f, Act::Continue).clash);
        one(&f, Act::Take { file: "a.txt".into(), side: "theirs".into() });
        assert_eq!(one(&f, Act::Continue), Done::default());
        assert_eq!(log(&f), ["New words", "b.txt", "a.txt", "first"]);
        assert_eq!(git(Some(&f.repo), &["log", "-1", "--format=%an %ae %ad", "--date=raw"]).unwrap().trim(), "Bo bo@x.dev 1700000000 +0700");
        assert!(read(&f.repo).unwrap().halfway.is_none() && !notes(&f.repo).exists());

        // When nothing of a commit is left, its message doesn't land on the one before it.
        let f = with("tidyempty", &[("a.txt", "1\n")]);
        for text in ["2\n", "3\n"] {
            commit_file(&f.repo, "a.txt", text);
            git(Some(&f.repo), &["commit", "-q", "--amend", "-m", text.trim()]).unwrap();
        }
        commit_file(&f.repo, "b.txt", "b\n");
        assert!(one(&f, plan(&f, &[("first", "k"), ("b.txt", "k"), ("3", "k Three"), ("2", "k")])).clash);
        one(&f, Act::Take { file: "a.txt".into(), side: "ours".into() });
        let next = one(&f, Act::Continue);
        if next.clash {
            one(&f, Act::Take { file: "a.txt".into(), side: "theirs".into() });
            one(&f, Act::Continue);
        }
        assert_eq!(log(&f)[1..], ["b.txt", "first"]);
    }

    #[test]
    fn changes_go_into_an_older_commit() {
        let f = with("into", &[("a.txt", "1\n2\n3\n4\n5\n6\n7\n8\n9\n"), ("mine.txt", "1\n")]);
        commit_file(&f.repo, "b.txt", "b\n");
        commit_file(&f.repo, "a.txt", "1\n2\n3\n4\n5\n6\n7\n8\nnine\n");
        commit_file(&f.repo, "c.txt", "c\n");
        let subjects = |f: &Fixture| git(Some(&f.repo), &["log", "--format=%s"]).unwrap();
        let ids = |f: &Fixture| drafts(&f.repo).unwrap().into_iter().map(|d| d.id).collect::<Vec<_>>();
        let (was, all) = (subjects(&f), ids(&f));
        assert!(refuses(&f, Act::Into { id: all[2].clone() }).contains("Stage"));

        // Only what is staged goes, and no file changes. Its number of lines is off by one there.
        put(&f, "a.txt", "zero\n1\n2\n3\n4\n5\n6\n7\n8\nnine\n");
        put(&f, "b.txt", "b\nand more\n");
        one(&f, Act::Stage { files: list(&["a.txt", "b.txt"]) });
        put(&f, "b.txt", "b\nand more\nnot yet\n");
        put(&f, "mine.txt", "2\n");
        assert_eq!(drafts(&f.repo).unwrap().iter().map(|d| d.near).collect::<Vec<_>>(), [false, true, true, true]);
        let before = state(&f);
        let done = one(&f, Act::Into { id: all[2].clone() });
        assert_eq!((subjects(&f), state(&f)), (was.clone(), (vec![], list(&["M b.txt", "M mine.txt"]))));
        assert_eq!(git(Some(&f.repo), &["show", "--format=", "--name-only", "HEAD~2"]).unwrap(), "a.txt\nb.txt\n");
        assert_eq!(git(Some(&f.repo), &["show", "HEAD~2:a.txt"]).unwrap(), "zero\n1\n2\n3\n4\n5\n6\n7\n8\n9\n");
        assert_eq!(git(Some(&f.repo), &["show", "HEAD~1:a.txt"]).unwrap(), "zero\n1\n2\n3\n4\n5\n6\n7\n8\nnine\n");
        assert_eq!(ids(&f)[3], all[3]);
        one(&f, done.undo.unwrap());
        assert_eq!((ids(&f), state(&f)), (all.clone(), before));
        assert_eq!(content(&f.repo, "b.txt"), "b\nand more\nnot yet\n");

        // Into the last one, and into the very first.
        one(&f, Act::Into { id: all[0].clone() });
        assert_eq!((subjects(&f), ids(&f)[1].clone()), (was.clone(), all[1].clone()));
        put(&f, "mine.txt", "3\n");
        one(&f, Act::Stage { files: list(&["mine.txt"]) });
        one(&f, Act::Into { id: ids(&f)[3].clone() });
        assert_eq!(git(Some(&f.repo), &["show", "HEAD~3:mine.txt"]).unwrap(), "3\n");
        assert_eq!(subjects(&f), was);

        // One that is on the host only when you are sure.
        git(Some(&f.repo), &["update-ref", "refs/remotes/origin/main", "HEAD~1"]).unwrap();
        put(&f, "mine.txt", "4\n");
        one(&f, Act::Stage { files: list(&["mine.txt"]) });
        let old = ids(&f)[1].clone();
        assert!(refuses(&f, Act::Into { id: old.clone() }).starts_with("[pushed]"));
        assert_eq!(state(&f).0, ["M mine.txt"]);
        assert!(!one(&f, Act::Anyway { deed: Box::new(Act::Into { id: old }) }).clash);
        assert_eq!(subjects(&f), was);
    }

    /// Git starts a few times for all of them, and what it makes is the same as one by one.
    #[test]
    fn many_new_commits_in_one_go_are_as_one_by_one() {
        let f = with("into-chain", &[("a.txt", "1\n2\n3\n4\n5\n6\n"), ("deep/in/it.txt", "1\n"), ("old name.txt", "x\n"), ("spot", "a file first\n")]);
        let at = Path::new(&f.repo);
        let commits = [("Ann Lee <ann@home.example>", "คำอธิบาย\n\nmark :1\nfrom here\n\n  - as it is"), ("O'Neil \"Bo\" Ö. <>", "commit refs/heads/x"), ("Sam <sam@acme.example>", ""), ("Sam <sam@acme.example>", "the same file"), ("Sam <sam@acme.example>", "last")];
        for (n, (who, message)) in commits.into_iter().enumerate() {
            fs::write(at.join("deep/in/it.txt"), format!("{n}\n")).unwrap();
            if n == 3 {
                put(&f, "a.txt", "1\n2\n3\n4\n5\nsix\n");
            }
            run(&f.repo, &["commit", "-q", "-a", "--allow-empty-message", "--author", who, "--date", &format!("{} +0530", 1_700_000_000 + n), "-m", message]).unwrap();
        }
        let many = commits.len();
        let (mut olds, head) = (last(&f.repo, many).unwrap(), known(&f.repo, "HEAD").unwrap());
        olds.reverse();
        let raw = |id: &str| {
            let all = git(Some(&f.repo), &["cat-file", "commit", id]).unwrap();
            all.split_inclusive('\n').filter(|line| !line.starts_with("committer ") && !line.starts_with("parent ")).collect::<String>()
        };
        let line = |id: &str| (0..many).map(|n| raw(&format!("{id}~{n}"))).collect::<Vec<_>>();
        let show = |what: &str| git(Some(&f.repo), &["show", what]).unwrap();

        put(&f, "a.txt", "one\n2\n3\n4\n5\nsix\n");
        put(&f, "deep/new ä.txt", "new\n");
        fs::remove_file(at.join("old name.txt")).unwrap();
        run(&f.repo, &["add", "-A"]).unwrap();
        run(&f.repo, &["commit", "-q", "-m", "fixup"]).unwrap();
        let made = known(&f.repo, "HEAD").unwrap();
        let refs = git(Some(&f.repo), &["for-each-ref"]).unwrap();
        let fast = slipped(&f.repo, &olds, &made).unwrap().unwrap();
        run(&f.repo, &["config", "i18n.commitEncoding", "UTF-8"]).unwrap();
        assert_eq!(line(&fast), line(&slipped(&f.repo, &olds, &made).unwrap().unwrap()));
        run(&f.repo, &["config", "--unset", "i18n.commitEncoding"]).unwrap();
        for n in 0..many {
            let old = many - 1 - n;
            assert_eq!(show(&format!("{fast}~{n}:a.txt")), format!("one\n2\n3\n4\n5\n{}\n", if old >= 3 { "six" } else { "6" }));
            assert_eq!(show(&format!("{fast}~{n}:deep/in/it.txt")), format!("{old}\n"));
            assert_eq!(git(Some(&f.repo), &["ls-tree", "-r", "-z", "--name-only", &format!("{fast}~{n}")]).unwrap(), "a.txt\0deep/in/it.txt\0deep/new ä.txt\0spot\0");
        }
        assert_eq!(known(&f.repo, &format!("{fast}~{many}")).unwrap(), known(&f.repo, &format!("{head}~{many}")).unwrap());
        assert_eq!(git(Some(&f.repo), &["for-each-ref"]).unwrap(), refs);
        run(&f.repo, &["fsck", "--strict", &fast]).unwrap();

        // A new file where one stood in its way until the last commit. It doesn't fit, and nothing goes missing for it.
        run(&f.repo, &["reset", "-q", "--hard", &head]).unwrap();
        run(&f.repo, &["rm", "-q", "spot"]).unwrap();
        run(&f.repo, &["commit", "-q", "-m", "make room"]).unwrap();
        let mut olds = last(&f.repo, 3).unwrap();
        olds.reverse();
        fs::create_dir(at.join("spot")).unwrap();
        put(&f, "spot/in.txt", "1\n");
        run(&f.repo, &["add", "-A"]).unwrap();
        run(&f.repo, &["commit", "-q", "-m", "fixup"]).unwrap();
        assert_eq!(slipped(&f.repo, &olds, &known(&f.repo, "HEAD").unwrap()).unwrap(), None);
        // The other way around: a file comes later where the new one is already.
        let mut olds = last(&f.repo, 1).unwrap();
        for (n, what) in ["spot/in.txt", "spot"].into_iter().enumerate() {
            if n == 1 {
                run(&f.repo, &["rm", "-q", "-r", "spot"]).unwrap();
            }
            put(&f, what, "2\n");
            run(&f.repo, &["add", "-A"]).unwrap();
            run(&f.repo, &["commit", "-q", "-m", what]).unwrap();
            olds.insert(n + 1, last(&f.repo, 1).unwrap().remove(0));
        }
        run(&f.repo, &["rm", "-q", "spot"]).unwrap();
        fs::create_dir(at.join("spot")).unwrap();
        put(&f, "spot/other.txt", "1\n");
        run(&f.repo, &["add", "-A"]).unwrap();
        run(&f.repo, &["commit", "-q", "-m", "fixup"]).unwrap();
        assert_eq!(slipped(&f.repo, &olds, &known(&f.repo, "HEAD").unwrap()).unwrap(), None);
    }

    #[test]
    fn changes_that_dont_fit_in_an_older_commit_clash() {
        let f = with("into-clash", &[("a.txt", "1\n"), ("mine.txt", "1\n")]);
        commit_file(&f.repo, "b.txt", "b\n");
        commit_file(&f.repo, "a.txt", "2\n");
        let all: Vec<_> = drafts(&f.repo).unwrap().into_iter().map(|d| d.id).collect();
        put(&f, "a.txt", "3\n");
        one(&f, Act::Stage { files: list(&["a.txt"]) });
        put(&f, "mine.txt", "2\n");
        put(&f, "new.txt", "new\n");
        let before = state(&f);
        let done = one(&f, Act::Into { id: all[1].clone() });
        assert!(done.clash && done.undo.is_none());
        assert_eq!(read(&f.repo).unwrap().halfway.unwrap().what, "tidy");
        one(&f, Act::Abort);
        assert_eq!((state(&f), read(&f.repo).unwrap().head, read(&f.repo).unwrap().halfway), (before, all[0].clone(), None));
        assert_eq!((content(&f.repo, "a.txt"), content(&f.repo, "mine.txt")), ("3\n".into(), "2\n".into()));

        one(&f, Act::Into { id: all[1].clone() });
        while read(&f.repo).unwrap().halfway.is_some() {
            if !clashing(&f.repo).is_empty() {
                one(&f, Act::Take { file: "a.txt".into(), side: "theirs".into() });
            }
            one(&f, Act::Continue);
        }
        assert_eq!(git(Some(&f.repo), &["log", "--format=%s"]).unwrap(), "a.txt\nb.txt\nfirst\n");
        assert_eq!((content(&f.repo, "mine.txt"), state(&f).0), ("2\n".into(), vec![]));
        assert_eq!(git(Some(&f.repo), &["show", "HEAD~1:a.txt"]).unwrap(), "3\n");
        assert!(!notes(&f.repo).exists() && !git_dirs(&f.repo).0.join("pushas-index-0").exists());
    }

    #[test]
    fn a_rewrite_stops_at_a_merge_and_leaves_pushed_commits_alone() {
        let f = with("tidymerge", &[("a.txt", "1\n")]);
        one(&f, Act::Branch { name: "side".into(), at: "HEAD".into(), switch: true });
        commit_file(&f.repo, "b.txt", "b\n");
        one(&f, Act::Switch { name: "main".into() });
        commit_file(&f.repo, "c.txt", "c\n");
        one(&f, merging("refs/heads/side"));
        for file in ["d.txt", "e.txt", "f.txt"] {
            commit_file(&f.repo, file, "1\n");
        }
        assert_eq!(drafts(&f.repo).unwrap().len(), 3);
        one(&f, plan(&f, &[("e.txt", "k"), ("d.txt", "k"), ("f.txt", "j")]));
        assert_eq!(log(&f)[..3], ["d.txt", "e.txt", "Merge branch 'side'"]);

        git(Some(&f.repo), &["update-ref", "refs/remotes/origin/main", "HEAD"]).unwrap();
        commit_file(&f.repo, "g.txt", "1\n");
        assert_eq!(drafts(&f.repo).unwrap().iter().map(|d| d.pushed).collect::<Vec<_>>(), [false, true, true]);
        one(&f, plan(&f, &[("e.txt", "k"), ("d.txt", "k"), ("g.txt", "k new")]));
        let deed = plan(&f, &[("e.txt", "k"), ("d.txt", "k newer"), ("new", "k")]);
        assert!(refuses(&f, deed.clone()).starts_with("[pushed]"));
        one(&f, Act::Anyway { deed: Box::new(deed) });
        assert_eq!(log(&f)[..3], ["new", "newer", "e.txt"]);
        let undo = one(&f, Act::Anyway { deed: Box::new(plan(&f, &[("e.txt", "k"), ("newer", "d"), ("new", "d")])) }).undo.unwrap();
        assert_eq!(log(&f)[0], "e.txt");
        one(&f, undo);
        assert_eq!(log(&f)[0], "new");
    }

    #[test]
    fn lines_go_one_by_one() {
        let f = with("lines", &[("a.txt", "a\nb\nc\nd\n")]);
        let index = || String::from_utf8(feed(&f.repo, &["show", ":a.txt"], b"").unwrap()).unwrap();
        let id = |staged| diff(&f.repo, &Of { staged, ..of("a.txt") }).unwrap().hunks[0].id.clone();
        let lines = |lines: &[usize], how| Act::Lines { file: "a.txt".into(), picks: [(id(how == How::Unstage), lines.to_vec())].into(), how };
        put(&f, "a.txt", "a\nB\nC\nnew\nd\n");
        assert_eq!(diff(&f.repo, &of("a.txt")).unwrap().hunks[0].text, " a\n-b\n-c\n+B\n+C\n+new\n d\n");
        let blind = diff(&f.repo, &Of { blind: true, ..of("a.txt") }).unwrap();
        assert!(!blind.parts && blind.hunks.len() == 1);
        one(&f, lines(&[1, 3], How::Stage));
        assert_eq!(index(), "a\nc\nB\nd\n");
        one(&f, lines(&[1], How::Unstage)); // b comes back
        assert_eq!(diff(&f.repo, &Of { staged: true, ..of("a.txt") }).unwrap().hunks[0].text, " a\n b\n c\n+B\n d\n");
        one(&f, Act::Unstage { files: list(&["a.txt"]) });
        let undo = one(&f, lines(&[2, 5], How::Discard)).undo.unwrap();
        assert_eq!((content(&f.repo, "a.txt").as_str(), index().as_str()), ("a\nc\nB\nC\nd\n", "a\nb\nc\nd\n"));
        one(&f, undo);
        assert_eq!(content(&f.repo, "a.txt"), "a\nB\nC\nnew\nd\n");

        // Without a line break at the end.
        put(&f, "a.txt", "a\nb\nc\nd\ne");
        one(&f, lines(&[3], How::Stage));
        assert_eq!(index(), "a\nb\nc\nd\ne");
        one(&f, Act::Commit { message: "x".into(), amend: false });
        put(&f, "a.txt", "a\nb\nc\nd\ne\nf\n");
        assert_eq!(diff(&f.repo, &of("a.txt")).unwrap().hunks[0].text, " b\n c\n d\n-e\n\\ No newline at end of file\n+e\n+f\n");
        assert!(refuses(&f, lines(&[6], How::Stage)).contains("no line break"));
        assert_eq!(index(), "a\nb\nc\nd\ne");
        one(&f, lines(&[3, 5], How::Stage));
        assert_eq!(index(), "a\nb\nc\nd\ne\n");
    }

    #[test]
    fn a_part_goes_where_it_was_in_a_file_that_repeats_itself() {
        let block = "{\n  one\n  two\n  three\n  four\n}\n";
        let f = with("repeats", &[("a.txt", &block.repeat(12))]);
        let changed = |tens: &[usize]| {
            let mut lines: Vec<String> = block.repeat(12).lines().map(Into::into).collect();
            for at in tens.iter().rev() {
                lines.insert(at * 6 + 3, "  new".into());
            }
            lines.join("\n") + "\n"
        };
        let top = format!("{}{}", "top\n".repeat(7), changed(&[4, 8]));
        put(&f, "a.txt", &top);
        let hunks = |staged| diff(&f.repo, &Of { staged, ..of("a.txt") }).unwrap().hunks;
        let act = |id: &str, how| Act::Hunks { file: "a.txt".into(), ids: vec![id.into()], how };
        one(&f, act(&hunks(false)[2].id, How::Stage));
        assert_eq!(String::from_utf8(feed(&f.repo, &["show", ":a.txt"], b"").unwrap()).unwrap(), changed(&[8]));
        let undo = one(&f, act(&hunks(false)[1].id, How::Discard)).undo.unwrap();
        assert_eq!(content(&f.repo, "a.txt"), format!("{}{}", "top\n".repeat(7), changed(&[8])));
        one(&f, undo);
        assert_eq!(content(&f.repo, "a.txt"), top);
        one(&f, act(&hunks(true)[0].id, How::Unstage));
        assert_eq!(hunks(true), []);
    }

    #[test]
    fn a_stash_can_take_only_some_files() {
        let f = with("stashsome", &[("a.txt", "1\n"), ("b.txt", "1\n"), ("[a].txt", "1\n")]);
        for file in ["a.txt", "b.txt", "[a].txt", "new.txt", "other.txt"] {
            put(&f, file, "2\n");
        }
        one(&f, Act::Stage { files: list(&["b.txt"]) });
        one(&f, Act::Stash { message: "some".into(), files: list(&["[a].txt", "new.txt"]) });
        assert_eq!(state(&f), (list(&["M b.txt"]), list(&["M a.txt", "? other.txt"])));
        let id = refs(&f.repo).unwrap().stashes[0].id.clone();
        one(&f, Act::Unstash { id, pop: true });
        assert_eq!((content(&f.repo, "[a].txt").as_str(), content(&f.repo, "new.txt").as_str()), ("2\n", "2\n"));
    }

    /// Where the tests put what goes to the trash.
    fn trashed(f: &Fixture, file: &str) -> String {
        fs::read_to_string(trash::kept(&Path::new(&f.repo).join(file))).unwrap_or_default()
    }

    fn ask(f: &Fixture, args: &[&str]) -> String {
        git(Some(&f.repo), args).unwrap().trim().into()
    }

    #[test]
    fn a_new_file_that_is_staged_is_out_too_once_it_is_ignored() {
        let f = with("ignore staged", &[("logs/kept.log", "1\n")]);
        put(&f, "logs/new.log", "x\n");
        one(&f, Act::Stage { files: list(&["logs/new.log"]) });
        let done = one(&f, Act::Ignore { what: vec![Out::Folder("logs".into())], untrack: false });
        assert_eq!(state(&f), (vec![], list(&["? .gitignore"])), "and the one git has stays in it");
        assert_eq!(ask(&f, &["ls-files"]), "logs/kept.log");
        one(&f, done.undo.unwrap());
        assert_eq!(state(&f), (list(&["A logs/new.log"]), vec![]));
    }

    #[test]
    fn a_file_with_the_name_of_a_folder_is_not_taken_away() {
        let f = with("folder name", &[("docs/a.txt", "1\n"), ("b.txt", "1\n")]);
        let id = ask(&f, &["rev-parse", "HEAD"]);
        fs::remove_dir_all(inside(&f.repo, "docs").unwrap()).unwrap();
        put(&f, "docs", "mine\n");
        for deed in [Act::Discard { files: list(&["docs/a.txt"]) }, Act::Restore { file: "docs/a.txt".into(), id, before: false }] {
            assert!(refuses(&f, deed).starts_with("docs/a.txt was in a folder, and docs is a file now."));
            assert_eq!(content(&f.repo, "docs"), "mine\n");
        }
    }

    #[test]
    fn a_hard_reset_also_keeps_what_has_an_old_name_or_clashes() {
        let f = with("hard rename", &[("old.txt", "same\nsame\nsame\n")]);
        ask(&f, &["mv", "old.txt", "new.txt"]);
        put(&f, "old.txt", "written since\n");
        let head = ask(&f, &["rev-parse", "HEAD"]);
        one(&f, Act::Reset { id: head.clone(), how: Reset::Hard });
        assert_eq!((content(&f.repo, "old.txt").as_str(), trashed(&f, "old.txt").as_str()), ("same\nsame\nsame\n", "written since\n"));

        put(&f, "old.txt", "stashed\n");
        one(&f, Act::Stash { message: String::new(), files: vec![] });
        commit_file(&f.repo, "old.txt", "other\n");
        let stash = refs(&f.repo).unwrap().stashes.remove(0).id;
        assert!(one(&f, Act::Unstash { id: stash, pop: true }).clash);
        assert!(refuses(&f, Act::Reset { id: head, how: Reset::Hard }).starts_with("[marks]"));
        assert!(content(&f.repo, "old.txt").contains("<<<<<<<"));
    }

    #[test]
    fn a_reset_leaves_the_files_of_a_submodule_alone() {
        let f = with("reset module", &[("a.txt", "1\n")]);
        let theme = f.root.join("theme").to_str().unwrap().to_string();
        git(None, &["init", "-q", &theme]).unwrap();
        commit_file(&theme, "a.css", "1\n");
        ask(&f, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", &theme, "theme"]);
        ask(&f, &["commit", "-q", "-m", "theme"]);
        let id = ask(&f, &["rev-parse", "HEAD"]);
        commit_file(&f.repo, "a.txt", "2\n");
        ask(&f, &["config", "submodule.recurse", "true"]);
        put(&f, "theme/a.css", "mine\n");
        one(&f, Act::Reset { id, how: Reset::Hard });
        assert_eq!((content(&f.repo, "a.txt").as_str(), content(&f.repo, "theme/a.css").as_str()), ("1\n", "mine\n"));
    }

    #[cfg(unix)]
    #[test]
    fn a_file_comes_back_as_a_program_and_not_through_a_link() {
        use std::os::unix::fs::PermissionsExt;
        let f = with("put", &[("run.sh", "one\n"), ("other.txt", "other\n")]);
        let (path, first) = (inside(&f.repo, "run.sh").unwrap(), ask(&f, &["rev-parse", "HEAD"]));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        commit_file(&f.repo, "run.sh", "two\n");
        let undo = one(&f, Act::Restore { file: "run.sh".into(), id: first, before: false }).undo.unwrap();
        assert_eq!(content(&f.repo, "run.sh"), "one\n");
        one(&f, undo.clone());
        assert_eq!((content(&f.repo, "run.sh").as_str(), fs::metadata(&path).unwrap().permissions().mode() & 0o111), ("two\n", 0o111));
        fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink("other.txt", &path).unwrap();
        one(&f, undo);
        assert_eq!((content(&f.repo, "run.sh").as_str(), content(&f.repo, "other.txt").as_str()), ("two\n", "other\n"));
    }

    #[test]
    fn notes_of_another_rewrite_dont_move_the_branch() {
        let f = with("old notes", &[("a.txt", "1\n")]);
        let first = ask(&f, &["rev-parse", "HEAD"]);
        ask(&f, &["switch", "-q", "-c", "side"]);
        commit_file(&f.repo, "a.txt", "side\n");
        ask(&f, &["switch", "-q", "main"]);
        commit_file(&f.repo, "a.txt", "main\n");
        let head = ask(&f, &["rev-parse", "HEAD"]);
        // Somebody ended an older one in a terminal.
        fs::create_dir_all(notes(&f.repo)).unwrap();
        fs::write(notes(&f.repo).join(BEFORE), &first).unwrap();
        fs::write(notes(&f.repo).join("from"), &first).unwrap();
        assert!(one(&f, Act::Rebase { name: "refs/heads/side".into() }).clash);
        assert_eq!(read(&f.repo).unwrap().halfway.unwrap().what, "rebase");
        one(&f, Act::Abort);
        assert_eq!((ask(&f, &["rev-parse", "HEAD"]), state(&f)), (head, (vec![], vec![])));
    }

    #[test]
    fn a_change_finds_its_place_in_an_older_commit() {
        // A later commit changed a line close to it, and the names of two files only differ in how big their letters are.
        let f = with("into near", &[("a.txt", "1\n2\n3\n4\n5\n6\n")]);
        let id = ask(&f, &["rev-parse", "HEAD"]);
        ask(&f, &["config", "core.ignoreCase", "true"]);
        let blob = |text: &str| String::from_utf8(feed(&f.repo, &["hash-object", "-w", "--stdin"], text.as_bytes()).unwrap()).unwrap().trim().to_string();
        let add = |file: &str, text: &str| drop(ask(&f, &["-c", "core.ignoreCase=false", "update-index", "--add", "--cacheinfo", &format!("100644,{},{file}", blob(text))]));
        add("note", "small\n");
        add("Note", "big\n");
        ask(&f, &["commit", "-q", "-m", "two notes"]);
        let notes = ask(&f, &["rev-parse", "HEAD"]);
        commit_file(&f.repo, "a.txt", "1\n2\n3\n4\nfive\n6\n");
        commit_file(&f.repo, "b.txt", "b\n");

        put(&f, "a.txt", "1\n2\nthree\n4\nfive\n6\n");
        one(&f, Act::Stage { files: list(&["a.txt"]) });
        assert!(!one(&f, Act::Into { id }).clash);
        let at = |commit: &str, file: &str| ask(&f, &["show", &format!("{commit}:{file}")]);
        assert_eq!((at("HEAD~3", "a.txt").as_str(), at("HEAD", "a.txt").as_str()), ("1\n2\nthree\n4\n5\n6", "1\n2\nthree\n4\nfive\n6"));

        add("note", "smaller\n");
        let two = ask(&f, &["rev-parse", "HEAD~2"]);
        assert_ne!(two, notes);
        assert!(!one(&f, Act::Into { id: two }).clash);
        for commit in ["HEAD~2", "HEAD~1", "HEAD"] {
            assert_eq!((at(commit, "Note").as_str(), at(commit, "note").as_str()), ("big", "smaller"), "{commit}");
        }
    }

    #[test]
    fn the_oldest_commit_of_a_short_clone_stays() {
        let f = with("short", &[("a.txt", "1\n")]);
        commit_file(&f.repo, "a.txt", "2\n");
        let to = f.root.join("newest").to_str().unwrap().to_string();
        // Only with a scheme git leaves some of it out.
        let from = format!("file://{}", f.repo.replace('\\', "/").replace(' ', "%20"));
        git(None, &["clone", "-q", "--depth=1", &from, &to]).unwrap();
        let id = git(Some(&to), &["rev-parse", "HEAD"]).unwrap().trim().to_string();
        fs::write(Path::new(&to).join("a.txt"), "3\n").unwrap();
        git(Some(&to), &["add", "-A"]).unwrap();
        let step = Step { id: id.clone(), how: Fate::Keep, message: Some("better".into()) };
        for deed in [Act::Commit { message: "better".into(), amend: true }, Act::Into { id: id.clone() }, Act::Rewrite { steps: vec![step] }] {
            assert!(super::act(&to, Act::Anyway { deed: Box::new(deed) }).unwrap_err().starts_with("[shallow]"));
        }
        assert_eq!(git(Some(&to), &["rev-parse", "HEAD"]).unwrap().trim(), id);
    }

    #[test]
    fn taking_a_reset_back_keeps_what_you_did_since() {
        let f = with("back", &[("a.txt", "1\n"), ("b.txt", "1\n")]);
        let first = ask(&f, &["rev-parse", "HEAD"]);
        commit_file(&f.repo, "a.txt", "2\n");
        let head = ask(&f, &["rev-parse", "HEAD"]);
        let undo = one(&f, Act::Reset { id: first.clone(), how: Reset::Soft }).undo.unwrap();
        put(&f, "b.txt", "staged since\n");
        one(&f, Act::Stage { files: list(&["b.txt"]) });
        ask(&f, &["switch", "-q", "-c", "side"]);
        assert_eq!(refuses(&f, undo.clone()), "You are on another branch now. Go back to main first.");
        ask(&f, &["switch", "-q", "main"]);
        one(&f, undo);
        assert_eq!((ask(&f, &["rev-parse", "HEAD"]), state(&f)), (head.clone(), (list(&["M b.txt"]), vec![])));

        // One file with a part that is staged and one that isn't. Git would forget which was which.
        put(&f, "b.txt", "and more\n");
        assert!(refuses(&f, Act::Return { id: first }).starts_with("[dirty] b.txt would be written over"));
        assert_eq!((ask(&f, &["show", ":b.txt"]).as_str(), content(&f.repo, "b.txt").as_str()), ("staged since", "and more\n"));
    }
}
