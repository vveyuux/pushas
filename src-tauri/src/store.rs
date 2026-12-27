//! Each account is one small gitconfig file. Assigning a repo adds a single `include.path`
//! line to that repo's own config, so git picks the right key even when PushAs is closed.

use crate::fix::{self, Fixable, Right};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    ffi::OsStr,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::{Arc, Condvar, Mutex},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// What the graph shows: every branch, children before their parents. 3000 at a time, `STEP` in GraphDialog knows.
const GRAPH: [&str; 7] = ["-n3000", "--date-order", "--branches", "--remotes", "--tags", "--ignore-missing", "HEAD"];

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

#[derive(Serialize)]
pub struct Change {
    pub path: String,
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
    /// Private key path. Empty asks for a new key.
    pub key: String,
    /// Who the host said we are at the last successful check.
    #[serde(default)]
    pub username: Option<String>,
    /// The username and email the user said belong together. SSH can only prove the username.
    #[serde(default)]
    pub confirmed: Option<String>,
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
    /// Git refuses commits in repos without an account.
    #[serde(default)]
    guard: bool,
    /// Emails no account has, and if the user said they are theirs.
    #[serde(default)]
    others: BTreeMap<String, bool>,
}

impl Saved {
    /// Every email you commit with, in lowercase.
    fn emails(&self) -> Vec<String> {
        let accounts = self.accounts.iter().map(|a| a.email.to_lowercase());
        let others = self.others.iter().filter(|(_, mine)| **mine).map(|(email, _)| email.clone());
        accounts.chain([global("user.email").to_lowercase()]).chain(others).collect()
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
    problem: Option<String>,
    /// What git puts on commits here right now.
    email: String,
    /// Submodules that aren't in the list, so nothing sets their account.
    inside: Vec<String>,
}

/// Bytes on disk. `git` and `rebuildable` are parts of `total`.
#[derive(Default, Serialize)]
pub struct Size {
    total: u64,
    git: u64,
    rebuildable: u64,
}

#[derive(Serialize)]
pub struct Found {
    path: String,
    name: String,
}

#[derive(Serialize)]
pub struct Folder {
    path: String,
    name: String,
    repos: Vec<Found>,
}

#[derive(Serialize)]
pub struct Snapshot {
    accounts: Vec<AccountView>,
    folders: BTreeMap<String, String>,
    guard: bool,
    others: BTreeMap<String, bool>,
    repos: Vec<Repo>,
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
        Self { dir, ssh, lock: Mutex::new(()), kept: Mutex::default() }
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

    fn include_file(&self, id: &str) -> String {
        slashes(&self.dir.join(format!("{id}.gitconfig")))
    }

    pub fn snapshot(&self) -> Res<Snapshot> {
        self.list_new_repos()?;
        let saved = self.read()?;
        let mut repos = in_parallel(&saved.repos, |path| {
            let mut repo = self.inspect(path, &saved.accounts);
            repo.folder = saved.folder_account(path).cloned();
            repo.inside = submodules(path).into_iter().filter(|p| !saved.repos.contains(p)).collect();
            repo
        });
        repos.sort_by_key(|r| (r.name.to_lowercase(), r.path.clone()));

        Ok(Snapshot {
            repos,
            keys: self.keys(),
            default_name: global("user.name"),
            default_email: global("user.email"),
            dir: self.dir.clone(),
            folders: saved.folders.clone(),
            guard: saved.guard,
            others: saved.others.clone(),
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
        for path in self.read()?.repos {
            let config = fs::metadata(git_dir(&path).join("config")).and_then(|m| m.modified()).ok();
            (branches(&path), config, path).hash(&mut hash);
        }
        Ok(hash.finish().to_string()) // JavaScript has no numbers this big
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
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err("That isn't a commit ID.".into());
        }
        let args =
            ["log", "-1", "--no-show-signature", "-m", "--first-parent", "-z", "--numstat", "-M", "--format=%b%x1f", id];
        let log = git(Some(path), &args)?;
        let (body, files) = log.rsplit_once('\x1f').unwrap_or((&log, ""));
        let mut parts = files.split('\0').map(|f| f.trim_start_matches('\n')).filter(|f| !f.is_empty());
        let mut changes = Vec::new();
        while let Some(part) = parts.next() {
            let mut fields = part.splitn(3, '\t');
            let (Some(added), Some(removed), Some(name)) = (fields.next(), fields.next(), fields.next()) else { continue };
            // A renamed file has no name here. The old and the new one follow.
            let name = if name.is_empty() { parts.nth(1).unwrap_or_default() } else { name };
            changes.push(Change { path: name.into(), added: added.parse().ok(), removed: removed.parse().ok() });
        }
        Ok(Detail { body: body.trim().into(), files: changes })
    }

    fn inspect(&self, path: &str, accounts: &[Account]) -> Repo {
        let mut repo = Repo { path: path.into(), name: base_name(path), ..Default::default() };
        if !Path::new(path).join(".git").exists() {
            repo.problem = Some("This folder is gone or is no longer a git repo.".into());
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
        // Git uses the last value it reads.
        let value = |key: &str| config.iter().rev().find(|(k, _)| *k == key).map(|(_, v)| *v);

        // Without a name git makes no commits, see `write_rules`.
        repo.email = value("user.email").filter(|_| value("user.name") != Some("")).unwrap_or_default().into();

        let remote_name = value("remote.origin.url").map(|_| "origin").or_else(|| {
            config.iter().find_map(|(k, _)| k.strip_prefix("remote.")?.strip_suffix(".url"))
        });
        // Ask git for the push URL, so insteadOf rewrites are already applied.
        let url = remote_name.and_then(|r| git(Some(path), &["remote", "get-url", "--push", r]).ok());
        let url = url.as_deref().map(str::trim);
        let remote = url.and_then(parse_remote);
        repo.remote = remote.as_ref().map(|r| format!("{}/{}", r.host, r.path)).or(url.map(Into::into));

        // The repo's own account is read after the one of its folder.
        let account = origins.rev().find_map(|file| accounts.iter().find(|a| self.include_file(&a.id) == file));
        let Some(account) = account else { return repo };
        repo.account = Some(account.id.clone());

        let label = &account.label;
        let command = ssh_command(&account.key);
        if value("user.name") != Some(&account.name)
            || value("user.email") != Some(&account.email)
            || value("core.sshcommand") != Some(&command)
        {
            repo.problem = Some(format!(
                "This repo's own settings override {label}. Remove user.name, user.email and core.sshCommand from its .git/config."
            ));
        } else if let Some(remote) = remote {
            if remote.http {
                repo.problem = Some(format!(
                    "Pushes over HTTPS, so {label}'s key isn't used. Change the remote to git@{}:{}.git",
                    remote.host, remote.path
                ));
            // `contains` lets SSH aliases such as github.com-work and ssh.github.com through.
            } else if remote.host.contains('.') && !remote.host.contains(&account.host) {
                repo.problem = Some(format!("This repo is on {}, but {label} is a {} account.", remote.host, account.host));
            }
        }
        repo
    }

    pub fn save_account(&self, mut account: Account) -> Res<String> {
        for field in [&mut account.label, &mut account.name, &mut account.email, &mut account.host] {
            *field = field.trim().to_string();
            if field.is_empty() {
                return Err("Fill in every field.".into());
            }
        }
        if !account.host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
            return Err("Enter the host as a plain name, like github.com.".into());
        }
        self.update(|saved| {
            let old = saved.accounts.iter().position(|a| a.id == account.id);
            if !account.id.is_empty() && old.is_none() {
                return Err("That account no longer exists.".into());
            }
            if account.key.is_empty() {
                account.key = self.create_key(&account.label, &account.email)?;
            } else if !Path::new(&account.key).is_file() {
                return Err(format!("There's no key at {}.", account.key));
            }
            if let Some(other) = saved
                .accounts
                .iter()
                .find(|a| a.id != account.id && a.key == account.key && a.host == account.host)
            {
                return Err(format!("{} already uses this key. {} links each key to one account.", other.label, account.host));
            }
            account.username = old
                .map(|i| &saved.accounts[i])
                .filter(|a| a.key == account.key && a.host == account.host)
                .and_then(|a| a.username.clone());
            if account.id.is_empty() {
                account.id = format!("{:x}", SystemTime::now().duration_since(UNIX_EPOCH).map_err(text)?.as_nanos());
            }
            self.write_include(&account)?;
            let id = account.id.clone();
            match old {
                Some(i) => saved.accounts[i] = account,
                None => saved.accounts.push(account),
            }
            Ok(id)
        })
    }

    fn write_include(&self, account: &Account) -> Res<()> {
        fs::create_dir_all(&self.dir).map_err(text)?;
        let file = self.include_file(&account.id);
        let temp = format!("{file}.tmp");
        let _ = fs::remove_file(&temp);
        for (key, value) in [
            ("user.name", account.name.clone()),
            ("user.email", account.email.clone()),
            ("core.sshCommand", ssh_command(&account.key)),
            // HTTPS remotes would skip the key, so send them over SSH too.
            (&format!("url.git@{}:.insteadOf", account.host), format!("https://{}/", account.host)),
        ] {
            git(None, &["config", "--file", &temp, key, &value])?;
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
        if found.is_empty() { Ok(()) } else { self.add_repos(found) }
    }

    /// Runs `work` with the account of a listed repo. None when it has no account, so nothing there is wrong.
    fn with_right<T>(&self, path: &str, work: impl Fn(&str, &Right) -> Res<T>) -> Res<Option<T>> {
        let saved = self.read()?;
        if !saved.repos.iter().any(|p| p == path) {
            return Err(format!("{path} isn't in the list."));
        }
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
        let account =
            self.read()?.accounts.into_iter().find(|a| a.id == id).ok_or("That account no longer exists.")?;
        let host = &account.host;
        let out = command("ssh")
            .args(["-i", &account.key, "-o", "IdentitiesOnly=yes", "-o", "BatchMode=yes"])
            .args(["-o", "ConnectTimeout=10", "-o", "StrictHostKeyChecking=accept-new", "-T"])
            .arg(format!("git@{host}"))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .and_then(|child| finish_within(child, Duration::from_secs(20)))
            .map_err(|e| cant_run("ssh", e))?;
        let reply = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        let username = greeting(&reply);
        self.update(|saved| {
            if let Some(a) = saved.accounts.iter_mut().find(|a| a.id == id && a.key == account.key && a.host == *host) {
                a.username = username.clone();
            }
            Ok(())
        })?;
        match username {
            Some(user) => Ok(format!("{host} knows this key as {user}.")),
            None if out.status.success() => Ok(format!("{host} accepted the key but didn't say whose it is.")),
            None if reply.contains("Permission denied") => Err(format!(
                "{host} doesn't know this key yet. Add the public key to your account, then check again. If the key has a passphrase, run ssh-add first."
            )),
            None => Err(format!("Can't connect to {host}: {}", reply.trim())),
        }
    }

    /// Repos under `path` that aren't listed yet, grouped by the folder they sit in.
    pub fn scan(&self, path: &str) -> Res<Vec<Folder>> {
        let mut found = Vec::new();
        find_repos(Path::new(path), 4, true, &mut found);
        if found.is_empty() {
            return Err(format!("No git repos found in {path}."));
        }
        let known = self.read()?.repos;
        let mut folders: BTreeMap<String, Vec<Found>> = BTreeMap::new();
        for path in found.into_iter().filter(|p| !known.contains(p)) {
            let parent = Path::new(&path).parent().unwrap_or(Path::new("")).to_string_lossy().into_owned();
            folders.entry(parent).or_default().push(Found { name: base_name(&path), path });
        }
        Ok(folders.into_iter().map(|(path, repos)| Folder { name: base_name(&path), path, repos }).collect())
    }

    pub fn add_repos(&self, paths: Vec<String>) -> Res<()> {
        self.update(|saved| {
            for path in paths {
                if !Path::new(&path).join(".git").exists() {
                    return Err(format!("{path} isn't a git repo."));
                }
                saved.hidden.remove(&path);
                if !saved.repos.contains(&path) {
                    saved.repos.push(path);
                }
            }
            Ok(())
        })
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
            if Path::new(path).join(".git").exists() {
                self.set_include(path, None)?;
            }
            saved.repos.retain(|p| p != path);
            if saved.folder_account(path).is_some() {
                saved.hidden.insert(path.into());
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

    fn create_key(&self, label: &str, email: &str) -> Res<String> {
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
        output(command("ssh-keygen").args(["-q", "-t", "ed25519", "-N", "", "-C", email, "-f", &path]))?;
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

/// Where git keeps the branches and settings of a repo. In a worktree or submodule, `.git` is a file that points there.
fn git_dir(repo: &str) -> PathBuf {
    let dot = Path::new(repo).join(".git");
    let line = |file: PathBuf| fs::read_to_string(file).ok().map(|text| text.trim().to_string());
    let Some(link) = line(dot.clone()) else { return dot };
    let dir = Path::new(repo).join(link.strip_prefix("gitdir: ").unwrap_or(&link));
    match line(dir.join("commondir")) {
        Some(common) => dir.join(common),
        None => dir,
    }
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

fn base_name(path: &str) -> String {
    Path::new(path).file_name().map_or(path.into(), |n| n.to_string_lossy().into_owned())
}

fn global(key: &str) -> String {
    git(None, &["config", "--global", key]).unwrap_or_default().trim().to_string()
}

struct Remote {
    http: bool,
    host: String,
    path: String,
}

/// None for local paths. Drops any user or token in the URL, so neither reaches the screen.
fn parse_remote(url: &str) -> Option<Remote> {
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
    let path = path.trim_matches('/');
    Some(Remote {
        http: scheme.starts_with("http"),
        host: host.into(),
        path: path.strip_suffix(".git").unwrap_or(path).into(),
    })
}

/// GitHub: "Hi ann! You've…", Gitea: "Hi there, ann! You've…", GitLab: "Welcome to GitLab, @ann!"
fn greeting(reply: &str) -> Option<String> {
    reply.lines().find_map(|line| {
        let rest = line
            .strip_prefix("Hi there, ")
            .or_else(|| line.strip_prefix("Hi "))
            .or_else(|| line.strip_prefix("Welcome to GitLab, @"))?;
        Some(rest.split_once('!')?.0.to_string())
    })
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

fn public_key(key: &str) -> Option<String> {
    fs::read_to_string(format!("{key}.pub")).ok().map(|s| s.trim().to_string())
}

/// Git runs this through a POSIX shell on every OS, so the path needs shell quoting.
fn ssh_command(key: &str) -> String {
    format!("ssh -i '{}' -o IdentitiesOnly=yes", slashes(Path::new(key)).replace('\'', r"'\''"))
}

/// A folder the way `includeIf` wants it: without links, and with the signs that mean something in a pattern escaped.
fn pattern(folder: &str) -> String {
    let path = slashes(&fs::canonicalize(folder).unwrap_or_else(|_| folder.into()));
    // Windows puts `//?/` before a path without links.
    let plain = path.strip_prefix("//?/").unwrap_or(&path).trim_end_matches('/');
    plain.chars().flat_map(|c| r"*?[\".contains(c).then_some('\\').into_iter().chain([c])).collect()
}

fn slashes(path: &Path) -> String {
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
    // An AppImage points this at its own libraries, which the git and ssh of the system can't use.
    #[cfg(target_os = "linux")]
    if std::env::var_os("APPDIR").is_some() {
        command.env_remove("LD_LIBRARY_PATH");
    }
    command
}

/// Some hosts take the connection and never hang up. Whatever they said by then is kept.
fn finish_within(mut child: Child, limit: Duration) -> std::io::Result<Output> {
    let start = Instant::now();
    while child.try_wait()?.is_none() {
        if start.elapsed() > limit {
            child.kill()?;
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    child.wait_with_output()
}

/// A new Windows or Linux computer often has no git yet.
pub fn cant_run(name: &str, e: std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::NotFound => format!("{name} isn't installed on this computer. Install it, then reopen PushAs."),
        _ => format!("Can't run {name}: {e}"),
    }
}

fn output(command: &mut Command) -> Res<String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let Output { status, stdout, stderr } = command.output().map_err(|e| cant_run(&name, e))?;
    if status.success() {
        Ok(String::from_utf8_lossy(&stdout).into_owned())
    } else {
        Err(format!("{name} failed: {}", String::from_utf8_lossy(&stderr).trim()))
    }
}

pub fn git(repo: Option<&str>, args: &[&str]) -> Res<String> {
    let mut git = command("git");
    if let Some(repo) = repo {
        git.args(["-C", repo]);
    }
    output(git.args(args))
}

pub fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Once, RwLock, RwLockReadGuard};

    /// The tests share one global git config, never the real one. What blocks commits everywhere needs it alone.
    static GLOBAL: RwLock<()> = RwLock::new(());

    struct Fixture {
        root: PathBuf,
        store: Store,
        repo: String,
        _turn: Option<RwLockReadGuard<'static, ()>>,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    /// The space and quote in the folder name check our quoting on every test.
    fn fixture(test: &str) -> Fixture {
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

    fn account(label: &str) -> Account {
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
            assert_eq!(repo.problem.is_some(), warning.is_some(), "{url}");
            assert!(repo.problem.as_deref().unwrap_or("").contains(warning.unwrap_or("")), "{url}");
            assert!(!format!("{:?}{:?}", repo.remote, repo.problem).contains("secret"));
        }
    }

    #[test]
    fn scanning_groups_new_repos_by_folder() {
        let f = fixture("scan");
        let code = f.root.join("code");
        for repo in ["team/web", "home/notes"] {
            fs::create_dir_all(code.join(repo).join(".git")).unwrap();
        }
        fs::create_dir_all(code.join("team/web/ui")).unwrap();
        fs::write(code.join("team/web/ui/.git"), "gitdir: ../.git/modules/ui").unwrap();
        let folders = f.store.scan(code.to_str().unwrap()).unwrap();
        let names: Vec<_> = folders.iter().map(|d| (d.name.as_str(), d.repos[0].name.as_str(), d.repos.len())).collect();
        // team/api is listed already, ui is a submodule of team/web
        assert_eq!(names, [("home", "notes", 1), ("team", "web", 1), ("web", "ui", 1)]);
        assert!(f.store.scan(f.root.join("ssh").to_str().unwrap()).is_err());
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
        assert!(f.store.fix(&f.repo).unwrap_err().contains("Finish the merge"));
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

    #[test]
    fn reads_who_the_host_says_we_are() {
        assert_eq!(greeting("Hi ann! You've successfully authenticated").as_deref(), Some("ann"));
        assert_eq!(greeting("notice\nHi there, bob! You've").as_deref(), Some("bob"));
        assert_eq!(greeting("Welcome to GitLab, @cat!").as_deref(), Some("cat"));
        assert_eq!(greeting("git@github.com: Permission denied (publickey)."), None);
    }

    #[cfg(unix)]
    #[test]
    fn a_host_that_never_hangs_up_is_cut_off() {
        let start = Instant::now();
        let child = Command::new("sh").args(["-c", "echo 'Hi ann! hello'; exec sleep 30"]).stdout(Stdio::piped()).spawn().unwrap();
        let out = finish_within(child, Duration::from_millis(300)).unwrap();
        assert!(start.elapsed() < Duration::from_secs(5) && !out.status.success());
        assert_eq!(greeting(&String::from_utf8_lossy(&out.stdout)).as_deref(), Some("ann"));
    }

    #[test]
    fn local_paths_are_not_hosts() {
        for url in [r"C:\repo", "/srv/api.git", "../a:b", "file:///srv/api.git"] {
            assert!(parse_remote(url).is_none(), "{url}");
        }
    }
}
