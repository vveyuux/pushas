//! Each account is one small gitconfig file. Assigning a repo adds a single `include.path`
//! line to that repo's own config, so git picks the right key even when PushAs is closed.

use crate::{
    around::{self, Finished},
    begin::{self, Fresh},
    clash::{self, Clash},
    editors,
    fix::{self, Fixable, Right},
    hosts,
    lfs::{self, Lock},
    lost::{self, Gone, Losing, Moved},
    pack::{self, Dir, Offer, Packed},
    parcel,
    past::{self, Blame, Compared, Content, Files, Trace},
    rules::{self, Rules, Tried},
    shim::{self, Shim},
    sign::{self, Signed},
    sync::{self, tag, Cloning, Forced, Joined, Much, Progress, Way},
    trash,
    work::{self, Act, Coming, Diff, Done, Draft, Of, Refs, Work},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    ffi::{OsStr, OsString},
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Condvar, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// What the graph shows: every branch, children before their parents. 3000 at a time, `STEP` in History knows.
pub const GRAPH: [&str; 7] = ["-n3000", "--date-order", "--branches", "--remotes", "--tags", "--ignore-missing", "HEAD"];

pub type Res<T> = Result<T, String>;
/// Repo path to local day to email to how many.
pub type Commits = BTreeMap<String, BTreeMap<String, BTreeMap<String, u32>>>;
/// Repo path to email to how many commits, and how many of those `fix` can still change.
pub type Past = BTreeMap<String, BTreeMap<String, (u32, u32)>>;

#[derive(Serialize)]
pub struct Commit {
    pub id: String,
    pub parents: Vec<String>,
    /// Local, as 2026-12-25 and 14:05.
    pub day: String,
    pub time: String,
    pub name: String,
    pub email: String,
    /// Branches and tags on it, with their full names.
    pub refs: String,
    pub subject: String,
}

/// The rest of a commit, to search in.
#[derive(Serialize)]
pub struct Text {
    pub body: String,
    pub files: Vec<String>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Change {
    pub path: String,
    /// Its old name, when it was renamed.
    pub from: Option<String>,
    /// None for files that aren't text.
    pub added: Option<u32>,
    pub removed: Option<u32>,
}

#[derive(Serialize)]
pub struct Detail {
    pub body: String,
    pub files: Vec<Change>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Account {
    /// Empty for a new account.
    pub id: String,
    pub label: String,
    pub color: String,
    pub name: String,
    pub email: String,
    pub host: String,
    /// The name ssh logs in with. Empty is `git`, as nearly every host wants it.
    #[serde(default)]
    pub user: String,
    /// Where ssh listens. None is 22.
    #[serde(default)]
    pub port: Option<u16>,
    /// Private key path. Empty asks for a new key.
    pub key: String,
    /// Who the host said we are at the last successful check.
    #[serde(default)]
    pub username: Option<String>,
    /// The host took the key at the last check. Not every host says whose it is.
    #[serde(default)]
    pub open: bool,
    /// The program the host runs, when it said so. See `hosts::runs`.
    #[serde(default)]
    pub runs: Option<String>,
    /// The username and email the user said belong together. SSH can only prove the username.
    #[serde(default)]
    pub confirmed: Option<String>,
    /// The public key when it was last there, to find the key again or see that it is another one now.
    #[serde(default)]
    pub seen: Option<String>,
    /// Port 22 was closed while 443 was not, so it goes through that one until a check finds 22 open. See `sync::DOORS`.
    #[serde(default)]
    pub door: bool,
    /// Git signs every commit with its key. See `sign`.
    #[serde(default)]
    pub sign: bool,
    /// The fingerprint of the GPG key it signs with. None is the key it pushes with.
    #[serde(default)]
    pub gpg: Option<String>,
}

impl Account {
    /// None until the host said who the key belongs to.
    fn pair(&self) -> Option<String> {
        self.username.as_ref().map(|user| format!("{user} {}", self.email))
    }

    /// Connected, but nobody confirmed that the email is on that same host account.
    fn unsure(&self) -> bool {
        let Some(user) = &self.username else { return false };
        // GitHub's private address names its owner: 123+ann@users.noreply.github.com
        let private = self.email.strip_suffix("@users.noreply.github.com").and_then(|name| name.rsplit('+').next());
        self.confirmed != self.pair() && !private.is_some_and(|name| name.eq_ignore_ascii_case(user))
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    accounts: Vec<Account>,
    repos: Vec<String>,
    /// Folder path to the account id for every repo in it. Sorted, so a folder comes after the one it is in.
    #[serde(default)]
    folders: BTreeMap<String, String>,
    /// Repos the user took off the list, so their folder doesn't bring them back.
    #[serde(default)]
    hidden: BTreeSet<String>,
    /// The account a repo had when it was taken off the list, and when its .git was made: another repo at that path is a stranger.
    #[serde(default)]
    left: BTreeMap<String, (String, Option<u64>)>,
    /// Your own tags on a repo, by path. They stay when it is taken off the list, for when it comes back.
    #[serde(default)]
    tags: BTreeMap<String, Vec<String>>,
    /// The color of each tag, by its name.
    #[serde(default)]
    tag_colors: BTreeMap<String, String>,
    /// Git refuses commits in repos without an account.
    #[serde(default)]
    guard: bool,
    /// Emails no account has, and if the user said they are theirs.
    #[serde(default)]
    others: BTreeMap<String, bool>,
    /// When each .git, folder and key was made, by path. See `lost`.
    #[serde(default)]
    born: BTreeMap<String, u64>,
    /// Where repos and files open, see `editors`.
    #[serde(default)]
    editor: Option<String>,
}

impl Saved {
    /// Everything on this computer that isn't where it was.
    fn gone(&self) -> Vec<Gone> {
        let repos = self.repos.iter().filter(|p| !Path::new(p).join(".git").exists()).map(|p| ("repo", p, None));
        let folders = self.folders.iter().filter(|(p, _)| !Path::new(p).is_dir()).map(|(p, id)| ("folder", p, Some(id)));
        let keys = self.accounts.iter().filter(|a| !Path::new(&a.key).is_file()).map(|a| ("key", &a.key, Some(&a.id)));
        let all = repos.chain(folders).chain(keys);
        all.map(|(kind, path, id)| Gone { kind, path: path.clone(), why: lost::why(Path::new(path)), account: id.cloned() }).collect()
    }

    /// Every email you commit with, in lowercase.
    fn emails(&self) -> Vec<String> {
        let accounts = self.accounts.iter().map(|a| a.email.to_lowercase());
        let others = self.others.iter().filter(|(_, mine)| **mine).map(|(email, _)| email.clone());
        accounts.chain([global("user.email").to_lowercase()]).chain(others).collect()
    }

    /// The repo at `from` is at `to` now, or that one was listed already.
    fn move_repo(&mut self, from: &str, to: &str) {
        self.repos.retain(|p| p != from && p != to);
        self.repos.push(to.into());
        self.hidden.remove(to);
        if let Some(tags) = self.tags.remove(from) {
            self.tags.insert(to.into(), tags);
        }
        // Worktrees and their repo know each other by path.
        let _ = git(Some(to), &["worktree", "repair"]);
    }

    /// The account of the closest folder around a repo that has one.
    fn folder_account(&self, repo: &str) -> Option<&String> {
        self.folders.iter().rev().find(|(folder, _)| Path::new(repo).starts_with(folder)).map(|(_, id)| id)
    }
}

#[derive(Serialize)]
pub struct AccountView {
    #[serde(flatten)]
    account: Account,
    public_key: Option<String>,
    unsure: bool,
    /// Another account here that turned out to be the same user on the same host.
    twin: Option<String>,
}

#[derive(Default, Serialize)]
pub struct Repo {
    path: String,
    name: String,
    remote: Option<String>,
    account: Option<String>,
    /// The account its folder gives it. `account` differs when the repo has its own.
    folder: Option<String>,
    pub problem: Option<String>,
    /// What can solve the problem: `ssh`, `own`, `host` or `trust`.
    pub remedy: Option<&'static str>,
    /// The lines in its own settings that are in the way, for `own`.
    pub own: Vec<String>,
    /// Commits of the branch you are on that aren't on the remote, and the other way around when git last asked.
    ahead: u32,
    behind: u32,
    /// What git puts on commits here right now.
    email: String,
    /// The account whose key git signs them with. None when it doesn't, or with a key that isn't here.
    pub signer: Option<String>,
    /// Submodules that aren't in the list, so nothing sets their account.
    inside: Vec<String>,
    /// Your own, to find it by. Git knows nothing of them.
    tags: Vec<String>,
}

/// Bytes on disk. `git` and `rebuildable` are parts of `total`.
#[derive(Default, Serialize)]
pub struct Size {
    total: u64,
    git: u64,
    rebuildable: u64,
}

#[derive(Debug, Serialize)]
pub struct Found {
    path: String,
    name: String,
    /// Where it is pushed to.
    host: Option<String>,
}

/// A folder to choose from.
#[derive(Debug, Serialize)]
pub struct Entry {
    path: String,
    name: String,
    /// It is a repo itself.
    git: bool,
    /// Repos in it that aren't in the list yet, and how many are. Itself too, and those in its submodules.
    repos: Vec<Found>,
    listed: usize,
    /// Git can start in it.
    start: bool,
}

/// What is in a folder, or the folders that were dropped on the window.
#[derive(Debug, Serialize)]
pub struct Place {
    path: String,
    name: String,
    /// The repo around it.
    inside: Option<String>,
    start: bool,
    /// It has files of its own, so it is a project and not a folder with projects.
    project: bool,
    entries: Vec<Entry>,
}

#[derive(Serialize)]
pub struct Snapshot {
    /// There is no git yet, so nothing was read from the repos.
    gitless: bool,
    accounts: Vec<AccountView>,
    folders: BTreeMap<String, String>,
    guard: bool,
    others: BTreeMap<String, bool>,
    tag_colors: BTreeMap<String, String>,
    pub repos: Vec<Repo>,
    /// What was moved, renamed or deleted, or is on a drive that isn't connected.
    gone: Vec<Gone>,
    /// A settings file of PushAs is missing, `follow` writes it again.
    broken: bool,
    keys: Vec<String>,
    default_name: String,
    default_email: String,
    dir: PathBuf,
}

pub struct Store {
    dir: PathBuf,
    ssh: PathBuf,
    lock: Mutex<()>,
    /// Repo path to the stamp of its branches and what was read at that moment.
    kept: Mutex<BTreeMap<String, (u64, Arc<Vec<Made>>)>>,
    /// Repo path to how far it is from its remote, with the stamp of what that depends on.
    ways: Mutex<BTreeMap<String, (u64, Way)>>,
    cloning: Mutex<Cloning>,
}

/// Commits by one person on one local day, on any branch.
struct Made {
    day: String,
    email: String,
    name: String,
    /// When the last one was made, in seconds.
    last: u64,
    count: u32,
    /// How many of them no remote or tag has, so they can still be fixed.
    loose: u32,
}

impl Store {
    pub fn new(dir: PathBuf, ssh: PathBuf) -> Self {
        Self { dir, ssh, lock: Mutex::new(()), kept: Mutex::default(), ways: Mutex::default(), cloning: Mutex::default() }
    }

    fn read(&self) -> Res<Saved> {
        let file = self.dir.join("state.json");
        match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| format!("Can't read {}: {e}. Fix or move that file, then reopen PushAs.", file.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Saved::default()),
            Err(e) => Err(format!("Can't read {}: {e}", file.display())),
        }
    }

    fn update<T>(&self, change: impl FnOnce(&mut Saved) -> Res<T>) -> Res<T> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut saved = self.read()?;
        let result = change(&mut saved)?;
        let json = serde_json::to_vec_pretty(&saved).map_err(text)?;
        fs::create_dir_all(&self.dir).map_err(text)?;
        let temp = self.dir.join("state.json.tmp");
        fs::write(&temp, json).map_err(text)?;
        fs::rename(&temp, self.dir.join("state.json")).map_err(text)?;
        Ok(result)
    }

    pub fn include_file(&self, id: &str) -> String {
        slashes(&self.dir.join(format!("{id}.gitconfig")))
    }

    pub fn snapshot(&self) -> Res<Snapshot> {
        self.list_new_repos()?;
        let saved = self.remember(self.read()?)?;
        let gitless = !has_git();
        let mut repos = in_parallel(if gitless { &[] } else { &saved.repos }, |path| {
            let mut repo = self.inspect(path, &saved.accounts);
            repo.folder = saved.folder_account(path).cloned();
            repo.tags = saved.tags.get(path).cloned().unwrap_or_default();
            repo.inside = submodules(path).into_iter().filter(|p| !saved.repos.contains(p)).collect();
            repo
        });
        repos.sort_by_key(|r| (r.name.to_lowercase(), r.path.clone()));

        Ok(Snapshot {
            gitless,
            repos,
            gone: saved.gone(),
            broken: self.broken(&saved),
            keys: self.keys(),
            default_name: global("user.name"),
            default_email: global("user.email"),
            dir: self.dir.clone(),
            folders: saved.folders.clone(),
            guard: saved.guard,
            others: saved.others.clone(),
            tag_colors: saved.tag_colors.clone(),
            accounts: saved
                .accounts
                .iter()
                .map(|account| AccountView {
                    public_key: public_key(&account.key),
                    unsure: account.unsure(),
                    twin: saved
                        .accounts
                        .iter()
                        .find(|a| {
                            a.id != account.id && a.host == account.host && a.username.is_some() && a.username == account.username
                        })
                        .map(|a| a.label.clone()),
                    account: account.clone(),
                })
                .collect(),
        })
    }

    /// Another one means that something was committed, pushed, fetched or set in one of the repos.
    /// The app asks every second, so this doesn't start git.
    pub fn stamp(&self) -> Res<String> {
        let mut hash = DefaultHasher::new();
        let saved = self.read()?;
        let changed = |path: &Path| fs::metadata(path).and_then(|m| m.modified()).ok();
        for path in &saved.repos {
            (heads(path), Path::new(path).is_dir(), path).hash(&mut hash);
        }
        for account in &saved.accounts {
            (changed(Path::new(&account.key)), Path::new(&self.include_file(&account.id)).exists()).hash(&mut hash);
        }
        for folder in saved.folders.keys() {
            Path::new(folder).is_dir().hash(&mut hash);
        }
        changed(&self.home().join(".gitconfig")).hash(&mut hash);
        Ok(hash.finish().to_string()) // JavaScript has no numbers this big
    }

    /// How far the branch you are on is from its remote. Only asks git again after something moved.
    fn way(&self, path: &str) -> Way {
        let stamp = heads(path);
        let ways = || self.ways.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, way)) = ways().get(path).filter(|(at, _)| *at == stamp) {
            return way.clone();
        }
        let way = sync::way(path);
        ways().insert(path.into(), (stamp, way.clone()));
        way
    }

    /// Everyone's commits, only read again after a branch changed.
    /// shortcut: all of them, 0.7 s for 200,000 commits, and the days stay as they were when you travel to another time zone.
    fn history(&self, path: &str) -> Arc<Vec<Made>> {
        let stamp = branches(path); // before reading, so what comes in meanwhile is read next time
        let kept = || self.kept.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, made)) = kept().get(path).filter(|(at, _)| *at == stamp) {
            return made.clone();
        }
        let mut found = BTreeMap::<[String; 3], (u64, u32, u32)>::new();
        let mut read = |range: &[&str], add: fn(&mut (u64, u32, u32))| -> Res<()> {
            let args = ["log", "--no-show-signature", "--date=short-local", "--format=%ad%x1f%ae%x1f%at%x1f%an", "--branches"];
            for line in git(Some(path), &[&args, range].concat())?.to_lowercase().lines() {
                let mut parts = line.splitn(4, '\x1f');
                let mut next = || parts.next().unwrap_or_default();
                let (day, email, at, name) = (next(), next(), next().parse().unwrap_or(0), next().trim());
                let entry = found.entry([day, email, name].map(Into::into)).or_default();
                entry.0 = entry.0.max(at);
                add(entry);
            }
            Ok(())
        };
        let done = read(&[], |n| n.1 += 1).and_then(|_| read(&["--not", "--remotes", "--tags"], |n| n.2 += 1));
        let made = found.into_iter().map(|([day, email, name], (last, count, loose))| Made { day, email, name, last, count, loose });
        let made = Arc::new(made.collect::<Vec<_>>());
        // A repo that can't be read already shows its problem in the list. It may be fine the next time.
        if done.is_ok() {
            kept().insert(path.into(), (stamp, made.clone()));
        }
        made
    }

    /// Your commits of the last `days` per repo, local day and email.
    /// Teammates' commits are left out, because only emails you use are counted.
    pub fn commits(&self, days: u32) -> Res<Commits> {
        self.list_new_repos()?; // runs next to `snapshot`, so it can't count on that one
        let saved = self.read()?;
        let mine = saved.emails();
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let since = now.saturating_sub(u64::from(days) * 86_400);
        let counts = in_parallel(&saved.repos, |path| {
            let mut days = BTreeMap::<String, BTreeMap<String, u32>>::new();
            for made in self.history(path).iter().filter(|m| m.last >= since && mine.contains(&m.email)) {
                *days.entry(made.day.clone()).or_default().entry(made.email.clone()).or_default() += made.count;
            }
            days
        });
        Ok(saved.repos.into_iter().zip(counts).collect())
    }

    /// When you last committed in each repo, in seconds, and 0 where you never did.
    pub fn latest(&self) -> Res<BTreeMap<String, u64>> {
        let saved = self.read()?;
        let mine = saved.emails();
        let last = in_parallel(&saved.repos, |path| self.history(path).iter().filter(|m| mine.contains(&m.email)).map(|m| m.last).max().unwrap_or(0));
        Ok(saved.repos.into_iter().zip(last).collect())
    }

    /// Every commit with one of your emails, or with only your name, so the app can ask if that email is yours.
    pub fn past(&self) -> Res<Past> {
        let saved = self.read()?;
        let mine = saved.emails();
        let names = saved.accounts.iter().map(|a| a.name.clone()).chain([global("user.name")]);
        let names: Vec<_> = names.map(|n| n.trim().to_lowercase()).filter(|n| !n.is_empty()).collect();
        // GitHub's private addresses belong to an account already, there is nothing to ask.
        let ask = |m: &Made| !m.email.is_empty() && !m.email.contains("@users.noreply.") && names.contains(&m.name);
        let counts = in_parallel(&saved.repos, |path| {
            let mut emails = BTreeMap::<String, (u32, u32)>::new();
            for made in self.history(path).iter().filter(|m| mine.contains(&m.email) || ask(m)) {
                let sum = emails.entry(made.email.clone()).or_default();
                sum.0 += made.count;
                sum.1 += made.loose;
            }
            emails
        });
        Ok(saved.repos.into_iter().zip(counts).collect())
    }

    /// Which emails without an account the user said are theirs, or not.
    pub fn set_emails(&self, emails: BTreeMap<String, bool>) -> Res<()> {
        self.update(|saved| {
            saved.others = emails;
            Ok(())
        })
    }

    /// The commits that `commits` counted on one day, newest first.
    pub fn commits_on(&self, day: &str) -> Res<BTreeMap<String, Vec<Commit>>> {
        let saved = self.read()?;
        let mine = saved.emails();
        let since = format!("--since={day} 00:00");
        let found = in_parallel(&saved.repos, |path| {
            let mut commits = log(path, &["--branches", &since]).unwrap_or_default();
            commits.retain(|c| c.day == day && mine.contains(&c.email));
            commits
        });
        Ok(saved.repos.into_iter().zip(found).filter(|(_, commits)| !commits.is_empty()).collect())
    }

    /// Everyone's commits after the first `skip`. A repo without commits has no HEAD yet, that is why a missing one is ignored.
    pub fn graph(&self, path: &str, skip: u32) -> Res<Vec<Commit>> {
        log(path, &[&[format!("--skip={skip}").as_str()][..], &GRAPH].concat())
    }

    /// Descriptions and file names of the same commits. Slower, so the graph doesn't wait for it.
    pub fn texts(&self, path: &str, skip: u32) -> Res<BTreeMap<String, Text>> {
        let format = ["log", "--no-show-signature", "-z", "--name-only", "--no-renames", "--format=%x1e%H%x1f%b%x1f"];
        let log = git(Some(path), &[&format[..], &[format!("--skip={skip}").as_str()], &GRAPH].concat())?;
        let text = |entry: &str| {
            let (id, rest) = entry.split_once('\x1f')?;
            let (body, files) = rest.rsplit_once('\x1f')?;
            let files = files.split('\0').map(|f| f.trim_start_matches('\n')).filter(|f| !f.is_empty());
            Some((id.into(), Text { body: body.trim().into(), files: files.map(Into::into).collect() }))
        };
        Ok(log.split('\x1e').filter_map(text).collect())
    }

    /// One commit in full. A merge lists what it brought into its branch.
    pub fn detail(&self, path: &str, id: &str) -> Res<Detail> {
        let args =
            ["log", "-1", "--no-show-signature", "-m", "--first-parent", "-z", "--numstat", "-M", "--format=%b%x1f", commit_id(id)?];
        let log = git(Some(path), &args)?;
        let (body, files) = log.rsplit_once('\x1f').unwrap_or((&log, ""));
        Ok(Detail { body: body.trim().into(), files: changes(files) })
    }

    /// Whose signature is on a commit.
    pub fn signed(&self, path: &str, id: &str) -> Res<Option<Signed>> {
        sign::signed(path, commit_id(id)?, &self.known()?, &self.read()?.accounts)
    }

    /// The file that tells git whose key is whose.
    fn known(&self) -> Res<String> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let (file, list) = (self.dir.join("allowed_signers"), sign::known(&self.read()?.accounts));
        if fs::read_to_string(&file).ok().as_ref() != Some(&list) {
            fs::create_dir_all(&self.dir).map_err(text)?;
            let temp = self.dir.join("allowed_signers.tmp");
            fs::write(&temp, list).map_err(text)?;
            fs::rename(&temp, &file).map_err(text)?; // git may be reading the old one
        }
        Ok(slashes(&file))
    }

    fn inspect(&self, path: &str, accounts: &[Account]) -> Repo {
        let mut repo = Repo { path: path.into(), name: base_name(path), ..Default::default() };
        if !Path::new(path).join(".git").exists() {
            let problem = match lost::why(Path::new(path)) {
                "drive" => "Its drive isn't connected.",
                "git" => "The .git in this folder is gone. Its files are still there.",
                _ => "This folder was moved, renamed or deleted.",
            };
            repo.problem = Some(problem.into());
            return repo;
        }
        let list = match git(Some(path), &["config", "--list", "--show-origin", "-z"]) {
            Ok(list) => list,
            Err(e) => {
                repo.problem = Some(e);
                return repo;
            }
        };
        // The file each entry is from, then the entry.
        let parts: Vec<&str> = list.split('\0').collect();
        let origins = parts.iter().step_by(2).filter_map(|origin| origin.strip_prefix("file:"));
        let config: Vec<(&str, &str)> = parts.iter().skip(1).step_by(2).filter_map(|e| e.split_once('\n')).collect();
        // Git leaves out the settings of a repo it doesn't trust, and only says so when asked for something else.
        if !config.iter().any(|(key, _)| *key == "core.repositoryformatversion") {
            if let Err(e) = readable(path) {
                let strange = e.contains("dubious ownership");
                repo.remedy = strange.then_some("trust");
                repo.problem = Some(if strange { "This folder belongs to another user of this computer, so git won't touch it.".into() } else { e });
                return repo;
            }
        }
        // Git uses the last value it reads.
        let value = |key: &str| config.iter().rev().find(|(k, _)| *k == key).map(|(_, v)| *v);

        // Without a name git makes no commits, see `write_rules`.
        repo.email = value("user.email").filter(|_| value("user.name") != Some("")).unwrap_or_default().into();

        let url = main_url(&config);
        let url = url.as_deref().map(str::trim);
        let remote = url.and_then(parse_remote);
        repo.remote = remote.as_ref().map(|r| format!("{}/{}", r.host, r.path)).or(url.map(Into::into));

        // The repo's own account is read after the one of its folder.
        let account = origins.rev().find_map(|file| accounts.iter().find(|a| self.include_file(&a.id) == file));
        let Some(account) = account else { return repo };
        repo.account = Some(account.id.clone());
        repo.signer = sign::signer(value, [account].into_iter().chain(accounts), self.home());

        let label = &account.label;
        let command = ssh_command(&account.key);
        let other = value("user.name") != Some(&account.name)
            || value("user.email") != Some(&account.email)
            || value("core.sshcommand") != Some(&command);
        if other || account.sign && repo.signer != repo.account {
            repo.own = own(path, account.sign).into_iter().map(|(key, value)| format!("{key} = {value}")).collect();
            repo.remedy = (!repo.own.is_empty()).then_some("own");
            repo.problem = Some(if repo.own.is_empty() {
                let names = if other { "user.name, user.email or core.sshCommand" } else { "commit.gpgsign, user.signingkey or gpg.format" };
                format!("Other settings on this computer override {label}. Look for {names} in your git config files.")
            } else {
                format!("This repo's own settings override {label}.")
            });
            return repo;
        }
        let Some(remote) = remote else { return repo };
        if remote.host.contains('.') && !remote.is_on(&account.host) {
            repo.remedy = Some("host");
            repo.problem = Some(format!("This repo is on {}, but {label} is a {} account.", remote.host, account.host));
        } else if remote.http {
            repo.remedy = Some("ssh");
            repo.problem = Some(format!("Pushes over HTTPS, so {label}'s key isn't used."));
        } else {
            let way = self.way(path);
            (repo.ahead, repo.behind) = (way.ahead, way.behind);
        }
        repo
    }

    /// Takes the settings out of the repo's own file that override its account.
    pub fn clear_own(&self, path: &str) -> Res<()> {
        let saved = self.listed(path)?;
        let id = self.inspect(path, &saved.accounts).account;
        let signs = saved.accounts.iter().any(|a| a.sign && Some(&a.id) == id.as_ref());
        for key in own(path, signs).into_iter().map(|(key, _)| key).collect::<BTreeSet<_>>() {
            git(Some(path), &["config", "--local", "--unset-all", &key])?;
        }
        Ok(())
    }

    /// Makes the remotes on the host of its account use SSH, the only way git can use a key.
    pub fn use_ssh(&self, path: &str) -> Res<()> {
        self.with_right(path, |repo, right| {
            let urls = git(Some(repo), &["config", "--local", "-z", "--get-regexp", r"^remote\..*\.(push)?url$"])?;
            for (key, url) in urls.split('\0').filter_map(|entry| entry.split_once('\n')) {
                let Some(remote) = parse_remote(url).filter(|r| r.http && r.is_on(&right.account.host)) else { continue };
                let host = remote.host.trim_start_matches("www.");
                let account = &right.account;
                // A gist is on a host of its own.
                let new = if host.eq_ignore_ascii_case(&account.host) { account.address(&account.path(&remote.path)) } else { format!("git@{host}:{}.git", remote.path) };
                git(Some(repo), &["config", "--local", "--fixed-value", "--replace-all", key, &new, url])?;
            }
            Ok(())
        })?
        .ok_or("Choose an account for this repo first.".into())
    }

    /// Tells git that a folder of another user is fine.
    pub fn trust(&self, path: &str) -> Res<()> {
        self.listed(path)?;
        let Err(e) = readable(path) else { return Ok(()) };
        // Git names the folder the way it wants it back.
        let folder = e.lines().find_map(|line| line.split_once("in repository at '")?.1.strip_suffix('\'')).map(String::from);
        git(None, &["config", "--global", "--add", "safe.directory", &folder.unwrap_or(slashes(Path::new(path)))]).map(drop)
    }

    fn listed(&self, path: &str) -> Res<Saved> {
        let saved = self.read()?;
        if saved.repos.iter().any(|p| p == path) { Ok(saved) } else { Err(format!("{path} isn't in the list.")) }
    }

    pub fn account(&self, id: &str) -> Res<Account> {
        self.read()?.accounts.into_iter().find(|a| a.id == id).ok_or("That account no longer exists.".into())
    }

    /// The account a listed repo uses.
    fn account_of(&self, path: &str) -> Res<String> {
        self.inspect(path, &self.listed(path)?.accounts).account.ok_or("Choose an account for this repo first.".into())
    }

    /// Runs something that needs the host. When this network closes the port, it goes on through the other one.
    fn online<T>(&self, id: &str, work: impl Fn(&Account) -> Res<T>) -> Res<T> {
        let account = self.account(id)?;
        let done = work(&account);
        let cut = matches!(&done, Err(e) if e.starts_with("[network]")) && sync::door(&account.host).is_some();
        let other = Account { door: !account.door, ..account.clone() };
        let reply = if cut { sync::knock(&other).map(|(_, reply)| reply).ok() } else { None };
        match reply.filter(|reply| !sync::unreachable(reply)) {
            None => return done,
            Some(reply) if sync::strange(&reply) => return Err(sync::stranger(&other.host)),
            // A network that was not up yet, as right after sleep, is up by now. Then port 22 was never closed.
            _ if other.door && sync::knock(&account).is_ok_and(|(_, reply)| !sync::unreachable(&reply)) => return work(&account),
            _ => {}
        }
        self.set_door(&other)?;
        work(&other)
    }

    fn set_door(&self, account: &Account) -> Res<()> {
        self.update(|saved| {
            let Some(own) = saved.accounts.iter_mut().find(|a| a.id == account.id) else { return Ok(()) };
            own.door = account.door;
            self.write_include(own)
        })
    }

    /// Pushes the branch you are on in a listed repo.
    pub fn push(&self, path: &str, to: Option<&str>) -> Res<()> {
        let mine = self.read()?.emails();
        self.online(&self.account_of(path)?, |account| sync::push(path, &Right { account, mine: mine.clone() }, to))
    }

    /// What a force push of that branch would take off the host.
    pub fn forced(&self, path: &str) -> Res<Forced> {
        self.online(&self.account_of(path)?, |account| sync::forced(path, account))
    }

    /// Pushes over the commits on the host, up to `there`. With `back` it puts that commit there again.
    pub fn replace(&self, path: &str, there: &str, back: Option<&str>) -> Res<()> {
        let mine = self.read()?.emails();
        self.online(&self.account_of(path)?, |account| sync::replace(path, &Right { account, mine: mine.clone() }, there, back))
    }

    /// Gets what others pushed, and says how many commits came.
    /// None when it stopped where both sides changed the same lines, which only happens with `stay`.
    pub fn pull(&self, path: &str, stay: bool) -> Res<Option<usize>> {
        self.online(&self.account_of(path)?, |account| sync::pull(path, account, stay))
    }

    /// Asks the hosts what is new, for many repos at once. Gives back what went wrong, by path.
    pub fn fetch(&self, paths: &[String]) -> BTreeMap<String, String> {
        let next = Mutex::new(paths.iter());
        let wrong = Mutex::new(BTreeMap::new());
        let work = || loop {
            let Some(path) = next.lock().unwrap_or_else(|e| e.into_inner()).next() else { return };
            let done = self.account_of(path).and_then(|id| self.online(&id, |account| sync::fetch(path, account)));
            if let Err(e) = done {
                wrong.lock().unwrap_or_else(|e| e.into_inner()).insert(path.clone(), e);
            }
        };
        // Hosts turn new connections away when there are many at once.
        thread::scope(|scope| (0..paths.len().min(6)).for_each(|_| drop(scope.spawn(work))));
        wrong.into_inner().unwrap_or_else(|e| e.into_inner())
    }

    /// Pushes a tag.
    pub fn send(&self, path: &str, remote: &str, name: &str) -> Res<()> {
        let mine = self.read()?.emails();
        work::is_remote(path, remote)?;
        self.online(&self.account_of(path)?, |account| sync::send(path, &Right { account, mine: mine.clone() }, remote, name))
    }

    /// Removes a branch or tag on the host.
    pub fn unsend(&self, path: &str, remote: &str, name: &str) -> Res<()> {
        let id = self.account_of(path)?;
        work::is_remote(path, remote)?;
        self.online(&id, |account| sync::unsend(path, account, remote, name))
    }

    pub fn work(&self, path: &str) -> Res<Work> {
        self.listed(path)?;
        work::read(path)
    }

    pub fn refs(&self, path: &str) -> Res<Refs> {
        self.listed(path)?;
        work::refs(path)
    }

    pub fn diff(&self, path: &str, of: &Of) -> Res<Diff> {
        self.listed(path)?;
        work::diff(path, of)
    }

    pub fn files(&self, path: &str, name: &str) -> Res<Files> {
        self.listed(path)?;
        past::files(path, name)
    }

    pub fn content(&self, path: &str, id: &str, file: &str) -> Res<Content> {
        self.listed(path)?;
        past::content(path, id, file)
    }

    pub fn blame(&self, path: &str, file: &str, commit: Option<&str>) -> Res<Blame> {
        self.listed(path)?;
        past::blame(path, file, commit)
    }

    pub fn compare(&self, path: &str, from: &str, to: &str, since: bool) -> Res<Compared> {
        self.listed(path)?;
        past::compare(path, from, to, since)
    }

    pub fn trail(&self, path: &str, file: &str, commit: Option<&str>) -> Res<Vec<(String, String)>> {
        self.listed(path)?;
        past::trail(path, file, commit)
    }

    pub fn code(&self, path: &str, text: &str) -> Res<Vec<Trace>> {
        self.listed(path)?;
        past::code(path, text)
    }

    pub fn picture(&self, path: &str, of: &Of, after: bool) -> Res<Vec<u8>> {
        self.listed(path)?;
        work::picture(path, of, after)
    }

    pub fn clash(&self, path: &str, file: &str) -> Res<Clash> {
        self.listed(path)?;
        clash::read(path, file)
    }

    pub fn drafts(&self, path: &str) -> Res<Vec<Draft>> {
        self.listed(path)?;
        work::drafts(path)
    }

    pub fn coming(&self, path: &str, name: &str) -> Res<Coming> {
        self.listed(path)?;
        work::coming(path, name)
    }

    pub fn after(&self, path: &str, id: &str) -> Res<(usize, usize)> {
        self.listed(path)?;
        work::after(path, id)
    }

    pub fn alone(&self, path: &str, name: &str) -> Res<usize> {
        self.listed(path)?;
        work::alone(path, name)
    }

    pub fn edit(&self, path: &str, file: &str) -> Res<()> {
        self.listed(path)?;
        work::edit(path, file, self.read()?.editor.as_deref())
    }

    pub fn terminal(&self, path: &str) -> Res<()> {
        self.listed(path)?;
        editors::terminal(Path::new(path))
    }

    pub fn editors(&self) -> Res<editors::Editors> {
        Ok(editors::list(self.read()?.editor))
    }

    pub fn set_editor(&self, app: String) -> Res<()> {
        self.update(|saved| Ok(saved.editor = Some(app)))
    }

    pub fn rules(&self, path: &str) -> Res<Rules> {
        self.listed(path)?;
        rules::rules(path)
    }

    pub fn try_rules(&self, path: &str, text: &str) -> Res<Tried> {
        self.listed(path)?;
        rules::try_out(path, text)
    }

    /// One thing you do in a listed repo, see `Act`.
    pub fn act(&self, path: &str, act: Act) -> Res<Done> {
        let saved = self.listed(path)?;
        let gone = if let Act::DropTree { path } = &act { saved.repos.into_iter().find(|repo| around::same(repo, path)) } else { None };
        let done = work::act(path, act)?;
        if let Some(gone) = gone {
            self.remove_repo(&gone)?;
        }
        Ok(done)
    }

    /// Branches that can go.
    pub fn finished(&self, path: &str) -> Res<Vec<Finished>> {
        self.listed(path)?;
        around::finished(path)
    }

    /// The commits its folder was on.
    pub fn places(&self, path: &str) -> Res<Vec<past::Place>> {
        self.listed(path)?;
        past::places(path)
    }

    pub fn people(&self, path: &str) -> Res<Vec<past::Person>> {
        self.listed(path)?;
        past::people(path)
    }

    pub fn template(&self, path: &str) -> Res<work::Template> {
        self.listed(path)?;
        Ok(work::template(path))
    }

    pub fn save_patch(&self, path: &str, ids: &[String], files: &[String], to: &str) -> Res<()> {
        self.listed(path)?;
        parcel::save(path, ids, files, to)
    }

    pub fn patch_name(&self, path: &str, id: &str) -> Res<String> {
        self.listed(path)?;
        parcel::name(path, id)
    }

    /// Gets the submodules at the commits a repo wants, or only one of them.
    pub fn modules(&self, path: &str, only: Option<&str>) -> Res<()> {
        self.online(&self.account_of(path)?, |account| sync::modules(path, account, only))
    }

    /// Which files people keep for themselves on the host.
    pub fn locks(&self, path: &str) -> Res<Vec<Lock>> {
        self.online(&self.account_of(path)?, |account| lfs::locks(path, account))
    }

    pub fn lock_file(&self, path: &str, file: &str) -> Res<()> {
        self.online(&self.account_of(path)?, |account| lfs::lock(path, account, file))
    }

    pub fn unlock_file(&self, path: &str, id: &str, file: &str, force: bool) -> Res<()> {
        self.online(&self.account_of(path)?, |account| lfs::unlock(path, account, id, file, force))
    }

    pub fn unshallow(&self, path: &str) -> Res<()> {
        self.online(&self.account_of(path)?, |account| sync::unshallow(path, account))
    }

    /// The accounts that can read the repo behind a link, or with `write` push to it. Asks for all of them at once.
    pub fn able(&self, link: &str, write: bool) -> Res<Vec<String>> {
        let accounts = self.read()?.accounts;
        let there: Vec<_> = accounts.iter().filter_map(|a| Some((a, sync::repo_path(link, a).ok()?))).collect();
        Ok(thread::scope(|scope| {
            let jobs: Vec<_> = there
                .iter()
                .map(|(a, path)| (&a.id, scope.spawn(|| sync::able(a, &self.include_file(&a.id), path, write))))
                .collect();
            jobs.into_iter().filter_map(|(id, job)| job.join().unwrap_or(false).then(|| id.clone())).collect()
        }))
    }

    /// Lists a repo that was just made with this account. The one its folder gives needs no line of its own.
    fn list_as(&self, saved: &mut Saved, path: &str, id: &str) -> Res<()> {
        if saved.folder_account(path).is_none_or(|account| account != id) {
            self.set_include(path, Some(id))?;
        }
        saved.hidden.remove(path);
        if !saved.repos.iter().any(|p| p == path) {
            saved.repos.push(path.into());
        }
        Ok(())
    }

    /// Connects a folder to a repo that has something in it, and starts git there first when it has none.
    pub fn join(&self, path: &str, id: &str, link: &str) -> Res<Joined> {
        sync::repo_path(link, &self.account(id)?)?;
        let fresh = !Path::new(path).join(".git").exists();
        let listed = self.listed(path);
        if fresh {
            begin::check(path, self.home())?;
        } else if let Err(e) = listed {
            return Err(e);
        }
        let work = || {
            if fresh {
                begin::init(path)?;
                self.update(|saved| self.list_as(saved, path, id))?;
            }
            self.online(id, |account| sync::join(path, account, link))
        };
        work().inspect_err(|_| {
            if fresh {
                let _ = fs::remove_dir_all(Path::new(path).join(".git"));
                if listed.is_err() {
                    self.forget(path);
                }
            }
        })
    }

    /// Clones a repo with an account and lists it. False when some of its submodules didn't come.
    pub fn clone_repo(&self, link: &str, id: &str, to: &str, much: Much, tell: impl Fn(Progress)) -> Res<bool> {
        // Once for both ports, so Stop also counts while it goes from one to the other.
        *self.cloning.lock().unwrap_or_else(|e| e.into_inner()) = Cloning::default();
        let listed = self.listed(to).is_ok();
        let done = self.online(id, |account| sync::clone(account, &self.include_file(id), link, to, much, &self.cloning, &tell));
        if !listed && done.as_ref().is_err_and(|e| !e.starts_with("[there]")) {
            self.forget(to); // a folder with an account lists what turns up in it
        }
        let whole = done?;
        self.update(|saved| self.list_as(saved, to, id))?;
        Ok(whole)
    }

    pub fn stop_clone(&self) {
        sync::stop(&self.cloning);
    }

    fn forget(&self, path: &str) {
        let _ = self.update(|saved| Ok(saved.repos.retain(|p| p != path)));
    }

    pub fn save_account(&self, mut account: Account) -> Res<String> {
        for field in [&mut account.label, &mut account.name, &mut account.email, &mut account.host] {
            *field = field.trim().to_string();
            if field.is_empty() {
                return Err("Fill in every field.".into());
            }
        }
        account.user = account.user.trim().to_string();
        if account.user == "git" {
            account.user.clear();
        }
        account.port = account.port.filter(|port| ![0, 22].contains(port));
        if !account.host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
            return Err("Enter the host as a plain name, like github.com.".into());
        }
        // It goes into a command, where one that starts with a dash would be an option.
        if account.user.starts_with('-') || !account.user.chars().all(|c| c.is_ascii_alphanumeric() || "._+-".contains(c)) {
            return Err("The SSH user is a plain name, like git.".into());
        }
        let rsa = hosts::way(&account.host).rsa;
        self.update(|saved| {
            let old = saved.accounts.iter().position(|a| a.id == account.id);
            if !account.id.is_empty() && old.is_none() {
                return Err("That account no longer exists.".into());
            }
            if account.key.is_empty() {
                account.key = self.create_key(&account.label, &account.email, rsa)?;
            } else if !Path::new(&account.key).is_file() {
                return Err(format!("There's no key at {}.", account.key));
            } else if rsa && public_key(&account.key).is_some_and(|line| !line.starts_with("ssh-rsa ")) {
                return Err(format!("{} only takes RSA keys, and this is another kind. Choose Create a new key, then PushAs makes one.", account.host));
            }
            if let Some(other) = saved
                .accounts
                .iter()
                .find(|a| a.id != account.id && a.key == account.key && a.host == account.host)
            {
                return Err(format!("{} already uses this key. {} links each key to one account.", other.label, account.host));
            }
            let before = old.map(|i| &saved.accounts[i]).filter(|a| a.host == account.host);
            let same = before.filter(|a| a.key == account.key && a.user == account.user && a.port == account.port);
            account.username = same.and_then(|a| a.username.clone());
            account.open = same.is_some_and(|a| a.open);
            account.runs = before.and_then(|a| a.runs.clone());
            account.door = before.is_some_and(|a| a.door);
            account.gpg = old.and_then(|i| saved.accounts[i].gpg.clone());
            let signs = old.map(|i| &saved.accounts[i]).filter(|a| a.sign);
            account.sign = signs.is_some_and(|a| a.gpg.is_some() || a.key == account.key || sign::attempt(&account, &self.dir.join("sign.git")).is_ok());
            if account.id.is_empty() {
                account.id = format!("{:x}", SystemTime::now().duration_since(UNIX_EPOCH).map_err(text)?.as_nanos());
            }
            account.seen = public_key(&account.key);
            self.write_include(&account)?;
            let id = account.id.clone();
            match old {
                Some(i) => saved.accounts[i] = account,
                None => saved.accounts.push(account),
            }
            Ok(id)
        })
    }

    /// In the order of these IDs. One that isn't in it comes last.
    pub fn sort_accounts(&self, ids: &[String]) -> Res<()> {
        self.update(|saved| {
            saved.accounts.sort_by_key(|a| ids.iter().position(|id| *id == a.id).unwrap_or(usize::MAX));
            Ok(())
        })
    }

    /// The tags of these repos and the colors of these tags from now on. The others keep theirs.
    /// A tag is there as long as it has a color, also without a repo. An empty color takes it away.
    pub fn set_tags(&self, tags: BTreeMap<String, Vec<String>>, colors: BTreeMap<String, String>) -> Res<()> {
        self.update(|saved| {
            for (path, names) in tags {
                if !saved.repos.contains(&path) {
                    return Err(format!("{path} isn't in the list."));
                }
                let mut kept: Vec<String> = vec![];
                for name in names.iter().map(|name| name.trim()).filter(|name| !name.is_empty()) {
                    if !kept.iter().any(|k| k.to_lowercase() == name.to_lowercase()) {
                        kept.push(name.into());
                    }
                }
                if kept.is_empty() { saved.tags.remove(&path) } else { saved.tags.insert(path, kept) };
            }
            saved.tag_colors.extend(colors);
            saved.tag_colors.retain(|_, color| !color.is_empty());
            Ok(())
        })
    }

    /// Writes every account and its folders to a file. Their keys stay here.
    pub fn save_accounts(&self, to: &str) -> Res<()> {
        let saved = self.read()?;
        let all = saved.accounts.iter().map(|a| Packed {
            label: a.label.clone(),
            color: a.color.clone(),
            name: a.name.clone(),
            email: a.email.clone(),
            host: a.host.clone(),
            user: a.user.clone(),
            port: a.port,
            folders: saved.folders.iter().filter(|(_, id)| **id == a.id).map(|(path, _)| pack::away(path, self.home())).collect(),
        });
        pack::save(to, all.collect())
    }

    /// What is in such a file, and what of it is here.
    pub fn read_accounts(&self, file: &str) -> Res<Vec<Offer>> {
        let saved = self.read()?;
        let label = |id: &String| saved.accounts.iter().find(|a| a.id == *id).map(|a| a.label.clone());
        let offer = |account: Packed| {
            let twin = saved.accounts.iter().find(|a| a.host.eq_ignore_ascii_case(account.host.trim()) && a.email.eq_ignore_ascii_case(account.email.trim()));
            let dir = |path: PathBuf| {
                let name = path.to_string_lossy().into_owned();
                Dir { there: path.is_dir(), taken: saved.folders.get(&name).and_then(label), path: name }
            };
            let dirs = account.folders.iter().filter_map(|path| pack::back(path, self.home())).map(dir).collect();
            Offer { twin: twin.map(|a| a.id.clone()), dirs, account }
        };
        Ok(pack::read(file)?.into_iter().map(offer).collect())
    }

    /// Takes in the accounts at these places in the file, each with a new key, and gives them their folders. Gives back how many are new.
    pub fn take_accounts(&self, file: &str, chosen: &[usize]) -> Res<usize> {
        let mut new = 0;
        for (_, offer) in self.read_accounts(file)?.into_iter().enumerate().filter(|(i, _)| chosen.contains(i)) {
            let Packed { label, color, name, email, host, user, port, .. } = offer.account;
            let id = match offer.twin {
                Some(id) => id,
                None => {
                    new += 1;
                    self.save_account(Account { label, color, name, email, host, user, port, ..Account::default() })?
                }
            };
            for dir in offer.dirs.iter().filter(|dir| dir.taken.is_none()) {
                fs::create_dir_all(&dir.path).map_err(|e| format!("Can't make {}: {e}", dir.path))?;
                self.set_folder(&dir.path, Some(&id))?;
            }
        }
        Ok(new)
    }

    pub fn shim(&self) -> Shim {
        shim::state(self.home())
    }

    pub fn set_shim(&self, on: bool) -> Res<Shim> {
        shim::set(self.home(), on)
    }

    /// The folder somebody asked for in a terminal.
    pub fn visit(&self) -> Option<String> {
        shim::ASKED.lock().unwrap_or_else(|e| e.into_inner()).take().or_else(|| shim::take(&self.dir))
    }

    /// Has git sign every commit of an account with its key or this GPG key, or no longer.
    pub fn set_sign(&self, id: &str, on: bool, gpg: Option<String>) -> Res<()> {
        if on {
            // Before the lock, as someone may have to type a passphrase first.
            sign::attempt(&Account { gpg: gpg.clone(), ..self.account(id)? }, &self.dir.join("sign.git"))?;
        }
        self.update(|saved| {
            let account = saved.accounts.iter_mut().find(|a| a.id == id).ok_or("That account no longer exists.")?;
            (account.sign, account.gpg) = (on, gpg);
            self.write_include(account)
        })
    }

    fn write_include(&self, account: &Account) -> Res<()> {
        fs::create_dir_all(&self.dir).map_err(text)?;
        let file = self.include_file(&account.id);
        let temp = format!("{file}.tmp");
        let _ = fs::remove_file(&temp);
        let host = &account.host;
        let (to, from) = match sync::door(host).filter(|_| account.door) {
            Some(door) => (format!("ssh://git@{door}:443/"), vec![format!("https://{host}/"), format!("git@{host}:"), format!("ssh://git@{host}/")]),
            None => (account.base(), account.others()),
        };
        let to = format!("url.{to}.insteadOf");
        let who = [("user.name", account.name.clone()), ("user.email", account.email.clone()), ("core.sshCommand", ssh_command(&account.key))];
        let sign = account.sign.then(|| sign::settings(account)).into_iter().flatten();
        for (key, value) in who.into_iter().chain(sign).chain(from.into_iter().map(|from| (to.as_str(), from))) {
            git(None, &["config", "--file", &temp, "--add", key, &value])?;
        }
        fs::rename(&temp, &file).map_err(text)
    }

    pub fn delete_account(&self, id: &str) -> Res<()> {
        self.update(|saved| {
            let index = saved.accounts.iter().position(|a| a.id == id).ok_or("That account no longer exists.")?;
            for path in &saved.repos {
                if self.inspect(path, &saved.accounts).account.as_deref() == Some(id) {
                    self.set_include(path, None)?;
                }
            }
            saved.accounts.remove(index);
            saved.folders.retain(|_, account| account != id);
            saved.left.retain(|_, (account, _)| account != id);
            self.write_rules(saved)?;
            let _ = fs::remove_file(self.include_file(id));
            Ok(())
        })
    }

    /// Gives every repo in a folder an account, also those that get there later. None ends that.
    pub fn set_folder(&self, path: &str, id: Option<&str>) -> Res<()> {
        self.update(|saved| {
            match id {
                Some(id) if !saved.accounts.iter().any(|a| a.id == id) => {
                    return Err("That account no longer exists.".into());
                }
                Some(_) if !Path::new(path).is_dir() => return Err(format!("There's no folder at {path}.")),
                Some(id) => saved.folders.insert(path.into(), id.into()),
                None => saved.folders.remove(path),
            };
            self.write_rules(saved)
        })
    }

    /// Makes git refuse commits in repos without an account.
    pub fn set_guard(&self, on: bool) -> Res<()> {
        self.update(|saved| {
            // Our file is read last, so it would also block the repos these give a name.
            if on && git(None, &["config", "--global", "--get-regexp", r"^includeif\."]).is_ok() {
                return Err("Your .gitconfig already sets accounts with includeIf, and this would block those repos too. Choose their folders here first and remove the includeIf lines.".into());
            }
            saved.guard = on;
            self.write_rules(saved)
        })
    }

    /// Everything that isn't about one repo sits in one file. The user's own .gitconfig only gets a line that includes it.
    fn write_rules(&self, saved: &Saved) -> Res<()> {
        let file = self.include_file("folders");
        let current = git(None, &["config", "--global", "--get-all", "include.path"]).unwrap_or_default();
        let included = current.lines().any(|line| line == file);
        if saved.folders.is_empty() && !saved.guard {
            if included {
                git(None, &["config", "--global", "--fixed-value", "--unset-all", "include.path", &file])?;
            }
            let _ = fs::remove_file(&file);
            return Ok(());
        }
        fs::create_dir_all(&self.dir).map_err(text)?;
        let temp = format!("{file}.tmp");
        let _ = fs::remove_file(&temp);
        let set = |key: &str, value: &str| git(None, &["config", "--file", &temp, key, value]);
        if saved.guard {
            // Git makes no commits with an empty name. The email stays, for repos that only set a name.
            set("user.name", "")?;
        }
        // Neither system tells upper and lower case apart in paths.
        let gitdir = if cfg!(any(windows, target_os = "macos")) { "gitdir/i" } else { "gitdir" };
        for (folder, id) in &saved.folders {
            set(&format!("includeIf.{gitdir}:{}/.path", pattern(folder)), &self.include_file(id))?;
        }
        fs::rename(&temp, &file).map_err(text)?;
        if !included {
            git(None, &["config", "--global", "--add", "include.path", &file])?;
        }
        Ok(())
    }

    /// Repos that turned up in a folder with an account. They use it already, this only shows them.
    fn list_new_repos(&self) -> Res<()> {
        let saved = self.read()?;
        let mut found = Vec::new();
        for folder in saved.folders.keys() {
            find_repos(Path::new(folder), 4, false, &mut found);
        }
        found.retain(|path| !saved.repos.contains(path) && !saved.hidden.contains(path));
        if found.is_empty() { Ok(()) } else { self.add_repos(found).map(|_| ()) }
    }

    /// Runs `work` with the account of a listed repo. None when it has no account, so nothing there is wrong.
    fn with_right<T>(&self, path: &str, work: impl Fn(&str, &Right) -> Res<T>) -> Res<Option<T>> {
        let saved = self.listed(path)?;
        let id = self.inspect(path, &saved.accounts).account;
        let Some(account) = saved.accounts.iter().find(|a| Some(&a.id) == id.as_ref()) else { return Ok(None) };
        work(path, &Right { account, mine: saved.emails() }).map(Some)
    }

    /// Which commits `fix` would change.
    pub fn fixable(&self, path: &str) -> Res<Fixable> {
        Ok(self.with_right(path, fix::fixable)?.unwrap_or_default())
    }

    /// Puts the repo's account on your unpushed commits that have another of your emails.
    pub fn fix(&self, path: &str) -> Res<usize> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        Ok(self.with_right(path, fix::rewrite)?.unwrap_or_default())
    }

    /// The user looked it up: the email is on the host account the key belongs to.
    pub fn confirm_email(&self, id: &str) -> Res<()> {
        self.update(|saved| {
            let account = saved.accounts.iter_mut().find(|a| a.id == id).ok_or("That account no longer exists.")?;
            account.confirmed = account.pair();
            Ok(())
        })
    }

    /// Asks the host which account the key belongs to. That answer is what a push will use.
    pub fn check_account(&self, id: &str) -> Res<String> {
        let mut account = self.account(id)?;
        if !Path::new(&account.key).is_file() {
            return Err(format!("There's no key at {}.", account.key));
        }
        // Port 22 first, also when it was closed the last time: it can be open again.
        let before = std::mem::take(&mut account.door);
        let (mut open, mut reply) = sync::knock(&account)?;
        if sync::unreachable(&reply) && sync::door(&account.host).is_some() {
            let through = Account { door: true, ..account.clone() };
            let again = sync::knock(&through)?;
            if !sync::unreachable(&again.1) {
                // Or the network was only not up yet, see `online`.
                let later = sync::knock(&account)?;
                let closed = sync::unreachable(&later.1);
                (open, reply) = if closed { again } else { later };
                if closed && !sync::strange(&reply) {
                    account = through;
                }
            }
        }
        if account.door != before && !sync::unreachable(&reply) && !sync::strange(&reply) {
            self.set_door(&account)?;
        }
        let host = &account.host;
        let way = hosts::way(host);
        let mut username = hosts::greeting(&reply);
        // Hugging Face lets in every key, and calls the ones it doesn't know this.
        let nobody = username.take_if(|name| name == "anonymous").is_some();
        let mut unknown = None;
        // Azure DevOps does too, but says nothing about it. So a repo of this account has to tell.
        let mut proof = false;
        if open && way.blind {
            let saved = self.read()?;
            let repo = saved.repos.iter().find(|path| {
                let repo = self.inspect(path, &saved.accounts);
                repo.account.as_deref() == Some(id) && repo.problem.is_none() && repo.remote.is_some()
            });
            match repo.map(|path| sync::fetch(path, &account)) {
                Some(Ok(())) => proof = true,
                Some(Err(e)) if e.starts_with("[key]") => unknown = Some(e),
                _ => {}
            }
        }
        open &= !nobody && unknown.is_none();
        self.update(|saved| {
            if let Some(a) = saved.accounts.iter_mut().find(|a| a.id == id && a.key == account.key && a.host == *host) {
                a.username = username.clone();
                a.open = open;
                a.runs = hosts::runs(&reply).map(Into::into).or(a.runs.take());
            }
            Ok(())
        })?;
        if let Some(e) = unknown {
            return Err(e);
        }
        match username {
            Some(user) if account.door && !before => Ok(format!("{host} knows this key as {user}. This network closes port 22, so PushAs goes through port 443.")),
            Some(user) => Ok(format!("{host} knows this key as {user}.")),
            None if open && way.blind && !proof => Ok(format!("{host} answers, but it only looks at the key when you open a repo. Clone or fetch one to see if it knows yours.")),
            None if open => Ok(format!("{host} accepted the key but didn't say whose it is.")),
            None if nobody => Err(sync::denied(&account)),
            None if way.named && account.user.is_empty() || reply.contains("No such Launchpad account") => {
                Err(tag("user", format!("{host} wants to know who you are. Edit {} and fill in its SSH user.", account.label)))
            }
            None if reply.contains("Permission denied") => Err(sync::denied(&account)),
            None if sync::strange(&reply) => Err(sync::stranger(host)),
            None if sync::unreachable(&reply) => Err(tag("network", format!("Can't reach {host}. Check your connection, then try again."))),
            None => Err(format!("Can't connect to {host}: {}", reply.trim())),
        }
    }

    /// What there is to add in a folder, one level at a time. Or in several, when they were dropped on the window.
    pub fn browse(&self, paths: &[String]) -> Res<Place> {
        let known = self.read()?.repos;
        let mut folders: Vec<String> = paths.iter().filter(|p| Path::new(p).is_dir()).cloned().collect();
        if folders.is_empty() {
            return Err(match paths {
                [path] if !Path::new(path).exists() => format!("There's no folder at {path}."),
                _ => "That isn't a folder. Choose the folder of a project.".into(),
            });
        }
        let mut place = Place { path: String::new(), name: String::new(), inside: None, start: false, project: false, entries: vec![] };
        let mut depth = 4;
        // Some keep their settings in a repo of their whole home folder. What is in there isn't part of it.
        let free = |path: &Path| fs::canonicalize(path).is_ok_and(|real| !begin::holds_more(&real, self.home()));
        let around = |path: &Path| path.ancestors().find(|p| p.join(".git").exists() && free(p)).map(Path::to_path_buf);
        if let [path] = &folders[..] {
            let path = path.clone();
            let root = Path::new(&path);
            let git = root.join(".git").exists();
            let inside: Vec<_> = fs::read_dir(root).map_err(|e| format!("Can't read {path}: {e}"))?.flatten().filter(|e| !e.file_name().to_string_lossy().starts_with('.')).collect();
            place.project = inside.iter().any(|e| e.file_type().is_ok_and(|t| t.is_file()));
            place.inside = around(root).filter(|top| top != root).map(|top| top.to_string_lossy().into_owned());
            place.start = !git && place.inside.is_none() && free(root);
            place.name = base_name(&path);
            folders = inside.iter().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).filter_map(|e| e.path().to_str().map(Into::into)).collect();
            if git {
                let new = !known.contains(&path);
                let repos = if new { vec![Found { path: path.clone(), name: base_name(&path), host: None }] } else { vec![] };
                place.entries.push(Entry { path: path.clone(), name: base_name(&path), git, repos, listed: usize::from(!new), start: false });
            }
            place.path = path;
            depth = 3;
        }
        let entries = in_parallel(&folders, |path| {
            let mut found = Vec::new();
            find_repos(Path::new(path), depth, true, &mut found);
            let all = found.len();
            found.retain(|p| !known.contains(p));
            found.sort();
            let git = Path::new(path).join(".git").exists();
            let start = all == 0 && around(Path::new(path)).is_none() && free(Path::new(path));
            let repos: Vec<_> = found.into_iter().map(|path| Found { name: base_name(&path), path, host: None }).collect();
            Entry { name: base_name(path), path: path.into(), git, listed: all - repos.len(), repos, start }
        });
        // Dependencies and builds are no projects.
        place.entries.extend(entries.into_iter().filter(|e| e.git || e.listed + e.repos.len() > 0 || Kind::Files.inside(e.name.as_ref()) == Kind::Files));
        place.entries.sort_by_key(|e| (e.path != place.path, e.repos.is_empty(), e.listed == 0, e.name.to_lowercase()));
        let mut repos: Vec<_> = place.entries.iter_mut().flat_map(|e| &mut e.repos).collect();
        let hosts = hosts_of(&repos.iter().map(|r| r.path.clone()).collect::<Vec<_>>());
        for (repo, host) in repos.iter_mut().zip(hosts) {
            repo.host = host;
        }
        Ok(place)
    }

    fn home(&self) -> &Path {
        self.ssh.parent().unwrap_or(&self.ssh)
    }

    /// What starting git in a folder would do.
    pub fn look(&self, path: &str) -> Res<Fresh> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        begin::check(path, self.home())?;
        fs::create_dir_all(&self.dir).map_err(text)?;
        Ok(Fresh { account: self.read()?.folder_account(path).cloned(), ..begin::look(path, &self.dir.join("look.git"))? })
    }

    /// Starts git in a folder with an account, and lists it.
    pub fn begin(&self, path: &str, id: &str, commit: bool) -> Res<()> {
        begin::check(path, self.home())?;
        self.update(|saved| {
            if !saved.accounts.iter().any(|a| a.id == id) {
                return Err("That account no longer exists.".into());
            }
            begin::start(path, commit, || self.list_as(saved, path, id))
        })
    }

    /// What the first commit of a repo would have. None when it has commits.
    pub fn first(&self, path: &str) -> Res<Option<Fresh>> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        self.listed(path)?;
        if !git(Some(path), &["rev-list", "-n1", "--all"])?.is_empty() {
            return Ok(None);
        }
        fs::create_dir_all(&self.dir).map_err(text)?;
        begin::look(path, &self.dir.join("look.git")).map(Some)
    }

    /// Pushes a repo that has no remote yet to the empty one behind `link`, with a first commit when it has none.
    pub fn publish(&self, path: &str, link: &str, commit: bool) -> Res<()> {
        let mine = self.read()?.emails();
        self.online(&self.account_of(path)?, |account| {
            sync::publish(path, &Right { account, mine: mine.clone() }, link, commit && self.first(path)?.is_some())
        })
    }

    /// Gives back those that have the account again they had before, with its ID.
    pub fn add_repos(&self, paths: Vec<String>) -> Res<Vec<(String, String)>> {
        let mut back = vec![];
        self.update(|saved| {
            for path in paths {
                if !Path::new(&path).join(".git").exists() {
                    return Err(format!("{path} isn't a git repo."));
                }
                saved.hidden.remove(&path);
                if let Some((id, born)) = saved.left.remove(&path) {
                    let same = born == lost::born(&Path::new(&path).join(".git")) && saved.accounts.iter().any(|a| a.id == id);
                    if same && self.own_account(&path, &saved.accounts).is_none() && self.set_include(&path, Some(&id)).is_ok() {
                        back.push((path.clone(), id));
                    }
                }
                if !saved.repos.contains(&path) {
                    saved.repos.push(path);
                }
            }
            Ok(())
        })?;
        Ok(back)
    }

    /// The account a repo has itself, not the one of its folder.
    fn own_account(&self, path: &str, accounts: &[Account]) -> Option<String> {
        let current = git(Some(path), &["config", "--local", "--get-all", "include.path"]).ok()?;
        accounts.iter().find(|a| current.lines().any(|line| line == self.include_file(&a.id))).map(|a| a.id.clone())
    }

    pub fn measure(&self, path: &str) -> Res<Size> {
        let mut repos = self.read()?.repos;
        if !repos.iter().any(|p| p == path) {
            return Err(format!("{path} isn't in the list."));
        }
        fs::read_dir(path).map_err(|e| format!("Can't read {path}: {e}"))?;
        repos.retain(|p| p != path);
        Ok(measure(Path::new(path), &repos))
    }

    pub fn remove_repo(&self, path: &str) -> Res<()> {
        self.update(|saved| {
            saved.repos.retain(|p| p != path);
            if !Path::new(path).join(".git").exists() {
                saved.tags.remove(path); // what comes there next is another repo
            }
            // The folders of one repo share their settings, so the account goes with the last of them.
            let shared = |repo: &str| fs::canonicalize(git_dirs(repo).1).ok();
            if Path::new(path).join(".git").exists() && !saved.repos.iter().any(|other| shared(other).is_some_and(|dir| Some(dir) == shared(path))) {
                if let Some(id) = self.own_account(path, &saved.accounts) {
                    saved.left.insert(path.into(), (id, lost::born(&Path::new(path).join(".git"))));
                }
                self.set_include(path, None)?;
            }
            if saved.folder_account(path).is_some() {
                saved.hidden.insert(path.into());
            }
            Ok(())
        })
    }

    /// Writes down what tells each repo, folder and key apart, for when one of them is gone.
    fn remember(&self, saved: Saved) -> Res<Saved> {
        let dots = saved.repos.iter().map(|p| Path::new(p).join(".git").to_string_lossy().into_owned());
        let all = dots.chain(saved.folders.keys().cloned()).chain(saved.accounts.iter().map(|a| a.key.clone()));
        let born: BTreeMap<String, u64> =
            all.filter_map(|path| Some((lost::born(Path::new(&path)).or_else(|| saved.born.get(&path).copied())?, path))).map(|(at, path)| (path, at)).collect();
        let other = |a: &Account| public_key(&a.key).filter(|key| a.seen.as_ref() != Some(key));
        let keys: BTreeMap<String, String> = saved.accounts.iter().filter_map(|a| Some((a.id.clone(), other(a)?))).collect();
        if born == saved.born && keys.is_empty() {
            return Ok(saved);
        }
        self.update(|saved| {
            saved.born = born;
            for account in &mut saved.accounts {
                let Some(key) = keys.get(&account.id) else { continue };
                // Another key in the same place may belong to somebody else.
                if account.seen.is_some() && !lost::same_key(account.seen.as_deref(), Some(key)) {
                    account.username = None;
                }
                account.seen = Some(key.clone());
            }
            Ok(())
        })?;
        self.read()
    }

    fn broken(&self, saved: &Saved) -> bool {
        let rules = self.include_file("folders");
        let listed = || git(None, &["config", "--global", "--get-all", "include.path"]).unwrap_or_default().lines().any(|line| line == rules);
        saved.accounts.iter().any(|a| !Path::new(&self.include_file(&a.id)).exists())
            || (!saved.folders.is_empty() || saved.guard) && !(Path::new(&rules).exists() && listed())
    }

    /// Looks for what was moved or renamed and uses it where it is now. Also puts back settings files of PushAs that are gone.
    pub fn follow(&self) -> Res<Vec<Moved>> {
        let saved = self.read()?;
        let gone: Vec<Gone> = saved.gone().into_iter().filter(|g| g.why != "drive").collect();
        let made = |path: &str| saved.born.get(path).copied();
        let dot = |path: &str| Path::new(path).join(".git").to_string_lossy().into_owned();
        let births = |kind: &str| -> BTreeSet<u64> {
            gone.iter().filter(|g| g.kind == kind).filter_map(|g| made(&if kind == "repo" { dot(&g.path) } else { g.path.clone() })).collect()
        };
        let (folders, repos) = (births("folder"), births("repo"));
        let mut found = <[std::collections::HashMap<u64, PathBuf>; 2]>::default();
        if !folders.is_empty() || !repos.is_empty() {
            let mut roots: BTreeSet<PathBuf> = gone.iter().filter(|g| g.kind != "key").flat_map(|g| lost::around(Path::new(&g.path), self.home())).collect();
            roots.extend(saved.folders.keys().map(PathBuf::from));
            roots.extend(saved.repos.iter().filter_map(|p| Path::new(p).parent()).filter(|p| !self.home().starts_with(p)).map(Into::into));
            found = lost::find(&roots, &folders, &repos);
        }
        let key = |g: &Gone| {
            let seen = saved.accounts.iter().find(|a| Some(&a.id) == g.account.as_ref()).and_then(|a| a.seen.as_deref());
            let old = Path::new(&g.path).parent().filter(|dir| !self.home().starts_with(dir)).unwrap_or(&self.ssh);
            lost::find_key(&[&self.ssh, old], made(&g.path), seen)
        };
        let places: Vec<(&Gone, String)> = gone
            .iter()
            .filter_map(|g| {
                let to = match g.kind {
                    "key" => key(g)?,
                    "repo" => found[1].get(&made(&dot(&g.path))?)?.clone(),
                    _ => found[0].get(&made(&g.path)?)?.clone(),
                };
                Some((g, to.to_str()?.to_string()))
            })
            .collect();
        if places.is_empty() && !self.broken(&saved) {
            return Ok(vec![]);
        }
        self.update(|saved| {
            let mut moved = Vec::new();
            for (g, to) in &places {
                let mut name = base_name(&g.path);
                match g.kind {
                    "repo" => saved.move_repo(&g.path, to),
                    "folder" => {
                        let Some(id) = saved.folders.remove(&g.path) else { continue };
                        saved.folders.entry(to.clone()).or_insert(id);
                        let inside = |path: &String| Path::new(path).strip_prefix(&g.path).ok().map(|rest| Path::new(to).join(rest).to_string_lossy().into_owned());
                        saved.hidden = saved.hidden.iter().map(|path| inside(path).unwrap_or(path.clone())).collect();
                        self.write_rules(saved)?;
                    }
                    _ => {
                        let Some(account) = saved.accounts.iter_mut().find(|a| Some(&a.id) == g.account.as_ref()) else { continue };
                        account.key = to.clone();
                        name = account.label.clone();
                        self.write_include(account)?;
                    }
                }
                moved.push(Moved { kind: g.kind, name, to: to.clone() });
            }
            if self.broken(saved) {
                for account in saved.accounts.iter().filter(|a| !Path::new(&self.include_file(&a.id)).exists()) {
                    self.write_include(account)?;
                }
                self.write_rules(saved)?;
                moved.push(Moved { kind: "settings", name: String::new(), to: slashes(&self.dir) });
            }
            Ok(moved)
        })
    }

    /// The user says where a repo is now.
    pub fn relink(&self, from: &str, to: &str) -> Res<()> {
        if !Path::new(to).join(".git").exists() {
            return Err(format!("{to} isn't a git repo."));
        }
        self.update(|saved| Ok(saved.move_repo(from, to)))
    }

    pub fn losing(&self, path: &str) -> Res<Losing> {
        let mut inside = Vec::new();
        find_repos(Path::new(path), 4, true, &mut inside);
        let mut losing = lost::losing(path);
        losing.inside = inside.iter().filter(|p| *p != path).map(|p| base_name(p)).collect();
        for module in submodules(path).iter().filter(|p| Path::new(p).join(".git").is_file()) {
            losing.commits += self.losing(module)?.commits;
            losing.modules.push(base_name(module));
        }
        Ok(losing)
    }

    /// Puts the .git of a listed repo in the trash, or with `all` its whole folder, and takes it off the list.
    pub fn discard(&self, path: &str, all: bool) -> Res<()> {
        self.update(|saved| {
            if !saved.repos.iter().any(|p| p == path) {
                return Err(format!("{path} isn't in the list."));
            }
            let folder = Path::new(path);
            let dot = folder.join(".git");
            if fs::read_dir(git_dir(path).join("worktrees")).is_ok_and(|mut dir| dir.next().is_some()) && dot.is_dir() {
                return Err("This repo has worktrees that need its git. Remove them first with git worktree remove.".into());
            }
            let failed = |e| format!("Can't move {path} to the trash: {e}. Nothing was removed.");
            if all {
                let real = fs::canonicalize(folder).map_err(|_| format!("There's no folder at {path}."))?;
                if begin::holds_more(&real, self.home()) {
                    return Err(format!("{path} holds much more than this repo, so PushAs won't delete it."));
                }
                trash::put(folder).map_err(failed)?;
            } else {
                if !dot.is_dir() {
                    return Err("The git of this repo is kept in another repo, so there is nothing to take out here.".into());
                }
                // Under its own name nobody would see it in the trash.
                let named = (1..)
                    .map(|n| folder.join(if n == 1 { format!("{}.git", base_name(path)) } else { format!("{} {n}.git", base_name(path)) }))
                    .find(|p| !p.exists())
                    .expect("an unused name");
                fs::rename(&dot, &named).map_err(|e| failed(e.to_string()))?;
                if let Err(e) = trash::put(&named) {
                    fs::rename(&named, &dot).map_err(text)?;
                    return Err(failed(e));
                }
            }
            let inside = |p: &String| if all { Path::new(p).starts_with(path) } else { p == path };
            saved.repos.retain(|p| !inside(p));
            saved.tags.retain(|p, _| !inside(p));
            if saved.folders.keys().any(|p| all && inside(p)) {
                saved.folders.retain(|p, _| !inside(p));
                self.write_rules(saved)?;
            }
            Ok(())
        })
    }

    pub fn assign(&self, paths: &[String], id: Option<&str>) -> Res<()> {
        self.update(|saved| {
            if id.is_some_and(|id| !saved.accounts.iter().any(|a| a.id == id)) {
                return Err("That account no longer exists.".into());
            }
            for path in paths {
                if !saved.repos.contains(path) {
                    return Err(format!("{path} isn't in the list."));
                }
                self.set_include(path, id)?;
            }
            Ok(())
        })
    }

    fn set_include(&self, path: &str, id: Option<&str>) -> Res<()> {
        let wanted = id.map(|id| self.include_file(id));
        // Exits 1 when the repo has no include at all.
        let current = git(Some(path), &["config", "--local", "--get-all", "include.path"]).unwrap_or_default();
        if let Some(wanted) = &wanted {
            if !current.lines().any(|line| line == wanted) {
                git(Some(path), &["config", "--local", "--add", "include.path", wanted])?;
            }
        }
        let ours = format!("{}/", slashes(&self.dir));
        for line in current.lines().filter(|l| l.starts_with(&ours) && Some(*l) != wanted.as_deref()) {
            git(Some(path), &["config", "--local", "--fixed-value", "--unset-all", "include.path", line])?;
        }
        Ok(())
    }

    fn keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = fs::read_dir(&self.ssh)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|p| p.extension().is_some_and(|e| e == "pub"))
            .map(|p| p.with_extension(""))
            .filter(|p| p.is_file())
            .filter_map(|p| p.to_str().map(Into::into))
            .collect();
        keys.sort();
        keys
    }

    fn create_key(&self, label: &str, email: &str, rsa: bool) -> Res<String> {
        if !self.ssh.exists() {
            fs::create_dir_all(&self.ssh).map_err(text)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&self.ssh, fs::Permissions::from_mode(0o700)).map_err(text)?;
            }
        }
        let slug: String =
            label.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        let path = (1..)
            .map(|n| self.ssh.join(if n == 1 { format!("pushas_{slug}") } else { format!("pushas_{slug}_{n}") }))
            .find(|p| !p.exists() && !p.with_extension("pub").exists())
            .expect("an unused key name");
        let path = path.to_str().ok_or("Your home folder path isn't valid text.")?.to_string();
        // shortcut: new keys have no passphrase, add a prompt when someone needs one
        let kind: &[&str] = if rsa { &["-t", "rsa", "-b", "4096"] } else { &["-t", "ed25519"] };
        output(command("ssh-keygen").arg("-q").args(kind).args(["-N", "", "-C", email, "-f", &path]))?;
        Ok(path)
    }
}

fn in_parallel<T: Send>(repos: &[String], work: impl Fn(&str) -> T + Sync) -> Vec<T> {
    let workers = thread::available_parallelism().map_or(4, |n| n.get());
    let size = repos.len().div_ceil(workers).max(1);
    thread::scope(|scope| {
        let jobs: Vec<_> = repos
            .chunks(size)
            .map(|chunk| scope.spawn(|| chunk.iter().map(|path| work(path)).collect::<Vec<_>>()))
            .collect();
        jobs.into_iter().flat_map(|job| job.join().expect("repo reader panicked")).collect()
    })
}

/// Where git keeps the branches and settings of a repo.
fn git_dir(repo: &str) -> PathBuf {
    git_dirs(repo).1
}

/// Where git keeps what is only about this folder, as the branch it is on, and what it shares with its other worktrees.
/// In a worktree or submodule, `.git` is a file that points there.
pub fn git_dirs(repo: &str) -> (PathBuf, PathBuf) {
    let dot = Path::new(repo).join(".git");
    let line = |file: PathBuf| fs::read_to_string(file).ok().map(|text| text.trim().to_string());
    let Some(link) = line(dot.clone()) else { return (dot.clone(), dot) };
    let dir = Path::new(repo).join(link.strip_prefix("gitdir: ").unwrap_or(&link));
    let common = line(dir.join("commondir")).map_or(dir.clone(), |common| dir.join(common));
    (dir, common)
}

/// Another number after a branch or tag moved, another branch was checked out, or the settings changed.
fn heads(repo: &str) -> u64 {
    let (own, common) = git_dirs(repo);
    let config = fs::metadata(common.join("config")).and_then(|m| m.modified()).ok();
    let mut hash = DefaultHasher::new();
    (branches(repo), fs::read(own.join("HEAD")).ok(), config).hash(&mut hash);
    hash.finish()
}

/// The settings in the repo's own file that say who you are, without what that file includes.
/// Those about signatures are only in the way of an account that `signs`.
fn own(repo: &str, signs: bool) -> Vec<(String, String)> {
    let names = if signs { r"^(user\.(name|email|signingkey)|core\.sshcommand|commit\.gpgsign|gpg\.(format|ssh\.program))$" } else { r"^(user\.(name|email)|core\.sshcommand)$" };
    let args = ["config", "--local", "-z", "--get-regexp", names];
    let list = git(Some(repo), &args).unwrap_or_default();
    list.split('\0').filter_map(|entry| entry.split_once('\n')).map(|(key, value)| (key.into(), value.into())).collect()
}

/// Another number after any branch or tag moved. Git replaces those files, which touches the folder they are in.
fn branches(repo: &str) -> u64 {
    let dir = git_dir(repo);
    let mut times: Vec<_> = ["packed-refs", "shallow", "reftable"]
        .map(|name| dir.join(name))
        .into_iter()
        .map(|path| (fs::metadata(&path).and_then(|m| m.modified()).ok(), path))
        .collect();
    let mut folders = vec![dir.join("refs")];
    while let Some(folder) = folders.pop() {
        let inside = fs::read_dir(&folder).into_iter().flatten().flatten();
        folders.extend(inside.filter(|e| e.file_type().is_ok_and(|kind| kind.is_dir())).map(|e| e.path()));
        times.push((fs::metadata(&folder).and_then(|m| m.modified()).ok(), folder));
    }
    times.sort();
    let mut hash = DefaultHasher::new();
    times.hash(&mut hash);
    hash.finish()
}

fn log(repo: &str, which: &[&str]) -> Res<Vec<Commit>> {
    let format = [
        "log",
        "--no-show-signature",
        "--decorate=full",
        "--date=format-local:%Y-%m-%d %H:%M",
        "--format=%H%x1f%P%x1f%ad%x1f%an%x1f%ae%x1f%D%x1f%s",
    ];
    let log = git(Some(repo), &[&format, which].concat())?;
    let commit = |line: &str| {
        let mut parts = line.splitn(7, '\x1f').map(String::from);
        let mut next = || parts.next();
        let (id, parents, date) = (next()?, next()?, next()?);
        let (day, time) = date.split_once(' ')?;
        Some(Commit {
            id,
            parents: parents.split_whitespace().map(Into::into).collect(),
            day: day.into(),
            time: time.into(),
            name: next()?,
            email: next()?.to_lowercase(),
            refs: next()?,
            subject: next()?,
        })
    };
    Ok(log.split('\n').filter_map(commit).collect())
}

/// The ID of a commit, and nothing git could take for something else.
/// Reads what `--numstat -z` says.
pub fn changes(files: &str) -> Vec<Change> {
    let mut parts = files.split('\0').map(|f| f.trim_start_matches('\n')).filter(|f| !f.is_empty());
    let mut changes = Vec::new();
    while let Some(part) = parts.next() {
        let mut fields = part.splitn(3, '\t');
        let (Some(added), Some(removed), Some(name)) = (fields.next(), fields.next(), fields.next()) else { continue };
        // A renamed file has no name here. The old and the new one follow.
        let from = if name.is_empty() { parts.next() } else { None };
        let name = if from.is_some() { parts.next().unwrap_or_default() } else { name };
        changes.push(Change { path: name.into(), from: from.map(Into::into), added: added.parse().ok(), removed: removed.parse().ok() });
    }
    changes
}

fn commit_id(id: &str) -> Res<&str> {
    if !id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit()) { Ok(id) } else { Err("That isn't a commit ID.".into()) }
}

fn base_name(path: &str) -> String {
    Path::new(path).file_name().map_or(path.into(), |n| n.to_string_lossy().into_owned())
}

fn global(key: &str) -> String {
    git(None, &["config", "--global", key]).unwrap_or_default().trim().to_string()
}

pub struct Remote {
    pub http: bool,
    pub host: String,
    pub path: String,
}

impl Remote {
    /// Over SSH a host can have another name from the SSH config, like github.com-work. Gists use the same keys.
    pub fn is_on(&self, host: &str) -> bool {
        let (there, host) = (self.host.to_lowercase(), host.to_lowercase());
        if self.http {
            return ["", "www.", "gist."].iter().any(|sub| there.strip_prefix(sub) == Some(&host));
        }
        let word = |c: char| c.is_ascii_alphanumeric();
        there.match_indices(&host).any(|(at, _)| !there[..at].ends_with(word) && !there[at + host.len()..].starts_with(word))
    }
}

/// None for local paths. Drops any user or token in the URL, so neither reaches the screen.
pub fn parse_remote(url: &str) -> Option<Remote> {
    let (scheme, authority, path) = match url.split_once("://") {
        Some((scheme, rest)) => {
            let (authority, path) = rest.split_once('/')?;
            (scheme, authority, path)
        }
        None => {
            let (authority, path) = url.split_once(':')?;
            // C:\repo and ./a:b are paths.
            if authority.len() < 2 || authority.contains('/') {
                return None;
            }
            ("ssh", authority, path)
        }
    };
    let host = authority.rsplit('@').next()?.split(':').next()?;
    if host.is_empty() {
        return None;
    }
    let host = sync::DOORS.iter().find(|(_, door)| *door == host).map_or(host, |(host, _)| *host);
    let path = path.trim_matches('/');
    Some(hosts::known(Remote {
        http: scheme.starts_with("http"),
        host: host.into(),
        path: path.strip_suffix(".git").unwrap_or(path).into(),
    }))
}

/// Submodules that are checked out.
fn submodules(repo: &str) -> Vec<String> {
    let file = Path::new(repo).join(".gitmodules");
    if !file.exists() {
        return Vec::new();
    }
    let args = ["config", "-z", "--file", ".gitmodules", "--get-regexp", r"^submodule\..*\.path$"];
    git(Some(repo), &args)
        .unwrap_or_default()
        .split('\0')
        .filter_map(|entry| entry.split_once('\n'))
        // Joined part by part, so Windows gets the same separators as the list.
        .map(|(_, path)| path.split('/').fold(PathBuf::from(repo), |at, part| at.join(part)))
        .filter(|path| path.join(".git").exists())
        .filter_map(|path| path.to_str().map(String::from))
        .collect()
}

// shortcut: looks 4 folders deep, raise it if someone nests repos deeper
/// `inside` also looks in the repos it finds, because submodules are repos too.
fn find_repos(dir: &Path, depth: u8, inside: bool, found: &mut Vec<String>) {
    if dir.join(".git").exists() {
        found.extend(dir.to_str().map(String::from));
        if !inside {
            return;
        }
    }
    if depth == 0 {
        return;
    }
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let skip = name == "node_modules" || name.to_string_lossy().starts_with('.');
        // `file_type` doesn't follow symlinks, so loops can't happen.
        if !skip && entry.file_type().is_ok_and(|t| t.is_dir()) {
            find_repos(&entry.path(), depth - 1, inside, found);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Files,
    Git,
    Rebuildable,
}

/// How many read folders at the same time. More only wait for each other in the kernel.
const READERS: usize = 8;

/// Folders inside that can't be read are left out, and so are `others`, the repos with a row of their own.
fn measure(root: &Path, others: &[String]) -> Size {
    let others: HashSet<&Path> = others.iter().map(Path::new).collect();
    // A file with several hard links, as pnpm makes, takes its space once.
    let linked = Mutex::new(HashSet::new());
    let size = Mutex::new(Size::default());
    // The folders to read, and how many are being read now and may have more in them.
    let todo = Mutex::new((vec![(root.to_path_buf(), Kind::Files)], 0));
    let more = Condvar::new();
    let read = || {
        let mut sum = Size::default();
        let mut found = vec![];
        loop {
            let mut now = more.wait_while(todo.lock().unwrap(), |(folders, busy)| folders.is_empty() && *busy > 0).unwrap();
            let Some((dir, kind)) = now.0.pop() else { break };
            now.1 += 1;
            drop(now);
            entries(&dir, &mut |name, file| {
                let Some(File { bytes, links, id }) = file else {
                    let path = dir.join(name);
                    if !others.contains(path.as_path()) {
                        found.push((path, kind.inside(name)));
                    }
                    return;
                };
                if links > 1 && !linked.lock().unwrap().insert(id) {
                    return;
                }
                sum.total += bytes;
                match kind {
                    Kind::Files => {}
                    Kind::Git => sum.git += bytes,
                    Kind::Rebuildable => sum.rebuildable += bytes,
                }
            });
            let mut now = todo.lock().unwrap();
            now.0.append(&mut found);
            now.1 -= 1;
            drop(now);
            more.notify_all();
        }
        let mut size = size.lock().unwrap();
        size.total += sum.total;
        size.git += sum.git;
        size.rebuildable += sum.rebuildable;
    };
    thread::scope(|s| {
        for _ in 0..READERS {
            s.spawn(read);
        }
    });
    size.into_inner().unwrap()
}

impl Kind {
    fn inside(self, name: &OsStr) -> Kind {
        match (self, name.to_string_lossy().as_ref()) {
            (Kind::Files, ".git") => Kind::Git,
            (
                Kind::Files,
                "node_modules" | "target" | "dist" | "build" | ".next" | ".nuxt" | ".turbo" | ".venv" | "venv" | "__pycache__"
                | ".gradle" | "Pods",
            ) => Kind::Rebuildable,
            _ => self,
        }
    }
}

pub struct File {
    pub bytes: u64,
    pub links: u64,
    /// The same for every hard link to it.
    pub id: (u64, u64),
}

/// Everything in a folder, without a `File` for a folder. A symlink is itself, so linked folders aren't counted or looped over.
fn entries(dir: &Path, each: &mut dyn FnMut(&OsStr, Option<File>)) {
    #[cfg(target_os = "macos")]
    if crate::bulk::entries(dir, each) {
        return;
    }
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        each(&entry.file_name(), (!meta.is_dir()).then(|| file(&meta)));
    }
}

#[cfg(unix)]
fn file(meta: &fs::Metadata) -> File {
    use std::os::unix::fs::MetadataExt;
    File { bytes: meta.blocks() * 512, links: meta.nlink(), id: (meta.dev(), meta.ino()) }
}

#[cfg(not(unix))]
fn file(meta: &fs::Metadata) -> File {
    File { bytes: meta.len(), links: 1, id: (0, 0) }
}

pub fn public_key(key: &str) -> Option<String> {
    fs::read_to_string(format!("{key}.pub")).ok().map(|s| s.trim().to_string())
}

/// Git runs this through a POSIX shell on every OS, so the path needs shell quoting.
pub fn ssh_command(key: &str) -> String {
    format!("ssh -i '{}' -o IdentitiesOnly=yes", slashes(Path::new(key)).replace('\'', r"'\''"))
}

/// A folder the way `includeIf` wants it: without links, and with the signs that mean something in a pattern escaped.
fn pattern(folder: &str) -> String {
    let path = slashes(&fs::canonicalize(folder).unwrap_or_else(|_| folder.into()));
    // Windows puts `//?/` before a path without links.
    let plain = path.strip_prefix("//?/").unwrap_or(&path).trim_end_matches('/');
    plain.chars().flat_map(|c| r"*?[\".contains(c).then_some('\\').into_iter().chain([c])).collect()
}

pub fn slashes(path: &Path) -> String {
    let path = path.to_string_lossy();
    if cfg!(windows) { path.replace('\\', "/") } else { path.into_owned() }
}

pub fn command(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(unix)]
    command.env("PATH", search_path());
    // An AppImage points this at its own libraries, which the git and ssh of the system can't use.
    #[cfg(target_os = "linux")]
    if std::env::var_os("APPDIR").is_some() {
        command.env_remove("LD_LIBRARY_PATH");
    }
    command
}

/// An app that isn't started from a terminal has a short PATH, and git needs more than itself: git-lfs, or node for a hook.
#[cfg(unix)]
fn search_path() -> &'static OsStr {
    static PATH: OnceLock<OsString> = OnceLock::new();
    PATH.get_or_init(|| format!("{}:/opt/homebrew/bin:/usr/local/bin", std::env::var("PATH").unwrap_or("/usr/bin:/bin".into())).into())
}

#[cfg(windows)]
fn search_path() -> OsString {
    std::env::var_os("PATH").unwrap_or_default()
}

/// The first git on that PATH. Every Mac has one, but without Apple's developer tools it only opens a window that asks for them, each time it starts.
#[cfg(unix)]
fn find_git(path: &OsStr) -> bool {
    let git = std::env::split_paths(path).map(|dir| dir.join("git")).find(|git| git.is_file());
    if cfg!(target_os = "macos") && git.as_deref() == Some(Path::new("/usr/bin/git")) {
        let tools = Command::new("/usr/bin/xcode-select").arg("-p").output();
        let there = tools.is_ok_and(|o| Path::new(String::from_utf8_lossy(&o.stdout).trim()).join("usr/bin/git").is_file());
        // Halfway the install the file is there, but it doesn't work yet.
        return there && !output(command("git").arg("--version")).is_err_and(|e| e.starts_with("[git]"));
    }
    git.is_some()
}

/// An app that is open keeps the PATH from before git was installed, so this also looks where git puts itself.
#[cfg(windows)]
fn find_git(path: &OsStr) -> bool {
    let mut dirs: Vec<PathBuf> = std::env::split_paths(path).collect();
    let has = |dir: &PathBuf| dir.join("git.exe").is_file();
    if dirs.iter().any(has) {
        return true;
    }
    let homes = [("ProgramFiles", "Git"), ("LocalAppData", "Programs\\Git")];
    let Some(dir) = homes.iter().filter_map(|(root, git)| Some(Path::new(&std::env::var_os(root)?).join(git).join("cmd"))).find(has) else { return false };
    dirs.push(dir);
    std::env::join_paths(dirs).map(|path| std::env::set_var("PATH", path)).is_ok()
}

/// Whether git can start. It keeps looking until there is one.
fn has_git() -> bool {
    static FOUND: AtomicBool = AtomicBool::new(false);
    if !FOUND.load(Ordering::Relaxed) {
        FOUND.store(find_git(&search_path()), Ordering::Relaxed);
    }
    FOUND.load(Ordering::Relaxed)
}

/// Opens Apple's own window that installs it. Other computers have none, so there it is an error.
pub fn get_git() -> Res<()> {
    let asked = cfg!(target_os = "macos") && command("xcode-select").arg("--install").status().is_ok_and(|s| s.success());
    if asked { Ok(()) } else { Err("Can't install git from here.".into()) }
}

/// Some hosts take the connection and never hang up. Whatever they said by then is kept.
pub fn finish_within(mut child: Child, limit: Duration) -> std::io::Result<Output> {
    let (out, err) = (gather(child.stdout.take()), gather(child.stderr.take()));
    let start = Instant::now();
    while child.try_wait()?.is_none() {
        if start.elapsed() > limit {
            // On Windows the programs it started go on without it.
            #[cfg(windows)]
            let _ = command("taskkill").args(["/T", "/F", "/PID", &child.id().to_string()]).output();
            let _ = child.kill();
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    let status = child.wait()?;
    // One it started can hold on to its output, as the agent of GnuPG does on Windows. What it said itself is here by now.
    let ended = Instant::now();
    while !(out.1.is_finished() && err.1.is_finished()) && ended.elapsed() < Duration::from_secs(1) {
        thread::sleep(Duration::from_millis(5));
    }
    let all = |(said, _): (Arc<Mutex<Vec<u8>>>, _)| std::mem::take(&mut *said.lock().unwrap_or_else(|e| e.into_inner()));
    Ok(Output { status, stdout: all(out), stderr: all(err) })
}

/// Reads all there is, for as long as it comes.
fn gather(pipe: Option<impl Read + Send + 'static>) -> (Arc<Mutex<Vec<u8>>>, thread::JoinHandle<()>) {
    let said = Arc::new(Mutex::new(vec![]));
    let into = said.clone();
    let reader = thread::spawn(move || {
        let (Some(mut pipe), mut part) = (pipe, [0; 8192]) else { return };
        while let Ok(n @ 1..) = pipe.read(&mut part) {
            into.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(&part[..n]);
        }
    });
    (said, reader)
}

/// `output` for a program that could wait for something nobody sees.
pub fn output_within(command: &mut Command, limit: Duration) -> Res<String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| cant_run(&name, e))?;
    said(&name, finish_within(child, limit).map_err(text)?)
}

/// A new Windows or Linux computer often has no git yet.
pub fn cant_run(name: &str, e: std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::NotFound => tag("git", format!("{name} isn't installed on this computer. Install it, then reopen PushAs.")),
        _ => format!("Can't run {name}: {e}"),
    }
}

pub fn output(command: &mut Command) -> Res<String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let out = command.output().map_err(|e| cant_run(&name, e))?;
    said(&name, out)
}

fn said(name: &str, Output { status, stdout, stderr }: Output) -> Res<String> {
    if status.success() {
        Ok(String::from_utf8_lossy(&stdout).into_owned())
    } else {
        let stderr = String::from_utf8_lossy(&stderr);
        // A Mac has a git that only asks for Apple's developer tools.
        if stderr.starts_with("xcode-select:") || stderr.starts_with("xcrun: error: invalid active developer path") {
            return Err(cant_run(name, std::io::ErrorKind::NotFound.into()));
        }
        Err(format!("{name} failed: {}", stderr.trim()))
    }
}

pub fn git(repo: Option<&str>, args: &[&str]) -> Res<String> {
    if !has_git() {
        return Err(cant_run("git", std::io::ErrorKind::NotFound.into()));
    }
    let mut git = command("git");
    if let Some(repo) = repo {
        git.args(["-C", repo]);
    }
    output(git.args(args))
}

/// Whether git works in this folder. In English, to read why not.
fn readable(path: &str) -> Res<String> {
    output(command("git").args(["-C", path, "rev-parse", "--git-dir"]).env("LC_ALL", "C"))
}

/// Where a push to a remote goes, the way `git remote get-url --push` says it. The settings are read already, so this saves one git for each repo.
fn push_url(config: &[(&str, &str)], remote: &str) -> Option<String> {
    let first = |key: &str| config.iter().find(|(k, _)| k.strip_prefix("remote.").and_then(|k| k.strip_suffix(key)) == Some(remote)).map(|(_, url)| *url);
    // The longest beginning wins, and the first of those as long.
    let swap = |url: &str, key: &str| {
        let ways = config.iter().filter_map(|(k, from)| Some((k.strip_prefix("url.")?.strip_suffix(key)?, *from))).filter(|(_, from)| url.starts_with(from));
        ways.reduce(|best, next| if next.1.len() > best.1.len() { next } else { best }).map(|(to, from)| format!("{to}{}", &url[from.len()..]))
    };
    if let Some(url) = first(".pushurl") {
        return Some(swap(url, ".insteadof").unwrap_or(url.into()));
    }
    let url = first(".url")?;
    Some(swap(url, ".pushinsteadof").or_else(|| swap(url, ".insteadof")).unwrap_or(url.into()))
}

/// Where a repo is pushed to: `origin`, or its first remote when there is none.
fn main_url(config: &[(&str, &str)]) -> Option<String> {
    let mut names = config.iter().filter_map(|(k, _)| k.strip_prefix("remote.")?.strip_suffix(".url"));
    let first = names.next()?;
    push_url(config, if first == "origin" || names.any(|name| name == "origin") { "origin" } else { first })
}

/// The host each repo is pushed to. One git reads the settings of all of them, as one for each takes seconds in a folder with hundreds.
fn hosts_of(repos: &[String]) -> Vec<Option<String>> {
    const KEYS: &str = r"^(remote\..*\.(push)?url|url\..*\.(push)?insteadof|pushas\.next)$";
    if repos.is_empty() {
        return vec![];
    }
    let own = |repo: &String| slashes(&git_dirs(repo).1.join("config")).replace('\\', r"\\").replace('"', "\\\"");
    let all: String = repos.iter().map(|repo| format!("[pushas]\n\tnext\n[include]\n\tpath = \"{}\"\n", own(repo))).collect();
    let Ok(said) = fix::feed(".", &["config", "--file", "-", "--includes", "-z", "--get-regexp", KEYS], all.as_bytes()) else {
        // One it can't read stops it, so that one is left out.
        return if let [_] = repos { vec![None] } else { let (a, b) = repos.split_at(repos.len() / 2); [hosts_of(a), hosts_of(b)].concat() };
    };
    let said = String::from_utf8_lossy(&said);
    let global = git(None, &["config", "--global", "--includes", "-z", "--get-regexp", KEYS]).unwrap_or_default();
    let read = |list: &'_ str| list.split('\0').filter_map(|e| e.split_once('\n')).map(|(k, v)| (k.to_string(), v.to_string())).collect::<Vec<_>>();
    let everywhere = read(&global);
    // A key without a value has no line for it.
    said.split("pushas.next\0")
        .skip(1)
        .map(|part| {
            let own = read(part);
            let config: Vec<_> = everywhere.iter().chain(&own).map(|(k, v)| (k.as_str(), v.as_str())).collect();
            parse_remote(main_url(&config)?.trim()).map(|remote| remote.host)
        })
        .collect()
}

pub fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::{
        process::Stdio,
        sync::{Once, RwLock, RwLockReadGuard},
    };

    /// The tests share one global git config, never the real one. What blocks commits everywhere needs it alone.
    static GLOBAL: RwLock<()> = RwLock::new(());

    pub struct Fixture {
        pub root: PathBuf,
        pub store: Store,
        pub repo: String,
        _turn: Option<RwLockReadGuard<'static, ()>>,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    /// The space and quote in the folder name check our quoting on every test.
    pub fn fixture(test: &str) -> Fixture {
        let turn = GLOBAL.read().unwrap_or_else(|e| e.into_inner());
        let mut fixture = fixture_alone(test);
        fixture._turn = Some(turn);
        fixture
    }

    /// For a test that holds `GLOBAL` itself.
    fn fixture_alone(test: &str) -> Fixture {
        static SETUP: Once = Once::new();
        SETUP.call_once(|| {
            let global = std::env::temp_dir().join(format!("pushas {}.gitconfig", std::process::id()));
            fs::write(&global, "[user]\n\tname = me\n\temail = me@example.com\n[init]\n\tdefaultBranch = main\n").unwrap();
            std::env::set_var("GIT_CONFIG_GLOBAL", global);
            // Never the real keys. The name is short, as GnuPG puts a socket in it.
            let keys = if cfg!(windows) { std::env::temp_dir() } else { "/tmp".into() }.join(format!("pushas-gpg-{}", std::process::id()));
            fs::create_dir_all(&keys).unwrap();
            #[cfg(unix)]
            fs::set_permissions(&keys, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
            // Nobody is there to type into the window Git for Windows has for a passphrase.
            fs::write(keys.join("gpg-agent.conf"), "pinentry-program /nowhere\n").unwrap();
            // The GnuPG of Git for Windows knows C:\ only as /c/.
            #[cfg(windows)]
            let keys = keys.to_str().unwrap().replace('\\', "/").replacen("C:", "/c", 1);
            std::env::set_var("GNUPGHOME", keys);
            std::env::set_var("GIT_CONFIG_NOSYSTEM", "1"); // on Windows it changes line ends, on GitHub it trusts every folder
        });
        let root = std::env::temp_dir().join(format!("pushas it's {test} {}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let repo = root.join("code").join("team").join("api"); // Windows gets its own separators, as when scanning
        fs::create_dir_all(&repo).unwrap();
        let repo = repo.to_str().unwrap().to_string();
        git(Some(&repo), &["init", "-q"]).unwrap();
        git(Some(&repo), &["remote", "add", "origin", "https://github.com/acme/api.git"]).unwrap();
        let store = Store::new(root.join("config"), root.join("ssh"));
        store.add_repos(vec![repo.clone()]).unwrap();
        Fixture { root, store, repo, _turn: None }
    }

    pub fn account(label: &str) -> Account {
        Account {
            label: label.into(),
            name: format!("{label} name"),
            email: format!("{label}@example.com"),
            host: "github.com".into(),
            ..Default::default()
        }
    }

    fn email(f: &Fixture) -> String {
        git(Some(&f.repo), &["config", "user.email"]).unwrap().trim().into()
    }

    #[test]
    fn accounts_stay_in_the_order_you_gave_them() {
        let f = fixture("order");
        let [a, b, c] = ["a", "b", "c"].map(|name| f.store.save_account(account(name)).unwrap());
        let order = || f.store.snapshot().unwrap().accounts.into_iter().map(|it| it.account.id).collect::<Vec<_>>();
        f.store.sort_accounts(&[c.clone(), a.clone(), "gone".into()]).unwrap();
        assert_eq!(order(), [c, a, b], "one it was not told about comes last");
    }

    #[test]
    fn tags_go_where_their_repo_goes() {
        let f = fixture("own tags");
        let set = |path: &str, names: &[&str]| f.store.set_tags([(path.to_string(), names.iter().map(|n| n.to_string()).collect())].into(), [("shop".into(), "blue".into())].into());
        let tags = || f.store.snapshot().unwrap().repos.remove(0).tags;
        assert!(set("/nowhere", &["x"]).is_err());
        set(&f.repo, &["  shop ", "Client", "", "SHOP"]).unwrap();
        assert_eq!(tags(), ["shop", "Client"], "each once, in the order you gave them");
        assert_eq!(f.store.snapshot().unwrap().tag_colors, [("shop".to_string(), "blue".to_string())].into());

        // Off the list and back on it.
        f.store.remove_repo(&f.repo).unwrap();
        f.store.add_repos(vec![f.repo.clone()]).unwrap();
        assert_eq!(tags(), ["shop", "Client"]);

        // To another folder.
        let to = f.root.join("elsewhere");
        fs::rename(&f.repo, &to).unwrap();
        let to = to.to_str().unwrap();
        f.store.relink(&f.repo, to).unwrap();
        assert_eq!(tags(), ["shop", "Client"]);

        // One that is gone takes them along: what comes there next is another repo.
        fs::remove_dir_all(to).unwrap();
        f.store.remove_repo(to).unwrap();
        assert!(f.store.read().unwrap().tags.is_empty());
    }

    #[test]
    fn a_repo_loses_its_last_tag() {
        let f = fixture("untag");
        let set = |names: Vec<String>| f.store.set_tags([(f.repo.clone(), names)].into(), [("shop".into(), "blue".into())].into()).unwrap();
        set(vec!["shop".into()]);
        set(vec![]);
        let saved = f.store.read().unwrap();
        assert!(saved.tags.is_empty() && f.store.snapshot().unwrap().repos[0].tags.is_empty());
        assert_eq!(saved.tag_colors.len(), 1, "it is still there for the next repo");
        f.store.set_tags([].into(), [("shop".into(), "".into())].into()).unwrap();
        assert!(f.store.read().unwrap().tag_colors.is_empty(), "until you take it away");
    }

    #[test]
    fn accounts_go_to_another_computer_without_their_keys() {
        let (f, other) = (fixture("pack"), fixture("unpack"));
        fs::create_dir_all(&f.store.ssh).unwrap();
        let work = f.store.save_account(Account { user: "tea".into(), port: Some(2222), host: "git.acme.example".into(), ..account("Work") }).unwrap();
        f.store.save_account(account("Home")).unwrap();
        let folder = f.root.join("code").join("team");
        f.store.set_folder(folder.to_str().unwrap(), Some(&work)).unwrap();
        let file = f.root.join("accounts.json").to_str().unwrap().to_string();
        f.store.save_accounts(&file).unwrap();
        let said = fs::read_to_string(&file).unwrap();
        assert!(said.contains("~/code/team") && !said.contains("pushas_work") && !said.contains("ssh-ed25519"), "{said}");

        let mine = other.store.save_account(Account { email: "HOME@example.com".into(), ..account("Mine") }).unwrap();
        let offers = other.store.read_accounts(&file).unwrap();
        assert_eq!(offers.iter().map(|o| o.twin.clone()).collect::<Vec<_>>(), [None, Some(mine)]);
        assert_eq!(offers[0].dirs.len(), 1);
        assert!(offers[0].dirs[0].there && offers[0].dirs[0].taken.is_none());
        assert_eq!(other.store.take_accounts(&file, &[0, 1]).unwrap(), 1, "the other one is here");
        let saved = other.store.read().unwrap();
        let new = saved.accounts.iter().find(|a| a.label == "Work").unwrap();
        assert_eq!((new.user.as_str(), new.port, new.username.as_deref()), ("tea", Some(2222), None));
        assert!(Path::new(&new.key).is_file() && Path::new(&new.key).starts_with(&other.root), "a key of its own");
        assert_eq!(saved.folders.get(other.root.join("code").join("team").to_str().unwrap()), Some(&new.id));
        assert_eq!(other.store.read_accounts(&file).unwrap()[0].dirs[0].taken.as_deref(), Some("Work"));
        assert_eq!(other.store.take_accounts(&file, &[0]).unwrap(), 0, "twice changes nothing");
    }

    #[test]
    fn assigning_switches_identity_key_and_transport() {
        let f = fixture("assign");
        let work = f.store.save_account(account("work")).unwrap();
        let home = f.store.save_account(account("home")).unwrap();
        for (id, label) in [(&work, "work"), (&home, "home"), (&work, "work")] {
            f.store.assign(&[f.repo.clone()], Some(id)).unwrap();
            let snapshot = f.store.snapshot().unwrap();
            assert_eq!(snapshot.repos[0].account.as_ref(), Some(id));
            assert_eq!(snapshot.repos[0].problem, None);
            assert_eq!(snapshot.repos[0].remote.as_deref(), Some("github.com/acme/api"));
            assert_eq!(email(&f), format!("{label}@example.com"));
            let url = git(Some(&f.repo), &["remote", "get-url", "--push", "origin"]).unwrap();
            assert_eq!(url.trim(), "git@github.com:acme/api.git");
            let ssh = git(Some(&f.repo), &["config", "core.sshCommand"]).unwrap();
            assert!(ssh.contains(&format!("pushas_{label}'")), "{ssh}");
            let includes = git(Some(&f.repo), &["config", "--local", "--get-all", "include.path"]).unwrap();
            assert_eq!(includes.lines().count(), 1);
        }
    }

    #[test]
    fn git_is_found_once_it_is_there() {
        let f = fixture("gitless");
        let (bin, name) = (f.root.join("bin"), if cfg!(windows) { "git.exe" } else { "git" });
        fs::create_dir(&bin).unwrap();
        if cfg!(unix) {
            assert!(!find_git(bin.as_os_str())); // on Windows it also looks in Program Files
        }
        fs::write(bin.join(name), "").unwrap();
        assert!(find_git(bin.as_os_str()));
        assert!(has_git() && !f.store.snapshot().unwrap().gitless);
    }

    #[cfg(unix)]
    #[test]
    fn a_real_push_hands_ssh_the_right_key() {
        use std::os::unix::fs::PermissionsExt;
        let f = fixture("push");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        git(Some(&f.repo), &["commit", "-q", "--allow-empty", "-m", "x"]).unwrap();
        let author = git(Some(&f.repo), &["log", "-1", "--format=%an <%ae>"]).unwrap();
        assert_eq!(author.trim(), "work name <work@example.com>");

        // A stand-in ssh writes down its arguments, one per line, and hangs up.
        let bin = f.root.join("bin");
        fs::create_dir(&bin).unwrap();
        fs::write(bin.join("ssh"), "#!/bin/sh\nprintf '%s\\n' \"$@\" >> \"$PUSHAS_LOG\"\nexit 1\n").unwrap();
        fs::set_permissions(bin.join("ssh"), fs::Permissions::from_mode(0o755)).unwrap();
        let log = f.root.join("log");
        let _ = Command::new("git")
            .args(["-C", &f.repo, "push", "origin", "HEAD"])
            .env("PATH", format!("{}:{}", bin.display(), std::env::var("PATH").unwrap()))
            .env("PUSHAS_LOG", &log)
            .env_remove("GIT_SSH_COMMAND")
            .output();
        let args = fs::read_to_string(log).unwrap();
        let key = f.root.join("ssh/pushas_work").display().to_string();
        assert!(args.lines().any(|line| line == key), "{args}");
        assert!(args.lines().any(|line| line == "git@github.com"), "{args}");
    }

    #[test]
    fn unassigning_and_deleting_restore_the_repo() {
        let f = fixture("restore");
        git(Some(&f.repo), &["config", "user.email", "before@example.com"]).unwrap();
        let config = Path::new(&f.repo).join(".git/config");
        let before = fs::read_to_string(&config).unwrap();
        let id = f.store.save_account(account("work")).unwrap();

        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        assert_eq!(email(&f), "work@example.com");
        f.store.assign(&[f.repo.clone()], None).unwrap();
        assert_eq!(fs::read_to_string(&config).unwrap(), before);

        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        f.store.delete_account(&id).unwrap();
        assert_eq!(fs::read_to_string(&config).unwrap(), before);
        assert!(f.store.snapshot().unwrap().accounts.is_empty());
    }

    #[test]
    fn editing_an_account_updates_its_repos_and_overrides_are_reported() {
        let f = fixture("edit");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        let mut edited = f.store.read().unwrap().accounts.remove(0);
        edited.email = "new@example.com".into();
        assert_eq!(f.store.save_account(edited), Ok(id));
        assert_eq!(email(&f), "new@example.com");

        let config = Path::new(&f.repo).join(".git/config");
        let own = fs::read_to_string(&config).unwrap() + "[user]\n\temail = other@example.com\n";
        fs::write(&config, own).unwrap();
        assert!(f.store.snapshot().unwrap().repos[0].problem.as_ref().unwrap().contains("override"));
    }

    #[test]
    fn warns_when_a_push_would_not_use_the_account() {
        let f = fixture("warn");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        for (url, warning) in [
            ("https://ann:secret@github.com/acme/api", Some("HTTPS")),
            ("git@gitlab.com:acme/api.git", Some("gitlab.com")),
            ("git@github.com-work:acme/api.git", None),
            ("ssh://git@ssh.github.com:443/acme/api.git", None),
        ] {
            git(Some(&f.repo), &["remote", "set-url", "origin", url]).unwrap();
            let repo = f.store.snapshot().unwrap().repos.remove(0);
            assert_eq!(repo.remedy, warning.map(|w| if w == "HTTPS" { "ssh" } else { "host" }), "{url}");
            assert_eq!(repo.problem.is_some(), warning.is_some(), "{url}");
            assert!(repo.problem.as_deref().unwrap_or("").contains(warning.unwrap_or("")), "{url}");
            assert!(!format!("{:?}{:?}", repo.remote, repo.problem).contains("secret"));
        }
    }

    #[test]
    fn a_folder_shows_what_can_be_added_level_by_level() {
        let f = fixture("browse");
        let code = f.root.join("code");
        for repo in ["team/web", "home/notes", "solo"] {
            fs::create_dir_all(code.join(repo).join(".git")).unwrap();
        }
        for dir in ["team/web/ui", "team/new", "ideas/old", "node_modules/x", ".hidden"] {
            fs::create_dir_all(code.join(dir)).unwrap();
        }
        fs::write(code.join("team/web/ui/.git"), "gitdir: ../.git/modules/ui").unwrap();
        let look = |paths: &[&Path]| f.store.browse(&paths.iter().map(|p| p.to_str().unwrap().into()).collect::<Vec<_>>());
        let brief = |place: &Place| -> Vec<(String, bool, usize, usize, bool)> {
            place.entries.iter().map(|e| (e.name.clone(), e.git, e.repos.len(), e.listed, e.start)).collect()
        };
        let entry = |name: &str, git, repos, listed, start| (name.to_string(), git, repos, listed, start);
        let top = look(&[&code]).unwrap();
        // team/api is in the list, ui is a submodule of team/web
        assert_eq!(brief(&top), [entry("team", false, 2, 1, false), entry("home", false, 1, 0, false), entry("solo", true, 1, 0, false), entry("ideas", false, 0, 0, true)]);
        assert!(!top.project && top.start && top.inside.is_none());
        assert_eq!(brief(&look(&[&code.join("team")]).unwrap()), [entry("web", true, 2, 0, false), entry("api", true, 0, 1, false), entry("new", false, 0, 0, true)]);

        // Each says where it is pushed to, the way git sees it.
        let hosts = |place: &Place| -> Vec<Option<String>> { place.entries.iter().flat_map(|e| e.repos.iter().map(|r| r.host.clone())).collect() };
        let forge = f.root.join("forge");
        for (name, remotes) in [("a", &[("up", "https://ann:secret@gitlab.com/ann/a.git"), ("origin", "git@github.com-work:ann/a.git")][..]), ("b", &[("up", "lab:ann/b")]), ("c", &[("origin", "/srv/c.git")]), ("d", &[])] {
            let repo = forge.join(name);
            fs::create_dir_all(&repo).unwrap();
            let repo = repo.to_str().unwrap();
            git(Some(repo), &["init", "-q"]).unwrap();
            git(Some(repo), &["config", "url.git@bitbucket.org:.insteadOf", "lab:"]).unwrap();
            for (remote, url) in remotes {
                git(Some(repo), &["remote", "add", remote, url]).unwrap();
            }
        }
        let on = |host: &str| Some(host.to_string());
        assert_eq!(hosts(&look(&[&forge]).unwrap()), [on("github.com-work"), on("bitbucket.org"), None, None]);
        assert_eq!(hosts(&look(&[&forge.join("b")]).unwrap()), [on("bitbucket.org")]);
        assert_eq!(hosts(&look(&[&f.root]).unwrap()).iter().flatten().count(), 2);
        // A worktree has the settings of its repo, and one git can't read leaves the others as they are.
        fs::create_dir_all(forge.join("a/.git/worktrees/e")).unwrap();
        fs::write(forge.join("a/.git/worktrees/e/commondir"), "../..\n").unwrap();
        fs::create_dir_all(forge.join("e")).unwrap();
        fs::write(forge.join("e/.git"), format!("gitdir: {}\n", slashes(&forge.join("a/.git/worktrees/e")))).unwrap();
        fs::write(forge.join("c/.git/config"), "[remote \"origin").unwrap();
        assert_eq!(hosts(&look(&[&forge]).unwrap()), [on("github.com-work"), on("bitbucket.org"), None, None, on("github.com-work")]);

        // In a repo there are only its submodules, and git doesn't start again.
        fs::write(code.join("team/web/index.html"), "x").unwrap();
        let web = look(&[&code.join("team/web")]).unwrap();
        assert_eq!(brief(&web), [entry("web", true, 1, 0, false), entry("ui", true, 1, 0, false)]);
        assert!(web.project && !web.start);
        fs::create_dir_all(code.join("team/web/src/lib")).unwrap();
        let src = look(&[&code.join("team/web/src")]).unwrap();
        assert_eq!(src.inside.as_deref(), code.join("team/web").to_str());
        assert!(!src.start && !src.entries[0].start);

        let dropped = look(&[&code.join("team"), &code.join("ideas"), &code.join("team/web/index.html")]).unwrap();
        assert_eq!(brief(&dropped).len(), 2);
        assert!(look(&[&code.join("team/web/index.html")]).unwrap_err().starts_with("That isn't a folder."));
        assert!(look(&[&code.join("gone")]).is_err());
        assert!(!look(&[&f.root]).unwrap().start, "a home folder");

        assert!(f.store.add_repos(vec![code.to_str().unwrap().into()]).is_err());
        f.store.add_repos(vec![f.repo.clone()]).unwrap();
        assert_eq!(f.store.read().unwrap().repos.len(), 1);
    }

    #[test]
    fn unlisted_submodules_and_the_email_in_use_are_reported() {
        let f = fixture("inside");
        let ui = Path::new(&f.repo).join("libs").join("ui");
        fs::create_dir_all(&ui).unwrap();
        fs::write(ui.join(".git"), "gitdir: ../../.git/modules/ui").unwrap();
        let modules = "[submodule \"my ui\"]\n\tpath = libs/ui\n[submodule \"not cloned\"]\n\tpath = libs/other\n";
        fs::write(Path::new(&f.repo).join(".gitmodules"), modules).unwrap();
        let ui = ui.to_str().unwrap().to_string();
        let api = || f.store.snapshot().unwrap().repos.into_iter().find(|r| r.path == f.repo).unwrap();
        assert_eq!(api().inside, [ui.clone()]);

        let work = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&work)).unwrap();
        assert_eq!(api().email, "work@example.com");
        f.store.add_repos(vec![ui]).unwrap();
        assert!(api().inside.is_empty());
    }

    #[test]
    fn a_connected_key_does_not_vouch_for_the_email() {
        let f = fixture("email");
        let work = f.store.save_account(account("work")).unwrap();
        let home = f.store.save_account(account("home")).unwrap();
        let view = |id: &str| f.store.snapshot().unwrap().accounts.into_iter().find(|a| a.account.id == id).unwrap();
        assert!(!view(&work).unsure); // not connected, so there is nothing to compare yet
        let connect = |id: &str, user: &str| {
            f.store.update(|s| Ok(s.accounts.iter_mut().find(|a| a.id == id).unwrap().username = Some(user.into()))).unwrap()
        };
        connect(&work, "ann");
        connect(&home, "bob");
        assert!(view(&work).unsure && view(&work).twin.is_none());
        f.store.confirm_email(&work).unwrap();
        assert!(!view(&work).unsure);

        // Another email or another user is a new question.
        f.store.save_account(Account { email: "ann@old.example".into(), ..view(&work).account }).unwrap();
        assert!(view(&work).unsure);
        f.store.save_account(Account { email: "12+Ann@users.noreply.github.com".into(), ..view(&work).account }).unwrap();
        assert!(!view(&work).unsure);
        connect(&home, "ann");
        assert_eq!(view(&home).twin.as_deref(), Some("work"));
    }

    #[test]
    fn measuring_splits_git_and_rebuildable_from_your_files() {
        let f = fixture("measure");
        let repo = Path::new(&f.repo);
        let empty = f.store.measure(&f.repo).unwrap();
        assert!(empty.git > 0 && empty.total == empty.git);

        fs::create_dir_all(repo.join("web/node_modules/dist")).unwrap();
        fs::write(repo.join("web/node_modules/dist/a.js"), vec![1; 50_000]).unwrap();
        fs::write(repo.join("main.rs"), vec![1; 100_000]).unwrap();
        // A listed repo inside this one is measured on its own row.
        let ui = repo.join("ui");
        fs::create_dir_all(ui.join(".git")).unwrap();
        fs::write(ui.join("big"), vec![1; 300_000]).unwrap();
        f.store.add_repos(vec![ui.to_str().unwrap().into()]).unwrap();
        let size = f.store.measure(&f.repo).unwrap();
        assert!(size.rebuildable >= 50_000 && size.rebuildable < 70_000);
        let files = size.total - size.git - size.rebuildable;
        assert!((100_000..120_000).contains(&files), "{files}");

        #[cfg(unix)]
        {
            fs::hard_link(repo.join("main.rs"), repo.join("copy.rs")).unwrap();
            std::os::unix::fs::symlink(repo, repo.join("loop")).unwrap();
            assert!(f.store.measure(&f.repo).unwrap().total < size.total + 10_000);
        }
        assert!(f.store.measure("/").is_err());

        // Many folders, so every reader gets some: the same as asking for each file.
        for n in 0..300 {
            let deep = repo.join(format!("many/{}/{n}/ชื่อยาว", n % 7));
            fs::create_dir_all(&deep).unwrap();
            for file in 0..5 {
                fs::write(deep.join(format!("{file}.txt")), vec![1; 5000 * file]).unwrap();
            }
        }
        fn slow(dir: &Path) -> u64 {
            let bytes = |e: fs::DirEntry| if e.file_type().unwrap().is_dir() { slow(&e.path()) } else { file(&e.metadata().unwrap()).bytes };
            fs::read_dir(dir).unwrap().map(|e| bytes(e.unwrap())).sum()
        }
        assert_eq!(measure(&repo.join("many"), &[]).total, slow(&repo.join("many")));
    }

    #[test]
    fn commits_are_counted_by_email_and_skip_teammates() {
        let f = fixture("commits");
        f.store.save_account(account("work")).unwrap();
        f.store.save_account(account("home")).unwrap();
        assert!(f.store.commits(31).unwrap()[&f.repo].is_empty());
        for who in ["work", "work", "Home", "teammate"] {
            let author = format!("--author=x <{who}@example.com>");
            git(Some(&f.repo), &["commit", "-q", "--allow-empty", "-m", "x", &author]).unwrap();
        }
        let day = f.store.commits(31).unwrap().remove(&f.repo).unwrap().into_values().next().unwrap();
        assert_eq!(day, BTreeMap::from([("work@example.com".into(), 2), ("home@example.com".into(), 1)]));
    }

    #[test]
    fn when_you_last_committed_and_not_a_teammate() {
        let f = fixture("latest");
        f.store.save_account(account("work")).unwrap();
        assert_eq!(f.store.latest().unwrap()[&f.repo], 0);
        for (who, date) in [("work", "2001-01-01T12:00:05Z"), ("work", "2000-01-01T12:00:00Z"), ("teammate", "2002-01-01T12:00:00Z")] {
            let (author, date) = (format!("--author=x <{who}@example.com>"), format!("--date={date}"));
            git(Some(&f.repo), &["commit", "-q", "--allow-empty", "-m", "x", &date, &author]).unwrap();
        }
        assert_eq!(f.store.latest().unwrap()[&f.repo], 978_350_405);
    }

    #[test]
    fn all_commits_ever_with_your_email_or_name() {
        let f = fixture("past");
        let work = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&work)).unwrap();
        assert!(f.store.past().unwrap()[&f.repo].is_empty());
        let commit = |author: &str| {
            let (date, author) = ("--date=2001-01-01T12:00", format!("--author={author}"));
            git(Some(&f.repo), &["commit", "-q", "--allow-empty", "-m", "x", date, &author]).unwrap();
        };
        commit("x <Work@example.com>");
        commit("Work name <old@example.com>");
        commit("me <me@example.com>"); // the global email
        git(Some(&f.repo), &["update-ref", "refs/remotes/origin/main", "HEAD"]).unwrap();
        commit("Work name <old@example.com>");
        commit("Work name <1+w@users.noreply.github.com>");
        commit("x <teammate@example.com>");
        let counts = |list: &[(&str, (u32, u32))]| list.iter().map(|(who, n)| (format!("{who}@example.com"), *n)).collect();
        assert_eq!(f.store.past().unwrap()[&f.repo], counts(&[("me", (1, 0)), ("old", (2, 1)), ("work", (1, 0))]));

        // Once it's yours, it is wrong here and can be fixed.
        assert!(f.store.fixable(&f.repo).unwrap().ids.is_empty());
        f.store.set_emails(BTreeMap::from([("old@example.com".into(), true)])).unwrap();
        assert_eq!(f.store.fixable(&f.repo).unwrap().ids.len(), 1);
        f.store.set_emails(BTreeMap::from([("old@example.com".into(), false)])).unwrap();
        assert!(f.store.fixable(&f.repo).unwrap().ids.is_empty());
    }

    #[test]
    fn the_stamp_changes_with_every_commit_and_push_and_else_stays() {
        let f = fixture("stamp");
        let commit = |repo: &str| git(Some(repo), &["commit", "-q", "--allow-empty", "-m", "x"]).unwrap();
        let mut last = f.store.stamp().unwrap();
        let mut changed = |what: &str, expected: bool| {
            f.store.snapshot().unwrap();
            f.store.commits(31).unwrap();
            f.store.past().unwrap();
            let next = f.store.stamp().unwrap();
            assert_eq!(next != last, expected, "{what}");
            last = next;
        };
        changed("only looking", false);
        commit(&f.repo);
        changed("the first commit", true);
        commit(&f.repo);
        changed("another commit", true);
        changed("looking again", false);
        git(Some(&f.repo), &["checkout", "-q", "-b", "a/deep/branch"]).unwrap();
        changed("a new branch", true);
        commit(&f.repo);
        changed("a commit in it", true);

        let bare = f.root.join("bare");
        git(None, &["init", "-q", "--bare", bare.to_str().unwrap()]).unwrap();
        git(Some(&f.repo), &["remote", "set-url", "origin", bare.to_str().unwrap()]).unwrap();
        changed("another remote", true);
        git(Some(&f.repo), &["push", "-q", "origin", "HEAD"]).unwrap();
        changed("the first push", true);
        commit(&f.repo);
        changed("a commit after it", true);
        git(Some(&f.repo), &["push", "-q", "origin", "HEAD"]).unwrap();
        changed("another push", true);
        git(Some(&f.repo), &["pack-refs", "--all"]).unwrap();
        changed("packed", true);
        commit(&f.repo);
        changed("a commit after that", true);

        // Its .git is a file, the branches are in the repo it came from.
        let tree = f.root.join("tree").to_str().unwrap().to_string();
        git(Some(&f.repo), &["worktree", "add", "-q", "-b", "side", &tree]).unwrap();
        f.store.remove_repo(&f.repo).unwrap();
        f.store.add_repos(vec![tree.clone()]).unwrap();
        changed("only the worktree is listed", true);
        commit(&tree);
        changed("a commit in the worktree", true);
        changed("looking at the worktree", false);
    }

    #[test]
    fn counts_are_kept_until_a_branch_changes() {
        let f = fixture("kept");
        f.store.save_account(account("work")).unwrap();
        let commit = |who: &str| {
            let author = format!("--author=x <{who}@example.com>");
            git(Some(&f.repo), &["commit", "-q", "--allow-empty", "-m", "x", &author]).unwrap();
        };
        let sums = || {
            let days = f.store.commits(31).unwrap().remove(&f.repo).unwrap();
            let past = f.store.past().unwrap().remove(&f.repo).unwrap();
            (days.values().flat_map(|d| d.values()).sum::<u32>(), past.values().map(|n| n.0).sum::<u32>(), past.values().map(|n| n.1).sum::<u32>())
        };
        commit("work");
        commit("home");
        assert_eq!(sums(), (1, 1, 1));
        // Reading again gives what was read before, even when git can't find the commits.
        let (objects, away) = (Path::new(&f.repo).join(".git/objects"), f.root.join("objects"));
        fs::rename(&objects, &away).unwrap();
        fs::create_dir(&objects).unwrap();
        assert_eq!(sums(), (1, 1, 1));
        // A new account counts without reading anything.
        f.store.save_account(account("home")).unwrap();
        assert_eq!(sums(), (2, 2, 2));
        fs::remove_dir(&objects).unwrap();
        fs::rename(&away, &objects).unwrap();
        commit("work");
        assert_eq!(sums(), (3, 3, 3));
        git(Some(&f.repo), &["update-ref", "refs/remotes/origin/main", "HEAD"]).unwrap();
        assert_eq!(sums(), (3, 3, 0));
    }

    #[test]
    fn a_day_and_the_graph_list_the_commits() {
        let f = fixture("graph");
        assert!(f.store.graph(&f.repo, 0).unwrap().is_empty());
        f.store.save_account(account("work")).unwrap();
        let commit = |who: &str, subject: &str| {
            let author = format!("--author=x <{who}@example.com>");
            git(Some(&f.repo), &["commit", "-q", "--allow-empty", "-m", subject, &author]).unwrap();
        };
        commit("Work", "first");
        git(Some(&f.repo), &["checkout", "-q", "-b", "side"]).unwrap();
        commit("teammate", "theirs");
        git(Some(&f.repo), &["checkout", "-q", "-"]).unwrap();
        commit("work", "mine \u{1f} odd");
        git(Some(&f.repo), &["merge", "-q", "--no-ff", "-m", "merge", "side"]).unwrap();

        let graph = f.store.graph(&f.repo, 0).unwrap();
        assert_eq!(graph.len(), 4);
        assert_eq!((graph[0].subject.as_str(), graph[0].parents.len()), ("merge", 2));
        assert!(graph[0].refs.starts_with("HEAD -> refs/heads/"));
        assert_eq!((graph[3].subject.as_str(), graph[3].email.as_str()), ("first", "work@example.com"));
        let ids = |commits: &[Commit]| commits.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&f.store.graph(&f.repo, 2).unwrap()), ids(&graph[2..]));
        assert_eq!(f.store.texts(&f.repo, 3).unwrap().into_keys().collect::<Vec<_>>(), ids(&graph[3..]));
        assert!(f.store.graph(&f.repo, 4).unwrap().is_empty());

        let day = f.store.commits_on(&graph[3].day).unwrap().remove(&f.repo).unwrap();
        let subjects: Vec<_> = day.iter().map(|c| c.subject.as_str()).filter(|s| *s != "merge").collect();
        assert_eq!(subjects, ["mine \u{1f} odd", "first"]);
        assert!(f.store.commits_on("2001-01-01").unwrap().is_empty());
    }

    #[test]
    fn descriptions_and_files_of_commits() {
        let f = fixture("texts");
        assert!(f.store.texts(&f.repo, 0).unwrap().is_empty());
        let run = |args: &[&str]| git(Some(&f.repo), args).unwrap();
        let write = |name: &str, text: &[u8]| fs::write(Path::new(&f.repo).join(name), text).unwrap();
        run(&["config", "user.name", "x"]);
        run(&["config", "user.email", "x@example.com"]);
        write("old name.txt", b"one\ntwo\nthree\nfour\n");
        write("ภาพ.bin", b"\0\x01");
        run(&["add", "-A"]);
        run(&["commit", "-q", "-m", "add", "-m", "Why: it was\nmissing."]);
        run(&["mv", "old name.txt", "new.txt"]);
        write("new.txt", b"one\ntwo\nthree\nFOUR\n");
        run(&["commit", "-qam", "rename"]);

        let graph = f.store.graph(&f.repo, 0).unwrap();
        let (rename, add) = (&graph[0].id, &graph[1].id);
        let texts = f.store.texts(&f.repo, 0).unwrap();
        assert_eq!(texts.len(), 2);
        assert_eq!(texts[add].body, "Why: it was\nmissing.");
        assert_eq!(texts[add].files, ["old name.txt", "ภาพ.bin"]);
        assert_eq!(texts[rename].body, "");
        assert_eq!(texts[rename].files, ["new.txt", "old name.txt"]);

        let detail = f.store.detail(&f.repo, add).unwrap();
        assert_eq!(detail.body, "Why: it was\nmissing.");
        let files: Vec<_> = detail.files.iter().map(|c| (c.path.as_str(), c.added, c.removed)).collect();
        assert_eq!(files, [("old name.txt", Some(4), Some(0)), ("ภาพ.bin", None, None)]);
        let detail = f.store.detail(&f.repo, rename).unwrap();
        assert_eq!((detail.files.len(), detail.files[0].path.as_str(), detail.files[0].added), (1, "new.txt", Some(1)));

        // A merge shows what came in, not nothing.
        run(&["checkout", "-q", "-b", "side", add]);
        write("side.txt", b"hi\n");
        run(&["add", "-A"]);
        run(&["commit", "-qm", "side"]);
        run(&["checkout", "-q", "-"]);
        run(&["merge", "-q", "--no-ff", "-m", "merge", "side"]);
        let merge = f.store.detail(&f.repo, &f.store.graph(&f.repo, 0).unwrap()[0].id).unwrap();
        assert_eq!(merge.files.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(), ["side.txt"]);

        assert!(f.store.detail(&f.repo, "--output=x").is_err());
        assert!(f.store.detail(&f.repo, "").is_err());
    }

    fn repo(f: &Fixture, path: &str) -> Repo {
        f.store.snapshot().unwrap().repos.into_iter().find(|r| Path::new(&r.path).ends_with(path)).unwrap()
    }

    #[test]
    fn a_folder_gives_its_account_to_repos_that_come_later() {
        let f = fixture(if cfg!(windows) { "folder [a]" } else { "folder [a]*" });
        let work = f.store.save_account(account("work")).unwrap();
        let home = f.store.save_account(account("home")).unwrap();
        let (team, code) = (f.root.join("code").join("team"), f.root.join("code"));
        let (team, code) = (team.to_str().unwrap(), code.to_str().unwrap());
        f.store.set_folder(code, Some(&home)).unwrap();
        f.store.set_folder(team, Some(&work)).unwrap();
        assert!(f.store.set_folder(team, Some("gone")).is_err());
        assert!(f.store.set_folder("/not/here", Some(&work)).is_err());

        // The closest folder wins, for repos that were there and for new ones, and those get listed.
        for (path, label) in [("code/team/api", "work"), ("code/team/new", "work"), ("code/blog", "home")] {
            let at = path.split('/').fold(f.root.clone(), |at, part| at.join(part));
            fs::create_dir_all(&at).unwrap();
            git(at.to_str(), &["init", "-q"]).unwrap();
            assert!(f.store.commits(1).unwrap().keys().any(|p| Path::new(p).ends_with(path)), "{path}");
            let repo = repo(&f, path);
            assert_eq!((repo.email.as_str(), &repo.problem), (format!("{label}@example.com").as_str(), &None), "{path}");
            assert!(repo.account.is_some() && repo.account == repo.folder);
        }
        // Its own account beats the folder, and taking it away goes back to the folder.
        f.store.assign(&[f.repo.clone()], Some(&home)).unwrap();
        let api = repo(&f, "api");
        assert_eq!((api.account, api.folder, api.email), (Some(home.clone()), Some(work.clone()), "home@example.com".into()));
        f.store.assign(&[f.repo.clone()], None).unwrap();
        assert_eq!(repo(&f, "api").account, Some(work.clone()));

        // A repo taken off the list stays off until it is added again.
        f.store.remove_repo(&f.repo).unwrap();
        assert!(f.store.snapshot().unwrap().repos.iter().all(|r| r.path != f.repo));
        f.store.add_repos(vec![f.repo.clone()]).unwrap();
        assert_eq!(repo(&f, "api").account, Some(work.clone()));

        f.store.delete_account(&work).unwrap();
        assert_eq!(repo(&f, "api").account, Some(home));
        f.store.set_folder(code, None).unwrap();
        assert_eq!((repo(&f, "api").account, email(&f)), (None, "me@example.com".into()));
        let ours = slashes(&f.root);
        let global = git(None, &["config", "--global", "--list"]).unwrap();
        assert!(!global.contains(&ours) && !Path::new(&f.store.include_file("folders")).exists(), "{global}");
    }

    #[test]
    fn the_guard_only_blocks_repos_without_an_account() {
        let _alone = GLOBAL.write().unwrap_or_else(|e| e.into_inner());
        let f = fixture_alone("guard");
        let config = std::env::var("GIT_CONFIG_GLOBAL").unwrap();
        let before = fs::read_to_string(&config).unwrap();
        let commit = || git(Some(&f.repo), &["commit", "-q", "--allow-empty", "-m", "x"]);
        f.store.set_guard(true).unwrap();
        assert!(commit().unwrap_err().contains("empty ident name"));
        let snapshot = f.store.snapshot().unwrap();
        assert_eq!((snapshot.guard, snapshot.repos[0].email.as_str(), snapshot.default_email.as_str()), (true, "", "me@example.com"));

        // A repo that sets its own name still commits, with the email it had before.
        git(Some(&f.repo), &["config", "user.name", "own"]).unwrap();
        commit().unwrap();
        assert_eq!(git(Some(&f.repo), &["log", "-1", "--format=%an %ae"]).unwrap().trim(), "own me@example.com");
        git(Some(&f.repo), &["config", "--unset", "user.name"]).unwrap();

        let work = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&work)).unwrap();
        commit().unwrap();
        f.store.assign(&[f.repo.clone()], None).unwrap();
        f.store.set_folder(f.root.join("code").to_str().unwrap(), Some(&work)).unwrap();
        commit().unwrap();
        f.store.set_folder(f.root.join("code").to_str().unwrap(), None).unwrap();
        assert!(commit().is_err());
        f.store.set_guard(false).unwrap();
        commit().unwrap();
        assert_eq!(fs::read_to_string(&config).unwrap(), before);

        git(None, &["config", "--global", "includeIf.gitdir:/work/.path", "/work.gitconfig"]).unwrap();
        assert!(f.store.set_guard(true).is_err() && !f.store.read().unwrap().guard);
        fs::write(&config, before).unwrap();
    }

    #[test]
    fn fixing_changes_who_made_unpushed_commits_and_nothing_else() {
        let f = fixture("fix");
        let work = f.store.save_account(account("work")).unwrap();
        f.store.save_account(account("home")).unwrap();
        let run = |args: &[&str]| git(Some(&f.repo), args).unwrap();
        let commit = |who: &str, file: &str| {
            fs::write(Path::new(&f.repo).join(file), who).unwrap();
            run(&["add", "-A"]);
            let user = [format!("user.name={who}"), format!("user.email={who}@example.com")];
            run(&["-c", &user[0], "-c", &user[1], "commit", "-q", "-m", &format!("{file}\n\nauthor home <home@example.com>\n\nเหตุผล")]);
        };
        assert!(f.store.fixable(&f.repo).unwrap().ids.is_empty()); // no commits and no account
        f.store.assign(&[f.repo.clone()], Some(&work)).unwrap();
        assert!(f.store.fixable(&f.repo).unwrap().ids.is_empty());
        commit("Home", "pushed");
        run(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        commit("work", "fine");
        run(&["branch", "early"]);
        commit("home", "wrong");
        run(&["checkout", "-q", "-b", "side"]);
        commit("teammate", "theirs");
        run(&["checkout", "-q", "main"]);
        commit("me", "wrong too");
        run(&["merge", "-q", "--no-ff", "-m", "merge", "side"]);
        fs::write(Path::new(&f.repo).join("unsaved"), "x").unwrap();

        let show = |format: &str| run(&["log", "--topo-order", &format!("--format={format}"), "main"]);
        let before = (show("%T %s%n%b %ad %cd"), run(&["rev-parse", "early", "origin/main"]), run(&["status", "--porcelain"]));
        assert_eq!(f.store.fixable(&f.repo).unwrap().ids.len(), 2);

        let lock = Path::new(&f.repo).join(".git/MERGE_HEAD");
        fs::write(&lock, "").unwrap();
        assert!(f.store.fix(&f.repo).unwrap_err().starts_with("[halfway] A merge is halfway"));
        fs::remove_file(lock).unwrap();

        let old = run(&["rev-parse", "main"]);
        assert_eq!(f.store.fix(&f.repo), Ok(2));
        assert_eq!(before, (show("%T %s%n%b %ad %cd"), run(&["rev-parse", "early", "origin/main"]), run(&["status", "--porcelain"])));
        let who = show("%s %an %ae %ce");
        let mut who: Vec<_> = who.lines().collect();
        who.sort();
        assert_eq!(
            who,
            [
                "fine work work@example.com work@example.com",
                "merge work name work@example.com work@example.com",
                "pushed Home Home@example.com Home@example.com",
                "theirs teammate teammate@example.com teammate@example.com",
                "wrong too work name work@example.com work@example.com",
                "wrong work name work@example.com work@example.com",
            ]
        );
        assert_eq!(run(&["merge-base", "main", "side"]), run(&["rev-parse", "side"])); // both branches moved together
        run(&["fsck", "--strict"]);
        assert_eq!(run(&["rev-parse", "main@{1}"]), old); // still there to go back to
        assert!(f.store.fixable(&f.repo).unwrap().ids.is_empty());
        assert_eq!(f.store.fix(&f.repo), Ok(0));
    }

    #[cfg(unix)]
    #[test]
    fn fixing_drops_signatures_that_no_longer_match() {
        let f = fixture("signed");
        let work = f.store.save_account(account("work")).unwrap();
        f.store.save_account(account("home")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&work)).unwrap();
        let key = f.store.read().unwrap().accounts[0].key.clone();
        let sign = ["-c", "gpg.format=ssh", "-c", &format!("user.signingkey={key}"), "-c", "user.email=home@example.com"];
        git(Some(&f.repo), &[&sign[..], &["commit", "-q", "-S", "--allow-empty", "-m", "x"]].concat()).unwrap();
        let raw = || git(Some(&f.repo), &["cat-file", "commit", "HEAD"]).unwrap();
        assert!(raw().contains("gpgsig") && raw().contains("SSH SIGNATURE"));
        assert_eq!(serde_json::to_value(f.store.fixable(&f.repo).unwrap()).unwrap()["signed"], 1);
        assert_eq!(f.store.fix(&f.repo), Ok(1));
        assert!(!raw().contains("SIGNATURE") && raw().ends_with("\n\nx\n"), "{}", raw());
        git(Some(&f.repo), &["fsck", "--strict"]).unwrap();
    }

    #[test]
    fn rejects_bad_accounts_and_never_loses_state() {
        let f = fixture("reject");
        let bad_host = Account { host: "github.com -oProxyCommand=x".into(), ..account("work") };
        assert!(f.store.save_account(bad_host).is_err());
        assert!(f.store.save_account(Account { email: " ".into(), ..account("work") }).is_err());
        f.store.save_account(account("work")).unwrap();
        let key = f.store.read().unwrap().accounts[0].key.clone();
        assert!(f.store.save_account(Account { key, ..account("copy") }).is_err());

        fs::write(f.root.join("config/state.json"), "{broken").unwrap();
        assert!(f.store.save_account(account("home")).is_err());
        assert_eq!(fs::read_to_string(f.root.join("config/state.json")).unwrap(), "{broken");
    }

    #[cfg(unix)]
    #[test]
    fn a_host_that_never_hangs_up_is_cut_off() {
        let start = Instant::now();
        let child = Command::new("sh").args(["-c", "echo 'Hi ann! hello'; exec sleep 30"]).stdout(Stdio::piped()).spawn().unwrap();
        let out = finish_within(child, Duration::from_millis(300)).unwrap();
        assert!(start.elapsed() < Duration::from_secs(5) && !out.status.success());
        assert_eq!(hosts::greeting(&String::from_utf8_lossy(&out.stdout)).as_deref(), Some("ann"));
    }

    #[test]
    fn nobody_waits_for_what_a_program_leaves_running() {
        let start = Instant::now();
        let ask = |alias: &str, ms| output_within(command("git").args(["-c", &format!("alias.its-x=!{alias}"), "its-x"]), Duration::from_millis(ms));
        // An agent keeps the output of the one that started it open.
        assert_eq!(ask("echo done; sleep 20 &", 15_000).unwrap().trim(), "done");
        // And what git started is not git: both hold on to it.
        assert!(ask("echo wait; sleep 20; echo late", 500).is_err());
        assert!(start.elapsed() < Duration::from_secs(12), "{:?}", start.elapsed());
    }

    #[test]
    fn a_push_goes_where_git_says_it_goes() {
        let f = fixture("pushurl");
        let set = |key: &str, value: &str| git(Some(&f.repo), &["config", "--add", key, value]).unwrap();
        for (key, value) in [
            ("url.git@github.com:.insteadOf", "https://github.com/"),
            ("url.git@github.com:.insteadOf", "gh:"),
            ("url.ssh://git@deep.example/.insteadOf", "https://github.com/acme/"),
            ("url.ssh://git@push.example/.pushInsteadOf", "https://read.example/"),
            ("url.https://mirror.example/.insteadOf", "https://read.example/"),
            ("remote.both.url", "https://read.example/a.git"),
            ("remote.both.pushurl", "gh:ann/a"),
            ("remote.two.url", "https://read.example/one"),
            ("remote.two.url", "https://read.example/two"),
            ("remote.my.fork.url", "gh:ann/fork"),
        ] {
            set(key, value);
        }
        for url in ["https://github.com/ann/shop.git", "https://github.com/acme/shop.git", "https://read.example/shop", "gh:ann/shop", "/srv/shop.git", "git@gitlab.com:ann/shop.git"] {
            git(Some(&f.repo), &["remote", "set-url", "origin", url]).unwrap();
            let list = git(Some(&f.repo), &["config", "--list", "-z"]).unwrap();
            let config: Vec<(&str, &str)> = list.split('\0').filter_map(|e| e.split_once('\n')).collect();
            for name in ["origin", "both", "two", "my.fork"] {
                let says = git(Some(&f.repo), &["remote", "get-url", "--push", name]).unwrap();
                assert_eq!(push_url(&config, name).as_deref(), Some(says.trim()), "{name} {url}");
            }
        }
        assert_eq!(push_url(&[("remote.a.url", "x")], "b"), None);
    }

    #[test]
    fn local_paths_are_not_hosts() {
        for url in [r"C:\repo", "/srv/api.git", "../a:b", "file:///srv/api.git"] {
            assert!(parse_remote(url).is_none(), "{url}");
        }
    }

    /// A folder without git, with what people have in theirs.
    fn plain(f: &Fixture, files: &[&str]) -> String {
        let shop = f.root.join("code").join("my shop");
        for file in files {
            fs::create_dir_all(shop.join(file).parent().unwrap()).unwrap();
            fs::write(shop.join(file), "x\n").unwrap();
        }
        shop.to_str().unwrap().into()
    }

    fn tracked(repo: &str) -> Vec<String> {
        git(Some(repo), &["ls-tree", "-r", "--name-only", "HEAD"]).unwrap().lines().map(Into::into).collect()
    }

    #[test]
    fn starting_git_leaves_passwords_and_dependencies_out() {
        let f = fixture("begin");
        let film = if cfg!(windows) { "a film [1].mov" } else { "a film*.mov" }; // Windows has no stars in names
        let id = f.store.save_account(account("work")).unwrap();
        let shop = plain(&f, &["index.html", "src/a [1].js", ".env", "api/.env.local", "api/.env.example", "node_modules/x/a.js", "api/node_modules/y.js", "server.pem"]);
        fs::File::create(Path::new(&shop).join(film)).unwrap().set_len((100 << 20) + 1).unwrap();
        let own = Path::new(&shop).join("deep");
        fs::create_dir(&own).unwrap();
        git(own.to_str(), &["init", "-q"]).unwrap();
        git(own.to_str(), &["commit", "-q", "--allow-empty", "-m", "x"]).unwrap();

        let fresh = f.store.look(&shop).unwrap();
        assert_eq!(fresh.left, [".env", ".env.local", film, "deep", "node_modules", "server.pem"]);
        assert!(!Path::new(&shop).join(".git").exists() && !Path::new(&shop).join(".gitignore").exists(), "looking changes nothing");

        f.store.begin(&shop, &id, true).unwrap();
        assert_eq!(tracked(&shop), [".gitignore", "api/.env.example", "index.html", "src/a [1].js"]);
        assert_eq!(fresh.files, 4);
        assert_eq!(git(Some(&shop), &["log", "--format=%an <%ae>"]).unwrap().trim(), "work name <work@example.com>");
        assert_eq!(git(Some(&shop), &["status", "--porcelain"]).unwrap(), "", "what stayed out is ignored from now on");
        let snapshot = f.store.snapshot().unwrap();
        let repo = snapshot.repos.iter().find(|r| r.path == shop).unwrap();
        assert_eq!((repo.account.as_ref(), &repo.problem), (Some(&id), &None));
        assert!(f.store.look(&shop).is_err() && f.store.begin(&shop, &id, true).is_err(), "only once");
    }

    #[test]
    fn starting_git_without_a_commit_stages_nothing() {
        let f = fixture("begin bare");
        let id = f.store.save_account(account("work")).unwrap();
        let shop = plain(&f, &["index.html", ".env"]);
        f.store.begin(&shop, &id, false).unwrap();
        assert_eq!(git(Some(&shop), &["status", "--porcelain"]).unwrap(), "?? .gitignore\n?? index.html\n");
        assert!(git(Some(&shop), &["rev-parse", "-q", "--verify", "HEAD"]).is_err());
        assert!(f.store.publish(&shop, "github.com/ann/shop", false).unwrap_err().starts_with("There's nothing to push yet."));
        assert_eq!(git(Some(&shop), &["remote"]).unwrap(), "");
    }

    #[test]
    fn your_own_gitignore_stays_and_only_gets_what_it_misses() {
        let f = fixture("begin ignore");
        let id = f.store.save_account(account("work")).unwrap();
        let shop = plain(&f, &["index.html", "notes.txt", "node_modules/x.js"]);
        let file = Path::new(&shop).join(".gitignore");
        fs::write(&file, "notes.txt\nnode_modules").unwrap();
        f.store.begin(&shop, &id, true).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "notes.txt\nnode_modules", "nothing was missing");
        assert_eq!(tracked(&shop), [".gitignore", "index.html"]);

        fs::remove_dir_all(Path::new(&shop).join(".git")).unwrap();
        fs::write(Path::new(&shop).join(".env"), "x").unwrap();
        f.store.begin(&shop, &id, true).unwrap();
        assert!(fs::read_to_string(&file).unwrap().starts_with("notes.txt\nnode_modules\n\n# Passwords and keys\n.env\n"));
        assert_eq!(tracked(&shop), [".gitignore", "index.html"]);

        // Who took a line out of our list wants that in git. A password still stays out.
        fs::remove_dir_all(&shop).unwrap();
        let shop = plain(&f, &["index.html", "dist/a.js", "build/b.o", ".env"]);
        let file = Path::new(&shop).join(".gitignore");
        fs::write(&file, begin::IGNORE.replace("dist/\n", "").replace(".env\n", "")).unwrap();
        assert_eq!(f.store.look(&shop).unwrap().left, [".env", "build"]);
        f.store.begin(&shop, &id, true).unwrap();
        assert_eq!(tracked(&shop), [".gitignore", "dist/a.js", "index.html"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_start_that_fails_leaves_the_folder_as_it_was() {
        use std::os::unix::fs::PermissionsExt;
        let f = fixture("begin fails");
        let id = f.store.save_account(account("work")).unwrap();
        let shop = plain(&f, &["index.html", "secret.txt"]);
        let secret = Path::new(&shop).join("secret.txt");
        fs::set_permissions(&secret, fs::Permissions::from_mode(0)).unwrap(); // git can't read it
        assert!(f.store.begin(&shop, &id, true).is_err());
        let mut left: Vec<_> = fs::read_dir(&shop).unwrap().map(|e| e.unwrap().file_name()).collect();
        left.sort();
        assert_eq!(left, ["index.html", "secret.txt"]);
        assert!(f.store.snapshot().unwrap().repos.iter().all(|r| r.path != shop));
    }

    #[test]
    fn git_does_not_start_in_a_home_folder_or_inside_a_repo() {
        let f = fixture("begin where");
        let id = f.store.save_account(account("work")).unwrap();
        let inside = Path::new(&f.repo).join("src");
        fs::create_dir_all(&inside).unwrap();
        fs::create_dir_all(f.root.join("Documents")).unwrap();
        for path in [f.root.clone(), f.root.parent().unwrap().into(), f.root.join("Documents"), inside, f.repo.clone().into(), f.root.join("gone")] {
            let path = path.to_str().unwrap();
            assert!(f.store.look(path).is_err() && f.store.begin(path, &id, true).is_err(), "{path}");
        }
        assert!(!f.root.join(".git").exists());
    }

    #[test]
    fn a_folder_with_an_account_gives_it_to_a_new_repo() {
        let _turn = GLOBAL.write().unwrap_or_else(|e| e.into_inner()); // it writes the global config
        let f = fixture_alone("begin folder");
        let id = f.store.save_account(account("work")).unwrap();
        let shop = plain(&f, &["index.html"]);
        f.store.set_folder(f.root.join("code").to_str().unwrap(), Some(&id)).unwrap();
        assert_eq!(f.store.look(&shop).unwrap().account.as_ref(), Some(&id));
        f.store.begin(&shop, &id, true).unwrap();
        assert!(git(Some(&shop), &["config", "--local", "--get-all", "include.path"]).is_err(), "it has none of its own");
        assert_eq!(git(Some(&shop), &["log", "--format=%ae"]).unwrap().trim(), "work@example.com");
        f.store.set_folder(f.root.join("code").to_str().unwrap(), None).unwrap();
    }

    /// An ssh that answers with the repos in `hub`, so git really talks to something. `first` runs before that.
    #[cfg(unix)]
    fn host(f: &Fixture, first: &str) {
        let hub = f.root.join("hub");
        fs::create_dir_all(&hub).unwrap();
        let hub = hub.to_str().unwrap().replace('\'', r"'\''");
        let fake = format!(
            r#"f() {{ [ "$1" = -G ] && return 0; for last; do :; done; {first}
            case "$last" in git-*) cd '{hub}' && eval "$(echo "$last" | sed "s#'/#'#")";; *) echo 'Hi ann! hello' >&2; return 1;; esac; }}; f"#
        );
        sync::FAKES.lock().unwrap().insert(f.root.clone(), fake);
    }

    /// An empty repo on that host.
    #[cfg(unix)]
    fn hosted(f: &Fixture, name: &str) -> String {
        let bare = f.root.join("hub").join(format!("{name}.git")).to_str().unwrap().to_string();
        git(None, &["init", "-q", "--bare", "-b", "main", &bare]).unwrap();
        bare
    }

    /// Somebody else pushes files there.
    #[cfg(unix)]
    fn pushed(f: &Fixture, bare: &str, files: &[(&str, &str)]) {
        let other = f.root.join("other").to_str().unwrap().to_string();
        let _ = fs::remove_dir_all(&other);
        git(None, &["clone", "-q", bare, &other]).unwrap();
        for (file, text) in files {
            let file = Path::new(&other).join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        git(Some(&other), &["add", "-A", "-f"]).unwrap();
        git(Some(&other), &["commit", "-q", "-m", "theirs"]).unwrap();
        git(Some(&other), &["push", "-q", "origin", "HEAD:main"]).unwrap();
    }

    pub fn merging(name: &str) -> Act {
        Act::Merge { name: name.into(), how: work::Join::Plain, message: String::new() }
    }

    pub fn commit_file(repo: &str, file: &str, text: &str) {
        fs::write(Path::new(repo).join(file), text).unwrap();
        git(Some(repo), &["add", "-f", file]).unwrap();
        git(Some(repo), &["commit", "-q", "-m", file]).unwrap();
    }

    pub fn read(repo: &str, file: &str) -> String {
        fs::read_to_string(Path::new(repo).join(file)).unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn the_first_push_sets_the_remote_and_a_failed_one_does_not() {
        let f = fixture("publish");
        let id = f.store.save_account(account("work")).unwrap();
        let shop = plain(&f, &["index.html"]);
        f.store.begin(&shop, &id, true).unwrap();
        let push = |link: &str| f.store.publish(&shop, link, false);
        for (link, says, error) in [
            ("https://gitlab.com/ann/shop", "return 1", "[host] This repo is on gitlab.com, but work is a github.com account."),
            ("shop", "return 1", "That isn't the link of a repo. It looks like github.com/name/repo."),
            ("github.com/ann/a b", "return 1", "That isn't the link of a repo. It looks like github.com/name/repo."),
            ("github.com/ann/shop", "echo 'ERROR: Repository not found.' >&2; return 1", "[access] work can't push to ann/shop. Make that repo on github.com first, signed in as work."),
            ("github.com/ann/shop", "echo 'git@github.com: Permission denied (publickey).' >&2; return 255", "[key] github.com doesn't know this key yet. Add the public key to your account, then check again."),
            ("github.com/ann/shop", "echo 'ssh: connect to host github.com port 22: Operation timed out' >&2; return 255", "[network] Can't reach github.com. Check your connection, then try again."),
        ] {
            host(&f, says);
            assert_eq!(push(link).unwrap_err(), error);
            assert_eq!(git(Some(&shop), &["remote"]).unwrap(), "", "{link}");
        }
        host(&f, "");
        let bare = hosted(&f, "ann/shop");
        push(" https://github.com/ann/shop.git?tab=readme ").unwrap();
        assert_eq!(git(Some(&shop), &["remote", "get-url", "origin"]).unwrap().trim(), "git@github.com:ann/shop.git");
        assert_eq!(git(Some(&bare), &["rev-parse", "main"]).unwrap(), git(Some(&shop), &["rev-parse", "@{upstream}"]).unwrap());
        assert_eq!(push("github.com/ann/shop").unwrap_err(), "This repo already has a remote.");

        // Something is there already, on a branch with another name too.
        git(Some(&shop), &["remote", "remove", "origin"]).unwrap();
        git(Some(&shop), &["branch", "-m", "master"]).unwrap();
        assert!(push("github.com/ann/shop").unwrap_err().starts_with("[taken] ann/shop already has files in it."));
        assert_eq!(git(Some(&bare), &["branch", "--list", "master"]).unwrap(), "");
    }

    #[cfg(unix)]
    #[test]
    fn the_first_commit_can_come_with_the_first_push() {
        let f = fixture("publish commit");
        let id = f.store.save_account(account("work")).unwrap();
        let shop = plain(&f, &["index.html", ".env"]);
        f.store.begin(&shop, &id, false).unwrap();
        git(Some(&shop), &["add", "-f", ".env", "index.html"]).unwrap(); // by accident
        let first = f.store.first(&shop).unwrap().unwrap();
        assert_eq!((first.files, first.left), (2, vec![".env".to_string()]));
        host(&f, "");
        assert!(f.store.publish(&shop, "github.com/ann/shop", true).unwrap_err().starts_with("[access]"));
        assert_eq!(git(Some(&shop), &["diff", "--cached", "--name-only"]).unwrap(), ".env\nindex.html\n", "nothing changed yet");

        let bare = hosted(&f, "ann/shop");
        f.store.publish(&shop, "github.com/ann/shop", true).unwrap();
        assert_eq!(tracked(&bare), [".gitignore", "index.html"]);
        assert!(f.store.first(&shop).unwrap().is_none());
    }

    #[cfg(unix)]
    #[test]
    fn pushing_and_getting_follow_the_branch() {
        let f = fixture("sync");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        host(&f, "");
        let bare = hosted(&f, "acme/api");
        let ways = || {
            let repo = f.store.snapshot().unwrap().repos.remove(0);
            (repo.ahead, repo.behind, repo.problem)
        };
        assert_eq!(ways(), (0, 0, None));
        assert!(f.store.push(&f.repo, None).unwrap_err().starts_with("There's nothing to push yet."));
        commit_file(&f.repo, "a", "1\n");
        commit_file(&f.repo, "b", "1\n");
        assert_eq!(ways(), (2, 0, None));
        f.store.push(&f.repo, None).unwrap();
        assert_eq!(ways(), (0, 0, None));

        // Someone else was faster.
        pushed(&f, &bare, &[("a", "theirs\n")]);
        commit_file(&f.repo, "b", "2\n");
        assert_eq!(ways(), (1, 0, None));
        assert!(f.store.push(&f.repo, None).unwrap_err().starts_with("[behind]"));
        assert_eq!(ways(), (1, 1, None));
        fs::write(Path::new(&f.repo).join("a"), "not in a commit\n").unwrap();
        assert!(f.store.pull(&f.repo, false).unwrap_err().starts_with("[dirty] a would be written over"));
        assert_eq!(read(&f.repo, "a"), "not in a commit\n");
        git(Some(&f.repo), &["checkout", "-q", "--", "a"]).unwrap();
        assert_eq!(f.store.pull(&f.repo, false), Ok(Some(1)));
        assert_eq!((read(&f.repo, "a"), read(&f.repo, "b"), ways()), ("theirs\n".into(), "2\n".into(), (2, 0, None)));
        assert_eq!(git(Some(&f.repo), &["log", "-1", "--format=%ae"]).unwrap().trim(), "work@example.com", "the merge is yours");
        f.store.push(&f.repo, None).unwrap();

        // The same lines on both sides: nothing changes, with merging and with rebasing.
        pushed(&f, &bare, &[("a", "again\n")]);
        commit_file(&f.repo, "a", "mine\n");
        let before = git(Some(&f.repo), &["rev-parse", "HEAD"]).unwrap();
        for rebase in ["false", "true"] {
            git(Some(&f.repo), &["config", "pull.rebase", rebase]).unwrap();
            assert!(f.store.pull(&f.repo, false).unwrap_err().starts_with("[clash] You and someone else changed the same lines in a."));
            assert_eq!((git(Some(&f.repo), &["rev-parse", "HEAD"]).unwrap(), read(&f.repo, "a")), (before.clone(), "mine\n".into()));
            assert_eq!(git(Some(&f.repo), &["status", "--porcelain"]).unwrap(), "");
        }
        // Yours halfway isn't thrown away.
        let _ = git(Some(&f.repo), &["merge", "-q", "origin/main"]);
        assert!(f.store.pull(&f.repo, false).unwrap_err().starts_with("[halfway] A merge"));
        assert!(Path::new(&f.repo).join(".git/MERGE_HEAD").exists());
        git(Some(&f.repo), &["merge", "--abort"]).unwrap();

        // A branch that started from another one gets its own place there.
        git(Some(&f.repo), &["checkout", "-q", "-b", "side", "origin/main"]).unwrap();
        commit_file(&f.repo, "c", "1\n");
        assert_eq!(ways(), (1, 0, None));
        let main = git(Some(&bare), &["rev-parse", "main"]).unwrap();
        f.store.push(&f.repo, None).unwrap();
        assert_eq!(git(Some(&bare), &["rev-parse", "main"]).unwrap(), main);
        assert_eq!(git(Some(&bare), &["rev-parse", "side"]).unwrap(), git(Some(&f.repo), &["rev-parse", "HEAD"]).unwrap());
        git(Some(&f.repo), &["checkout", "-q", "--detach"]).unwrap();
        assert_eq!(ways(), (0, 0, None));
    }

    #[cfg(unix)]
    #[test]
    fn a_force_push_only_replaces_what_you_saw() {
        let f = fixture("force");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        host(&f, "");
        let bare = hosted(&f, "acme/api");
        commit_file(&f.repo, "a", "1\n");
        assert!(f.store.forced(&f.repo).unwrap_err().contains("isn't on the host yet"));
        commit_file(&f.repo, "b", "1\n");
        commit_file(&f.repo, "c", "1\n");
        f.store.push(&f.repo, None).unwrap();
        pushed(&f, &bare, &[("d", "theirs\n")]);
        let there = || git(Some(&bare), &["rev-parse", "main"]).unwrap().trim().to_string();

        // b says something else now, c only has another parent.
        let steps = |repo: &str| -> Vec<_> { work::drafts(repo).unwrap().iter().rev().map(|d| work::Step { id: d.id.clone(), how: work::Fate::Keep, message: (d.subject == "b").then(|| "better".into()) }).collect() };
        let deed = Act::Rewrite { steps: steps(&f.repo) };
        assert!(f.store.act(&f.repo, deed.clone()).unwrap_err().starts_with("[pushed] Commits that are already on the host would change (2)."));
        f.store.act(&f.repo, Act::Anyway { deed: Box::new(deed) }).unwrap();
        let plan = f.store.forced(&f.repo).unwrap();
        assert_eq!((plan.branch.as_str(), plan.main, plan.coming, &plan.there), ("main", true, 2, &there()));
        assert_eq!(plan.leaving.iter().map(|c| (&*c.subject, c.again)).collect::<Vec<_>>(), [("theirs", false), ("c", true), ("b", true)]);

        // Someone pushes while you read that.
        pushed(&f, &bare, &[("e", "theirs\n")]);
        let now = there();
        assert!(f.store.replace(&f.repo, &plan.there, None).unwrap_err().starts_with("[moved] Someone pushed to github.com"));
        assert_eq!(there(), now);
        let plan = f.store.forced(&f.repo).unwrap();
        assert_eq!(plan.leaving.len(), 4);
        f.store.replace(&f.repo, &plan.there, None).unwrap();
        let head = git(Some(&f.repo), &["rev-parse", "HEAD"]).unwrap().trim().to_string();
        assert_eq!(there(), head);
        // And back, but only while nobody pushed after it.
        f.store.replace(&f.repo, &head, Some(&plan.there)).unwrap();
        assert_eq!(there(), plan.there);
        assert_eq!(git(Some(&f.repo), &["rev-parse", "HEAD"]).unwrap().trim(), head, "yours stays");
        f.store.replace(&f.repo, &plan.there, None).unwrap();
        pushed(&f, &bare, &[("f", "theirs\n")]);
        assert!(f.store.replace(&f.repo, &head, Some(&plan.there)).unwrap_err().starts_with("[moved]"));
        let plan = f.store.forced(&f.repo).unwrap();
        f.store.replace(&f.repo, &plan.there, None).unwrap();
        assert_eq!(f.store.snapshot().unwrap().repos.remove(0).behind, 0);
        assert_eq!(f.store.forced(&f.repo).unwrap().leaving, []);
    }

    #[cfg(unix)]
    #[test]
    fn a_refused_push_says_what_to_do() {
        let f = fixture("refused");
        let work = f.store.save_account(account("work")).unwrap();
        let home = f.store.save_account(account("home")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&work)).unwrap();
        host(&f, "");
        let bare = hosted(&f, "acme/api");
        commit_file(&f.repo, "a", "1");
        let hook = |says: &str| {
            use std::os::unix::fs::PermissionsExt;
            let file = Path::new(&bare).join("hooks/pre-receive");
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, format!("#!/bin/sh\necho '{says}'\nexit 1\n")).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
        };
        hook("error: GH007: Your push would publish a private email address.");
        assert!(f.store.push(&f.repo, None).unwrap_err().starts_with("[private] github.com keeps your email private"));
        hook("error: GH006: Protected branch update failed for refs/heads/main.");
        assert_eq!(
            f.store.push(&f.repo, None).unwrap_err(),
            "[protected] github.com has rules for this branch and refused the push:\nGH006: Protected branch update failed for refs/heads/main."
        );
        fs::remove_file(Path::new(&bare).join("hooks/pre-receive")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&home)).unwrap();
        assert!(f.store.push(&f.repo, None).unwrap_err().starts_with("[wrong]"));
        f.store.fix(&f.repo).unwrap();
        f.store.push(&f.repo, None).unwrap();

        // Only the account that may push is offered for it.
        let key = f.store.account(&work).unwrap().key;
        host(&f, "");
        assert_eq!(f.store.able("github.com/acme/api", false).unwrap(), [work.clone(), home.clone()]);
        assert_eq!(f.store.able("github.com/acme/none", true).unwrap(), Vec::<String>::new());
        assert!(key.ends_with("pushas_work"));
        host(&f, r#"case "$last" in git-receive*) echo 'ERROR: Permission to acme/api.git denied to ann.' >&2; return 1;; esac"#);
        assert_eq!(f.store.able("https://github.com/acme/api", true).unwrap(), Vec::<String>::new());
        assert_eq!(f.store.able("github.com/acme/api", false).unwrap().len(), 2);
        commit_file(&f.repo, "a", "2");
        assert!(f.store.push(&f.repo, None).unwrap_err().starts_with("[access] home can't push to this repo."));
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_joins_a_repo_with_files_and_keeps_its_own() {
        let f = fixture("join files");
        let id = f.store.save_account(account("work")).unwrap();
        host(&f, "");
        let bare = hosted(&f, "ann/shop");
        let shop = plain(&f, &["index.html", "mine.txt", ".env", "node_modules/x.js"]);
        let link = "https://github.com/ann/shop";
        let as_it_was = || {
            let mut left: Vec<_> = fs::read_dir(&shop).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            left.sort();
            assert_eq!(left, [".env", "index.html", "mine.txt", "node_modules"]);
            assert!(f.store.read().unwrap().repos.iter().all(|r| *r != shop));
        };
        assert!(f.store.join(&shop, &id, link).unwrap_err().starts_with("[empty] ann/shop is still empty"));
        as_it_was();
        assert!(f.store.join(&shop, &id, "github.com/ann/none").unwrap_err().starts_with("[access] work can't see ann/none"));
        as_it_was();
        assert!(f.store.join(&shop, "gone", link).is_err());

        pushed(&f, &bare, &[("index.html", "theirs\n"), ("src/a b.js", "new\n"), (".gitignore", "*.log\n")]);
        let joined = f.store.join(&shop, &id, link).unwrap();
        assert_eq!((joined.how, joined.came, joined.both, joined.ahead), ("files", 2, vec!["index.html".into()], 0));
        assert_eq!(joined.left, [".env", "node_modules"]);
        assert_eq!((read(&shop, "index.html"), read(&shop, "src/a b.js")), ("x\n".into(), "new\n".into()));
        assert_eq!(git(Some(&shop), &["status", "--porcelain"]).unwrap(), " M .gitignore\n M index.html\n?? mine.txt\n");
        assert!(read(&shop, ".gitignore").starts_with("*.log\n\n# Passwords"));
        let repo = repo(&f, "my shop");
        assert_eq!((repo.account, repo.problem, repo.ahead), (Some(id), None, 0));
        assert_eq!(git(Some(&shop), &["rev-parse", "@{upstream}"]).unwrap(), git(Some(&bare), &["rev-parse", "main"]).unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn a_repo_joins_one_with_commits() {
        let f = fixture("join commits");
        let id = f.store.save_account(account("work")).unwrap();
        host(&f, "");
        let link = "github.com/ann/shop";
        let shop = plain(&f, &["index.html", "README.md"]);
        f.store.begin(&shop, &id, true).unwrap();
        git(Some(&shop), &["branch", "-m", "master"]).unwrap();

        // Two projects that never met: someone ticked "Add a README".
        let bare = hosted(&f, "ann/shop");
        pushed(&f, &bare, &[("README.md", "# shop\n"), ("LICENSE", "MIT\n")]);
        fs::write(Path::new(&shop).join("LICENSE"), "own").unwrap();
        assert!(f.store.join(&shop, &id, link).unwrap_err().starts_with("[dirty] LICENSE would be written over"));
        assert_eq!((git(Some(&shop), &["remote"]).unwrap().as_str(), read(&shop, "LICENSE").as_str()), ("", "own"));
        fs::remove_file(Path::new(&shop).join("LICENSE")).unwrap();
        let joined = f.store.join(&shop, &id, link).unwrap();
        assert_eq!((joined.how, joined.came, joined.both, joined.ahead), ("mixed", 1, vec!["README.md".into()], 2));
        assert_eq!((read(&shop, "README.md"), read(&shop, "LICENSE")), ("x\n".into(), "MIT\n".into()));
        assert_eq!(git(Some(&shop), &["branch", "--show-current"]).unwrap().trim(), "main");
        assert_eq!(git(Some(&bare), &["rev-list", "--count", "main"]).unwrap().trim(), "1", "it pushes nothing");
        f.store.push(&shop, None).unwrap();
        assert_eq!(git(Some(&bare), &["log", "-1", "--format=%s", "main"]).unwrap().trim(), "Join with ann/shop");

        let again = || {
            git(Some(&shop), &["remote", "remove", "origin"]).unwrap();
            let joined = f.store.join(&shop, &id, link).unwrap();
            (joined.how, joined.came, joined.both, joined.ahead)
        };
        assert_eq!(again(), ("same", 0, vec![], 0));
        pushed(&f, &bare, &[("new", "1\n")]);
        assert_eq!(again(), ("newer", 1, vec![], 0));
        pushed(&f, &bare, &[("new", "2\n")]);
        commit_file(&shop, "index.html", "mine\n");
        assert_eq!(again(), ("merged", 1, vec![], 2));
        pushed(&f, &bare, &[("index.html", "theirs\n"), ("new", "3\n")]);
        commit_file(&shop, "index.html", "mine again\n");
        assert_eq!(again(), ("apart", 1, vec!["index.html".into()], 3));
        assert_eq!((read(&shop, "index.html"), git(Some(&shop), &["status", "--porcelain"]).unwrap()), ("mine again\n".into(), String::new()));
        assert_eq!((repo(&f, "my shop").ahead, repo(&f, "my shop").behind), (3, 1));
    }

    #[cfg(unix)]
    #[test]
    fn a_clone_uses_the_account_and_leaves_nothing_when_it_fails() {
        let f = fixture("clone");
        let id = f.store.save_account(account("work")).unwrap();
        host(&f, "");
        let bare = hosted(&f, "ann/shop");
        pushed(&f, &bare, &[("a", "1\n"), ("big", &"x\n".repeat(50_000))]);
        let to = f.root.join("code").join("it's a shop").to_str().unwrap().to_string();
        let seen = std::cell::RefCell::new(vec![]);
        let clone = |link: &str, to: &str| f.store.clone_repo(link, &id, to, Much::All, |at| seen.borrow_mut().push(at));
        assert!(clone("github.com/ann/none", &to).unwrap_err().starts_with("[access] work can't see ann/none"));
        assert!(!Path::new(&to).exists());
        fs::create_dir(&to).unwrap();
        assert!(clone("github.com/ann/none", &to).is_err());
        assert!(Path::new(&to).is_dir(), "it was there before");

        assert_eq!(clone("github.com/ann/shop", &to), Ok(true));
        assert_eq!(seen.borrow().iter().filter(|at| !at.unpacking).next_back().unwrap().share, 100);
        let repo = repo(&f, "it's a shop");
        assert_eq!((repo.account.as_ref(), repo.problem, repo.remote.as_deref()), (Some(&id), None, Some("github.com/ann/shop")));
        assert_eq!((read(&to, "a"), git(Some(&to), &["config", "user.email"]).unwrap().trim()), ("1\n".into(), "work@example.com"));

        assert_eq!(clone("github.com/ann/shop", &to).unwrap_err(), "[there] There is a repo named it's a shop in that folder already.");
        let full = plain(&f, &["index.html"]);
        assert_eq!(clone("github.com/ann/shop", &full).unwrap_err(), "[exists] There is a folder named my shop already, with files in it.");
        assert_eq!(read(&full, "index.html"), "x\n");
        assert!(clone("github.com/ann/shop", f.root.join("no").join("x").to_str().unwrap()).unwrap_err().starts_with("There's no folder"));

        // Stopped halfway.
        host(&f, "sleep 20");
        let gone = f.root.join("code").join("gone").to_str().unwrap().to_string();
        let start = Instant::now();
        let done = thread::scope(|scope| {
            scope.spawn(|| {
                while f.store.cloning.lock().unwrap().is_idle() {
                    thread::sleep(Duration::from_millis(5));
                }
                thread::sleep(Duration::from_millis(100));
                f.store.stop_clone();
            });
            clone("github.com/ann/shop", &gone)
        });
        assert_eq!(done.unwrap_err(), "[stopped] Stopped.");
        assert!(!Path::new(&gone).exists() && start.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn reads_how_far_a_clone_is() {
        let at = |share, size: &str, unpacking| Some(Progress { share, size: size.into(), unpacking });
        assert_eq!(sync::progress("Receiving objects:  45% (450/1000), 12.30 MiB | 2.10 MiB/s"), at(45, "12.30 MB", false));
        assert_eq!(sync::progress("Receiving objects:   3% (3/100)"), at(3, "", false));
        assert_eq!(sync::progress("Receiving objects: 100% (9/9), 812 bytes | 812.00 KiB/s, done."), at(100, "812 B", false));
        assert_eq!(sync::progress("Updating files:  88% (88/100)"), at(88, "", true));
        for line in ["remote: Counting objects: 100% (9/9), done.", "Resolving deltas: 100% (1/1)", "fatal: x: 5% y", "Cloning into 'x'..."] {
            assert_eq!(sync::progress(line), None, "{line}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn goes_through_the_other_port_when_the_network_closes_one() {
        let f = fixture("door");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        hosted_door(&f);
        commit_file(&f.repo, "a", "1");
        f.store.push(&f.repo, None).unwrap();
        assert!(f.store.account(&id).unwrap().door);
        let repo = repo(&f, "api");
        assert_eq!((repo.remote.as_deref(), repo.problem, repo.ahead), (Some("github.com/acme/api"), None, 0));
        assert!(f.store.check_account(&id).unwrap().ends_with("knows this key as ann."), "it stays with what works");
        f.store.save_account(f.store.account(&id).unwrap()).unwrap();
        assert!(f.store.account(&id).unwrap().door);

        let home = f.store.save_account(account("home")).unwrap();
        assert!(f.store.check_account(&home).unwrap().ends_with("so PushAs goes through port 443."));
        let git_lab = f.store.save_account(Account { host: "git.acme.example".into(), ..account("lab") }).unwrap();
        assert!(f.store.check_account(&git_lab).unwrap_err().starts_with("[network]"));
    }

    #[cfg(unix)]
    #[test]
    fn a_network_that_was_not_up_yet_has_not_closed_a_port() {
        let f = fixture("woke up");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        // The first one to knock comes too early, as when a Mac wakes for a moment and it is time to fetch.
        let up = f.root.join("up");
        let mark = up.to_str().unwrap().replace('\'', r"'\''");
        host(&f, &format!("[ -e '{mark}' ] || {{ touch '{mark}'; echo 'ssh: connect to host github.com port 22: Operation timed out' >&2; return 255; }}"));
        hosted(&f, "acme/api");
        commit_file(&f.repo, "a", "1");
        f.store.push(&f.repo, None).unwrap();
        assert!(up.exists() && !f.store.account(&id).unwrap().door, "it tries port 22 again before it says so");

        fs::remove_file(&up).unwrap();
        assert!(f.store.check_account(&id).unwrap().ends_with("knows this key as ann."));
        assert!(up.exists() && !f.store.account(&id).unwrap().door);
    }

    #[cfg(unix)]
    #[test]
    fn a_check_goes_back_to_the_usual_port_once_it_is_open() {
        let f = fixture("door opens");
        let id = f.store.save_account(account("work")).unwrap();
        hosted_door(&f);
        f.store.check_account(&id).unwrap();
        host(&f, "echo 'ssh: connect to host github.com: Network is unreachable' >&2; return 255");
        assert!(f.store.check_account(&id).unwrap_err().starts_with("[network]"));
        assert!(f.store.account(&id).unwrap().door, "without a network it learns nothing");
        host(&f, "");
        assert!(f.store.check_account(&id).unwrap().ends_with("knows this key as ann."));
        let own = f.store.account(&id).unwrap();
        assert!(!own.door && !fs::read_to_string(f.store.include_file(&id)).unwrap().contains(":443/"));
    }

    #[cfg(unix)]
    fn hosted_door(f: &Fixture) {
        host(f, r#"case "$*" in *443*) ;; *) echo 'ssh: connect to host github.com port 22: Operation timed out' >&2; return 255;; esac"#);
        hosted(f, "acme/api");
    }

    #[cfg(unix)]
    #[test]
    fn hosts_that_let_every_key_in_dont_count_as_connected() {
        let f = fixture("everyone");
        let save = |label: &str, host: &str, user: &str| f.store.save_account(Account { host: host.into(), user: user.into(), ..account(label) }).unwrap();
        let state = |id: &str| f.store.account(id).map(|a| (a.username, a.open)).unwrap();
        let (face, azure, pad) = (save("face", "huggingface.co", ""), save("azure", "dev.azure.com", ""), save("pad", "git.launchpad.net", ""));
        let key = |id: &str| public_key(&f.store.account(id).unwrap().key).unwrap();
        assert!(key(&azure).starts_with("ssh-rsa ") && key(&face).starts_with("ssh-ed25519 "), "the kind the host takes");
        let wrong = f.store.save_account(Account { host: "dev.azure.com".into(), key: f.store.account(&face).unwrap().key, ..account("no") });
        assert!(wrong.unwrap_err().contains("only takes RSA keys"));

        host(&f, "echo 'Hi anonymous, welcome to Hugging Face.'; return 0");
        assert!(f.store.check_account(&face).unwrap_err().starts_with("[key]"));
        assert_eq!(state(&face), (None, false));
        host(&f, "echo 'Hi ann, welcome to Hugging Face.'; return 0");
        assert!(f.store.check_account(&face).unwrap().ends_with("knows this key as ann."));
        assert_eq!(state(&face), (Some("ann".into()), true));

        let says = "case \"$last\" in git-*) echo 'remote: Public key authentication failed.' >&2; return 128;; esac; echo 'Authenticated to ssh.dev.azure.com' >&2; return 255";
        host(&f, says);
        assert!(f.store.check_account(&azure).unwrap().contains("only looks at the key when you open a repo"));
        git(Some(&f.repo), &["remote", "set-url", "origin", "git@ssh.dev.azure.com:v3/acme/shop/api"]).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&azure)).unwrap();
        assert_eq!(repo(&f, "api").remote.as_deref(), Some("dev.azure.com/acme/shop/api"));
        assert!(f.store.check_account(&azure).unwrap_err().starts_with("[key]"), "a repo tells");
        assert_eq!(state(&azure), (None, false));

        host(&f, "echo 'No such Launchpad account: git' >&2; echo 'Permission denied (publickey).' >&2; return 255");
        assert!(f.store.check_account(&pad).unwrap_err().starts_with("[user] git.launchpad.net wants to know who you are."));
    }

    #[cfg(unix)]
    #[test]
    fn a_server_with_its_own_user_and_port_gets_every_kind_of_link() {
        let f = fixture("port");
        let own = |user: &str, port| Account { host: "code.acme.example".into(), user: user.into(), port, ..account("work") };
        for bad in ["-oProxyCommand=x", "a b", "a@b"] {
            assert!(f.store.save_account(own(bad, None)).is_err(), "{bad}");
        }
        let id = f.store.save_account(own("git", Some(22))).unwrap();
        let saved = f.store.account(&id).unwrap();
        assert_eq!((saved.user.as_str(), saved.port), ("", None), "what every host has isn't kept");
        f.store.save_account(Account { id: id.clone(), key: saved.key, ..own("", Some(7999)) }).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        for url in ["https://code.acme.example/scm/SHOP/api.git", "https://code.acme.example/SHOP/api.git", "git@code.acme.example:SHOP/api.git", "ssh://git@code.acme.example/SHOP/api.git", "ssh://git@code.acme.example:7999/SHOP/api.git"] {
            git(Some(&f.repo), &["remote", "set-url", "origin", url]).unwrap();
            assert_eq!(git(Some(&f.repo), &["remote", "get-url", "--push", "origin"]).unwrap().trim(), "ssh://git@code.acme.example:7999/SHOP/api.git", "{url}");
            assert_eq!(repo(&f, "api").problem, None, "{url}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_locked_key_isnt_an_unknown_one() {
        let f = fixture("locked");
        let key = f.root.join("locked").to_str().unwrap().to_string();
        output(command("ssh-keygen").args(["-q", "-t", "ed25519", "-N", "a secret", "-f", &key])).unwrap();
        let locked = f.store.save_account(Account { key, ..account("work") }).unwrap();
        let open = f.store.save_account(account("home")).unwrap();
        host(&f, "echo 'git@github.com: Permission denied (publickey).' >&2; return 255");
        assert!(f.store.check_account(&locked).unwrap_err().starts_with("[passphrase] The key of work has a passphrase"));
        assert!(f.store.check_account(&open).unwrap_err().starts_with("[key] github.com doesn't know this key yet."));
    }

    #[test]
    fn what_is_in_the_way_of_an_account_can_be_taken_away() {
        let f = fixture("mend");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        let run = |args: &[&str]| git(Some(&f.repo), args).unwrap();
        for (key, value) in [("user.name", "x"), ("user.email", "x@old.example"), ("core.sshCommand", "ssh -i old"), ("core.editor", "vim")] {
            run(&["config", key, value]);
        }
        let api = repo(&f, "api");
        assert_eq!((api.remedy, api.own.len()), (Some("own"), 3));
        f.store.clear_own(&f.repo).unwrap();
        assert_eq!(repo(&f, "api").problem, None);
        assert_eq!((email(&f).as_str(), run(&["config", "core.editor"]).trim()), ("work@example.com", "vim"));

        run(&["remote", "set-url", "origin", "https://ann:token@www.github.com/acme/api.git"]);
        run(&["remote", "set-url", "--push", "origin", "http://github.com/acme/api"]);
        run(&["remote", "add", "lab", "https://ann@gitlab.com/acme/api"]);
        assert_eq!(repo(&f, "api").remedy, Some("ssh"));
        f.store.use_ssh(&f.repo).unwrap();
        assert_eq!(repo(&f, "api").problem, None);
        assert_eq!(run(&["remote", "-v"]).matches("git@github.com:acme/api.git").count(), 2);
        assert!(run(&["remote", "get-url", "lab"]).contains("ann@gitlab.com"));
    }

    #[test]
    fn a_folder_of_another_user_can_be_trusted() {
        let _alone = GLOBAL.write().unwrap_or_else(|e| e.into_inner());
        let f = fixture_alone("trust");
        let config = std::env::var("GIT_CONFIG_GLOBAL").unwrap();
        let before = fs::read_to_string(&config).unwrap();
        std::env::set_var("GIT_TEST_ASSUME_DIFFERENT_OWNER", "1");
        let api = repo(&f, "api");
        let trusted = f.store.trust(&f.repo);
        let after = repo(&f, "api");
        std::env::remove_var("GIT_TEST_ASSUME_DIFFERENT_OWNER");
        fs::write(&config, before).unwrap();
        assert_eq!((api.remedy, trusted), (Some("trust"), Ok(())));
        assert_eq!((after.remedy, after.problem), (None, None));
    }

    #[cfg(unix)]
    #[test]
    fn a_clone_can_leave_some_of_it_out() {
        let f = fixture("less");
        let id = f.store.save_account(account("work")).unwrap();
        host(&f, "");
        let bare = hosted(&f, "acme/api");
        git(Some(&bare), &["config", "uploadpack.allowFilter", "true"]).unwrap();
        for n in ["1\n", "2\n", "3\n"] {
            pushed(&f, &bare, &[("a", n), ("web/one/x", n), ("web/two/x", n), ("server/x", n)]);
        }
        git(Some(&bare), &["branch", "side", "main~1"]).unwrap();
        let seen = std::cell::RefCell::new(vec![]);
        let clone = |name: &str, much| {
            let to = f.root.join("code").join(name).to_str().unwrap().to_string();
            assert_eq!(f.store.clone_repo("github.com/acme/api", &id, &to, much, |at| seen.borrow_mut().push((at.unpacking, at.share))), Ok(true)); // a slow computer counts the files too
            to
        };
        let count = |to: &str| git(Some(to), &["rev-list", "--count", "HEAD"]).unwrap().trim().to_string();

        let lean = clone("lean", Much::Lean);
        assert!(seen.borrow().is_sorted(), "{seen:?}");
        let missing = git(Some(&lean), &["rev-list", "--objects", "--all", "--missing=print"]).unwrap().lines().filter(|line| line.starts_with('?')).count();
        assert_eq!((count(&lean).as_str(), read(&lean, "a"), missing), ("3", "3\n".into(), 2));
        assert!(!f.store.refs(&lean).unwrap().short);

        let new = clone("new", Much::New);
        let refs = f.store.refs(&new).unwrap();
        assert_eq!((count(&new).as_str(), refs.short, refs.remotes[0].branches.len()), ("1", true, 2));
        assert!(f.store.act(&new, Act::Merge { name: "refs/remotes/origin/side".into(), how: work::Join::Plain, message: String::new() }).unwrap_err().starts_with("[shallow]"));
        f.store.unshallow(&new).unwrap();
        assert_eq!((count(&new).as_str(), f.store.refs(&new).unwrap().short), ("3", false));

        // Only some folders. What git ignores in the others stays, and so does what you changed.
        let act = |folders: Option<&[&str]>| f.store.act(&new, Act::Only { folders: folders.map(|all| all.iter().map(|f| f.to_string()).collect()) });
        let has = |file: &str| Path::new(&new).join(file).exists();
        fs::write(Path::new(&new).join("server/.env"), "secret").unwrap();
        fs::create_dir_all(Path::new(&new).join("web/two/.env.d/x")).unwrap();
        fs::write(Path::new(&new).join("web/two/.env.d/x/y"), "secret").unwrap();
        fs::write(Path::new(&new).join(".git/info/exclude"), ".env*\n").unwrap();
        assert_eq!(f.store.refs(&new).unwrap().only, None);
        let done = act(Some(&["web/one"])).unwrap();
        assert_eq!((has("a"), has("web/one/x"), has("web/two/x"), has("server/x"), has("server/.env")), (true, true, false, false, true));
        assert!(has("web/two/.env.d/x/y") && !has(".git/pushas-aside"));
        assert_eq!(f.store.refs(&new).unwrap().only, Some(vec!["web/one".to_string()]));
        assert!(f.store.work(&new).unwrap().changed.is_empty());
        fs::write(Path::new(&new).join("web/one/x"), "mine\n").unwrap();
        let next = act(Some(&["server"])).unwrap();
        assert_eq!((read(&new, "web/one/x"), has("server/x")), ("mine\n".into(), true));
        f.store.act(&new, next.undo.unwrap()).unwrap();
        assert_eq!(f.store.refs(&new).unwrap().only, Some(vec!["web/one".to_string()]));
        f.store.act(&new, done.undo.unwrap()).unwrap();
        assert_eq!((f.store.refs(&new).unwrap().only, has("web/two/x"), read(&new, "web/one/x")), (None, true, "mine\n".into()));
        assert!(act(Some(&[])).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn older_commits_come_when_a_fix_needs_them() {
        let f = fixture("shallow");
        let id = f.store.save_account(account("work")).unwrap();
        host(&f, "");
        let bare = hosted(&f, "acme/api");
        for n in ["1", "2", "3"] {
            pushed(&f, &bare, &[("a", n)]);
        }
        let to = f.root.join("code").join("short").to_str().unwrap().to_string();
        git(None, &["clone", "-q", "--depth", "1", &format!("file://{bare}"), &to]).unwrap();
        git(Some(&to), &["remote", "set-url", "origin", "git@github.com:acme/api.git"]).unwrap();
        git(Some(&to), &["update-ref", "-d", "refs/remotes/origin/main"]).unwrap();
        f.store.add_repos(vec![to.clone()]).unwrap();
        f.store.assign(&[to.clone()], Some(&id)).unwrap();
        assert!(f.store.fix(&to).unwrap_err().starts_with("[shallow]"));
        f.store.unshallow(&to).unwrap();
        assert_eq!(git(Some(&to), &["rev-list", "--count", "HEAD"]).unwrap().trim(), "3");
        assert_eq!(f.store.fix(&to), Ok(0), "they are on the remote");
    }

    #[test]
    fn a_home_folder_with_git_is_no_project() {
        let f = fixture("home repo");
        let id = f.store.save_account(account("work")).unwrap();
        git(f.root.to_str(), &["init", "-q"]).unwrap();
        let shop = plain(&f, &["index.html"]);
        assert!(f.store.browse(&[shop.clone()]).unwrap().start);
        f.store.begin(&shop, &id, true).unwrap();
        assert!(Path::new(&shop).join(".git").exists());
    }

    #[test]
    fn commits_with_the_wrong_account_are_not_pushed() {
        let f = fixture("publish wrong");
        let work = f.store.save_account(account("work")).unwrap();
        let home = f.store.save_account(account("home")).unwrap();
        let shop = plain(&f, &["index.html"]);
        f.store.begin(&shop, &work, true).unwrap();
        f.store.assign(&[shop.clone()], Some(&home)).unwrap();
        assert!(f.store.publish(&shop, "github.com/ann/shop", false).unwrap_err().starts_with("[wrong] Some commits here have the wrong account."));
    }

    /// The branches of a repo with the subject of their last commit.
    #[cfg(unix)]
    fn tips(bare: &str) -> String {
        git(Some(bare), &["for-each-ref", "--format=%(refname:short) %(subject)", "refs/heads"]).unwrap().trim().replace('\n', ", ")
    }

    /// A folder with git, a first commit and an account, next to a host.
    #[cfg(unix)]
    fn shop(name: &str, files: &[&str]) -> (Fixture, String, String) {
        let f = fixture(name);
        let id = f.store.save_account(account("work")).unwrap();
        host(&f, "");
        let shop = plain(&f, files);
        f.store.begin(&shop, &id, true).unwrap();
        (f, id, shop)
    }

    #[cfg(unix)]
    #[test]
    fn what_git_ignores_is_never_written_over() {
        let (f, id, shop) = shop("ignored", &["index.html", ".env"]);
        plain(&f, &["logs/a.log"]);
        fs::write(Path::new(&shop).join(".gitignore"), ".env\n*.log\n").unwrap();
        git(Some(&shop), &["commit", "-qam", "ignore"]).unwrap();
        let bare = hosted(&f, "ann/shop");
        let link = "github.com/ann/shop";
        let kept = || (read(&shop, ".env"), read(&shop, "logs/a.log")) == ("x\n".into(), "x\n".into());

        // Two projects that never met.
        pushed(&f, &bare, &[(".env", "theirs\n")]);
        assert!(f.store.join(&shop, &id, link).unwrap_err().starts_with("[ignored] .env would be written over, and git has no copy"));
        assert!(kept() && git(Some(&shop), &["remote"]).unwrap().is_empty());
        git(Some(&bare), &["update-ref", "-d", "refs/heads/main"]).unwrap();

        // Getting commits, with nothing new here, with something new, and with rebasing.
        f.store.publish(&shop, link, false).unwrap();
        pushed(&f, &bare, &[(".env", "theirs\n")]);
        assert!(f.store.pull(&shop, false).unwrap_err().starts_with("[ignored] .env would"));
        commit_file(&shop, "a", "1");
        assert!(f.store.pull(&shop, false).unwrap_err().starts_with("[ignored] .env would"));
        git(Some(&shop), &["config", "pull.rebase", "true"]).unwrap();
        assert!(f.store.pull(&shop, false).unwrap_err().starts_with("[ignored] .env would"));
        git(Some(&shop), &["config", "--unset", "pull.rebase"]).unwrap();
        // A file that takes the place of a folder.
        pushed(&f, &bare, &[("logs", "a file\n")]);
        assert!(f.store.pull(&shop, false).unwrap_err().starts_with("[ignored] .env, logs would"));
        assert!(kept());

        // Out of the way, so it comes in.
        for name in [".env", "logs"] {
            fs::rename(Path::new(&shop).join(name), f.root.join(name)).unwrap();
        }
        assert_eq!(f.store.pull(&shop, false), Ok(Some(2)));
        assert_eq!((read(&shop, ".env"), read(&shop, "logs")), ("theirs\n".into(), "a file\n".into()));

        // Taken out of git here but not on the disk. Others don't touch it, so it stays and nothing is in the way.
        git(Some(&shop), &["rm", "-q", "--cached", ".env"]).unwrap();
        git(Some(&shop), &["commit", "-q", "-m", "without .env"]).unwrap();
        fs::write(Path::new(&shop).join(".env"), "mine\n").unwrap();
        pushed(&f, &bare, &[("b", "1\n")]);
        assert_eq!(f.store.pull(&shop, false), Ok(Some(1)));
        assert_eq!(read(&shop, ".env"), "mine\n");
        // Rebasing would write it for a moment, and then delete it.
        pushed(&f, &bare, &[("b", "2\n")]);
        git(Some(&shop), &["config", "pull.rebase", "true"]).unwrap();
        assert!(f.store.pull(&shop, false).unwrap_err().starts_with("[ignored] .env would"));
        assert_eq!(read(&shop, ".env"), "mine\n");
    }

    #[cfg(unix)]
    #[test]
    fn a_pull_does_what_you_chose_for_the_repo() {
        let (f, _, shop) = shop("pulls", &["index.html"]);
        let bare = hosted(&f, "ann/shop");
        f.store.publish(&shop, "github.com/ann/shop", false).unwrap();
        let act = |act| f.store.act(&shop, act).unwrap();
        let merges = || git(Some(&shop), &["rev-list", "--count", "--merges", "HEAD"]).unwrap().trim().to_string();
        assert!(!f.store.refs(&shop).unwrap().rebases);
        pushed(&f, &bare, &[("one", "1\n")]);
        commit_file(&shop, "mine", "1");
        act(Act::Pulls { rebase: true });
        assert!(f.store.refs(&shop).unwrap().rebases);
        assert_eq!((f.store.pull(&shop, false), &*merges()), (Ok(Some(1)), "0"));
        assert_eq!(git(Some(&shop), &["log", "-1", "--format=%s"]).unwrap().trim(), "mine", "yours is on top");

        // A branch with its own setting follows too.
        git(Some(&shop), &["config", "branch.main.rebase", "true"]).unwrap();
        act(Act::Pulls { rebase: false });
        assert!(!f.store.refs(&shop).unwrap().rebases);
        pushed(&f, &bare, &[("two", "2\n")]);
        assert_eq!((f.store.pull(&shop, false), &*merges()), (Ok(Some(1)), "1"));
    }

    #[cfg(unix)]
    #[test]
    fn submodules_come_with_the_key_of_the_account() {
        let (f, _, shop) = shop("modules", &["index.html"]);
        let bare = hosted(&f, "ann/theme");
        pushed(&f, &bare, &[("a.css", "1\n")]);
        let add = ["-c", "protocol.file.allow=always", "submodule", "add", "-q", &bare, "my theme"];
        git(Some(&shop), &add).unwrap();
        git(Some(&shop), &["config", "-f", ".gitmodules", "submodule.my theme.url", "git@github.com:ann/theme.git"]).unwrap();
        git(Some(&shop), &["submodule", "sync", "-q"]).unwrap();
        git(Some(&shop), &["commit", "-qam", "theme"]).unwrap();
        let state = || f.store.refs(&shop).unwrap().modules.iter().map(|m| (m.path.clone(), m.state)).collect::<Vec<_>>();
        let theme = Path::new(&shop).join("my theme").to_str().unwrap().to_string();
        assert_eq!(state(), [("my theme".into(), "same")]);

        // It isn't there, as after a clone that couldn't get it.
        git(Some(&shop), &["submodule", "deinit", "-q", "-f", "my theme"]).unwrap();
        assert_eq!(state()[0].1, "missing");
        f.store.modules(&shop, Some("my theme")).unwrap();
        assert_eq!((state()[0].1, read(&theme, "a.css")), ("same", "1\n".into()));

        // On a commit of its own that no branch has.
        commit_file(&theme, "b.css", "2");
        assert_eq!(state()[0].1, "other");
        assert!(f.store.modules(&shop, None).unwrap_err().starts_with("No branch has the last commits in my theme"));
        git(Some(&theme), &["branch", "mine"]).unwrap();
        f.store.modules(&shop, None).unwrap();
        assert_eq!((state()[0].1, git(Some(&theme), &["rev-parse", "--verify", "mine"]).is_ok()), ("same", true));

        // The next commit there changes a file that is changed here too.
        pushed(&f, &bare, &[("a.css", "2\n")]);
        git(Some(&theme), &["fetch", "-q", &bare, "main:refs/remotes/origin/main"]).unwrap();
        git(Some(&theme), &["checkout", "-q", "origin/main"]).unwrap();
        git(Some(&shop), &["commit", "-qam", "newer theme"]).unwrap();
        git(Some(&theme), &["checkout", "-q", "HEAD^"]).unwrap();
        fs::write(Path::new(&theme).join("a.css"), "yours\n").unwrap();
        assert_eq!(f.store.modules(&shop, None).unwrap_err(), "my theme has changes that would be written over. Commit or stash them there first.");
        assert_eq!(read(&theme, "a.css"), "yours\n");
    }

    #[test]
    fn a_folder_that_goes_leaves_the_list_too() {
        let f = fixture("tree");
        commit_file(&f.repo, "a", "1");
        let path = f.root.join("code").join("api two").to_str().unwrap().to_string();
        let act = |act| f.store.act(&f.repo, act);
        act(Act::Tree { path: path.clone(), branch: "two".into(), at: Some("HEAD".into()) }).unwrap();
        f.store.add_repos(vec![path.clone()]).unwrap();
        assert_eq!(f.store.work(&path).unwrap().branch, "two");
        act(Act::DropTree { path: path.clone() }).unwrap();
        assert!(!Path::new(&path).exists() && !f.store.snapshot().unwrap().repos.iter().any(|r| r.path == path));
    }

    #[cfg(unix)]
    #[test]
    fn fetching_only_looks_and_says_what_is_new() {
        let (f, _, shop) = shop("fetch", &["index.html"]);
        let bare = hosted(&f, "ann/shop");
        f.store.publish(&shop, "github.com/ann/shop", false).unwrap();
        pushed(&f, &bare, &[("new", "1\n")]);
        // One of another host has another key, so it is left alone.
        git(Some(&shop), &["remote", "add", "deploy", "git@deploy.example.com:shop.git"]).unwrap();
        assert_eq!(repo(&f, &shop).behind, 0);
        assert!(f.store.fetch(&[shop.clone()]).is_empty());
        assert_eq!((repo(&f, &shop).behind, Path::new(&shop).join("new").exists()), (1, false));
        fs::remove_dir_all(&bare).unwrap();
        let wrong = f.store.fetch(&[shop.clone(), f.repo.clone()]);
        assert!(wrong[&shop].starts_with("[access]"), "{wrong:?}");
        assert_eq!(wrong[&f.repo], "Choose an account for this repo first.");
    }

    #[cfg(unix)]
    #[test]
    fn a_branch_that_is_gone_on_the_host_goes_here_too() {
        let (f, _, shop) = shop("prune", &["index.html"]);
        let bare = hosted(&f, "ann/shop");
        f.store.publish(&shop, "github.com/ann/shop", false).unwrap();
        let run = |args: &[&str]| git(Some(&shop), args).unwrap();
        let there = |args: &[&str]| git(Some(&bare), args).unwrap();
        let far = || f.store.refs(&shop).unwrap().remotes[0].branches.iter().map(|b| b.name.clone()).collect::<BTreeSet<_>>();
        let names = |all: &[&str]| all.iter().map(|name| name.to_string()).collect::<BTreeSet<_>>();
        run(&["checkout", "-q", "-b", "done"]);
        commit_file(&shop, "a", "1");
        f.store.push(&shop, None).unwrap();
        run(&["checkout", "-q", "main"]);
        there(&["branch", "ben", "main"]);
        assert!(f.store.fetch(&[shop.clone()]).is_empty());
        assert_eq!(far(), names(&["ben", "done", "main"]));

        // Somebody merged them there and removed them. A new one has the old name as its folder.
        there(&["branch", "-D", "done", "ben"]);
        there(&["branch", "ben/two", "main"]);
        run(&["config", "fetch.prune", "false"]);
        f.store.fetch(&[shop.clone()]);
        assert!(far().contains("done"), "as your git is set");
        run(&["config", "--unset", "fetch.prune"]);
        assert!(f.store.fetch(&[shop.clone()]).is_empty());
        assert_eq!(far(), names(&["ben/two", "main"]));
        let mine = f.store.refs(&shop).unwrap().branches.into_iter().find(|b| b.name == "done").unwrap();
        assert!(mine.gone, "yours stays, and says so");

        // A pull does the same, also when the main branch there has another name now.
        run(&["remote", "set-head", "origin", "main"]);
        there(&["branch", "-D", "ben/two"]);
        assert_eq!(f.store.pull(&shop, false), Ok(Some(0)));
        assert_eq!(far(), names(&["main"]));
        there(&["branch", "-m", "main", "trunk"]);
        assert!(f.store.fetch(&[shop.clone()]).is_empty());
        assert_eq!(far(), names(&["trunk"]));
        assert!(f.store.finished(&shop).is_ok());
        assert_eq!(f.store.pull(&shop, false).unwrap_err(), "The branch this one follows is gone on the host, so there is nothing to pull.");
    }

    #[cfg(unix)]
    #[test]
    fn a_pull_that_clashes_can_be_settled_here() {
        let (f, _, shop) = shop("pull clash", &["index.html"]);
        let bare = hosted(&f, "ann/shop");
        f.store.publish(&shop, "github.com/ann/shop", false).unwrap();
        pushed(&f, &bare, &[("index.html", "theirs\n")]);
        commit_file(&shop, "index.html", "mine\n");
        assert!(f.store.pull(&shop, false).unwrap_err().starts_with("[clash]"));
        assert!(f.store.work(&shop).unwrap().halfway.is_none(), "all as it was");
        assert_eq!(f.store.pull(&shop, true), Ok(None));
        assert_eq!(f.store.work(&shop).unwrap().clash.len(), 1);
        f.store.act(&shop, Act::Take { file: "index.html".into(), side: "theirs".into() }).unwrap();
        f.store.act(&shop, Act::Continue).unwrap();
        assert_eq!((read(&shop, "index.html").as_str(), repo(&f, &shop).behind), ("theirs\n", 0));
        f.store.push(&shop, None).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn tags_and_old_branches_go_to_the_host_and_off_it() {
        let (f, id, shop) = shop("tags", &["index.html"]);
        let bare = hosted(&f, "ann/shop");
        f.store.publish(&shop, "github.com/ann/shop", false).unwrap();
        let act = |act| f.store.act(&shop, act).unwrap();
        let there = || git(Some(&bare), &["for-each-ref", "--format=%(refname)"]).unwrap().lines().map(String::from).collect::<Vec<_>>();
        act(Act::Tag { name: "v1".into(), at: "HEAD".into(), message: String::new() });
        f.store.send(&shop, "origin", "refs/tags/v1").unwrap();
        assert_eq!(there(), ["refs/heads/main", "refs/tags/v1"]);
        f.store.unsend(&shop, "origin", "refs/tags/v1").unwrap();

        act(Act::Branch { name: "old".into(), at: "HEAD".into(), switch: true });
        commit_file(&shop, "a", "1\n");
        f.store.push(&shop, None).unwrap();
        assert_eq!(there(), ["refs/heads/main", "refs/heads/old"]);
        f.store.unsend(&shop, "origin", "refs/heads/old").unwrap();
        assert_eq!(there(), ["refs/heads/main"]);
        assert_eq!(f.store.refs(&shop).unwrap().branches.iter().find(|b| b.name == "old").unwrap().upstream, "origin/old");
        assert!(f.store.unsend(&shop, "origin", "refs/heads/main").is_err(), "the main one stays");
        assert!(f.store.unsend(&shop, "--mirror", "refs/heads/main").unwrap_err().contains("no remote named"));

        // A tag on a commit of another account stays here.
        let other = f.store.save_account(account("home")).unwrap();
        f.store.assign(&[shop.clone()], Some(&other)).unwrap();
        commit_file(&shop, "b", "1\n");
        act(Act::Tag { name: "v2".into(), at: "HEAD".into(), message: String::new() });
        f.store.assign(&[shop.clone()], Some(&id)).unwrap();
        assert!(f.store.send(&shop, "origin", "refs/tags/v2").unwrap_err().starts_with("[wrong]"));
    }

    #[cfg(unix)]
    #[test]
    fn a_push_goes_where_git_itself_would_push() {
        let (f, _, shop) = shop("push where", &["index.html"]);
        let (company, mine, ann) = (hosted(&f, "company/shop"), hosted(&f, "me/shop"), hosted(&f, "ann/shop"));
        let run = |args: &[&str]| git(Some(&shop), args).unwrap();
        f.store.publish(&shop, "github.com/company/shop", false).unwrap();
        run(&["remote", "add", "fork", "git@github.com:me/shop.git"]);

        // Its branch on the fork was deleted after a merge.
        run(&["checkout", "-q", "-b", "feature"]);
        run(&["push", "-q", &mine, "feature"]);
        run(&["update-ref", "refs/remotes/fork/feature", "HEAD"]);
        run(&["branch", "-q", "--set-upstream-to=fork/feature"]);
        run(&["update-ref", "-d", "refs/remotes/fork/feature"]);
        git(Some(&mine), &["update-ref", "-d", "refs/heads/feature"]).unwrap();
        commit_file(&shop, "a", "1");
        f.store.push(&shop, None).unwrap();
        assert_eq!((tips(&company).as_str(), tips(&mine).as_str()), ("main First commit", "feature a"));
        assert_eq!(repo(&f, "my shop").ahead, 0);

        // Gets from the company, pushes to the fork.
        run(&["checkout", "-q", "main"]);
        run(&["config", "remote.pushDefault", "fork"]);
        commit_file(&shop, "b", "1");
        assert_eq!(repo(&f, "my shop").ahead, 1);
        f.store.push(&shop, None).unwrap();
        assert_eq!((tips(&company).as_str(), tips(&mine).as_str()), ("main First commit", "feature a, main b"));
        assert_eq!(run(&["rev-parse", "--abbrev-ref", "@{upstream}"]).trim(), "origin/main", "it still gets from the company");
        assert_eq!(repo(&f, "my shop").ahead, 0);
        run(&["config", "--unset", "remote.pushDefault"]);

        // One that follows another branch of yours.
        run(&["checkout", "-q", "-b", "local", "--track", "main"]);
        commit_file(&shop, "l", "1");
        f.store.push(&shop, None).unwrap();
        assert_eq!(tips(&company), "local l, main First commit");
        git(Some(&company), &["update-ref", "-d", "refs/heads/local"]).unwrap();
        run(&["checkout", "-q", "main"]);

        // What `gh pr checkout` writes for a pull request from somebody's fork.
        run(&["push", "-q", &ann, "main:fix-typo"]);
        run(&["checkout", "-q", "-b", "ann-fix-typo"]);
        for (key, value) in [("remote", "git@github.com:ann/shop.git"), ("pushRemote", "git@github.com:ann/shop.git"), ("merge", "refs/heads/fix-typo")] {
            run(&["config", &format!("branch.ann-fix-typo.{key}"), value]);
        }
        commit_file(&shop, "c", "1");
        f.store.push(&shop, None).unwrap();
        assert_eq!((tips(&company).as_str(), tips(&ann).as_str()), ("main First commit", "fix-typo c"));
        assert_eq!(repo(&f, "my shop").ahead, 0);
        let other = f.root.join("other").to_str().unwrap().to_string();
        git(None, &["clone", "-q", "-b", "fix-typo", &ann, &other]).unwrap();
        commit_file(&other, "d", "1");
        git(Some(&other), &["push", "-q"]).unwrap();
        assert_eq!(f.store.pull(&shop, false), Ok(Some(1)), "gets it from there too");
        assert_eq!(repo(&f, "my shop").ahead, 0);
        commit_file(&shop, "e", "1");
        assert_eq!(repo(&f, "my shop").ahead, 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_new_branch_that_is_there_already_can_be_got() {
        let (f, _, shop) = shop("same branch", &["index.html"]);
        let bare = hosted(&f, "ann/shop");
        f.store.publish(&shop, "github.com/ann/shop", false).unwrap();
        git(Some(&bare), &["branch", "side", "main"]).unwrap();
        pushed(&f, &bare, &[("theirs", "1\n")]);
        git(Some(&bare), &["update-ref", "refs/heads/side", "refs/heads/main"]).unwrap();
        git(Some(&shop), &["checkout", "-q", "-b", "side"]).unwrap();
        assert_eq!(f.store.pull(&shop, false).unwrap_err(), "This branch doesn't follow one on the host yet, so there is nothing to pull. Push it first.");
        commit_file(&shop, "mine", "1");
        assert!(f.store.push(&shop, None).unwrap_err().starts_with("[behind]"));
        assert_eq!(repo(&f, "my shop").behind, 1);
        assert_eq!(f.store.pull(&shop, false), Ok(Some(1)));
        f.store.push(&shop, None).unwrap();
        assert_eq!(repo(&f, "my shop").ahead, 0);
    }

    #[cfg(unix)]
    #[test]
    fn a_file_with_the_name_of_a_folder_stops_no_other_file() {
        let f = fixture("join blocked");
        let id = f.store.save_account(account("work")).unwrap();
        host(&f, "");
        let bare = hosted(&f, "ann/shop");
        pushed(&f, &bare, &[("a.txt", "1\n"), ("docs/guide.md", "1\n"), ("src/main.js", "1\n"), ("z.txt", "1\n")]);
        let shop = plain(&f, &["docs"]);
        let joined = f.store.join(&shop, &id, "github.com/ann/shop").unwrap();
        assert_eq!((joined.came, joined.both), (3, vec!["docs/guide.md".to_string()]));
        assert_eq!((read(&shop, "docs"), read(&shop, "z.txt")), ("x\n".into(), "1\n".into()));
        assert_eq!(git(Some(&shop), &["status", "--porcelain"]).unwrap(), " D docs/guide.md\n?? docs\n");

        // With commits on both sides git can't choose. It says so, and nothing changes.
        fs::remove_dir_all(Path::new(&shop).join(".git")).unwrap();
        for file in ["a.txt", "src/main.js", "z.txt"] {
            fs::remove_file(Path::new(&shop).join(file)).unwrap();
        }
        f.store.begin(&shop, &id, true).unwrap();
        let error = f.store.join(&shop, &id, "github.com/ann/shop").unwrap_err();
        assert!(error.starts_with("[clash] docs isn't the same kind of thing on both sides"), "{error}");
        assert_eq!((git(Some(&shop), &["status", "--porcelain"]).unwrap().as_str(), read(&shop, "docs").as_str()), ("", "x\n"));
    }

    #[cfg(unix)]
    #[test]
    fn joining_counts_an_empty_file_of_yours_as_new() {
        let (f, id, shop) = shop("join empty", &["index.html", "empty"]);
        commit_file(&shop, "empty", "");
        let bare = hosted(&f, "ann/shop");
        pushed(&f, &bare, &[("empty", "text\n"), ("index.html", "theirs\n")]);
        let joined = f.store.join(&shop, &id, "github.com/ann/shop").unwrap();
        assert_eq!((joined.how, joined.came, joined.both), ("mixed", 1, vec!["index.html".to_string()]));
        assert_eq!((read(&shop, "empty"), read(&shop, "index.html")), ("text\n".into(), "x\n".into()));
    }

    #[cfg(unix)]
    #[test]
    fn master_joins_main_with_other_branches_around() {
        let (f, id, shop) = shop("join master", &["index.html"]);
        git(Some(&shop), &["branch", "-m", "master"]).unwrap();
        git(Some(&shop), &["branch", "dev"]).unwrap();
        let bare = hosted(&f, "ann/shop");
        pushed(&f, &bare, &[("README.md", "1\n")]);
        f.store.join(&shop, &id, "github.com/ann/shop").unwrap();
        f.store.push(&shop, None).unwrap();
        assert_eq!(tips(&bare), "main Join with ann/shop");
    }

    #[test]
    fn only_remotes_on_the_host_of_the_account_change_to_ssh() {
        let f = fixture("longer host");
        let id = f.store.save_account(Account { host: "gitlab.com".into(), ..account("lab") }).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        let set = |url: &str| git(Some(&f.repo), &["remote", "set-url", "origin", url]).unwrap();
        let url = || git(Some(&f.repo), &["config", "remote.origin.url"]).unwrap().trim().to_string();
        for url_there in ["https://gitlab.company.com/team/app.git", "git@gitlab.company.com:team/app.git", "https://notgitlab.com/team/app.git"] {
            set(url_there);
            assert_eq!(repo(&f, "api").remedy, Some("host"), "{url_there}");
            f.store.use_ssh(&f.repo).unwrap();
            assert_eq!(url(), url_there);
        }
        set("git@gitlab.com-work:team/app.git");
        assert_eq!(repo(&f, "api").problem, None, "a name from the SSH config");

        // A gist has the same keys, on a host of its own.
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        set("https://gist.github.com/abc123.git");
        assert_eq!(repo(&f, "api").remedy, Some("ssh"));
        f.store.use_ssh(&f.repo).unwrap();
        assert_eq!((url().as_str(), repo(&f, "api").problem), ("git@gist.github.com:abc123.git", None));
    }

    #[cfg(unix)]
    #[test]
    fn a_repo_stays_in_the_list_when_connecting_it_again_fails() {
        let f = fixture("stay listed");
        let id = f.store.save_account(account("work")).unwrap();
        host(&f, "");
        let listed = || f.store.read().unwrap().repos == [f.repo.clone()];
        assert!(f.store.clone_repo("gitlab.com/acme/api", &id, &f.repo, Much::All, |_| {}).unwrap_err().starts_with("[host]") && listed());
        fs::remove_dir_all(Path::new(&f.repo).join(".git")).unwrap();
        assert!(f.store.join(&f.repo, &id, "github.com/ann/none").unwrap_err().starts_with("[access]") && listed());
        assert!(f.store.clone_repo("github.com/ann/none", &id, &f.repo, Much::All, |_| {}).unwrap_err().starts_with("[access]") && listed());
    }

    #[cfg(unix)]
    #[test]
    fn the_other_port_has_to_show_the_key_of_the_host() {
        let f = fixture("door stranger");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        host(&f, r#"case "$*" in *HostKeyAlias=github.com*) echo 'Host key verification failed.' >&2; return 255;; *443*) ;; *) echo 'ssh: connect to host github.com port 22: Operation timed out' >&2; return 255;; esac"#);
        hosted(&f, "acme/api");
        commit_file(&f.repo, "a", "1");
        assert!(f.store.push(&f.repo, None).unwrap_err().starts_with("[stranger] github.com shows another key"));
        assert!(f.store.check_account(&id).unwrap_err().starts_with("[stranger] github.com shows another key"));
        assert!(!f.store.account(&id).unwrap().door);
    }

    #[cfg(unix)]
    #[test]
    fn a_wrong_commit_with_a_tag_is_not_pushed_either() {
        let f = fixture("tagged");
        let work = f.store.save_account(account("work")).unwrap();
        let home = f.store.save_account(account("home")).unwrap();
        host(&f, "");
        let bare = hosted(&f, "acme/api");
        f.store.assign(&[f.repo.clone()], Some(&work)).unwrap();
        commit_file(&f.repo, "a", "1");
        git(Some(&f.repo), &["tag", "v1"]).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&home)).unwrap();
        let error = f.store.push(&f.repo, None).unwrap_err();
        assert!(error.starts_with("[wrong] A commit with the wrong account has a tag (v1), so Fix leaves it alone."), "{error}");
        assert_eq!(tips(&bare), "");
        host(&f, "echo 'ssh: connect to host github.com port 22: Operation timed out' >&2; return 255");
        assert!(f.store.push(&f.repo, None).unwrap_err().starts_with("[network]"), "it can't know which tags are there");
        host(&f, "");

        // With the tag on the host everybody has that commit already.
        git(Some(&f.repo), &["push", "-q", &bare, "v1"]).unwrap();
        f.store.push(&f.repo, None).unwrap();
        assert_eq!(tips(&bare), "main a");
    }

    #[cfg(unix)]
    #[test]
    fn a_clone_gets_submodules_with_the_account_and_stops_at_the_other_port() {
        let f = fixture("clone more");
        let id = f.store.save_account(account("work")).unwrap();
        host(&f, "");
        let (sub, bare) = (hosted(&f, "ann/sub"), hosted(&f, "ann/shop"));
        pushed(&f, &sub, &[("s", "1\n")]);
        pushed(&f, &bare, &[(".gitmodules", "[submodule \"sub\"]\n\tpath = sub\n\turl = https://github.com/ann/sub.git\n")]);
        let other = f.root.join("other").to_str().unwrap().to_string();
        let tip = git(Some(&sub), &["rev-parse", "main"]).unwrap();
        git(Some(&other), &["update-index", "--add", "--cacheinfo", &format!("160000,{},sub", tip.trim())]).unwrap();
        git(Some(&other), &["commit", "-q", "-m", "sub"]).unwrap();
        git(Some(&other), &["push", "-q", "origin", "HEAD:main"]).unwrap();
        let to = f.root.join("code").join("whole").to_str().unwrap().to_string();
        assert_eq!(f.store.clone_repo("github.com/ann/shop", &id, &to, Much::All, |_| {}), Ok(true));
        assert_eq!(read(&to, "sub/s"), "1\n");

        // Port 22 is closed, and Stop comes while it asks at the other one.
        let asked = f.root.join("asked");
        let mark = asked.to_str().unwrap().replace('\'', r"'\''");
        host(&f, &format!(
            r#"case "$*" in *443*) case "$last" in git-*) ;; *) touch '{mark}'; sleep 1;; esac;; *) echo 'ssh: connect to host github.com port 22: Operation timed out' >&2; return 255;; esac"#
        ));
        let to = f.root.join("code").join("stopped").to_str().unwrap().to_string();
        let done = thread::scope(|scope| {
            scope.spawn(|| {
                while !asked.exists() {
                    thread::sleep(Duration::from_millis(5));
                }
                f.store.stop_clone();
            });
            f.store.clone_repo("github.com/ann/shop", &id, &to, Much::All, |_| {})
        });
        assert_eq!(done.unwrap_err(), "[stopped] Stopped.");
        assert!(!Path::new(&to).exists());
    }

    #[cfg(unix)]
    #[test]
    fn only_the_rebase_setting_of_this_branch_counts() {
        let (f, _, shop) = shop("rebase setting", &["index.html"]);
        let bare = hosted(&f, "ann/shop");
        f.store.publish(&shop, "github.com/ann/shop", false).unwrap();
        for (branch, subjects) in [("dev", "Merge branch 'main' of github.com:ann/shop"), ("main", "again")] {
            pushed(&f, &bare, &[("theirs", branch)]);
            commit_file(&shop, "again", branch);
            git(Some(&shop), &["config", &format!("branch.{branch}.rebase"), "true"]).unwrap();
            assert_eq!(f.store.pull(&shop, false), Ok(Some(1)));
            assert_eq!(git(Some(&shop), &["log", "-1", "--format=%s"]).unwrap().trim(), subjects);
            f.store.push(&shop, None).unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn what_you_would_lose_is_counted_everywhere() {
        let (f, _, shop) = shop("losing more", &["index.html"]);
        git(Some(&shop), &["checkout", "-q", "--orphan", "pages"]).unwrap();
        assert_eq!(f.store.losing(&shop).unwrap().commits, 1, "on a branch without commits");
        git(Some(&shop), &["checkout", "-q", "-f", "main"]).unwrap();
        git(Some(&shop), &["checkout", "-q", "--detach"]).unwrap();
        commit_file(&shop, "a", "1");
        assert_eq!(f.store.losing(&shop).unwrap().commits, 2, "on no branch");
        git(Some(&shop), &["checkout", "-q", "main"]).unwrap();

        let sub = hosted(&f, "ann/sub");
        pushed(&f, &sub, &[("s", "1\n")]);
        git(Some(&shop), &["-c", "protocol.file.allow=always", "submodule", "add", "-q", &sub, "sub"]).unwrap();
        assert_eq!(f.store.losing(&shop).unwrap().modules, ["sub"]);
        commit_file(&format!("{shop}/sub"), "only here", "1");
        assert_eq!(f.store.losing(&shop).unwrap().commits, 2, "its git goes along");
    }

    /// `snapshot` sees that something is gone, and `follow` is what the app asks for then.
    fn follow(f: &Fixture) -> Vec<(&'static str, String, String)> {
        assert!(f.store.snapshot().unwrap().gone.iter().all(|g| g.why != "drive"));
        f.store.follow().unwrap().into_iter().map(|m| (m.kind, m.name, m.to)).collect()
    }

    #[test]
    fn a_repo_that_was_renamed_or_moved_is_found_again() {
        let f = fixture("follow");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        f.store.snapshot().unwrap();
        let before = f.store.stamp().unwrap();
        // A new one with the old name isn't it, and neither is another repo.
        let now = f.root.join("code").join("moved").join("shop");
        fs::create_dir_all(now.parent().unwrap()).unwrap();
        fs::rename(&f.repo, &now).unwrap();
        fs::create_dir_all(&f.repo).unwrap();
        let other = f.root.join("code").join("other");
        fs::create_dir_all(&other).unwrap();
        git(other.to_str(), &["init", "-q"]).unwrap();
        assert_ne!(f.store.stamp().unwrap(), before, "the app hears of it");
        let snapshot = f.store.snapshot().unwrap();
        assert_eq!((snapshot.gone[0].kind, snapshot.gone[0].why), ("repo", "git"));
        fs::remove_dir(&f.repo).unwrap();
        assert_eq!(f.store.snapshot().unwrap().gone[0].why, "moved");

        let to = now.to_str().unwrap().to_string();
        assert_eq!(follow(&f), [("repo", "api".into(), to.clone())]);
        let snapshot = f.store.snapshot().unwrap();
        assert!(snapshot.gone.is_empty() && snapshot.repos.len() == 1);
        assert_eq!((&snapshot.repos[0].path, snapshot.repos[0].account.as_ref()), (&to, Some(&id)));
        assert!(f.store.follow().unwrap().is_empty());

        // Out of reach, so the user points at it.
        let far = f.root.join("a").join("b").join("c").join("shop");
        fs::create_dir_all(far.parent().unwrap()).unwrap();
        fs::rename(&now, &far).unwrap();
        fs::remove_dir_all(f.root.join("code")).unwrap();
        fs::create_dir_all(f.root.join("ssh").join("x")).unwrap();
        assert!(f.store.relink(&to, f.root.to_str().unwrap()).is_err());
        f.store.relink(&to, far.to_str().unwrap()).unwrap();
        assert_eq!(f.store.snapshot().unwrap().repos[0].account.as_ref(), Some(&id));
    }

    #[test]
    fn a_folder_with_an_account_keeps_it_under_another_name() {
        let _turn = GLOBAL.write().unwrap_or_else(|e| e.into_inner()); // it writes the global config
        let f = fixture_alone("follow folder");
        let id = f.store.save_account(account("work")).unwrap();
        let (old, new) = (f.root.join("code"), f.root.join("projects"));
        f.store.set_folder(old.to_str().unwrap(), Some(&id)).unwrap();
        f.store.snapshot().unwrap();
        fs::rename(&old, &new).unwrap();
        let mut moved = follow(&f);
        moved.sort();
        let repo = new.join("team").join("api").to_str().unwrap().to_string();
        assert_eq!(moved, [("folder", "code".into(), new.to_str().unwrap().into()), ("repo", "api".into(), repo.clone())]);
        let snapshot = f.store.snapshot().unwrap();
        assert!(snapshot.gone.is_empty() && !snapshot.broken);
        assert_eq!((&snapshot.repos[0].path, snapshot.repos[0].account.as_ref()), (&repo, Some(&id)));
        f.store.set_folder(new.to_str().unwrap(), None).unwrap();
    }

    #[test]
    fn a_key_that_was_renamed_is_found_and_another_one_has_to_connect_again() {
        let f = fixture("follow key");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        f.store.snapshot().unwrap();
        let ssh = f.root.join("ssh");
        let (old, new) = (ssh.join("pushas_work"), ssh.join("old.keys").join("acme.key"));
        fs::create_dir(ssh.join("old.keys")).unwrap();
        fs::rename(&old, &new).unwrap();
        assert_eq!(f.store.snapshot().unwrap().gone[0].kind, "key");
        assert!(f.store.check_account(&id).unwrap_err().starts_with("There's no key at"));
        assert_eq!(follow(&f), [("key", "work".into(), new.to_str().unwrap().into())]);
        assert!(git(Some(&f.repo), &["config", "core.sshCommand"]).unwrap().contains("old.keys/acme.key"));
        assert_eq!(f.store.snapshot().unwrap().repos[0].problem, None);

        // Copied, so it was made at another time. The public key next to it tells.
        fs::rename(old.with_extension("pub"), ssh.join("copy.pub")).unwrap();
        fs::write(ssh.join("copy"), fs::read(&new).unwrap()).unwrap();
        fs::remove_file(&new).unwrap();
        assert_eq!(follow(&f), [("key", "work".into(), ssh.join("copy").to_str().unwrap().into())]);

        f.store.update(|saved| Ok(saved.accounts[0].username = Some("ann".into()))).unwrap();
        let line = fs::read_to_string(ssh.join("copy.pub")).unwrap();
        fs::write(ssh.join("copy.pub"), line.replace("work@example.com", "a new comment")).unwrap();
        assert_eq!(f.store.snapshot().unwrap().accounts[0].account.username.as_deref(), Some("ann"));
        fs::write(ssh.join("copy.pub"), "ssh-ed25519 AAAAanother ann").unwrap();
        assert_eq!(f.store.snapshot().unwrap().accounts[0].account.username, None, "it may be somebody else's");
    }

    #[test]
    fn settings_files_that_are_gone_come_back() {
        let _turn = GLOBAL.write().unwrap_or_else(|e| e.into_inner());
        let f = fixture_alone("heal");
        let id = f.store.save_account(account("work")).unwrap();
        let code = f.root.join("code");
        f.store.set_folder(code.to_str().unwrap(), Some(&id)).unwrap();
        assert!(!f.store.snapshot().unwrap().broken);
        fs::remove_file(f.store.include_file(&id)).unwrap();
        git(None, &["config", "--global", "--fixed-value", "--unset-all", "include.path", &f.store.include_file("folders")]).unwrap();
        assert!(f.store.snapshot().unwrap().broken);
        assert_eq!(follow(&f)[0].0, "settings");
        assert!(!f.store.snapshot().unwrap().broken);
        assert_eq!(email(&f), "work@example.com");
        f.store.set_folder(code.to_str().unwrap(), None).unwrap();
    }

    #[test]
    fn what_you_would_lose_is_counted_before_it_goes_to_the_trash() {
        let f = fixture("discard");
        let shop = Path::new(&f.repo);
        assert_eq!(f.store.losing(&f.repo).unwrap().commits, 0);
        for n in 0..3 {
            git(Some(&f.repo), &["commit", "-q", "--allow-empty", "-m", &n.to_string()]).unwrap();
        }
        git(Some(&f.repo), &["update-ref", "refs/remotes/origin/main", "HEAD~2"]).unwrap();
        fs::write(shop.join("new.txt"), "x").unwrap();
        fs::create_dir(shop.join("inner")).unwrap();
        git(shop.join("inner").to_str(), &["init", "-q"]).unwrap();
        let losing = f.store.losing(&f.repo).unwrap();
        assert_eq!((losing.commits, losing.changes, losing.stashes, losing.remote, losing.unknown), (2, 2, 0, true, false));
        assert_eq!(losing.inside, ["inner"]);

        // A worktree needs the git of its repo, and has none of its own.
        let tree = f.root.join("tree").to_str().unwrap().to_string();
        git(Some(&f.repo), &["worktree", "add", "-q", &tree]).unwrap();
        f.store.add_repos(vec![tree.clone(), shop.join("inner").to_str().unwrap().into()]).unwrap();
        assert!(f.store.losing(&tree).unwrap().linked);
        for (path, all) in [(&f.repo, false), (&f.repo, true), (&tree, false)] {
            assert!(f.store.discard(path, all).is_err());
        }
        f.store.discard(&tree, true).unwrap();
        git(Some(&f.repo), &["worktree", "prune"]).unwrap();
        assert!(!Path::new(&tree).exists());

        f.store.discard(&f.repo, false).unwrap();
        assert!(!shop.join(".git").exists() && !shop.join("api.git").exists() && shop.join("new.txt").exists());
        assert!(trash::kept(&shop.join("api.git")).join("HEAD").exists(), "under a name you can see");
        assert_eq!(f.store.read().unwrap().repos, [shop.join("inner").to_str().unwrap()]);
        assert!(f.store.discard(&f.repo, true).is_err(), "only what is in the list");

        f.store.relink(shop.join("inner").to_str().unwrap(), shop.join("inner").to_str().unwrap()).unwrap();
        fs::rename(trash::kept(&shop.join("api.git")), shop.join(".git")).unwrap();
        f.store.add_repos(vec![f.repo.clone()]).unwrap();
        f.store.discard(&f.repo, true).unwrap();
        assert!(!shop.exists() && f.store.read().unwrap().repos.is_empty(), "what was inside is gone too");
    }

    #[test]
    fn a_home_folder_never_goes_to_the_trash() {
        let f = fixture("discard home");
        for dir in [f.root.clone(), f.root.join("Documents")] {
            fs::create_dir_all(&dir).unwrap();
            git(dir.to_str(), &["init", "-q"]).unwrap();
            f.store.add_repos(vec![dir.to_str().unwrap().into()]).unwrap();
            assert!(f.store.discard(dir.to_str().unwrap(), true).unwrap_err().ends_with("so PushAs won't delete it."));
            assert!(dir.exists());
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_branch_with_new_commits_stays_on_the_host() {
        let (f, _, shop) = shop("unsend", &["index.html"]);
        let bare = hosted(&f, "ann/shop");
        f.store.publish(&shop, "github.com/ann/shop", false).unwrap();
        git(Some(&shop), &["push", "-q", &bare, "main:side"]).unwrap();
        assert!(f.store.fetch(&[shop.clone()]).is_empty());
        let there = || git(Some(&bare), &["rev-parse", "-q", "--verify", "side"]).ok();
        // Someone pushes to it, and this computer doesn't know yet.
        let other = f.root.join("other").to_str().unwrap().to_string();
        git(None, &["clone", "-q", "-b", "side", &bare, &other]).unwrap();
        commit_file(&other, "new", "1");
        git(Some(&other), &["push", "-q"]).unwrap();
        let theirs = there();
        assert!(f.store.unsend(&shop, "origin", "refs/heads/side").unwrap_err().starts_with("Someone pushed to it on github.com"));
        assert_eq!(there(), theirs);
        // Now it has seen them.
        f.store.unsend(&shop, "origin", "refs/heads/side").unwrap();
        assert_eq!(there(), None);
    }

    #[cfg(unix)]
    #[test]
    fn a_branch_that_follows_another_name_asks_where_it_goes() {
        let (f, _, shop) = shop("aim", &["index.html"]);
        let bare = hosted(&f, "ann/shop");
        f.store.publish(&shop, "github.com/ann/shop", false).unwrap();
        let run = |args: &[&str]| git(Some(&shop), args).unwrap();
        run(&["push", "-q", &bare, "main:ann/fix"]);
        assert!(f.store.fetch(&[shop.clone()]).is_empty());
        let begin = |name: &str| {
            run(&["checkout", "-q", "-b", name, "--track", "origin/ann/fix"]);
            commit_file(&shop, name, "1");
            assert_eq!(f.store.push(&shop, None).unwrap_err(), format!("[aim] {name} follows ann/fix, which has another name. Push to that one, or make {name} on github.com?"));
        };
        begin("one");
        assert_eq!(tips(&bare), "ann/fix First commit, main First commit", "nothing went anywhere");
        f.store.push(&shop, Some("ann/fix")).unwrap();
        assert_eq!(tips(&bare), "ann/fix one, main First commit");
        // It is only asked once, and the list compares with that one from now on.
        commit_file(&shop, "more", "1");
        assert_eq!(repo(&f, "my shop").ahead, 1);
        f.store.push(&shop, None).unwrap();
        assert_eq!((tips(&bare).as_str(), repo(&f, "my shop").ahead), ("ann/fix more, main First commit", 0));
        begin("two");
        f.store.push(&shop, Some("two")).unwrap();
        assert_eq!(tips(&bare), "ann/fix more, main First commit, two two");
        // From main it is just a new branch, as always.
        run(&["checkout", "-q", "-b", "three", "--track", "origin/main"]);
        f.store.push(&shop, None).unwrap();
        assert!(tips(&bare).contains("three First commit"));
    }

    #[cfg(unix)]
    #[test]
    fn a_force_push_to_two_places_replaces_both_or_none() {
        let (f, _, shop) = shop("two places", &["index.html"]);
        let (bare, second) = (hosted(&f, "ann/shop"), hosted(&f, "ann/copy"));
        f.store.publish(&shop, "github.com/ann/shop", false).unwrap();
        for link in ["git@github.com:ann/shop.git", "git@github.com:ann/copy.git"] {
            git(Some(&shop), &["remote", "set-url", "--add", "--push", "origin", link]).unwrap();
        }
        commit_file(&shop, "a", "1");
        f.store.push(&shop, None).unwrap();
        pushed(&f, &second, &[("b", "theirs")]);
        git(Some(&shop), &["commit", "-q", "--amend", "-m", "better"]).unwrap();
        let plan = f.store.forced(&shop).unwrap();
        assert!(f.store.replace(&shop, &plan.there, None).unwrap_err().starts_with("[moved]"));
        assert_eq!((tips(&bare).as_str(), tips(&second).as_str()), ("main a", "main theirs"));
        git(Some(&second), &["update-ref", "refs/heads/main", "main~1"]).unwrap();
        f.store.replace(&shop, &plan.there, None).unwrap();
        assert_eq!((tips(&bare).as_str(), tips(&second).as_str()), ("main better", "main better"));
    }

    #[cfg(unix)]
    #[test]
    fn a_repo_with_settings_of_its_own_still_gets_what_is_new() {
        let (f, _, shop) = shop("own settings", &["index.html"]);
        let bare = hosted(&f, "ann/shop");
        f.store.publish(&shop, "github.com/ann/shop", false).unwrap();
        // Git shows the filter of such a clone behind the link.
        git(Some(&shop), &["config", "remote.origin.promisor", "true"]).unwrap();
        git(Some(&shop), &["config", "remote.origin.partialclonefilter", "blob:none"]).unwrap();
        pushed(&f, &bare, &[("b", "theirs")]);
        assert!(f.store.fetch(&[shop.clone()]).is_empty());
        assert_eq!(repo(&f, "my shop").behind, 1);

        // A mirror has the branches of the host as its own. The ones that are only here stay.
        git(Some(&shop), &["branch", "mine"]).unwrap();
        git(Some(&shop), &["checkout", "-q", "--detach"]).unwrap();
        git(Some(&shop), &["config", "remote.origin.fetch", "+refs/*:refs/*"]).unwrap();
        assert!(f.store.fetch(&[shop.clone()]).is_empty());
        assert!(git(Some(&shop), &["rev-parse", "-q", "--verify", "refs/heads/mine"]).is_ok());
    }

    #[test]
    fn a_repo_that_comes_back_has_the_account_it_had() {
        let f = fixture("comes back");
        let [work, home] = ["work", "home"].map(|name| f.store.save_account(account(name)).unwrap());
        let (path, off) = (vec![f.repo.clone()], || f.store.remove_repo(&f.repo).unwrap());
        let add = || f.store.add_repos(vec![f.repo.clone()]).unwrap();
        off();
        assert_eq!(add(), [], "it had none");

        f.store.assign(&path, Some(&work)).unwrap();
        off();
        assert_eq!(email(&f), "me@example.com", "nothing of it stays in the repo meanwhile");
        assert_eq!(add(), [(f.repo.clone(), work.clone())]);
        assert_eq!(email(&f), "work@example.com");
        assert_eq!(add(), [], "only once");

        // Its own account goes before that of its folder.
        let code = Path::new(&f.repo).parent().unwrap().to_str().unwrap().to_string();
        f.store.set_folder(&code, Some(&home)).unwrap();
        off();
        assert_eq!(add().len(), 1);
        assert_eq!(email(&f), "work@example.com");
        f.store.set_folder(&code, None).unwrap();

        // Another repo came to the same path, or the account is gone.
        off();
        fs::rename(Path::new(&f.repo).join(".git"), f.root.join("old.git")).unwrap();
        git(None, &["init", "-q", &f.repo]).unwrap();
        assert_eq!(add(), []);
        f.store.assign(&path, Some(&work)).unwrap();
        off();
        f.store.delete_account(&work).unwrap();
        assert_eq!(add(), []);
        assert_eq!(email(&f), "me@example.com");
    }

    #[test]
    fn the_folders_of_a_repo_keep_its_account_until_the_last_one_goes() {
        let f = fixture("shared account");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        commit_file(&f.repo, "a", "1");
        let two = f.root.join("code").join("two").to_str().unwrap().to_string();
        git(Some(&f.repo), &["worktree", "add", "-q", "-b", "side", &two]).unwrap();
        f.store.add_repos(vec![two.clone()]).unwrap();
        f.store.remove_repo(&two).unwrap();
        assert_eq!(email(&f), "work@example.com");
        f.store.remove_repo(&f.repo).unwrap();
        assert_eq!(email(&f), "me@example.com");
    }

    #[test]
    fn what_an_older_version_wrote_opens_as_it_was() {
        let f = fixture("older");
        let key = f.root.join("ssh").join("old");
        let file = f.root.join("config").join("state.json");
        // As 0.7.0 wrote it.
        let was = serde_json::json!({
            "accounts": [{ "id": "a1", "label": "Work", "color": "#8f5bea", "name": "Ann", "email": "ann@work.example", "host": "gitlab.com", "user": "", "port": null, "key": key,
                "username": "ann", "open": false, "runs": null, "confirmed": "ann@work.example", "seen": null, "door": true }],
            "repos": [f.repo], "folders": { f.root.join("code").to_str().unwrap(): "a1" }, "hidden": ["/gone"], "guard": false,
            "others": { "old@acme.example": true }, "born": {}, "editor": "com.microsoft.VSCode"
        });
        fs::write(&file, was.to_string()).unwrap();
        f.store.update(|_| Ok(())).unwrap();
        let now: serde_json::Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        for (name, value) in was.as_object().unwrap().iter().filter(|(name, _)| *name != "accounts") {
            assert_eq!(&now[name], value, "{name}");
        }
        for (name, value) in was["accounts"][0].as_object().unwrap() {
            assert_eq!(&now["accounts"][0][name], value, "{name}");
        }
        assert_eq!((&now["accounts"][0]["sign"], &now["accounts"][0]["gpg"]), (&false.into(), &serde_json::Value::Null));
    }
}
