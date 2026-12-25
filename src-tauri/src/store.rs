//! Each account is one small gitconfig file. Assigning a repo adds a single `include.path`
//! line to that repo's own config, so git picks the right key even when PushAs is closed.

use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::Mutex,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// What the graph shows: every branch, children before their parents.
// shortcut: the latest 3000 commits, load more in steps when someone needs older ones
const GRAPH: [&str; 7] = ["-n3000", "--date-order", "--branches", "--remotes", "--tags", "--ignore-missing", "HEAD"];

type Res<T> = Result<T, String>;
/// Repo path to local day to email to how many.
pub type Commits = BTreeMap<String, BTreeMap<String, BTreeMap<String, u32>>>;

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
}

impl Saved {
    /// Every email you commit with, in lowercase.
    fn emails(&self) -> Vec<String> {
        let accounts = self.accounts.iter().map(|a| a.email.to_lowercase());
        accounts.chain([global("user.email").to_lowercase()]).collect()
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
}

impl Store {
    pub fn new(dir: PathBuf, ssh: PathBuf) -> Self {
        Self { dir, ssh, lock: Mutex::new(()) }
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
        let saved = self.read()?;
        let mut repos = in_parallel(&saved.repos, |path| {
            let mut repo = self.inspect(path, &saved.accounts);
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

    /// Your commits of the last `days` per repo, local day and email.
    /// Teammates' commits are left out, because only emails you use are counted.
    pub fn commits(&self, days: u32) -> Res<Commits> {
        let saved = self.read()?;
        let mine = saved.emails();
        let since = format!("--since={days}.days");
        let counts = in_parallel(&saved.repos, |path| {
            let args = ["log", "--branches", &since, "--date=short-local", "--format=%ad %ae"];
            // A repo that can't be read already shows its problem in the list.
            let log = git(Some(path), &args).unwrap_or_default().to_lowercase();
            let mut days = BTreeMap::<String, BTreeMap<String, u32>>::new();
            for (day, email) in log.lines().filter_map(|line| line.split_once(' ')) {
                if mine.iter().any(|m| m == email) {
                    *days.entry(day.into()).or_default().entry(email.into()).or_default() += 1;
                }
            }
            days
        });
        Ok(saved.repos.into_iter().zip(counts).collect())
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

    /// Everyone's commits. A repo without commits has no HEAD yet, that is why a missing one is ignored.
    pub fn graph(&self, path: &str) -> Res<Vec<Commit>> {
        log(path, &GRAPH)
    }

    /// Descriptions and file names of the commits in the graph. Slower, so the graph doesn't wait for it.
    pub fn texts(&self, path: &str) -> Res<BTreeMap<String, Text>> {
        let format = ["log", "--no-show-signature", "-z", "--name-only", "--no-renames", "--format=%x1e%H%x1f%b%x1f"];
        let log = git(Some(path), &[&format, &GRAPH[..]].concat())?;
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
        let list = match git(Some(path), &["config", "--list", "-z"]) {
            Ok(list) => list,
            Err(e) => {
                repo.problem = Some(e);
                return repo;
            }
        };
        let config: Vec<(&str, &str)> = list.split('\0').filter_map(|entry| entry.split_once('\n')).collect();
        // Git uses the last value it reads.
        let value = |key: &str| config.iter().rev().find(|(k, _)| *k == key).map(|(_, v)| *v);

        repo.email = value("user.email").unwrap_or_default().into();

        let remote_name = value("remote.origin.url").map(|_| "origin").or_else(|| {
            config.iter().find_map(|(k, _)| k.strip_prefix("remote.")?.strip_suffix(".url"))
        });
        // Ask git for the push URL, so insteadOf rewrites are already applied.
        let url = remote_name.and_then(|r| git(Some(path), &["remote", "get-url", "--push", r]).ok());
        let url = url.as_deref().map(str::trim);
        let remote = url.and_then(parse_remote);
        repo.remote = remote.as_ref().map(|r| format!("{}/{}", r.host, r.path)).or(url.map(Into::into));

        let account = config
            .iter()
            .rev()
            .filter(|(k, _)| *k == "include.path")
            .find_map(|(_, v)| accounts.iter().find(|a| self.include_file(&a.id) == *v));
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
            let _ = fs::remove_file(self.include_file(id));
            Ok(())
        })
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
            .map_err(|e| format!("Can't run ssh: {e}"))?;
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
        find_repos(Path::new(path), 4, &mut found);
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
fn find_repos(dir: &Path, depth: u8, found: &mut Vec<String>) {
    if dir.join(".git").exists() {
        found.extend(dir.to_str().map(String::from)); // and keep looking, submodules are repos too
    }
    if depth == 0 {
        return;
    }
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let skip = name == "node_modules" || name.to_string_lossy().starts_with('.');
        // `file_type` doesn't follow symlinks, so loops can't happen.
        if !skip && entry.file_type().is_ok_and(|t| t.is_dir()) {
            find_repos(&entry.path(), depth - 1, found);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Files,
    Git,
    Rebuildable,
}

/// Folders inside that can't be read are left out, and so are `others`, the repos with a row of their own.
fn measure(root: &Path, others: &[String]) -> Size {
    let mut size = Size::default();
    let mut linked = HashSet::new();
    let mut todo = vec![(root.to_path_buf(), Kind::Files)];
    while let Some((dir, kind)) = todo.pop() {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            // Describes a symlink itself, so linked folders aren't counted or looped over.
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                if others.iter().any(|p| Path::new(p) == entry.path()) {
                    continue;
                }
                let kind = match (kind, entry.file_name().to_string_lossy().as_ref()) {
                    (Kind::Files, ".git") => Kind::Git,
                    (
                        Kind::Files,
                        "node_modules" | "target" | "dist" | "build" | ".next" | ".nuxt" | ".turbo" | ".venv" | "venv"
                        | "__pycache__" | ".gradle" | "Pods",
                    ) => Kind::Rebuildable,
                    _ => kind,
                };
                todo.push((entry.path(), kind));
                continue;
            }
            let bytes = disk_bytes(&meta, &mut linked);
            size.total += bytes;
            match kind {
                Kind::Files => {}
                Kind::Git => size.git += bytes,
                Kind::Rebuildable => size.rebuildable += bytes,
            }
        }
    }
    size
}

/// A file with several hard links, as pnpm makes, takes its space once.
#[cfg(unix)]
fn disk_bytes(meta: &fs::Metadata, linked: &mut HashSet<(u64, u64)>) -> u64 {
    use std::os::unix::fs::MetadataExt;
    if meta.nlink() > 1 && !linked.insert((meta.dev(), meta.ino())) {
        return 0;
    }
    meta.blocks() * 512
}

#[cfg(not(unix))]
fn disk_bytes(meta: &fs::Metadata, _: &mut HashSet<(u64, u64)>) -> u64 {
    meta.len()
}

fn public_key(key: &str) -> Option<String> {
    fs::read_to_string(format!("{key}.pub")).ok().map(|s| s.trim().to_string())
}

/// Git runs this through a POSIX shell on every OS, so the path needs shell quoting.
fn ssh_command(key: &str) -> String {
    format!("ssh -i '{}' -o IdentitiesOnly=yes", slashes(Path::new(key)).replace('\'', r"'\''"))
}

fn slashes(path: &Path) -> String {
    let path = path.to_string_lossy();
    if cfg!(windows) { path.replace('\\', "/") } else { path.into_owned() }
}

fn command(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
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

fn output(command: &mut Command) -> Res<String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let Output { status, stdout, stderr } = command.output().map_err(|e| format!("Can't run {name}: {e}"))?;
    if status.success() {
        Ok(String::from_utf8_lossy(&stdout).into_owned())
    } else {
        Err(format!("{name} failed: {}", String::from_utf8_lossy(&stderr).trim()))
    }
}

fn git(repo: Option<&str>, args: &[&str]) -> Res<String> {
    let mut git = command("git");
    if let Some(repo) = repo {
        git.args(["-C", repo]);
    }
    output(git.args(args))
}

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        root: PathBuf,
        store: Store,
        repo: String,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    /// The space and quote in the folder name check our quoting on every test.
    fn fixture(test: &str) -> Fixture {
        let root = std::env::temp_dir().join(format!("pushas it's {test} {}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let repo = root.join("code/team/api");
        fs::create_dir_all(&repo).unwrap();
        let repo = repo.to_str().unwrap().to_string();
        git(Some(&repo), &["init", "-q"]).unwrap();
        git(Some(&repo), &["remote", "add", "origin", "https://github.com/acme/api.git"]).unwrap();
        let store = Store::new(root.join("config"), root.join("ssh"));
        store.add_repos(vec![repo.clone()]).unwrap();
        Fixture { root, store, repo }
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
    fn a_day_and_the_graph_list_the_commits() {
        let f = fixture("graph");
        assert!(f.store.graph(&f.repo).unwrap().is_empty());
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

        let graph = f.store.graph(&f.repo).unwrap();
        assert_eq!(graph.len(), 4);
        assert_eq!((graph[0].subject.as_str(), graph[0].parents.len()), ("merge", 2));
        assert!(graph[0].refs.starts_with("HEAD -> refs/heads/"));
        assert_eq!((graph[3].subject.as_str(), graph[3].email.as_str()), ("first", "work@example.com"));

        let day = f.store.commits_on(&graph[3].day).unwrap().remove(&f.repo).unwrap();
        let subjects: Vec<_> = day.iter().map(|c| c.subject.as_str()).filter(|s| *s != "merge").collect();
        assert_eq!(subjects, ["mine \u{1f} odd", "first"]);
        assert!(f.store.commits_on("2001-01-01").unwrap().is_empty());
    }

    #[test]
    fn descriptions_and_files_of_commits() {
        let f = fixture("texts");
        assert!(f.store.texts(&f.repo).unwrap().is_empty());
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

        let graph = f.store.graph(&f.repo).unwrap();
        let (rename, add) = (&graph[0].id, &graph[1].id);
        let texts = f.store.texts(&f.repo).unwrap();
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
        let merge = f.store.detail(&f.repo, &f.store.graph(&f.repo).unwrap()[0].id).unwrap();
        assert_eq!(merge.files.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(), ["side.txt"]);

        assert!(f.store.detail(&f.repo, "--output=x").is_err());
        assert!(f.store.detail(&f.repo, "").is_err());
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
