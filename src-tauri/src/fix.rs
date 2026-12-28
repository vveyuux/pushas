//! Puts the right name and email on commits you made as another of your accounts.
//! It writes new commits and moves the branches to them. Files, the index and everything already pushed stay as they are.

use crate::{
    sign,
    store::{cant_run, command, git, text, Account, Res},
    sync::tag,
};
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
};

/// What `rewrite` would change.
#[derive(Default, Serialize)]
pub struct Fixable {
    /// Commits with a wrong email that aren't on a remote or tag.
    pub ids: Vec<String>,
    /// How many commits lose their signature. Those after a wrong one count too, because their parent changes.
    /// Not those the account signs again.
    signed: usize,
    /// Its main repo remembers a commit ID, so it has to be told about the new one.
    submodule: bool,
}

struct Old {
    id: String,
    raw: Vec<u8>,
    wrong: bool,
}

/// Which emails are wrong in a repo, and what goes in their place.
pub struct Right<'a> {
    pub account: &'a Account,
    /// Every email of yours, in lowercase.
    pub mine: Vec<String>,
}

impl Right<'_> {
    /// Whether a new version of this commit gets a signature, which says who committed it. The key says nothing about others.
    fn signs(&self, raw: &[u8]) -> bool {
        let who = header(raw).split(|b| *b == b'\n').find_map(|line| line.strip_prefix(b"committer "));
        self.account.sign && who.and_then(email).is_some_and(|(email, _)| self.mine.contains(&email))
    }

    /// The line with the account in it when it carries another email of yours.
    fn correct(&self, line: &[u8]) -> Option<Vec<u8>> {
        let who = line.strip_prefix(b"author ").or_else(|| line.strip_prefix(b"committer "))?;
        let (email, close) = email(who)?;
        if email == self.account.email.to_lowercase() || !self.mine.contains(&email) {
            return None;
        }
        let clean = |s: &str| s.replace(['<', '>', '\n'], "");
        let role = &line[..line.len() - who.len()];
        let name = format!("{} <{}", clean(&self.account.name), clean(&self.account.email));
        Some([role, name.as_bytes(), &who[close..]].concat())
    }
}

/// The email in a name with one, in lowercase, and where it ends.
fn email(who: &[u8]) -> Option<(String, usize)> {
    let open = who.iter().rposition(|b| *b == b'<')?;
    let close = who.iter().rposition(|b| *b == b'>')?;
    Some((String::from_utf8_lossy(who.get(open + 1..close)?).to_lowercase(), close))
}

/// The lines before the message.
pub fn header(raw: &[u8]) -> &[u8] {
    raw.windows(2).position(|w| w == b"\n\n").map_or(raw, |end| &raw[..end])
}

/// What can still change: the commits that aren't on a remote or tag.
const LOOSE: [&str; 4] = ["--branches", "--not", "--remotes", "--tags"];

/// The commits of `range` from the first wrong one on, parents before their children.
fn plan(repo: &str, right: &Right, range: &[&str]) -> Res<Vec<Old>> {
    let ids = git(Some(repo), &[&["rev-list", "--topo-order", "--reverse"], range].concat())?;
    let all = feed(repo, &["--no-replace-objects", "cat-file", "--batch"], ids.as_bytes())?;
    let mut rest = &all[..];
    let mut redo = HashSet::new();
    let mut plan = Vec::new();
    for id in ids.lines() {
        // "<id> commit <size>", then that many bytes and a line break.
        let end = rest.iter().position(|b| *b == b'\n').ok_or("Git stopped before the last commit.")?;
        let size = String::from_utf8_lossy(&rest[..end]).rsplit(' ').next().and_then(|n| n.parse::<usize>().ok());
        let size = size.filter(|size| end + 1 + size < rest.len()).ok_or("Git stopped before the last commit.")?;
        let raw = &rest[end + 1..end + 1 + size];
        rest = &rest[end + 2 + size..];

        let mut lines = header(raw).split(|b| *b == b'\n');
        let wrong = lines.clone().any(|line| right.correct(line).is_some());
        let moved = lines.any(|line| line.strip_prefix(b"parent ").is_some_and(|parent| redo.contains(parent)));
        if wrong || moved {
            redo.insert(id.as_bytes());
            plan.push(Old { id: id.into(), raw: raw.into(), wrong });
        }
    }
    Ok(plan)
}

/// The commits of `range` with a wrong email.
pub fn wrong(repo: &str, right: &Right, range: &[&str]) -> Res<Vec<String>> {
    Ok(plan(repo, right, range)?.into_iter().filter(|c| c.wrong).map(|c| c.id).collect())
}

pub fn fixable(repo: &str, right: &Right) -> Res<Fixable> {
    let plan = plan(repo, right, &LOOSE)?;
    if plan.is_empty() {
        return Ok(Fixable::default());
    }
    let signed = |c: &&Old| header(&c.raw).split(|b| *b == b'\n').any(|line| line.starts_with(b"gpgsig"));
    Ok(Fixable {
        signed: plan.iter().filter(signed).filter(|c| !right.signs(&c.raw)).count(),
        submodule: !git(Some(repo), &["rev-parse", "--show-superproject-working-tree"])?.trim().is_empty(),
        ids: plan.into_iter().filter(|c| c.wrong).map(|c| c.id).collect(),
    })
}

/// Names the branch of a squash that stopped halfway. Git takes its own note away with the commit, or when somebody resets.
pub const SQUASH: &str = "pushas-squash";

/// What git waits for the end of in this folder.
pub fn state(dir: &Path) -> Option<&'static str> {
    let states = [
        ("rebase-apply/applying", "patch"),
        ("rebase-merge", "rebase"),
        ("rebase-apply", "rebase"),
        ("MERGE_HEAD", "merge"),
        ("CHERRY_PICK_HEAD", "cherry-pick"),
        ("REVERT_HEAD", "revert"),
        ("sequencer", "cherry-pick"),
        ("BISECT_LOG", "bisect"),
    ];
    let squash = || (dir.join(SQUASH).exists() && dir.join("SQUASH_MSG").exists()).then_some("squash");
    states.iter().find(|(file, _)| dir.join(file).exists()).map(|(_, what)| *what).or_else(squash)
}

/// Fails when git waits in one of these folders for the end of something.
pub fn halfway(dirs: impl IntoIterator<Item = PathBuf>) -> Res<()> {
    match dirs.into_iter().find_map(|dir| state(&dir)) {
        None => Ok(()),
        Some("bisect") => Err(tag("halfway", "You are looking for a broken commit in this repo. End that first.")),
        Some(what) => Err(tag("halfway", format!("A {what} is halfway in this repo. Finish or abort it first."))),
    }
}

/// The same for what can be done while you look for a broken commit.
pub fn busy(dir: &Path) -> Res<()> {
    if state(dir) == Some("bisect") { Ok(()) } else { halfway([dir.into()]) }
}

/// Returns how many commits had a wrong email.
// shortcut: starts git once per commit, about 10 ms each. Use `git fast-import` when someone fixes thousands
pub fn rewrite(repo: &str, right: &Right) -> Res<usize> {
    let common = Path::new(repo).join(git(Some(repo), &["rev-parse", "--git-common-dir"])?.trim_end_matches(['\r', '\n']));
    let worktrees = fs::read_dir(common.join("worktrees")).into_iter().flatten().flatten().map(|entry| entry.path());
    halfway(worktrees.chain([common.clone()]))?;
    let plan = plan(repo, right, &LOOSE)?;
    // The oldest commit of a shallow clone is known by its ID, a new one would point at parents that aren't here.
    let shallow = fs::read_to_string(common.join("shallow")).unwrap_or_default();
    if shallow.lines().any(|id| plan.iter().any(|c| c.id == id)) {
        return Err(tag("shallow", "This clone is missing its older commits, and the first wrong one needs them."));
    }

    let mut new = HashMap::<&str, String>::new();
    for old in &plan {
        let head = header(&old.raw);
        let mut lines = Vec::new();
        let mut signature = false;
        for line in head.split(|b| *b == b'\n') {
            signature = line.starts_with(b"gpgsig") || (signature && line.starts_with(b" "));
            if signature {
                continue; // it was for the old content
            }
            let parent = line.strip_prefix(b"parent ").and_then(|id| new.get(std::str::from_utf8(id).ok()?));
            lines.push(match parent {
                Some(id) => format!("parent {id}").into_bytes(),
                None => right.correct(line).unwrap_or_else(|| line.into()),
            });
        }
        let mut raw = [&lines.join(&b'\n'), &old.raw[head.len()..]].concat();
        if right.signs(&old.raw) {
            raw = sign::add(&raw, right.account, old.id.len() == 64)?;
        }
        let id = feed(repo, &["hash-object", "-t", "commit", "-w", "--stdin"], &raw)?;
        new.insert(&old.id, String::from_utf8_lossy(&id).trim().into());
    }

    let heads = git(Some(repo), &["for-each-ref", "--format=%(objectname) %(refname) %(symref)", "refs/heads"])?;
    let moves: String = heads
        .lines()
        .filter_map(|line| {
            let mut parts = line.split(' ');
            let (old, name, link) = (parts.next()?, parts.next()?, parts.next()?);
            // The old ID makes git refuse when the branch got a new commit in the meantime.
            link.is_empty().then(|| new.get(old).map(|new| format!("update {name} {new} {old}\n")))?
        })
        .collect();
    feed(repo, &["update-ref", "-m", "PushAs: use the right account", "--stdin"], moves.as_bytes())?;
    Ok(plan.iter().filter(|c| c.wrong).count())
}

/// Runs git with something to read.
pub fn feed(repo: &str, args: &[&str], input: &[u8]) -> Res<Vec<u8>> {
    pipe(command("git").args(["-C", repo]).args(args), input)
}

pub fn pipe(command: &mut Command, input: &[u8]) -> Res<Vec<u8>> {
    let name = command.get_program().to_string_lossy().into_owned();
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().map_err(|e| cant_run(&name, e))?;
    let mut stdin = child.stdin.take().ok_or(format!("Can't write to {name}."))?;
    // Written on the side, or both would wait for each other once the pipes are full.
    let out = thread::scope(|scope| {
        scope.spawn(move || stdin.write_all(input));
        child.wait_with_output()
    })
    .map_err(text)?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!("{name} failed: {}", String::from_utf8_lossy(&out.stderr).trim()))
    }
}
