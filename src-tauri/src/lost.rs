//! Finds repos, folders and keys again after they were moved or renamed.
//! A move keeps the time something was made, to the nanosecond, so that tells which one it is.

use crate::{begin::SHARED, store::Res};
use serde::Serialize;
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant, UNIX_EPOCH},
};

/// Something PushAs uses that isn't in its place.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Gone {
    /// `repo`, `folder` with an automatic account, or `key`.
    pub kind: &'static str,
    pub path: String,
    /// `drive` isn't connected, `git` is a folder that lost its .git, `moved` is all else.
    pub why: &'static str,
    /// Whose key or folder it is.
    pub account: Option<String>,
}

/// What `follow` put right.
#[derive(Debug, PartialEq, Serialize)]
pub struct Moved {
    /// As in `Gone`, or `settings` for a file of PushAs itself.
    pub kind: &'static str,
    pub name: String,
    pub to: String,
}

/// When it was made. None when it is gone, or on a disk that doesn't keep it.
pub fn born(path: &Path) -> Option<u64> {
    let made = fs::metadata(path).ok()?.created().ok()?;
    Some(made.duration_since(UNIX_EPOCH).ok()?.as_nanos() as u64).filter(|at| *at > 0)
}

/// The drive a path is on, when that is one you can take out.
fn drive(path: &Path) -> Option<PathBuf> {
    let parts = match path {
        _ if cfg!(windows) => 2,
        p if p.starts_with("/Volumes") || p.starts_with("/mnt") => 3,
        p if p.starts_with("/media") => 4,
        p if p.starts_with("/run/media") => 5,
        _ => return None,
    };
    Some(path.components().take(parts).collect())
}

pub fn why(path: &Path) -> &'static str {
    if drive(path).is_some_and(|drive| !drive.exists()) {
        "drive"
    } else if path.is_dir() {
        "git"
    } else {
        "moved"
    }
}

/// Where to look for something that was at `path`: around its old place. Not in all of a home folder, that is slow
/// and makes a Mac ask for permission.
pub fn around(path: &Path, home: &Path) -> BTreeSet<PathBuf> {
    let mut roots = BTreeSet::new();
    for root in path.ancestors().skip(1).take(2) {
        if !home.starts_with(root) {
            roots.insert(root.into());
        } else if root == home {
            let inside = fs::read_dir(home).into_iter().flatten().flatten();
            let own = inside.filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).filter(|e| {
                let name = e.file_name();
                !name.to_string_lossy().starts_with('.') && !SHARED.iter().any(|shared| name == *shared)
            });
            roots.extend(own.map(|e| e.path()));
        }
    }
    roots
}

/// Where the folders and the repos with these births are now. Folders made in one go can share a birth, then it is the outer one,
/// so what is around comes before what is inside. A .git can share it too, so repos have a list of their own.
pub fn find(roots: &BTreeSet<PathBuf>, folders: &BTreeSet<u64>, repos: &BTreeSet<u64>) -> [HashMap<u64, PathBuf>; 2] {
    let mut found = [HashMap::new(), HashMap::new()];
    let end = Instant::now() + Duration::from_secs(3);
    let mut todo: Vec<(PathBuf, u8)> = roots.iter().rev().map(|root| (root.clone(), 4)).collect();
    while let Some((dir, depth)) = todo.pop() {
        if found[0].len() == folders.len() && found[1].len() == repos.len() || Instant::now() > end {
            break;
        }
        let git = born(&dir.join(".git"));
        if let Some(at) = git.filter(|at| repos.contains(at)) {
            found[1].insert(at, dir.clone());
        }
        if let Some(at) = born(&dir).filter(|at| folders.contains(at)) {
            found[0].entry(at).or_insert(dir.clone());
        }
        if depth == 0 || git.is_some() {
            continue;
        }
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let skip = name == "node_modules" || name.to_string_lossy().starts_with('.');
            if !skip && entry.file_type().is_ok_and(|t| t.is_dir()) {
                todo.push((entry.path(), depth - 1));
            }
        }
    }
    found
}

/// The key with this birth, or the one next to the same public key when it was copied.
pub fn find_key(dirs: &[&Path], born_at: Option<u64>, public: Option<&str>) -> Option<PathBuf> {
    let mut todo: Vec<(PathBuf, u8)> = dirs.iter().map(|dir| (dir.to_path_buf(), 2)).collect();
    let mut twin = None;
    while let Some((dir, depth)) = todo.pop() {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                if depth > 0 && entry.file_type().is_ok_and(|t| t.is_dir()) {
                    todo.push((path, depth - 1));
                }
            } else if path.extension().is_some_and(|e| e == "pub") {
                let key = path.with_extension("");
                if public.is_some() && key.is_file() && same_key(fs::read_to_string(&path).ok().as_deref(), public) {
                    twin = Some(key);
                }
            } else if born_at.is_some() && born(&path) == born_at {
                return Some(path);
            }
        }
    }
    twin
}

/// Compares two public keys without the comment behind them.
pub fn same_key(one: Option<&str>, other: Option<&str>) -> bool {
    let key = |line: Option<&str>| line.map(|line| line.split_whitespace().take(2).map(String::from).collect::<Vec<_>>());
    key(one) == key(other)
}

/// What you lose with the .git of a repo, or with all of its folder.
#[derive(Default, Serialize)]
pub struct Losing {
    /// Commits that no remote has.
    pub commits: usize,
    /// Files that changed since the last commit.
    pub changes: usize,
    pub stashes: usize,
    pub remote: bool,
    /// Git can't read it, so the numbers say nothing.
    pub unknown: bool,
    /// Its git is kept in another repo, so there is none to take out.
    pub linked: bool,
    /// Other repos in the same folder.
    pub inside: Vec<String>,
    /// Submodules that keep their git in the one of this repo.
    pub modules: Vec<String>,
}

pub fn losing(repo: &str) -> Losing {
    use crate::store::git;
    let count = |args: &[&str]| -> Res<usize> { Ok(git(Some(repo), args)?.lines().count()) };
    let all = || -> Res<Losing> {
        // On a branch without commits there is no HEAD, but others can have some.
        let head = git(Some(repo), &["rev-parse", "-q", "--verify", "HEAD"]).is_ok().then_some("HEAD");
        let ids: Vec<&str> = ["rev-list"].into_iter().chain(head).chain(["--branches", "--tags", "--not", "--remotes"]).collect();
        Ok(Losing {
            commits: count(&ids)?,
            changes: count(&["status", "--porcelain", "--ignore-submodules=dirty"])?,
            stashes: count(&["stash", "list"])?,
            remote: count(&["remote"])? > 0,
            ..Default::default()
        })
    };
    let linked = Path::new(repo).join(".git").is_file();
    Losing { linked, ..all().unwrap_or(Losing { unknown: true, ..Default::default() }) }
}
