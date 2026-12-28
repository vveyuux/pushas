//! What is around a repo: its other folders, the repos inside it, and branches nobody needs any more.

use crate::{
    fix,
    store::{git, git_dirs, text, Res},
    sync::names,
    trash,
    work::{self, inside, known, run, Act, Branch, Done},
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    thread,
};

// ---- Only some folders

/// The folders this computer has of a repo, when that isn't all of them.
pub fn only(repo: &str) -> Option<Vec<String>> {
    if !git_dirs(repo).0.join("info/sparse-checkout").exists() {
        return None;
    }
    let list = || git(Some(repo), &["-c", "core.quotePath=false", "sparse-checkout", "list"]).unwrap_or_default().lines().map(Into::into).collect();
    on(repo, "core.sparseCheckout").then(|| if on(repo, "core.sparseCheckoutCone") { list() } else { vec![] })
}

fn on(repo: &str, key: &str) -> bool {
    git(Some(repo), &["config", "--type=bool", key]).is_ok_and(|on| on.trim() == "true")
}

/// Names what waits in the room, in the order of their numbers there.
const WAITING: &str = "names";

/// Git takes a folder away with all it ignores in there, like an .env. So that waits somewhere else meanwhile.
fn aside<T>(repo: &str, folders: &[String], work: impl FnOnce() -> Res<T>) -> Res<T> {
    let room = git_dirs(repo).0.join("pushas-aside");
    back(repo, &room)?; // from a time the app ended halfway
    let ignored = names(repo, &["ls-files", "-o", "-i", "--exclude-standard", "--directory", "-z"])?;
    let goes = |file: &&String| file.trim_end_matches('/').contains('/') && !folders.iter().any(|folder| file.starts_with(&format!("{folder}/")));
    let files: Vec<&str> = ignored.iter().filter(goes).map(|file| file.trim_end_matches('/')).collect();
    fs::create_dir_all(&room).map_err(text)?;
    fs::write(room.join(WAITING), files.join("\0")).map_err(text)?;
    let stuck = files.iter().enumerate().find(|(n, file)| fs::rename(Path::new(repo).join(file), room.join(n.to_string())).is_err());
    let done = stuck.map_or_else(work, |(_, file)| Err(format!("Can't move {file}. A program may be using it.")));
    back(repo, &room)?;
    done
}

/// Puts everything that waits in the room back. What came in its place meanwhile stays, and this one gets another name beside it.
fn back(repo: &str, room: &Path) -> Res<()> {
    let Ok(files) = fs::read_to_string(room.join(WAITING)) else { return Ok(()) };
    let mut stuck = vec![];
    for (n, file) in files.split('\0').enumerate() {
        let from = room.join(n.to_string());
        if fs::symlink_metadata(&from).is_err() {
            continue;
        }
        let there = |to: &PathBuf| fs::symlink_metadata(to).is_ok();
        let beside = (1..).map(|n| Path::new(repo).join(format!("{file}.kept{}", if n > 1 { n.to_string() } else { String::new() })));
        let to = std::iter::once(Path::new(repo).join(file)).chain(beside).find(|to| !there(to)).unwrap_or_default();
        let _ = to.parent().map(fs::create_dir_all);
        if fs::rename(&from, &to).is_err() {
            stuck.push(format!("{file} ({})", from.display()));
        }
    }
    if !stuck.is_empty() {
        return Err(format!("Can't put these back: {}. They wait there.", stuck.join(", ")));
    }
    fs::remove_dir_all(room).map_err(text)
}

/// Leaves only these on the disk, with the files beside and above them. A file that has changes stays.
pub fn keep_only(repo: &str, folders: Option<&[String]>) -> Res<Done> {
    fix::halfway([git_dirs(repo).0])?;
    let was = only(repo);
    if was.as_ref().is_some_and(Vec::is_empty) {
        return Err("Somebody wrote down by hand which files of this repo are here. Change that in a terminal.".into());
    }
    match folders {
        None => run(repo, &["sparse-checkout", "disable"])?,
        Some([]) => return Err("Choose a folder first.".into()),
        Some(folders) => {
            let set = |more: &[&str]| fix::feed(repo, &[&["sparse-checkout", "set"], more, &["--stdin"]].concat(), (folders.join("\n") + "\n").as_bytes());
            // Before 2.35 only `init` can say that these are folders and no patterns, and `set` takes the word for one of them.
            let all = || set(&["--cone"]).and_then(|_| if on(repo, "core.sparseCheckoutCone") { Ok(vec![]) } else { run(repo, &["sparse-checkout", "init", "--cone"]).and_then(|_| set(&[])) });
            aside(repo, folders, all)?;
            String::new()
        }
    };
    Ok(Done { undo: Some(Act::Only { folders: was }), ..Default::default() })
}

// ---- Worktrees: more folders of the same repo, each on a branch of its own

#[derive(Debug, PartialEq, Serialize)]
pub struct Tree {
    pub path: String,
    /// Empty when it is on a commit and not on a branch.
    pub branch: String,
    pub id: String,
    /// The folder all of it began in, which has to stay.
    pub main: bool,
    /// It is the one you are looking at.
    pub here: bool,
    /// Somebody said that it can't go.
    pub locked: bool,
    /// The folder isn't there.
    pub gone: bool,
}

/// Empty when there is only one folder.
pub fn trees(repo: &str) -> Res<Vec<Tree>> {
    if !git_dirs(repo).1.join("worktrees").is_dir() {
        return Ok(vec![]);
    }
    let all = git(Some(repo), &["worktree", "list", "--porcelain"])?;
    let tree = |(n, lines): (usize, &str)| {
        let value = |key: &str| lines.lines().find_map(|line| line.strip_prefix(key)).map(str::trim);
        if value("bare").is_some() {
            return None; // it has no files
        }
        // Git writes slashes everywhere, also where folders have another sign between them.
        let path = Path::new(value("worktree ")?).components().collect::<PathBuf>().to_string_lossy().into_owned();
        Some(Tree {
            branch: value("branch refs/heads/").unwrap_or_default().into(),
            id: value("HEAD ").unwrap_or_default().into(),
            main: n == 0,
            here: same(&path, repo),
            locked: value("locked").is_some(),
            gone: !Path::new(&path).exists(),
            path,
        })
    };
    Ok(all.replace("\r\n", "\n").split("\n\n").enumerate().filter_map(tree).collect())
}

/// Whether two paths are the same folder, also when one of them goes through a link.
pub fn same(one: &str, other: &str) -> bool {
    let real = |path: &str| fs::canonicalize(path).ok();
    one == other || real(one).is_some_and(|one| Some(one) == real(other))
}

/// A new folder on a branch. With `at` that is a new one, which starts there.
pub fn add_tree(repo: &str, path: &str, branch: &str, at: Option<&str>) -> Res<Done> {
    let target = Path::new(path);
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    if !target.is_absolute() || !target.parent().is_some_and(Path::is_dir) {
        return Err(format!("There's no folder at {}.", target.parent().unwrap_or(target).display()));
    }
    if fs::read_dir(target).map_or(target.exists(), |mut dir| dir.next().is_some()) {
        return Err(format!("There is a folder named {name} already, with files in it."));
    }
    let mut args = vec!["worktree", "add", "-q"];
    match at {
        Some(at) => {
            work::named(repo, branch)?;
            known(repo, at)?;
            args.extend([work::track(branch, at), "-b", branch, path, at.trim_start_matches("refs/remotes/")]);
        }
        None => {
            known(repo, &format!("refs/heads/{branch}"))?;
            args.extend([path, branch]);
        }
    }
    run(repo, &args).map(|_| Done::default()).map_err(|e| taken_there(&e, branch).unwrap_or(e))
}

/// Git keeps a branch to one folder.
pub fn taken_there(e: &str, branch: &str) -> Option<String> {
    let path = e.split_once("already checked out at '").or_else(|| e.split_once("already used by worktree at '"))?.1.split('\'').next()?;
    Some(format!("{branch} is open in another folder: {path}."))
}

/// Takes a folder away, to the trash. The branch stays.
pub fn drop_tree(repo: &str, path: &str) -> Res<Done> {
    let tree = trees(repo)?.into_iter().find(|tree| same(&tree.path, path)).ok_or(format!("{path} isn't a folder of this repo any more."))?;
    let name = Path::new(path).file_name().unwrap_or_default().to_string_lossy().into_owned();
    if tree.main || tree.here {
        return Err(if tree.main { "This is the folder the others belong to, so it stays." } else { "This is the folder you are looking at. Remove it from another one." }.into());
    }
    // Git says so in the list only since 2.31.
    if tree.locked || !tree.gone && git_dirs(path).0.join("locked").exists() {
        return Err(format!("{name} is locked with git worktree lock, so it stays."));
    }
    if !tree.gone {
        if !git(Some(path), &["status", "--porcelain", "--ignore-submodules=none"])?.trim().is_empty() {
            return Err(format!("{name} has changes that aren't in a commit yet. Commit or stash them there first."));
        }
        fix::halfway([git_dirs(path).0]).map_err(|_| format!("{name} is in the middle of a merge or rebase. Finish that there first."))?;
        if tree.branch.is_empty() && lonely(path)? {
            return Err(format!("No branch has the last commits in {name}, so nobody would find them again. Make a branch there first."));
        }
        // Git keeps what is in a submodule of this folder nowhere else.
        for (module, inner) in all_modules(path)? {
            if git(Some(&inner), &["rev-list", "-n1", "HEAD", "--branches", "--not", "--remotes"])? != "" {
                return Err(format!("{module} in {name} has commits that aren't on a host yet. Push them first."));
            }
            if git(Some(&inner), &["stash", "list"])? != "" {
                return Err(format!("{module} in {name} has a stash, and that would go too. Put it back or drop it there first."));
            }
        }
        trash::put(Path::new(path)).map_err(|e| format!("Can't move {name} to the trash: {e}. It stays as it is."))?;
    }
    run(repo, &["worktree", "remove", path])?;
    let undo = Some(Act::Tree { path: path.into(), branch: tree.branch, at: None }).filter(|act| !matches!(act, Act::Tree { branch, .. } if branch.is_empty()));
    Ok(Done { undo, ..Default::default() })
}

/// Whether only the commit you are on knows the last ones.
fn lonely(repo: &str) -> Res<bool> {
    Ok(git(Some(repo), &["rev-list", "-n1", "HEAD", "--not", "--branches", "--remotes", "--tags"])? != "")
}

// ---- Submodules: repos inside this one, each at the commit it wants

#[derive(Debug, PartialEq, Serialize)]
pub struct Module {
    pub path: String,
    /// The commit this repo wants.
    pub id: String,
    /// `same`, `other` when it is on another commit, `missing` when its files never came, or `clash`.
    pub state: &'static str,
}

/// Reads what it can from the files itself, as `git submodule status` starts many programs for each of them.
pub fn modules(repo: &str) -> Res<Vec<Module>> {
    let file = Path::new(repo).join(".gitmodules");
    if !file.is_file() {
        return Ok(vec![]);
    }
    // It fails without any, and for a file that isn't right.
    let all = git(Some(repo), &["config", "-f", &file.to_string_lossy(), "-z", "--get-regexp", r"^submodule\..*\.path$"]).unwrap_or_default();
    let paths: Vec<&str> = all.split('\0').filter_map(|entry| Some(entry.split_once('\n')?.1)).filter(|path| inside(repo, path).is_ok()).collect();
    if paths.is_empty() {
        return Ok(vec![]);
    }
    let mut modules: Vec<Module> = vec![];
    // "160000 <id> <stage>\t<path>", three of them for one that clashes.
    for entry in names(repo, &[&["--literal-pathspecs", "ls-files", "-s", "-z", "--"], &paths[..]].concat())? {
        let Some((info, path)) = entry.split_once('\t') else { continue };
        let [mode, id, stage] = info.split(' ').collect::<Vec<_>>()[..] else { continue };
        if mode != "160000" || modules.last().is_some_and(|last| last.path == path) {
            continue;
        }
        let state = match head(&Path::new(repo).join(path)) {
            _ if stage != "0" => "clash",
            None => "missing",
            Some(head) if head == id => "same",
            _ => "other",
        };
        modules.push(Module { path: path.into(), id: id.into(), state });
    }
    Ok(modules)
}

/// The commit a repo is on. Most submodules have it in the file, as they aren't on a branch.
fn head(repo: &Path) -> Option<String> {
    repo.join(".git").exists().then_some(())?;
    let repo = repo.to_string_lossy();
    let head = fs::read_to_string(git_dirs(&repo).0.join("HEAD")).ok()?;
    if !head.starts_with("ref: ") {
        return Some(head.trim().into());
    }
    git(Some(&repo), &["rev-parse", "HEAD"]).ok().map(|id| id.trim().into())
}

/// The submodules that are here, with those inside them: the path, and where that is on the disk.
fn all_modules(repo: &str) -> Res<Vec<(String, String)>> {
    let mut all = vec![];
    for module in modules(repo)?.into_iter().filter(|module| module.state != "missing") {
        let at = inside(repo, &module.path)?.to_string_lossy().into_owned();
        let more = all_modules(&at)?;
        all.push((module.path.clone(), at));
        all.extend(more.into_iter().map(|(path, at)| (format!("{}/{path}", module.path), at)));
    }
    Ok(all)
}

/// Fails when a submodule would leave commits nobody finds again.
pub fn movable(repo: &str, only: Option<&str>) -> Res<()> {
    for (path, at) in all_modules(repo)?.iter().filter(|(path, _)| only.is_none_or(|only| Path::new(path).starts_with(only))) {
        if lonely(at)? {
            return Err(format!("No branch has the last commits in {path}, so nobody would find them again. Make a branch there first."));
        }
    }
    Ok(())
}

// ---- Branches that are done

#[derive(Debug, PartialEq, Serialize)]
pub struct Finished {
    pub name: String,
    pub id: String,
    pub at: u64,
    pub subject: String,
    /// `merged`: the main branch has its commits. `squashed`: it has the same change, in other commits. `gone`: only the
    /// branch on the host was removed. `same`: it has nothing of its own, as a new one.
    pub why: &'static str,
    /// Commits that are nowhere else but in branches.
    pub alone: usize,
    /// You are on it, or another folder is. Then it stays.
    pub open: bool,
}

/// Branches people keep, also when all of their commits are in the main one.
const LASTING: [&str; 7] = ["main", "master", "develop", "dev", "staging", "production", "trunk"];

/// The full names of the main branch, here and on the host.
fn mains(repo: &str) -> Vec<String> {
    let head = git(Some(repo), &["symbolic-ref", "-q", "refs/remotes/origin/HEAD"]).unwrap_or_default();
    let there = |name: &String| known(repo, name).is_ok();
    let both = |name: &str| [format!("refs/heads/{name}"), format!("refs/remotes/origin/{name}")].into_iter().filter(there).collect::<Vec<_>>();
    let named = head.trim().strip_prefix("refs/remotes/origin/").map(both).filter(|all| !all.is_empty());
    named.or_else(|| ["main", "master", "trunk"].into_iter().map(both).find(|all| !all.is_empty())).unwrap_or_default()
}

pub fn finished(repo: &str) -> Res<Vec<Finished>> {
    let mains = mains(repo);
    let mut merged = vec![];
    let mut tips = vec![];
    for main in &mains {
        let all = git(Some(repo), &["for-each-ref", "--format=%(refname:strip=2)", &format!("--merged={main}"), "refs/heads"])?;
        merged.extend(all.lines().map(String::from));
        tips.push(known(repo, main)?);
    }
    tips.dedup(); // here and on the host it is mostly the same commit
    let head = known(repo, "HEAD").unwrap_or_default();
    let now = sync_branch(repo);
    let left = work::refs(repo)?.branches.into_iter().filter(|Branch { name, gone, .. }| {
        let is_main = mains.iter().any(|main| *main == format!("refs/heads/{name}"));
        !is_main && !LASTING.contains(&&**name) && (*gone || merged.contains(name))
    });
    let left: Vec<_> = left.collect();
    let look = |Branch { name, id, upstream, at, subject, elsewhere, .. }: &Branch| -> Res<Finished> {
        let merged = merged.contains(name);
        let mut args = vec!["rev-list", "--count", id, "--not", "--remotes", "--tags"];
        args.extend(tips.iter().map(|id| &**id));
        if *name != now && !head.is_empty() {
            args.push(&head);
        }
        // A merged one has nothing alone, and there can be hundreds of them.
        let alone = if merged { 0 } else { git(Some(repo), &args)?.trim().parse().map_err(text)? };
        let why = match () {
            _ if merged && upstream.is_empty() && tips.contains(id) => "same",
            _ if merged => "merged",
            _ if tips.iter().any(|main| squashed(repo, main, id)) => "squashed",
            _ => "gone",
        };
        Ok(Finished { open: *name == now || *elsewhere, name: name.clone(), id: id.clone(), at: *at, subject: subject.clone(), why, alone })
    };
    // One that is gone on the host takes four calls to git, and in a big repo that is a while.
    let next = Mutex::new(left.iter().enumerate());
    let done = Mutex::new(vec![]);
    let each = || loop {
        let Some((n, branch)) = next.lock().unwrap_or_else(|e| e.into_inner()).next() else { return };
        let one = look(branch);
        done.lock().unwrap_or_else(|e| e.into_inner()).push((n, one));
    };
    thread::scope(|scope| (0..left.len().min(6)).for_each(|_| drop(scope.spawn(each))));
    let mut done = done.into_inner().unwrap_or_else(|e| e.into_inner());
    done.sort_by_key(|(n, _)| *n);
    done.into_iter().map(|(_, one)| one).collect()
}

fn sync_branch(repo: &str) -> String {
    crate::sync::on_branch(repo).unwrap_or_default()
}

/// Whether `main` has one commit with all a branch did. Hosts make that when they squash a pull request.
fn squashed(repo: &str, main: &str, id: &str) -> bool {
    let all = || {
        let base = git(Some(repo), &["merge-base", main, id]).ok()?;
        // Nobody ever sees this commit. Git only compares what it changes with every one there.
        let one = git(Some(repo), &["-c", "user.name=x", "-c", "user.email=x", "commit-tree", "--no-gpg-sign", "-m", "x", "-p", base.trim(), &format!("{id}^{{tree}}")]).ok()?;
        git(Some(repo), &["cherry", main, one.trim()]).ok()
    };
    all().is_some_and(|marks| marks.starts_with('-'))
}

/// A branch as it was, to make it again.
#[derive(Clone, Debug, serde::Deserialize, PartialEq, Serialize)]
pub struct Was {
    name: String,
    id: String,
    upstream: String,
    #[serde(default)]
    set: Vec<(String, String)>,
}

/// All of them, or none.
pub fn drop_branches(repo: &str, names: &[String]) -> Res<Done> {
    let now = sync_branch(repo);
    let all = work::refs(repo)?.branches;
    let mut was = vec![];
    for name in names {
        let branch = all.iter().find(|branch| branch.name == *name).ok_or(format!("{name} isn't there any more."))?;
        if branch.name == now || branch.elsewhere {
            return Err(format!("{name} is open in a folder, so it stays."));
        }
        was.push(Was { name: name.clone(), id: branch.id.clone(), upstream: branch.upstream.clone(), set: work::settings(repo, name) });
    }
    if was.is_empty() {
        return Ok(Done::default());
    }
    if let Err(e) = run(repo, &[&["branch", "-q", "-D", "--"][..], &names.iter().map(|name| &**name).collect::<Vec<_>>()].concat()) {
        // Git stops at one it keeps, and those before it are gone by then.
        was.retain(|one| known(repo, &format!("refs/heads/{}", one.name)).is_err());
        keep_branches(repo, &was)?;
        return Err(e);
    }
    Ok(Done { undo: Some(Act::KeepBranches { all: was }), ..Default::default() })
}

pub fn keep_branches(repo: &str, all: &[Was]) -> Res<Done> {
    // One can be there again. The others still come back.
    let all: Vec<Res<()>> = all.iter().map(|Was { name, id, upstream, set }| work::keep(repo, &format!("refs/heads/{name}"), id, upstream, set)).collect();
    all.into_iter().collect::<Res<Vec<()>>>().map(|_| Done::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::{commit_file, fixture, read, Fixture};

    fn one(f: &Fixture, act: Act) -> Done {
        work::act(&f.repo, act).unwrap()
    }

    fn refuses(f: &Fixture, act: Act) -> String {
        work::act(&f.repo, act).unwrap_err()
    }

    fn run(f: &Fixture, args: &[&str]) -> String {
        git(Some(&f.repo), args).unwrap().trim().into()
    }

    #[test]
    fn a_repo_can_have_more_folders() {
        let f = fixture("trees");
        commit_file(&f.repo, "a", "1");
        let main = run(&f, &["symbolic-ref", "--short", "HEAD"]);
        assert!(trees(&f.repo).unwrap().is_empty());
        let path = |name: &str| f.root.join(name).to_str().unwrap().to_string();
        let add = |name: &str, branch: &str, at: Option<&str>| Act::Tree { path: path(name), branch: branch.into(), at: at.map(Into::into) };
        one(&f, add("api refunds", "feature/refunds", Some("HEAD")));
        let there = trees(&f.repo).unwrap();
        assert_eq!(there.iter().map(|t| (&*t.branch, t.main, t.here, t.gone)).collect::<Vec<_>>(), [(&*main, true, true, false), ("feature/refunds", false, false, false)]);
        let two = there[1].path.clone();
        assert!(trees(&two).unwrap()[1].here, "from the other side");

        assert!(refuses(&f, add("other", "feature/refunds", None)).starts_with("feature/refunds is open in another folder: "));
        assert!(refuses(&f, Act::Switch { name: "feature/refunds".into() }).starts_with("feature/refunds is open in another folder: "));
        assert!(refuses(&f, add("api refunds", "x", Some("HEAD"))).starts_with("There is a folder named api refunds already"));
        assert!(refuses(&f, add("no/folder", "x", Some("HEAD"))).starts_with("There's no folder at "));
        assert!(refuses(&f, add("bad", "a b", Some("HEAD"))).contains("can't be a name in git"));

        fs::write(Path::new(&two).join("new"), "x").unwrap();
        assert!(refuses(&f, Act::DropTree { path: two.clone() }).starts_with("api refunds has changes that aren't in a commit yet."));
        fs::remove_file(Path::new(&two).join("new")).unwrap();
        // What git ignores isn't in the way, and it goes to the trash with the rest.
        fs::write(git_dirs(&f.repo).1.join("info/exclude"), ".env\n").unwrap();
        fs::write(Path::new(&two).join(".env"), "secret").unwrap();
        run(&f, &["worktree", "lock", &two]);
        assert!(refuses(&f, Act::DropTree { path: two.clone() }).contains("is locked"));
        run(&f, &["worktree", "unlock", &two]);
        let done = one(&f, Act::DropTree { path: two.clone() });
        assert!(!Path::new(&two).exists() && trees(&f.repo).unwrap().len() < 2);
        assert_eq!(read(trash::kept(Path::new(&two)).to_str().unwrap(), ".env"), "secret");
        one(&f, done.undo.unwrap());
        assert_eq!(read(&two, "a"), "1");

        // Without a branch its last commit would be lost.
        git(Some(&two), &["switch", "-q", "--detach"]).unwrap();
        commit_file(&two, "b", "2");
        assert!(refuses(&f, Act::DropTree { path: two.clone() }).starts_with("No branch has the last commits in api refunds"));
        let mains = trees(&f.repo).unwrap()[0].path.clone();
        assert!(work::act(&two, Act::DropTree { path: mains }).unwrap_err().starts_with("This is the folder the others belong to"));
        assert!(work::act(&two, Act::DropTree { path: two.clone() }).unwrap_err().starts_with("This is the folder you are looking at"));

        // Somebody deleted the folder. Only what git knows about it goes.
        fs::remove_dir_all(&two).unwrap();
        assert!(trees(&f.repo).unwrap()[1].gone);
        one(&f, Act::DropTree { path: two });
        assert!(trees(&f.repo).unwrap().len() < 2);
    }

    #[test]
    fn branches_that_are_done_can_go_and_come_back() {
        let f = fixture("finished");
        commit_file(&f.repo, "a", "1");
        run(&f, &["branch", "-M", "main"]);
        let branch = |name: &str, files: &[&str]| {
            run(&f, &["switch", "-q", "-c", name, "main"]);
            files.iter().for_each(|file| commit_file(&f.repo, file, "x"));
            run(&f, &["switch", "-q", "main"]);
        };
        branch("merged", &["m"]);
        branch("squashed", &["s1", "s2"]);
        branch("mine", &["g"]);
        branch("busy", &["w"]);
        branch("develop", &[]);
        run(&f, &["merge", "-q", "--no-ff", "--no-edit", "merged"]);
        run(&f, &["merge", "-q", "--squash", "squashed"]);
        run(&f, &["commit", "-q", "-m", "all of it (#12)"]);
        branch("new", &[]);
        // The host deleted what these two follow.
        for name in ["squashed", "mine"] {
            run(&f, &["config", &format!("branch.{name}.remote"), "origin"]);
            run(&f, &["config", &format!("branch.{name}.merge"), &format!("refs/heads/{name}")]);
        }
        let mut all: Vec<_> = finished(&f.repo).unwrap().into_iter().map(|b| (b.name, b.why, b.alone, b.open)).collect();
        all.sort();
        let row = |name: &str, why, alone| (name.to_string(), why, alone, false);
        assert_eq!(all, [row("merged", "merged", 0), row("mine", "gone", 1), row("new", "same", 0), row("squashed", "squashed", 2)]);

        let names = |all: &[&str]| all.iter().map(|name| name.to_string()).collect::<Vec<_>>();
        run(&f, &["switch", "-q", "mine"]);
        assert!(finished(&f.repo).unwrap().iter().any(|b| b.name == "mine" && b.open));
        assert_eq!(refuses(&f, Act::DropBranches { names: names(&["merged", "mine"]) }), "mine is open in a folder, so it stays.");
        assert_eq!(finished(&f.repo).unwrap().len(), 4, "none of them went");
        run(&f, &["switch", "-q", "main"]);
        let done = one(&f, Act::DropBranches { names: names(&["merged", "squashed", "mine"]) });
        assert_eq!(run(&f, &["branch", "--format=%(refname:short)"]).lines().count(), 4);
        one(&f, done.undo.unwrap());
        let back = finished(&f.repo).unwrap();
        assert_eq!((back.len(), back.iter().filter(|b| ["squashed", "gone"].contains(&b.why)).count()), (4, 2), "also what they follow");
    }

    #[test]
    fn a_folder_with_work_in_a_repo_inside_it_stays() {
        let f = fixture("inner");
        let path = |name: &str| f.root.join(name).to_str().unwrap().to_string();
        let (theme, icons) = (path("theme"), path("icons"));
        for (repo, file) in [(&icons, "icon"), (&theme, "a.css")] {
            git(None, &["init", "-q", repo]).unwrap();
            commit_file(repo, file, "1");
        }
        let add = |repo: &str, from: &str, name: &str| {
            git(Some(repo), &["-c", "protocol.file.allow=always", "submodule", "add", "-q", from, name]).unwrap();
            git(Some(repo), &["commit", "-q", "-m", name]).unwrap();
        };
        add(&theme, &icons, "icons");
        add(&f.repo, &theme, "theme");
        let two = path("two");
        one(&f, Act::Tree { path: two.clone(), branch: "side".into(), at: Some("HEAD".into()) });
        git(Some(&two), &["-c", "protocol.file.allow=always", "submodule", "update", "-q", "--init", "--recursive"]).unwrap();
        let inner = Path::new(&two).join("theme/icons").to_str().unwrap().to_string();
        fs::write(Path::new(&inner).join("icon"), "mine").unwrap();
        git(Some(&inner), &["stash", "-q"]).unwrap();
        assert!(refuses(&f, Act::DropTree { path: two.clone() }).starts_with("theme/icons in two has a stash"));
        git(Some(&inner), &["stash", "drop", "-q"]).unwrap();
        git(Some(&inner), &["switch", "-q", "-c", "mine"]).unwrap();
        commit_file(&inner, "icon", "2");
        git(Some(&inner), &["switch", "-q", "--detach", "HEAD~1"]).unwrap();
        assert!(refuses(&f, Act::DropTree { path: two.clone() }).starts_with("theme/icons in two has commits that aren't on a host yet"));
        commit_file(&inner, "icon", "3");
        assert!(movable(&two, None).unwrap_err().starts_with("No branch has the last commits in theme/icons"));
        assert!(movable(&two, Some("theme")).is_err(), "one that goes takes those inside it along");
        assert!(Path::new(&inner).join("icon").exists());
    }

    #[test]
    fn what_waits_aside_comes_back_after_the_app_ended() {
        let f = fixture("aside");
        for folder in ["web", "api"] {
            fs::create_dir_all(Path::new(&f.repo).join(folder)).unwrap();
            commit_file(&f.repo, &format!("{folder}/a"), "1");
        }
        fs::write(git_dirs(&f.repo).1.join("info/exclude"), ".env\n").unwrap();
        let room = git_dirs(&f.repo).0.join("pushas-aside");
        let all = |folder: &str| Act::Only { folders: Some(vec![folder.into()]) };
        fs::write(Path::new(&f.repo).join("api/.env"), "secret").unwrap();
        one(&f, all("web"));
        assert_eq!((read(&f.repo, "api/.env").as_str(), room.exists()), ("secret", false));

        // It ended between the two, and a new one was made in its place.
        fs::create_dir_all(&room).unwrap();
        fs::write(room.join(WAITING), "api/.env\0gone/.env").unwrap();
        fs::write(room.join("0"), "first").unwrap();
        fs::write(room.join("1"), "second").unwrap();
        one(&f, all("api"));
        assert_eq!((read(&f.repo, "api/.env"), read(&f.repo, "api/.env.kept"), read(&f.repo, "gone/.env")), ("secret".into(), "first".into(), "second".into()));
        assert!(!room.exists());
    }

    #[test]
    fn branches_go_together_or_not_at_all() {
        let f = fixture("half gone");
        commit_file(&f.repo, "a", "1");
        for name in ["one", "three", "two"] {
            run(&f, &["branch", name]);
            run(&f, &["config", &format!("branch.{name}.description"), &format!("about {name}")]);
        }
        let all = Act::DropBranches { names: ["one", "two", "three"].map(String::from).to_vec() };
        let there = || run(&f, &["for-each-ref", "--format=%(refname:short)", "refs/heads"]);
        // A rebase of one of them waits, so a newer git keeps that one.
        let waits = git_dirs(&f.repo).0.join("rebase-merge");
        fs::create_dir(&waits).unwrap();
        fs::write(waits.join("head-name"), "refs/heads/two").unwrap();
        fs::write(waits.join("onto"), "x").unwrap();
        // An older git, such as 2.34, lets it go. Then Undo has to bring all of them back.
        if let Ok(done) = work::act(&f.repo, all.clone()) {
            one(&f, done.undo.unwrap());
        }
        fs::remove_dir_all(&waits).unwrap();
        assert_eq!(there(), "main\none\nthree\ntwo");
        let done = one(&f, all);
        assert_eq!(there(), "main");
        // One of them is there again by the time you take it back.
        run(&f, &["branch", "one"]);
        refuses(&f, done.undo.unwrap());
        assert_eq!((there().as_str(), run(&f, &["config", "branch.two.description"]).as_str()), ("main\none\nthree\ntwo", "about two"));
    }
}
