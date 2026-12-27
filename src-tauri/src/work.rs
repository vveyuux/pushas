//! What you do in a repo on this computer: changes, commits, branches, stashes, tags and remotes.
//! Nothing here asks a host or changes a commit that is on one. What could cost you work gives back an `Act` that undoes it,
//! or puts the files in the trash.

use crate::{
    clash, editors,
    fix::{feed, halfway},
    store::{command, git, git_dirs, output, parse_remote, text, Res},
    sync::{self, apart, covered, has_commit, names, on_branch, stopped, tag, taken},
    trash,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Component, Path, PathBuf},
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

/// Fails when a commit that would be made again, or go, is on a host already.
fn only_here(repo: &str, range: &[&str], instead: &str) -> Res<()> {
    let all: usize = git(Some(repo), &[&["rev-list", "--count"], range].concat())?.trim().parse().map_err(text)?;
    let pushed = all - loose(repo, range)?.min(all);
    if pushed == 0 { Ok(()) } else { Err(tag("pushed", format!("Commits that are already on the host would change ({pushed}), and PushAs never does that. {instead}"))) }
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
    /// `text`, `binary`, `image`, `big` or `repo`.
    pub kind: &'static str,
    pub hunks: Vec<Hunk>,
    /// Another mode, as 100755.
    pub mode: Option<String>,
    /// Its hunks can be staged one by one.
    pub parts: bool,
}

/// More than this nobody reads, and the window would have to hold it.
const MOST: usize = 6 << 20;
const PATCH: [&str; 9] =
    ["--no-ext-diff", "--no-textconv", "--no-color", "--find-renames", "-U3", "--inter-hunk-context=0", "--src-prefix=a/", "--dst-prefix=b/", "--submodule=short"];

fn is_image(file: &str) -> bool {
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
    let args = match &of.commit {
        Some(id) => vec!["show", "--format=", "--no-show-signature", "-m", "--first-parent", hex(id)?],
        None if of.staged => vec!["--no-optional-locks", "diff", "--cached"],
        None => vec!["--no-optional-locks", "diff"],
    };
    let show = ["--literal-pathspecs", "-c", "log.showRoot=true", "-c", "diff.suppressBlankEmpty=false"];
    let (options, revision) = args.split_at(if of.commit.is_some() { args.len() - 1 } else { args.len() });
    feed(repo, &[&show, options, &PATCH, revision, &["--"], &files].concat(), b"")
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
        if fs::symlink_metadata(&path).map_err(text)?.len() > MOST as u64 {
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
    if is_image(&of.file) && !of.file.to_lowercase().ends_with(".svg") || head.lines().any(|line| line.starts_with("Binary files ")) {
        return only(if is_image(&of.file) { "image" } else { "binary" });
    }
    if raw.len() > MOST {
        return only("big");
    }
    let parts = of.commit.is_none() && !["new file mode ", "deleted file mode ", "rename from ", "copy from "].iter().any(|start| line(start).is_some());
    Ok(Diff { kind: "text", hunks: hunks.into_iter().filter_map(hunk).collect(), mode, parts })
}

/// A picture as it was, or with `after` as it is.
pub fn picture(repo: &str, of: &Of, after: bool) -> Res<Vec<u8>> {
    let path = inside(repo, &of.file)?;
    let file = of.from.as_ref().filter(|_| !after).unwrap_or(&of.file);
    let from = match (&of.commit, after) {
        (Some(id), true) => format!("{}:{file}", hex(id)?),
        (Some(id), false) => format!("{}^:{file}", hex(id)?),
        (None, true) if of.staged => format!(":{file}"),
        (None, false) if of.staged => format!("HEAD:{file}"),
        (None, false) => format!(":{file}"),
        (None, true) => return on_disk(&path),
    };
    feed(repo, &["cat-file", "blob", &from], b"")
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
    /// Undoes a `Hunks` that discarded. The patch is kept in git.
    Patch { id: String },
    Commit { message: String, amend: bool },
    Stash { message: String },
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
    KeepRef { name: String, id: String, upstream: String },
    /// Which branch of a remote a branch follows, none for an empty one.
    Follow { name: String, upstream: String },
    /// By its full name.
    Merge { name: String },
    Rebase { name: String },
    Pick { id: String },
    Revert { id: String },
    /// Takes the commits after this one back. What they changed stays, with `soft` also staged.
    Reset { id: String, soft: bool },
    /// Undoes a reset.
    Back { id: String },
    Tag { name: String, at: String, message: String },
    /// Adds a remote, or changes the one named `name`.
    Remote { name: String, to: String, url: String },
    DropRemote { name: String },
    /// One side of a file that clashes, `ours` or `theirs`.
    Take { file: String, side: String },
    /// A choice for each clash in a file: `ours`, `theirs`, `both` or `none`.
    Settle { file: String, picks: Vec<String>, seen: String },
    /// They have no clashes left.
    Resolve { files: Vec<String> },
    Continue,
    Abort,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Done {
    /// Takes it back.
    pub undo: Option<Act>,
    /// It stopped halfway, because both sides changed the same lines.
    pub clash: bool,
}

/// Git with nobody there to write in an editor. In English, because `stopped` reads what it says.
pub fn run(repo: &str, args: &[&str]) -> Res<String> {
    let mut git = command("git");
    git.args(["-C", repo]).args(args);
    output(git.env("LC_ALL", "C").env("GIT_EDITOR", "true").env("GIT_SEQUENCE_EDITOR", "true").env("GIT_TERMINAL_PROMPT", "0"))
}

/// The same for many files, whatever is in their names.
fn on_files(repo: &str, args: &[&str], files: &[String]) -> Res<()> {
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
    match run(repo, args) {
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
        Act::Hunks { file, ids, how } => hunks(repo, file, &ids, how),
        Act::Patch { id } => {
            let patch = feed(repo, &["cat-file", "blob", hex(&id)?], b"")?;
            feed(repo, &["apply", "--whitespace=nowarn", "-"], &patch).map(|_| Done::default())
        }
        Act::Commit { message, amend } => commit(repo, &message, amend),
        Act::Stash { message } => {
            halfway([git_dirs(repo).0])?;
            if git(Some(repo), &["status", "--porcelain", "--ignore-submodules=all"])?.trim().is_empty() {
                return Err("There's nothing to stash.".into());
            }
            let args = ["stash", "push", "-q", "--include-untracked", "-m", message.trim()];
            done(run(repo, &args[..if message.trim().is_empty() { 4 } else { 6 }]))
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
            let track = at.strip_prefix("refs/remotes/").and_then(|far| far.split_once('/')).is_some_and(|(_, far)| far == name);
            let track = if track { "--track" } else { "--no-track" };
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
        Act::KeepRef { name, id, upstream } => {
            if !name.starts_with("refs/heads/") && !name.starts_with("refs/tags/") {
                return Err(format!("{name} isn't a branch or tag."));
            }
            // The zeros make git refuse when there is one with that name again.
            run(repo, &["update-ref", &name, hex(&id)?, &"0".repeat(id.len())])?;
            if let Some(branch) = name.strip_prefix("refs/heads/").filter(|_| !upstream.is_empty()) {
                run(repo, &["branch", "-q", &format!("--set-upstream-to={upstream}"), branch])?;
            }
            Ok(Done::default())
        }
        Act::Follow { name, upstream } => {
            known(repo, &format!("refs/heads/{name}"))?;
            let how = if upstream.is_empty() { "--unset-upstream".to_string() } else { format!("--set-upstream-to={upstream}") };
            done(run(repo, &["branch", "-q", &how, &name]))
        }
        Act::Merge { name } => merge(repo, &name),
        Act::Rebase { name } => {
            halfway([git_dirs(repo).0])?;
            on_branch(repo)?;
            let there = known(repo, &name)?;
            only_here(repo, &["HEAD", &format!("^{there}")], "Merge instead.")?;
            covered(repo, &there, None).map_err(String::from)?;
            let merges = git(Some(repo), &["rev-list", "-n1", "--merges", &format!("{there}..HEAD")])?;
            try_to(repo, &["rebase", "-q", if merges.trim().is_empty() { "--no-rebase-merges" } else { "--rebase-merges" }, &there])
        }
        Act::Pick { id } => {
            halfway([git_dirs(repo).0])?;
            let parents = parents(repo, hex(&id)?)?;
            if git(Some(repo), &["merge-base", "--is-ancestor", &id, "HEAD"]).is_ok() {
                return Err("This commit is already in the branch you are on.".into());
            }
            covered(repo, &id, parents.first().map(|p| &**p)).map_err(String::from)?;
            if parents.len() > 1 { try_to(repo, &["cherry-pick", "-m1", &id]) } else { try_to(repo, &["cherry-pick", &id]) }
        }
        Act::Revert { id } => {
            halfway([git_dirs(repo).0])?;
            let parents = parents(repo, hex(&id)?)?;
            if let Some(parent) = parents.first() {
                covered(repo, parent, Some(&id)).map_err(String::from)?;
            }
            if parents.len() > 1 { try_to(repo, &["revert", "--no-edit", "-m1", &id]) } else { try_to(repo, &["revert", "--no-edit", &id]) }
        }
        Act::Reset { id, soft } => {
            halfway([git_dirs(repo).0])?;
            on_branch(repo)?;
            let head = known(repo, "HEAD")?;
            if git(Some(repo), &["merge-base", "--is-ancestor", hex(&id)?, "HEAD"]).is_err() {
                return Err("This commit isn't in the branch you are on.".into());
            }
            only_here(repo, &["HEAD", &format!("^{id}")], "Revert them instead.")?;
            run(repo, &["reset", "-q", if soft { "--soft" } else { "--mixed" }, &id])?;
            undo(Act::Back { id: head })
        }
        Act::Back { id } => {
            if git(Some(repo), &["merge-base", "--is-ancestor", "HEAD", hex(&id)?]).is_err() {
                return Err("There are new commits here since then.".into());
            }
            done(run(repo, &["reset", "-q", "--mixed", &id]))
        }
        Act::Tag { name, at, message } => {
            named(repo, &name)?;
            let at = known(repo, &at)?;
            let message = message.trim();
            done(if message.is_empty() { run(repo, &["tag", "--no-sign", &name, &at]) } else { run(repo, &["tag", "-a", "-m", message, &name, &at]) })
        }
        Act::Remote { name, to, url } => remote(repo, &name, to.trim(), url.trim()),
        Act::DropRemote { name } => {
            is_remote(repo, &name)?;
            done(run(repo, &["remote", "remove", &name]))
        }
        Act::Take { file, side } => clash::take(repo, &file, &side).map(|_| Done::default()),
        Act::Settle { file, picks, seen } => clash::settle(repo, &file, &picks, &seen).map(|_| Done::default()),
        Act::Resolve { files } => clash::resolve(repo, &files).map(|_| Done::default()),
        Act::Continue => clash::go_on(repo),
        Act::Abort => clash::abort(repo).map(|_| Done::default()),
    }
}

/// The commit behind a name, which has to be there.
fn known(repo: &str, name: &str) -> Res<String> {
    let missing = |_| format!("{} isn't there any more.", name.trim_start_matches("refs/heads/").trim_start_matches("refs/remotes/"));
    git(Some(repo), &["rev-parse", "-q", "--verify", "--end-of-options", &format!("{name}^{{commit}}")]).map(|id| id.trim().into()).map_err(missing)
}

fn named(repo: &str, name: &str) -> Res<()> {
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
    if has_commit(repo) {
        // Only the commit you are on knows these.
        let left = git(Some(repo), &["rev-list", "--count", "HEAD", "--not", "--branches", "--remotes", "--tags", there])?;
        if left.trim() != "0" {
            return Err(tag("loose", format!("No branch has the last commits here ({}), so nobody would find them again. Make a branch for them first.", left.trim())));
        }
        covered(repo, there, None).map_err(String::from)?;
    }
    run(repo, args).map(|_| Done::default()).map_err(|e| stopped(repo, e).into())
}

fn discard(repo: &str, files: &[String]) -> Res<()> {
    let wanted: HashSet<&String> = files.iter().collect();
    let items: Vec<Item> = read(repo)?.changed.into_iter().filter(|item| wanted.contains(&item.path)).collect();
    if let Some(item) = items.iter().find(|item| item.repo) {
        return Err(format!("{} is a repo of its own. Discard its changes there.", item.path));
    }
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

fn hunks(repo: &str, file: String, ids: &[String], how: How) -> Res<Done> {
    let whole = patch(repo, &Of { file, from: None, staged: how == How::Unstage, new: false, commit: None })?;
    let (head, all) = cut(&whole);
    let chosen: Vec<&[u8]> = all.into_iter().filter(|raw| ids.contains(&id_of(raw))).collect();
    if chosen.is_empty() || chosen.len() != ids.len() {
        return Err("This file changed in the meantime. Look at it again, then choose.".into());
    }
    let some = [&[head], &chosen[..]].concat().concat();
    let args: &[&str] = match how {
        How::Stage => &["--cached"],
        How::Unstage => &["--cached", "-R"],
        How::Discard => &["-R"],
    };
    let undo = if how == How::Discard {
        let id = feed(repo, &["hash-object", "-w", "--stdin"], &some)?;
        Some(Act::Patch { id: String::from_utf8_lossy(&id).trim().into() })
    } else {
        None
    };
    feed(repo, &[&["apply", "--whitespace=nowarn"], args, &["-"]].concat(), &some)?;
    Ok(Done { undo, clash: false })
}

fn commit(repo: &str, message: &str, amend: bool) -> Res<Done> {
    if message.trim().is_empty() {
        return Err("Write what this commit does first.".into());
    }
    if !clashing(repo).is_empty() {
        return Err(tag("halfway", "Some files still clash. Choose what stays in them first."));
    }
    if amend {
        only_here(repo, &["-n1", "HEAD"], "Make a new commit instead.")?;
    }
    let args = ["commit", "-q", "-F", "-", "--amend"];
    feed(repo, &args[..if amend { 5 } else { 4 }], message.trim().as_bytes()).map(|_| Done::default()).map_err(refused)
}

/// Why git made no commit. What a hook says is all there is to go by, so it stays whole.
pub fn refused(e: String) -> String {
    let said = plain(e.trim_start_matches("git failed: "));
    if ["empty ident name", "tell me who you are", "no email was given"].iter().any(|words| said.contains(words)) {
        return "Choose an account for this repo first.".into();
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
    halfway([git_dirs(repo).0])?;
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
    let mut upstream = String::new();
    if let Some(branch) = name.strip_prefix("refs/heads/") {
        upstream = git(Some(repo), &["for-each-ref", "--format=%(upstream:short)", &name])?.trim().into();
        run(repo, &["branch", "-q", "-D", "--", branch])?;
    } else if let Some(tag) = name.strip_prefix("refs/tags/") {
        run(repo, &["tag", "-d", "--", tag])?;
    } else {
        return Err(format!("{name} isn't a branch or tag."));
    }
    Ok(Done { undo: Some(Act::KeepRef { name, id: id.trim().into(), upstream }), clash: false })
}

fn merge(repo: &str, name: &str) -> Res<Done> {
    halfway([git_dirs(repo).0])?;
    let branch = on_branch(repo)?;
    let there = known(repo, name)?;
    if apart(repo, "HEAD", &there)?.1 == 0 {
        return Err("Everything in that branch is here already.".into());
    }
    let base = git(Some(repo), &["merge-base", "HEAD", &there]).ok();
    covered(repo, &there, base.as_deref().map(str::trim)).map_err(String::from)?;
    let from = match name.strip_prefix("refs/remotes/") {
        Some(name) => format!("remote-tracking branch '{name}'"),
        None => format!("branch '{}'", name.trim_start_matches("refs/heads/")),
    };
    let into = if ["main", "master"].contains(&&*branch) { String::new() } else { format!(" into {branch}") };
    try_to(repo, &["merge", "-q", "--no-edit", "-m", &format!("Merge {from}{into}"), &there])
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
}

/// A tag with a message has the commit behind it.
const POINT: &str = "%(refname)%1f%(if)%(*objectname)%(then)%(*objectname)%(else)%(objectname)%(end)%1f%(creatordate:unix)%1f%(symref)";
const BRANCH: &str = "%1f%(upstream:short)%1f%(upstream:track,nobracket)%1f%(worktreepath)%1f%(HEAD)%1f%(subject)";

pub fn refs(repo: &str) -> Res<Refs> {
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
    Ok(Refs { branches, remotes, tags: of("refs/tags/".into()), stashes: stashes.lines().filter_map(stash).collect() })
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
    use crate::store::tests::{commit_file, fixture, read as content, Fixture};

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
        Of { file: file.into(), from: None, staged: false, new: false, commit: None }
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
        assert_eq!(e, "[check] A check of this repo stopped the commit:\n2 problems in a.txt");
        assert_eq!(state(&f).0, ["M a.txt"]);
    }

    #[test]
    fn a_stash_keeps_everything_and_comes_back() {
        let f = with("stash", &[("a.txt", "1\n"), ("b.txt", "1\n")]);
        assert!(refuses(&f, Act::Stash { message: String::new() }).contains("nothing to stash"));
        put(&f, "a.txt", "2\n");
        one(&f, Act::Stage { files: list(&["a.txt"]) });
        put(&f, "b.txt", "2\n");
        put(&f, "new.txt", "n\n");
        let before = state(&f);
        one(&f, Act::Stash { message: "half done".into() });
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
        one(&f, Act::Stash { message: String::new() });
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
        for act in [Act::Switch { name: "other".into() }, Act::Detach { id: other.clone() }, Act::Merge { name: name.clone() }, Act::Rebase { name }, Act::Pick { id: other }] {
            assert!(refuses(&f, act).starts_with("[ignored] .env"));
            assert_eq!(content(&f.repo, ".env"), "SECRET\n");
        }
    }

    #[test]
    fn commits_without_a_branch_are_not_left_behind() {
        let f = with("detached", &[("a.txt", "1\n")]);
        let first = read(&f.repo).unwrap().head;
        one(&f, Act::Detach { id: first });
        assert_eq!(read(&f.repo).unwrap().branch, "");
        one(&f, Act::Switch { name: "main".into() });
        let first = read(&f.repo).unwrap().head;
        one(&f, Act::Detach { id: first });
        commit_file(&f.repo, "a.txt", "2\n");
        assert!(refuses(&f, Act::Switch { name: "main".into() }).starts_with("[loose]"));
        one(&f, Act::Branch { name: "kept".into(), at: "HEAD".into(), switch: true });
        one(&f, Act::Switch { name: "main".into() });
        assert_eq!(alone(&f.repo, "kept").unwrap(), 1);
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
        one(&f, Act::Merge { name: side.clone() });
        assert_eq!(git(Some(&f.repo), &["log", "-1", "--format=%s"]).unwrap(), "Merge branch 'side'\n");
        assert!(refuses(&f, Act::Merge { name: side.clone() }).contains("already"));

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
    fn picking_reverting_and_going_back() {
        let f = with("pick", &[("a.txt", "1\n")]);
        one(&f, Act::Branch { name: "side".into(), at: "HEAD".into(), switch: true });
        commit_file(&f.repo, "b.txt", "b\n");
        let picked = read(&f.repo).unwrap().head;
        one(&f, Act::Switch { name: "main".into() });
        commit_file(&f.repo, "c.txt", "c\n");
        one(&f, Act::Pick { id: picked.clone() });
        assert_eq!(content(&f.repo, "b.txt"), "b\n");
        assert_eq!(refuses(&f, Act::Pick { id: picked }), "Those changes are here already.");
        assert!(read(&f.repo).unwrap().halfway.is_none());
        let head = read(&f.repo).unwrap().head;
        assert!(refuses(&f, Act::Pick { id: head.clone() }).contains("already in the branch"));
        one(&f, Act::Revert { id: head });
        assert!(!Path::new(&f.repo).join("b.txt").exists());

        let head = read(&f.repo).unwrap().head;
        let first = git(Some(&f.repo), &["rev-parse", "HEAD~2"]).unwrap().trim().to_string();
        let undo = one(&f, Act::Reset { id: first.clone(), soft: false }).undo.unwrap();
        assert_eq!((read(&f.repo).unwrap().head, state(&f)), (first.clone(), (vec![], vec![])), "one took the other back");
        one(&f, undo);
        assert_eq!((read(&f.repo).unwrap().head, state(&f)), (head, (vec![], vec![])));
        git(Some(&f.repo), &["update-ref", "refs/remotes/origin/main", "HEAD~1"]).unwrap();
        assert!(refuses(&f, Act::Reset { id: first, soft: true }).starts_with("[pushed]"));
    }

    #[test]
    fn a_reset_keeps_what_the_commits_changed() {
        let f = with("reset", &[("a.txt", "1\n")]);
        let first = read(&f.repo).unwrap().head;
        commit_file(&f.repo, "a.txt", "2\n");
        one(&f, Act::Reset { id: first.clone(), soft: true });
        assert_eq!(state(&f), (list(&["M a.txt"]), vec![]));
        one(&f, Act::Commit { message: "again".into(), amend: false });
        one(&f, Act::Reset { id: first, soft: false });
        assert_eq!((state(&f), content(&f.repo, "a.txt").as_str()), ((vec![], list(&["M a.txt"])), "2\n"));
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
}
