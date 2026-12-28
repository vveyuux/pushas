//! Everything that talks to a host with the key of an account: the first push, push, get, clone, and connecting a folder.
//! Only `replace` forces a push, and only over commits you saw before. A step that fails leaves the repo as it was.

use crate::{
    around, begin,
    fix::{self, feed, Right},
    work::{clashing, hex},
    store::{cant_run, command, finish_within, git, git_dirs, output, parse_remote, public_key, ssh_command, text, Account, Res},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashSet},
    fmt::Display,
    fs,
    io::Read,
    path::Path,
    process::{Command, Stdio},
    sync::Mutex,
    time::Duration,
};

/// An error the window has a button for. It takes the kind off again, see `kindOf` there.
pub fn tag(kind: &str, text: impl Display) -> String {
    format!("[{kind}] {text}")
}

/// Hosts that also listen for SSH on port 443, for networks that close port 22.
pub const DOORS: [(&str, &str); 3] =
    [("github.com", "ssh.github.com"), ("gitlab.com", "altssh.gitlab.com"), ("bitbucket.org", "altssh.bitbucket.org")];

pub fn door(host: &str) -> Option<&'static str> {
    DOORS.iter().find(|(name, _)| host.eq_ignore_ascii_case(name)).map(|(_, door)| *door)
}

/// What a test connects with instead of ssh, as a line for a shell, by the folder its keys are in.
#[cfg(test)]
pub static FAKES: Mutex<std::collections::BTreeMap<std::path::PathBuf, String>> = Mutex::new(std::collections::BTreeMap::new());

/// How git connects while nobody is there to answer a question.
fn ssh(account: &Account) -> String {
    #[cfg(test)]
    if let Some((_, fake)) = FAKES.lock().unwrap().iter().find(|(root, _)| Path::new(&account.key).starts_with(root)) {
        return fake.clone();
    }
    format!("{} -o BatchMode=yes -o ConnectTimeout=10 -o ServerAliveInterval=15 -o StrictHostKeyChecking=accept-new", ssh_command(&account.key))
}

/// Asks the host who the key belongs to: whether it let us in, and what it said.
pub fn knock(account: &Account) -> Res<(bool, String)> {
    let mut to = vec!["-T".to_string()];
    match door(&account.host).filter(|_| account.door) {
        // Under the name of the host, so its key is compared with the one this computer knows. They are the same on both.
        Some(door) => to.extend(["-p".into(), "443".into(), "-o".into(), format!("HostKeyAlias={}", account.host), format!("git@{door}")]),
        None => {
            if let Some(port) = account.port {
                to.extend(["-p".into(), port.to_string()]);
            }
            to.push(format!("{}@{}", account.login(), account.ssh_host()));
        }
    }
    // Then ssh says itself that the key was taken. What the host says after that is different everywhere.
    to.extend(["-o".into(), "LogLevel=VERBOSE".into()]);
    // Through a shell, as git does it, so this is the same command.
    let mut shell = if cfg!(windows) {
        let mut ssh = command("ssh");
        ssh.args(["-i", &account.key, "-o", "IdentitiesOnly=yes", "-o", "BatchMode=yes", "-o", "ConnectTimeout=10", "-o", "StrictHostKeyChecking=accept-new"]);
        ssh
    } else {
        let mut shell = command("sh");
        shell.args(["-c", &format!("{} \"$@\"", ssh(account)), "ssh"]);
        shell
    };
    let out = shell
        .args(to)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|child| finish_within(child, Duration::from_secs(20)))
        .map_err(|e| cant_run("ssh", e))?;
    let reply = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    Ok((out.status.success() || reply.contains("Authenticated to "), reply))
}

/// The host didn't answer at all.
pub fn unreachable(reply: &str) -> bool {
    let reply = reply.to_lowercase();
    ["could not resolve", "timed out", "connection refused", "no route to host", "network is unreachable", "connection closed by", "connection reset", "kex_exchange"]
        .iter()
        .any(|words| reply.contains(words))
}

/// The host shows another key than before.
pub fn strange(reply: &str) -> bool {
    let reply = reply.to_lowercase();
    ["host key verification failed", "remote host identification has changed"].iter().any(|words| reply.contains(words))
}

pub fn stranger(host: &str) -> String {
    tag("stranger", format!("{host} shows another key than this computer knows. Someone may be in between, or the host has a new one. Compare it with the one on its website before you go on."))
}

/// The host said no to the key. Tells apart a key it doesn't know from one that is locked.
pub fn denied(account: &Account) -> String {
    let (host, label) = (&account.host, &account.label);
    let locked = output(command("ssh-keygen").args(["-y", "-P", "", "-f", &account.key])).is_err_and(|e| e.contains("passphrase"));
    let body = |line: &str| line.split_whitespace().nth(1).map(String::from);
    let open = || {
        let known = output(command("ssh-add").arg("-L")).unwrap_or_default();
        let ours = public_key(&account.key).and_then(|line| body(&line));
        ours.is_some() && known.lines().any(|line| body(line) == ours)
    };
    if locked && !open() {
        tag("passphrase", format!("The key of {label} has a passphrase, and this computer hasn't unlocked it. Do that once in a terminal."))
    } else {
        tag("key", format!("{host} doesn't know this key yet. Add the public key to your account, then check again."))
    }
}

/// What git or the host said, in words that tell what to do. `access` is for when this account can't get there.
pub fn explain(e: String, account: &Account, access: String) -> String {
    let low = e.to_lowercase();
    let says = |words: &[&str]| words.iter().any(|w| low.contains(w));
    let host = &account.host;
    let remote = || {
        let lines = e.trim_start_matches("git failed: ").lines().filter_map(|l| l.strip_prefix("remote:")).map(|l| l.trim().trim_start_matches("error: ")).filter(|l| !l.is_empty());
        lines.take(6).collect::<Vec<_>>().join("\n")
    };
    if says(&["permission denied (publickey", "permission denied (password,publickey", "public key authentication failed", "too many authentication failures"]) {
        denied(account)
    } else if strange(&low) {
        stranger(host)
    } else if says(&["gh007"]) {
        tag("private", format!("{host} keeps your email private and refused these commits. Use your private address from its email page in this account, then fix the commits."))
    } else if says(&["protected branch", "gh006", "gh013", "protected branches", "denying non-fast-forward"]) {
        tag("protected", format!("{host} has rules for this branch and refused the push:\n{}", remote()))
    } else if says(&[
        "repository not found",
        "could not be found",
        "permission to ",
        "does not exist",
        "cannot find repository",
        "not authorized",
        "access denied",
        "not allowed to push code to this project",
        "not appear to be a git repository",
    ]) {
        tag("access", access)
    } else if unreachable(&low) {
        tag("network", format!("Can't reach {host}. Check your connection, then try again."))
    } else if says(&["command not found", "pre-push", "husky", "lefthook"]) {
        tag("hook", format!("A check that runs before every push in this repo stopped it. Push from your terminal to see all of it.\n{}", e.lines().last().unwrap_or_default()))
    } else {
        e
    }
}

/// Runs git with the key of an account. In English, because `explain` reads what it says.
pub fn call(repo: Option<&str>, args: &[&str], account: &Account) -> Res<String> {
    let mut git = command("git");
    if let Some(repo) = repo {
        git.args(["-C", repo]);
    }
    output(quiet(git.args(args), account))
}

fn quiet<'a>(git: &'a mut Command, account: &Account) -> &'a mut Command {
    git.env("GIT_SSH_COMMAND", ssh(account)).env("GIT_TERMINAL_PROMPT", "0").env("LC_ALL", "C")
}

fn who(account: &Account) -> &String {
    account.username.as_ref().unwrap_or(&account.label)
}

fn unseen(account: &Account, path: &str) -> String {
    format!("{} can't see {path} on {}. Check the link, or ask its owner to let {} in.", who(account), account.host, who(account))
}

pub fn shut(account: &Account) -> String {
    format!("{} can't push to this repo. Ask its owner, or use another account.", who(account))
}

/// The path of the repo behind a link, when it is on the host of the account.
pub fn repo_path(link: &str, account: &Account) -> Res<String> {
    let (host, label) = (&account.host, &account.label);
    let link = link.trim().split(['?', '#']).next().unwrap_or_default();
    let remote = parse_remote(link).or_else(|| parse_remote(&format!("https://{link}")));
    let good = |path: &str| path.contains('/') && path.chars().all(|c| c.is_ascii_alphanumeric() || "-_./~+%".contains(c));
    let Some(remote) = remote.filter(|r| good(&r.path)) else {
        return Err(format!("That isn't the link of a repo. It looks like {host}/name/repo."));
    };
    if !remote.host.eq_ignore_ascii_case(host) {
        return Err(tag("host", format!("This repo is on {}, but {label} is a {host} account.", remote.host)));
    }
    Ok(account.path(&remote.path))
}

/// Its default branch, or the first one. None when it is empty.
fn default_branch(repo: &str, account: &Account) -> Res<Option<String>> {
    let refs = call(Some(repo), &["ls-remote", "--symref", "origin", "HEAD", "refs/heads/*"], account)?;
    let named = refs.lines().find_map(|line| line.strip_prefix("ref: refs/heads/")?.strip_suffix("\tHEAD"));
    let first = || refs.lines().find_map(|line| Some(line.split_once("\trefs/heads/")?.1));
    Ok(named.or_else(first).map(Into::into))
}

/// Runs `work` in a repo without a remote that has one now, and takes it away again when that fails.
fn with_origin<T>(repo: &str, account: &Account, path: &str, work: impl FnOnce() -> Res<T>) -> Res<T> {
    if !git(Some(repo), &["remote"])?.trim().is_empty() {
        return Err("This repo already has a remote.".into());
    }
    git(Some(repo), &["remote", "add", "origin", &account.address(path)])?;
    work().inspect_err(|_| drop(git(Some(repo), &["remote", "remove", "origin"])))
}

pub fn has_commit(repo: &str) -> bool {
    git(Some(repo), &["rev-parse", "-q", "--verify", "HEAD"]).is_ok()
}

/// The branch you are on.
pub fn on_branch(repo: &str) -> Res<String> {
    let branch = git(Some(repo), &["symbolic-ref", "-q", "--short", "HEAD"]).map_err(|_| "This repo isn't on a branch. Switch to one first.")?;
    Ok(branch.trim().into())
}

/// Fails when a push to `remote` would put commits there with the wrong account. None is one that is still empty.
fn no_wrong(repo: &str, right: &Right, remote: Option<&str>) -> Res<()> {
    if !fix::fixable(repo, right)?.ids.is_empty() {
        return Err(tag("wrong", "Some commits here have the wrong account. Fix them in the history first, because after a push they stay that way."));
    }
    let tagged = fix::wrong(repo, right, &["HEAD", "--not", "--remotes"])?;
    if tagged.is_empty() {
        return Ok(());
    }
    let ask = |remote| call(Some(repo), &["ls-remote", "--tags", remote], right.account).map_err(|e| explain(e, right.account, shut(right.account)));
    let there = remote.map(ask).transpose()?.unwrap_or_default();
    let there: HashSet<&str> = there.lines().filter_map(|line| Some(line.split_once("refs/tags/")?.1)).collect();
    for id in tagged {
        let tags = git(Some(repo), &["for-each-ref", "--format=%(refname:strip=2)", "--contains", &id, "refs/tags"])?;
        // With one of them on the host everybody has the commit already.
        if !tags.lines().any(|tag| there.contains(tag)) {
            let tags = list(&tags.lines().map(Into::into).collect::<Vec<_>>());
            return Err(tag("wrong", format!("A commit with the wrong account has a tag ({tags}), so Fix leaves it alone. Delete its tags, fix it in the history, then tag it again.")));
        }
    }
    Ok(())
}

/// Pushes a repo without a remote to an empty one on the host of its account. With `commit` it makes the first commit before that.
pub fn publish(repo: &str, right: &Right, link: &str, commit: bool) -> Res<()> {
    let account = right.account;
    let path = repo_path(link, account)?;
    if has_commit(repo) {
        on_branch(repo)?;
        no_wrong(repo, right, None)?;
    } else if !commit {
        return Err("There's nothing to push yet. Make a commit in this repo first.".into());
    }
    with_origin(repo, account, &path, || {
        let access = || format!("{0} can't push to {path}. Make that repo on {1} first, signed in as {0}.", who(account), account.host);
        if default_branch(repo, account).map_err(|e| explain(e, account, access()))?.is_some() {
            return Err(tag("taken", format!("{path} already has files in it. Connect this folder to it instead.")));
        }
        if commit {
            begin::save(repo, true)?;
        }
        call(Some(repo), &["push", "-q", "-u", "origin", "HEAD"], account).map_err(|e| explain(e, account, access())).map(drop)
    })
}

/// How a folder and the repo it now belongs to came together.
#[derive(Debug, PartialEq, Serialize)]
pub struct Joined {
    /// `files` had no commits here. `same` had nothing new there, `newer` only had new ones there. `merged` had both, and in
    /// `apart` those clash. `mixed` are two projects that didn't know each other.
    pub how: &'static str,
    /// How many commits came, or files for `files` and `mixed`.
    pub came: usize,
    /// Files that are different there. Yours stayed, but in `apart` nobody chose yet.
    pub both: Vec<String>,
    /// Commits here that aren't there.
    pub ahead: usize,
    /// What .gitignore keeps out from now on.
    pub left: Vec<String>,
}

pub fn names(repo: &str, args: &[&str]) -> Res<Vec<String>> {
    Ok(git(Some(repo), args)?.split('\0').filter(|p| !p.is_empty()).map(Into::into).collect())
}

/// What has the place of a file that comes in: one with the same name, or with the name of one of its folders.
pub fn taken<'a>(repo: &str, file: &'a str) -> Option<&'a str> {
    let folders = file.match_indices('/').map(|(at, _)| &file[..at]);
    folders.chain([file]).find(|path| fs::symlink_metadata(Path::new(repo).join(path)).is_ok_and(|on_disk| *path == file || !on_disk.is_dir()))
}

/// Fails when files that .gitignore keeps out here also come from `there`. Git asks about all others, but writes over those.
/// `base` is what a merge compares both sides with, none when all of `there` gets written, as in a rebase or a switch.
pub fn covered(repo: &str, there: &str, base: Option<&str>) -> Result<(), Stopped> {
    let list = |args: &[&str]| names(repo, &[&["diff", "--name-only", "-z", "--no-renames"], args].concat());
    let mut new = list(&["--diff-filter=A", "HEAD", there])?;
    if let Some(base) = base {
        // One that was taken out of git here stays out when nobody changed it there. Only a rebase writes it, and then deletes it.
        let changed: HashSet<String> = list(&[base, there])?.into_iter().collect();
        new.retain(|file| changed.contains(file));
    }
    hidden(repo, &new)
}

/// Fails when one of these is here already and .gitignore keeps it out.
pub fn hidden(repo: &str, new: &[String]) -> Result<(), Stopped> {
    let taken: BTreeSet<&str> = new.iter().filter_map(|file| taken(repo, file)).collect();
    if taken.is_empty() {
        return Ok(());
    }
    // In lowercase, as most disks take A and a for the same file.
    let ignored = names(repo, &["ls-files", "-z", "--others", "--ignored", "--exclude-standard"])?;
    let ignored: BTreeSet<String> = ignored.iter().map(|file| file.to_lowercase()).collect();
    let lost = taken.into_iter().filter(|path| {
        let (file, folder) = (path.to_lowercase(), format!("{}/", path.to_lowercase()));
        ignored.contains(&file) || ignored.range(folder.clone()..).next().is_some_and(|inside| inside.starts_with(&folder))
    });
    let lost: Vec<String> = lost.map(Into::into).collect();
    if lost.is_empty() { Ok(()) } else { Err(Stopped::Ignored(lost)) }
}

/// The commit you both began from.
fn base(repo: &str, there: &str) -> Option<String> {
    git(Some(repo), &["merge-base", "HEAD", there]).ok().map(|id| id.trim().into())
}

/// How many commits only the first, and only the second one has.
pub fn apart(repo: &str, one: &str, other: &str) -> Res<(usize, usize)> {
    let counts = git(Some(repo), &["rev-list", "--left-right", "--count", &format!("{one}...{other}")])?;
    let mut counts = counts.split_whitespace().map(|n| n.parse().unwrap_or(0));
    Ok((counts.next().unwrap_or(0), counts.next().unwrap_or(0)))
}

/// Connects a repo without a remote to one that has something in it. Pushes nothing, and your files stay as they are.
pub fn join(repo: &str, account: &Account, link: &str) -> Res<Joined> {
    let path = repo_path(link, account)?;
    fix::halfway([git_dirs(repo).0])?;
    with_origin(repo, account, &path, || {
        let told = |e| explain(e, account, unseen(account, &path));
        let Some(main) = default_branch(repo, account).map_err(told)? else {
            return Err(tag("empty", format!("{path} is still empty, so there is nothing to connect. Push this folder to it.")));
        };
        call(Some(repo), &["fetch", "-q", "origin"], account).map_err(told)?;
        if has_commit(repo) { join_commits(repo, &main, &path) } else { join_files(repo, &main) }
    })
}

/// The files here have no commits, so they become changes on top of what is there. Only what is missing gets written.
fn join_files(repo: &str, main: &str) -> Res<Joined> {
    let (branch, there) = (format!("refs/heads/{main}"), format!("refs/remotes/origin/{main}"));
    let before = git(Some(repo), &["symbolic-ref", "HEAD"])?;
    // The zeros make git refuse when the branch is there already.
    git(Some(repo), &["update-ref", &branch, &there, &"0".repeat(git(Some(repo), &["rev-parse", &there])?.trim().len())])?;
    // Without those under a file of yours that has the name of their folder. Git would stop there, and they show up as different below.
    let missing = || -> Res<Vec<Vec<u8>>> {
        let all = feed(repo, &["ls-files", "-z", "--deleted"], b"")?;
        let all = all.split(|b| *b == 0).filter(|path| !path.is_empty());
        Ok(all.filter(|path| taken(repo, &String::from_utf8_lossy(path)).is_none()).map(<[u8]>::to_vec).collect())
    };
    let work = || {
        git(Some(repo), &["symbolic-ref", "HEAD", &branch])?;
        git(Some(repo), &["reset", "-q"])?;
        let new = missing()?;
        // Never writes over a file.
        let written = feed(repo, &["checkout-index", "-z", "-u", "-q", "--stdin"], &new.join(&0));
        // What didn't come would look like you deleted it.
        if missing()?.is_empty() { Ok(new.len()) } else { Err(written.err().unwrap_or("Git couldn't write all files.".into())) }
    };
    let came = work().inspect_err(|_| {
        let _ = git(Some(repo), &["read-tree", "--empty"]);
        let _ = git(Some(repo), &["symbolic-ref", "HEAD", before.trim()]);
        let _ = git(Some(repo), &["update-ref", "-d", &branch]);
    })?;
    git(Some(repo), &["branch", "-q", &format!("--set-upstream-to=origin/{main}")])?;
    Ok(Joined {
        how: "files",
        came,
        both: names(repo, &["diff", "--name-only", "-z"])?,
        ahead: 0,
        left: begin::guard(repo)?,
    })
}

fn join_commits(repo: &str, main: &str, path: &str) -> Res<Joined> {
    let ours = &*on_branch(repo)?;
    let known = |name: &str| git(Some(repo), &["rev-parse", "-q", "--verify", name]).is_ok();
    let main = if known(&format!("refs/remotes/origin/{ours}")) { ours } else { main };
    let there = format!("refs/remotes/origin/{main}");
    let (came, ahead) = apart(repo, &there, "HEAD")?;
    let joined = |how, came, both| Joined { how, came, both, ahead, left: vec![] };
    let mut done = if git(Some(repo), &["merge-base", "HEAD", &there]).is_ok() {
        if came == 0 {
            joined("same", 0, vec![])
        } else if ahead == 0 {
            merge(repo, &["--ff-only", &there])?;
            joined("newer", came, vec![])
        } else {
            match merge(repo, &["--no-edit", &there]) {
                Ok(()) => joined("merged", came, vec![]),
                Err(Stopped::Clash(both)) => joined("apart", came, both),
                Err(e) => return Err(e.into()),
            }
        }
    } else {
        let differ = |filter: &str| names(repo, &["diff", "--name-only", "-z", "--no-renames", &format!("--diff-filter={filter}"), "HEAD", &there]);
        let (before, new) = (differ("MT")?.len(), differ("A")?.len());
        merge(repo, &["--allow-unrelated-histories", "-X", "ours", "-m", &format!("Join with {path}"), &there]).map_err(|e| match e {
            // Git adds where a file is from to its name, as in docs~HEAD.
            Stopped::Clash(files) => {
                let files: Vec<String> = files.iter().map(|file| file.rsplit_once('~').map_or(&**file, |(name, _)| name).into()).collect();
                tag("clash", format!("{} isn't the same kind of thing on both sides, like a file here and a folder there. Rename yours, commit that, then try again.", list(&files)))
            }
            e => e.into(),
        })?;
        // An empty file of yours got what is in theirs.
        let both = differ("MT")?;
        joined("mixed", new + before - both.len(), both)
    };
    done.ahead = apart(repo, &there, "HEAD")?.1;
    // A new project on master, and a host that says main: one name is less to think about.
    let only = ours == "master" || git(Some(repo), &["for-each-ref", "refs/heads"])?.lines().count() == 1;
    if ours != main && only && !known(&format!("refs/heads/{main}")) {
        git(Some(repo), &["branch", "-m", main])?;
    }
    git(Some(repo), &["branch", "-q", &format!("--set-upstream-to=origin/{main}")])?;
    Ok(done)
}

/// Why commits didn't come together. The repo is as it was.
pub enum Stopped {
    /// Both sides changed these files.
    Clash(Vec<String>),
    /// Changes without a commit are in the way.
    Dirty(Vec<String>),
    /// So are files git keeps no copy of.
    Ignored(Vec<String>),
    Else(String),
}

/// The first few names, the rest as a number.
pub fn list(files: &[String]) -> String {
    let more = files.len().saturating_sub(3);
    files.iter().take(3).cloned().chain((more > 0).then(|| format!("+{more}"))).collect::<Vec<_>>().join(", ")
}

impl From<Stopped> for String {
    fn from(stopped: Stopped) -> String {
        match stopped {
            Stopped::Clash(files) => tag("clash", format!("You and someone else changed the same lines in {}. Nothing changed here yet. You can choose which lines stay.", list(&files))),
            Stopped::Dirty(files) if files.is_empty() => tag("dirty", "Some files here have changes that aren't in a commit yet. Commit or stash them first, then try again."),
            Stopped::Dirty(files) => tag("dirty", format!("{} would be written over, and what you changed isn't in a commit yet. Commit or stash it first, then try again.", list(&files))),
            Stopped::Ignored(files) => tag("ignored", format!("{} would be written over, and git has no copy of yours. Rename it first, then try again.", list(&files))),
            Stopped::Else(e) => e,
        }
    }
}

impl From<String> for Stopped {
    fn from(e: String) -> Self {
        Stopped::Else(e)
    }
}

/// What stopped git, after putting the repo back. `halfway` ran before, so what is halfway now is ours.
pub fn stopped(repo: &str, e: String) -> Stopped {
    let files = names(repo, &["diff", "--name-only", "--diff-filter=U", "-z"]).unwrap_or_default();
    let dir = git_dirs(repo).0;
    if let Some(what) = fix::state(&dir).filter(|what| *what != "bisect") {
        let _ = git(Some(repo), &[if what == "patch" { "am" } else { what }, "--abort"]);
    }
    let low = e.to_lowercase();
    if !files.is_empty() {
        Stopped::Clash(files)
    } else if ["would be overwritten", "unstaged changes", "uncommitted changes"].iter().any(|words| low.contains(words)) {
        Stopped::Dirty(e.lines().filter_map(|line| line.strip_prefix('\t')).map(Into::into).collect())
    } else if low.contains("unrelated histories") && short(repo) {
        Stopped::Else(tag("shallow", "This clone has only the newest commits, and git needs the older ones for this."))
    } else {
        Stopped::Else(e)
    }
}

/// Whether older commits never came.
pub fn short(repo: &str) -> bool {
    git_dirs(repo).1.join("shallow").exists()
}

/// The last of `args` is what to merge.
fn merge(repo: &str, args: &[&str]) -> Result<(), Stopped> {
    let there = args[args.len() - 1];
    covered(repo, there, base(repo, there).as_deref())?;
    let mut git = command("git");
    let done = output(git.args(["-C", repo, "merge", "-q"]).args(args).env("LC_ALL", "C"));
    done.map(drop).map_err(|e| stopped(repo, e))
}

/// Where the branch you are on is pushed to, and how it compares with what is there. As of the last time git asked the host.
#[derive(Clone, Default)]
pub struct Way {
    /// The remote git itself would push to. Empty when nothing says which one.
    remote: String,
    /// The full name of the branch there. Empty when git has none for it yet.
    name: String,
    /// It follows no branch to get commits from.
    alone: bool,
    /// The branch it follows, when that has another name and it isn't clear that a push should go there too.
    other: String,
    pub ahead: u32,
    pub behind: u32,
}

/// Behind a link git keeps nothing about what is there, so the last commit that was goes in the settings of the branch.
const THERE: &str = ".pushas-there";
/// The branch with another name that this one is pushed to, because you said so.
const TO: &str = ".pushas-to";

/// The commit that was noted there for the branch you are on.
pub fn noted(repo: &str) -> Option<String> {
    // Most repos have none, and then there is no need to ask git.
    if !fs::read_to_string(git_dirs(repo).1.join("config")).ok()?.contains(&THERE[1..]) {
        return None;
    }
    let branch = on_branch(repo).ok()?;
    git(Some(repo), &["config", &format!("branch.{branch}{THERE}")]).ok().map(|id| id.trim().into())
}

fn note(repo: &str, branch: &str, remote: &str, id: &str) {
    if remote.contains(':') {
        let _ = git(Some(repo), &["config", &format!("branch.{branch}{THERE}"), id]);
    }
}

/// Follows what git itself would do, so a branch that only started from another one isn't pushed to that.
pub fn way(repo: &str) -> Way {
    // From the file, one git less for each repo when the app opens. In a reftable repo the file only says .invalid.
    let head = fs::read_to_string(git_dirs(repo).0.join("HEAD")).unwrap_or_default();
    let read = head.trim().strip_prefix("ref: ").filter(|name| !name.ends_with(".invalid")).map(String::from);
    let Some(branch) = read.or_else(|| git(Some(repo), &["symbolic-ref", "-q", "HEAD"]).ok()) else { return Way::default() };
    let format = "--format=%(push)%1f%(push:remotename)%1f%(push:track,nobracket)%1f%(upstream:track,nobracket)%1f%(upstream:remotename)%1f%(upstream)";
    let Ok(line) = git(Some(repo), &["for-each-ref", format, branch.trim()]) else { return Way::default() };
    let mut parts = line.trim_end_matches(['\r', '\n']).split('\u{1f}');
    let mut next = || parts.next().unwrap_or_default();
    let (push, remote, pushed, pulled, from, follows) = (next(), next(), next(), next(), next(), next());
    let remote = if remote == "." { "" } else { remote }; // it follows another branch of yours
    let count = |track: &str, word: &str| {
        track.split(", ").find_map(|part| part.strip_prefix(word)?.trim().parse().ok()).unwrap_or(0)
    };
    let own = |key: &str| {
        let key = branch.trim().replacen("refs/heads/", "branch.", 1) + key;
        git(Some(repo), &["config", &key]).map(|value| value.trim().to_string()).unwrap_or_default()
    };
    let name = match push.strip_prefix(&format!("refs/remotes/{remote}/")) {
        Some(name) => format!("refs/heads/{name}"),
        // `gh pr checkout` puts a link where others have the name of a remote.
        None if remote.contains(':') && own(".remote") == remote => own(".merge"),
        // It gets from one remote and pushes to another, a fork most of the time.
        None if !remote.is_empty() && !from.is_empty() && remote != from => branch.trim().into(),
        None => String::new(),
    };
    let other = follows.strip_prefix(&format!("refs/remotes/{remote}/")).filter(|_| name.is_empty() && from == remote && pulled != "gone").unwrap_or_default();
    // Git has no word for this that is only about one branch, so what you said goes in the settings of it.
    if !other.is_empty() && own(TO) == other {
        return Way { ahead: count(pulled, "ahead"), behind: count(pulled, "behind"), alone: false, other: String::new(), remote: remote.into(), name: format!("refs/heads/{other}") };
    }
    let known = !push.is_empty() && !name.is_empty() && pushed != "gone";
    let new = || {
        let there = if remote.contains(':') { own(THERE) } else { String::new() };
        let mut args = vec!["rev-list", "--count", "--ignore-missing", "HEAD", "--not", "--remotes"];
        args.extend(Some(&*there).filter(|id| !id.is_empty()));
        git(Some(repo), &args).ok().and_then(|n| n.trim().parse().ok()).unwrap_or(0)
    };
    Way {
        ahead: if known { count(pushed, "ahead") } else { new() },
        behind: if from == "." { 0 } else { count(pulled, "behind") },
        alone: from.is_empty(),
        other: other.into(),
        remote: remote.into(),
        name,
    }
}

/// The main branch of a remote. Git writes it down in a clone.
fn main_there(repo: &str, remote: &str, branch: &str) -> bool {
    let head = git(Some(repo), &["symbolic-ref", "-q", &format!("refs/remotes/{remote}/HEAD")]).unwrap_or_default();
    if head.trim().is_empty() { ["main", "master"].contains(&branch) } else { head.trim() == format!("refs/remotes/{remote}/{branch}") }
}

/// Pushes the branch you are on. `to` is the name it has there, asked for with `aim` when it follows one with another name.
pub fn push(repo: &str, right: &Right, to: Option<&str>) -> Res<()> {
    let account = right.account;
    if !has_commit(repo) {
        return Err("There's nothing to push yet. Make a commit in this repo first.".into());
    }
    let branch = on_branch(repo)?;
    let mut way = way(repo);
    if !way.other.is_empty() {
        let other = way.other.clone();
        if to == Some(&other) {
            git(Some(repo), &["config", &format!("branch.{branch}{TO}"), &other])?;
            way.name = format!("refs/heads/{other}");
        } else if to.is_none() && !main_there(repo, &way.remote, &other) {
            return Err(tag("aim", format!("{branch} follows {other}, which has another name. Push to that one, or make {branch} on {}?", account.host)));
        }
    }
    let remotes = git(Some(repo), &["remote"])?;
    let origin = || remotes.lines().find(|r| *r == "origin").or(remotes.lines().next());
    let remote = Some(&*way.remote).filter(|r| !r.is_empty()).or_else(origin).ok_or("This repo has no remote yet.")?;
    no_wrong(repo, right, Some(remote))?;
    let new = way.alone || way.name.is_empty(); // so it follows the branch it gets there
    let to = if way.name.is_empty() { "HEAD".into() } else { format!("HEAD:{}", way.name) };
    let args = ["push", "-q", remote, &to, "-u"];
    let head = git(Some(repo), &["rev-parse", "HEAD"])?;
    let done = call(Some(repo), &args[..if new { 5 } else { 4 }], account);
    done.map(|_| note(repo, &branch, remote, head.trim())).map_err(|e| {
        if ["fetch first", "non-fast-forward"].iter().any(|words| e.contains(words)) {
            // So the list knows how many, and getting them works.
            let _ = call(Some(repo), &[fetching(repo), &[remote]].concat(), account);
            if new {
                let _ = git(Some(repo), &["branch", "-q", &format!("--set-upstream-to={remote}/{branch}")]);
            }
            return tag("behind", format!("{} has newer commits than you. Pull them first, then push.", account.host));
        }
        explain(e, account, shut(account))
    })
}

/// A commit on the host that a force push takes away.
#[derive(Debug, PartialEq, Serialize)]
pub struct Leaving {
    pub id: String,
    pub subject: String,
    pub name: String,
    pub email: String,
    /// The same change is in a commit here, or a new version of it.
    pub again: bool,
}

/// What a force push would do.
#[derive(Debug, PartialEq, Serialize)]
pub struct Forced {
    /// The branch there, and the last commit it has now.
    pub branch: String,
    pub there: String,
    /// It is the main one, so everybody has it.
    pub main: bool,
    pub leaving: Vec<Leaving>,
    /// How many commits come in their place.
    pub coming: usize,
}

/// Where a force push of the branch you are on goes: the remote, and the full name there.
fn aim(repo: &str) -> Res<(String, String)> {
    on_branch(repo)?;
    let way = way(repo);
    if way.remote.is_empty() || way.name.is_empty() { Err("This branch isn't on the host yet. Push it as usual.".into()) } else { Ok((way.remote, way.name)) }
}

/// Asks the host what is there now, and compares. Nothing changes.
pub fn forced(repo: &str, account: &Account) -> Res<Forced> {
    let (remote, name) = aim(repo)?;
    call(Some(repo), &["fetch", "-q", &remote, &name], account).map_err(|e| {
        if e.contains("find remote ref") { "This branch isn't on the host yet. Push it as usual.".into() } else { explain(e, account, lost_sight(account)) }
    })?;
    let there = git(Some(repo), &["rev-parse", "FETCH_HEAD"])?.trim().to_string();
    let branch = name.trim_start_matches("refs/heads/").to_string();
    let main = main_there(repo, &remote, &branch);
    // Changes that are the same on both sides get a =, and a new version of a commit still has its author and when it was written.
    let written = |range: &str, side: &str| git(Some(repo), &["log", "--cherry-mark", side, "--no-show-signature", "--no-color", "--format=%m%x1f%H%x1f%s%x1f%an%x1f%ae%x1f%at", range]);
    let range = format!("HEAD...{there}");
    let ours = written(&range, "--left-only")?;
    let ours: Vec<Vec<&str>> = ours.lines().map(|line| line.split('\u{1f}').collect()).collect();
    let theirs = written(&range, "--right-only")?;
    let leaving = theirs.lines().filter_map(|line| {
        let parts: Vec<&str> = line.split('\u{1f}').collect();
        let [mark, id, subject, name, email, at] = parts[..] else { return None };
        let again = mark == "=" || ours.iter().any(|own| own[4..] == [email, at]);
        Some(Leaving { id: id.into(), subject: subject.into(), name: name.into(), email: email.into(), again })
    });
    Ok(Forced { leaving: leaving.collect(), coming: ours.len(), branch, there, main })
}

/// Puts the branch you are on in the place of the one on the host, when `there` is still the last commit it has.
/// With `back` it is that commit instead, which was there before. Then nothing here changes.
pub fn replace(repo: &str, right: &Right, there: &str, back: Option<&str>) -> Res<()> {
    let account = right.account;
    let (remote, name) = aim(repo)?;
    let branch = on_branch(repo)?;
    if back.is_none() {
        no_wrong(repo, right, Some(&remote))?;
    }
    let head = git(Some(repo), &["rev-parse", "--verify", back.map(hex).transpose()?.unwrap_or("HEAD")])?;
    let lease = format!("--force-with-lease={name}:{}", hex(there)?);
    let moved = || tag("moved", format!("Someone pushed to {} in the meantime, so nothing was replaced. Look again at what is there.", account.host));
    // Git asks one place after the other, so the first would be replaced already when the second says no.
    let places = git(Some(repo), &["remote", "get-url", "--push", "--all", &remote]).unwrap_or_default();
    for place in places.lines().filter(|_| places.lines().count() > 1) {
        let last = call(Some(repo), &["ls-remote", place, &name], account).map_err(|e| explain(e, account, shut(account)))?;
        if last.split_whitespace().next() != Some(there) {
            return Err(moved());
        }
    }
    let done = call(Some(repo), &["push", "-q", &lease, &remote, &format!("{}:{name}", head.trim())], account);
    done.map(|_| note(repo, &branch, &remote, head.trim())).map_err(|e| {
        if e.contains("stale info") {
            return moved();
        }
        explain(e, account, shut(account))
    })
}

/// Branches that are gone on the host go from the list here too, unless your git is set to keep them.
/// Not in a repo that gets them as branches of its own, a mirror, where yours would go as well.
fn fetching(repo: &str) -> &'static [&'static str] {
    let set = git(Some(repo), &["config", "--get-regexp", r"^(fetch\.prune|remote\..*\.fetch)$"]).unwrap_or_default();
    let own = |line: &str| line.starts_with("fetch.prune") || line.split_once(':').is_some_and(|(_, to)| !to.starts_with("refs/remotes/") && !to.starts_with("refs/tags/"));
    if set.to_lowercase().lines().any(own) { &["fetch", "-q"] } else { &["-c", "fetch.prune=true", "fetch", "-q"] }
}

/// Asks the host what is new, for every remote that is on it. Nothing of yours changes.
pub fn fetch(repo: &str, account: &Account) -> Res<()> {
    let all = git(Some(repo), &["remote", "-v"])?;
    let mut remotes: Vec<&str> = all
        .lines()
        .filter_map(|line| line.split_once(" (fetch)")?.0.split_once('\t'))
        .filter(|(_, url)| parse_remote(url).is_none_or(|remote| !remote.host.contains('.') || remote.is_on(&account.host)))
        .map(|(name, _)| name)
        .collect();
    remotes.dedup();
    if remotes.is_empty() {
        return Err(if all.is_empty() { "This repo has no remote yet.".into() } else { format!("No remote of this repo is on {}.", account.host) });
    }
    call(Some(repo), &[fetching(repo), &["--multiple"], &remotes[..]].concat(), account).map(drop).map_err(|e| explain(e, account, lost_sight(account)))
}

fn lost_sight(account: &Account) -> String {
    format!("{0} can't see this repo any more. Ask its owner to let {0} in, or use another account.", who(account))
}

/// Pushes a tag, by its full name.
pub fn send(repo: &str, right: &Right, remote: &str, name: &str) -> Res<()> {
    if !fix::wrong(repo, right, &[name, "--not", "--remotes"])?.is_empty() {
        return Err(tag("wrong", "Some commits here have the wrong account. Fix them in the history first, because after a push they stay that way."));
    }
    call(Some(repo), &["push", "-q", remote, &format!("{name}:{name}")], right.account).map(drop).map_err(|e| {
        if e.contains("already exists") {
            return format!("{} has a tag with this name already, on another commit.", right.account.host);
        }
        explain(e, right.account, shut(right.account))
    })
}

/// Removes a branch or tag on the host, by its full name.
pub fn unsend(repo: &str, account: &Account, remote: &str, name: &str) -> Res<()> {
    let known = name.replacen("refs/heads/", &format!("refs/remotes/{remote}/"), 1);
    // Only when the last commit there is still the one you know. Else commits would go that you never saw.
    let seen = git(Some(repo), &["rev-parse", "-q", "--verify", &known]).ok().filter(|_| known != name).map(|id| format!("--force-with-lease={name}:{}", id.trim()));
    let to = format!(":{name}");
    call(Some(repo), &[&["push", "-q"][..], &seen.as_deref().into_iter().collect::<Vec<_>>(), &[remote, &to]].concat(), account).map(drop).map_err(|e| {
        let gone = || call(Some(repo), &["ls-remote", "--exit-code", remote, name], account).is_err_and(|e| !e.contains("fatal"));
        if e.contains("remote ref does not exist") || e.contains("stale info") && gone() {
            // Someone else was faster, so what is known here goes too.
            let _ = git(Some(repo), &["update-ref", "-d", &known]);
            return "It was gone on the host already.".into();
        }
        if e.contains("stale info") {
            let _ = call(Some(repo), &["fetch", "-q", remote], account);
            return format!("Someone pushed to it on {} in the meantime, so it is still there. Look at the new commits first.", account.host);
        }
        if e.contains("refusing to delete the current branch") {
            return format!("This is the main branch on {}, so it stays.", account.host);
        }
        explain(e, account, shut(account))
    })
}

/// What your git is set to do in a pull.
struct Pulling {
    rebase: Option<String>,
    ff: bool,
    recurse: bool,
}

impl Pulling {
    fn read(repo: &str, branch: &str) -> Pulling {
        let set = git(Some(repo), &["config", "--get-regexp", r"^(pull\.(rebase|ff)|branch\..*\.rebase|submodule\.recurse)$"]).unwrap_or_default();
        let set: Vec<(&str, &str)> = set.lines().map(|line| line.split_once(' ').unwrap_or((line, "true"))).collect();
        let value = |wanted: &str| set.iter().rev().find(|(key, _)| *key == wanted).map(|(_, value)| value.to_lowercase());
        Pulling { rebase: value(&format!("branch.{branch}.rebase")).or(value("pull.rebase")), ff: value("pull.ff").is_some(), recurse: value("submodule.recurse").is_some() }
    }

    fn rebases(&self) -> bool {
        self.rebase.as_ref().is_some_and(|how| !["false", "no", "off", "0"].contains(&&**how))
    }
}

pub fn rebases(repo: &str) -> bool {
    Pulling::read(repo, &on_branch(repo).unwrap_or_default()).rebases()
}

/// Goes in the settings of the repo, so a pull in a terminal does the same.
pub fn set_rebases(repo: &str, on: bool) -> Res<()> {
    let on = on.to_string();
    git(Some(repo), &["config", "pull.rebase", &on])?;
    // A branch can have its own, which counts more.
    let own = on_branch(repo).map(|branch| format!("branch.{branch}.rebase")).ok().filter(|key| git(Some(repo), &["config", key]).is_ok());
    own.map_or(Ok(()), |key| git(Some(repo), &["config", &key, &on]).map(drop))
}

/// Gets the submodules at the commits this repo wants, with those inside them. With `only` just that one.
pub fn modules(repo: &str, account: &Account, only: Option<&str>) -> Res<()> {
    around::movable(repo, only)?;
    let args = ["submodule", "update", "-q", "--init", "--recursive", "--", only.unwrap_or_default()];
    call(Some(repo), &args[..if only.is_some() { 7 } else { 5 }], account).map(drop).map_err(|e| {
        if e.contains("would be overwritten by checkout") {
            let name = e.split_once("in submodule path '").and_then(|(_, rest)| rest.split('\'').next()).unwrap_or("A submodule");
            return format!("{name} has changes that would be written over. Commit or stash them there first.");
        }
        explain(e, account, format!("{} can't see a submodule of this repo. Ask its owner to let {0} in.", who(account)))
    })
}

/// Gets the commits that are only on the host, and says how many. Merges, unless your git is set to rebase.
/// When both sides changed the same lines nothing happens, or with `stay` it stops there for you to choose. That gives None.
pub fn pull(repo: &str, account: &Account, stay: bool) -> Res<Option<usize>> {
    let dir = git_dirs(repo).0;
    fix::halfway([dir.clone()])?;
    let branch = on_branch(repo)?;
    let before = git(Some(repo), &["rev-parse", "HEAD"])?;
    let told = |e| explain(e, account, lost_sight(account));
    call(Some(repo), fetching(repo), account).map_err(told)?;
    // Git marks all but the branch this one follows.
    let fetched = fs::read_to_string(dir.join("FETCH_HEAD")).map_err(text)?;
    let there = fetched.lines().find_map(|line| Some(line.split_once("\t\t")?.0)).ok_or_else(|| {
        let follows = git(Some(repo), &["config", &format!("branch.{branch}.merge")]).is_ok();
        if follows { "The branch this one follows is gone on the host, so there is nothing to pull." } else { "This branch doesn't follow one on the host yet, so there is nothing to pull. Push it first." }
    })?;

    let set = Pulling::read(repo, &branch);
    covered(repo, there, base(repo, there).as_deref().filter(|_| !set.rebases()))?;
    let args: &[&str] = if set.rebase.is_some() || set.ff {
        &["pull", "-q", "--no-edit"]
    } else if set.recurse {
        &["pull", "-q", "--no-edit", "--no-rebase"]
    } else {
        &["merge", "-q", "--no-edit", "FETCH_HEAD"] // what a pull does next, without asking the host again
    };
    if let Err(e) = call(Some(repo), args, account) {
        if stay && !clashing(repo).is_empty() {
            return Ok(None);
        }
        return Err(match stopped(repo, e) {
            Stopped::Else(e) => told(e),
            other => other.into(),
        });
    }
    note(repo, &branch, git(Some(repo), &["config", &format!("branch.{branch}.remote")])?.trim(), there);
    git(Some(repo), &["rev-list", "--count", there, &format!("^{}", before.trim())])?.trim().parse().map(Some).map_err(text)
}

/// Gets the older commits of a clone that was made without them.
pub fn unshallow(repo: &str, account: &Account) -> Res<()> {
    call(Some(repo), &["fetch", "-q", "--unshallow"], account).map(drop).map_err(|e| explain(e, account, lost_sight(account)))
}

/// Whether this account can read the repo, or with `write` also push to it. `include` is its settings file.
pub fn able(account: &Account, include: &str, path: &str, write: bool) -> bool {
    let (settings, address) = (format!("include.path={include}"), account.address(path));
    let mut args = vec!["-c", &settings, "ls-remote"];
    if write {
        args.push("--upload-pack=git-receive-pack"); // the host checks who may push before it says anything
    }
    args.extend(["--", &address]);
    call(None, &args, account).is_ok()
}

/// How far a clone is. `share` is a percentage, of what comes in or, with `unpacking`, of what is written to the disk.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Progress {
    pub share: u8,
    pub size: String,
    pub unpacking: bool,
}

/// "Receiving objects:  45% (450/1000), 12.30 MiB | 2.10 MiB/s"
pub fn progress(line: &str) -> Option<Progress> {
    let (what, rest) = line.trim().split_once(':')?;
    let share = rest.split_once('%')?.0.trim().parse().ok()?;
    let unpacking = match what {
        "Receiving objects" => false,
        "Updating files" | "Checking out files" => true,
        _ => return None,
    };
    let size = rest.split(", ").nth(1).and_then(|part| part.split(" | ").next()).filter(|part| part.contains('B') || part.ends_with("bytes")).unwrap_or_default();
    Some(Progress { share, size: size.replace("iB", "B").replace(" bytes", " B"), unpacking })
}

/// The clone that runs, to stop it.
#[derive(Default)]
pub struct Cloning {
    pid: Option<u32>,
    stopped: bool,
}

#[cfg(test)]
impl Cloning {
    pub fn is_idle(&self) -> bool {
        self.pid.is_none()
    }
}

/// Ends git and what it started. They are a group of their own, as ssh can hang on for a while.
pub fn stop(cloning: &Mutex<Cloning>) {
    let mut now = cloning.lock().unwrap_or_else(|e| e.into_inner());
    now.stopped = true;
    if let Some(pid) = now.pid.map(|pid| pid.to_string()) {
        // Without the dashes, kill on Ubuntu 22.04 reads only the first digit: -1234 is -1, everything the user runs.
        let _ = if cfg!(windows) { output(command("taskkill").args(["/T", "/F", "/PID", &pid])) } else { output(command("kill").args(["-TERM", "--", &format!("-{pid}")])) };
    }
}

/// How much of a repo comes with a clone.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Much {
    #[default]
    All,
    /// Every commit, but not what the files were before. Git gets that once you look at it.
    Lean,
    /// Only the newest commit of every branch.
    New,
}

/// Clones into `to`, a folder that isn't there or is empty. False when some of its submodules didn't come.
pub fn clone(account: &Account, include: &str, link: &str, to: &str, much: Much, cloning: &Mutex<Cloning>, tell: impl Fn(Progress)) -> Res<bool> {
    let path = repo_path(link, account)?;
    let target = Path::new(to);
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    if !target.parent().is_some_and(Path::is_dir) {
        return Err(format!("There's no folder at {}.", target.parent().unwrap_or(target).display()));
    }
    if target.join(".git").exists() {
        return Err(tag("there", format!("There is a repo named {name} in that folder already.")));
    }
    let empty = target.is_dir();
    if fs::read_dir(target).map_or(target.exists(), |mut dir| dir.next().is_some()) {
        return Err(tag("exists", format!("There is a folder named {name} already, with files in it.")));
    }
    let run = |args: &[&str]| -> Res<()> {
        let mut git = command("git");
        quiet(git.args(args), account).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut git, 0);
        let mut child = {
            let mut now = cloning.lock().unwrap_or_else(|e| e.into_inner());
            if now.stopped {
                return Err(tag("stopped", "Stopped."));
            }
            let child = git.spawn().map_err(|e| cant_run("git", e))?;
            now.pid = Some(child.id());
            child
        };
        let mut pipe = child.stderr.take().ok_or("Can't read from git.")?;
        let (mut said, mut line, mut some) = (String::new(), Vec::new(), [0; 4096]);
        while let Ok(n @ 1..) = pipe.read(&mut some) {
            for byte in &some[..n] {
                if !matches!(byte, b'\r' | b'\n') {
                    line.push(*byte);
                    continue;
                }
                let text = String::from_utf8_lossy(&line).into_owned();
                line.clear();
                match progress(&text) {
                    Some(at) => tell(at),
                    None if text.contains("% (") => {}
                    None => said += &(text + "\n"),
                }
            }
        }
        said += &String::from_utf8_lossy(&line);
        let done = child.wait().map_err(text)?;
        let mut now = cloning.lock().unwrap_or_else(|e| e.into_inner());
        now.pid = None;
        match () {
            _ if now.stopped => Err(tag("stopped", "Stopped.")),
            _ if done.success() => Ok(()),
            _ => Err(format!("git failed: {}", said.trim())),
        }
    };
    let (address, settings) = (account.address(&path), format!("include.path={include}"));
    let less: &[&str] = match much {
        Much::All => &[],
        Much::Lean => &["--filter=blob:none"],
        Much::New => &["--depth=1", "--no-single-branch"],
    };
    let done = run(&[&["-c", &settings, "clone", "--progress"], less, &["--", &address, to]].concat()).and_then(|_| {
        if !target.join(".gitmodules").exists() {
            return Ok(true);
        }
        match run(&["-c", &settings, "-C", to, "submodule", "update", "--init", "--recursive"]) {
            Err(e) if e.starts_with("[stopped]") => Err(e),
            other => Ok(other.is_ok()),
        }
    });
    done.map_err(|e| {
        let _ = fs::remove_dir_all(target); // it wasn't there or was empty, so all of it is from this clone
        if empty {
            let _ = fs::create_dir(target);
        }
        if e.starts_with('[') { e } else { explain(e, account, unseen(account, &path)) }
    })
}
