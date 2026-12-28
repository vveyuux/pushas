//! Starts git in a folder that has none, and makes the first commit in one.

use crate::{
    fix::feed,
    store::{git, text, Res},
};
use serde::Serialize;
use std::{collections::BTreeSet, fs, io::ErrorKind, path::Path};

/// What a folder without a .gitignore gets. The first commit never has any of it.
pub const IGNORE: &str = "\
# Passwords and keys
.env
.env.*
!.env.example
!.env.sample
!.env.template
.envrc
.netrc
.pypirc
*.pem
*.key
*.p12
*.pfx
*.jks
*.keystore
*.tfstate
id_rsa
id_ecdsa
id_ed25519
credentials.json
*service-account*.json

# Can be installed or built again
node_modules/
target/
dist/
build/
.next/
.nuxt/
.turbo/
.venv/
venv/
__pycache__/
.gradle/
Pods/

# Left behind by the system
.DS_Store
Thumbs.db
";

/// Above what somebody can want in git after all. Once their .gitignore has this line, it says what of it stays out.
const BUILT: &str = "# Can be installed or built again";

/// GitHub refuses a push with a bigger file in it.
const BIGGEST: u64 = 100 << 20;

/// Folders in your home folder that hold a bit of everything.
pub const SHARED: [&str; 11] =
    ["Applications", "Desktop", "Documents", "Downloads", "Library", "Movies", "Music", "Pictures", "Public", "Videos", ".ssh"];

/// A folder before the first commit.
#[derive(Serialize)]
pub struct Fresh {
    /// How many files the first commit would have, and their bytes.
    pub files: usize,
    pub bytes: u64,
    /// Names of some of what is in it, for the papers in its folder.
    pub names: Vec<String>,
    /// Names of what stays out.
    pub left: Vec<String>,
    /// The account of the folder around it.
    pub account: Option<String>,
}

struct Plan {
    /// Paths as git wrote them, not always valid text.
    go: Vec<Vec<u8>>,
    bytes: u64,
    left: Vec<String>,
    /// What to add to .gitignore so the same stays out later.
    ignore: String,
}

/// Your home folder, one around it, or one like Documents.
pub fn holds_more(path: &Path, home: &Path) -> bool {
    let home = fs::canonicalize(home).unwrap_or(home.into());
    let shared = path.parent() == Some(&home) && path.file_name().is_some_and(|name| SHARED.iter().any(|s| name == *s));
    home.starts_with(path) || shared
}

/// Fails when git shouldn't start here.
pub fn check(path: &str, home: &Path) -> Res<()> {
    let real = fs::canonicalize(path).ok().filter(|p| p.is_dir()).ok_or(format!("There's no folder at {path}."))?;
    if holds_more(&real, home) {
        return Err(format!("{path} holds more than one project. Choose the folder of one project."));
    }
    // Some keep their settings in a repo of their whole home folder. A project in there gets its own git.
    let top = git(Some(path), &["rev-parse", "--absolute-git-dir"]).ok().map(|dir| dir.trim().trim_end_matches("/.git").to_string());
    if let Some(top) = top.filter(|top| !holds_more(&fs::canonicalize(top).unwrap_or(top.into()), home)) {
        return Err(format!("{path} is already inside the repo {top}. Choose that folder instead."));
    }
    // Broken, but not ours to replace.
    if fs::symlink_metadata(Path::new(path).join(".git")).is_ok() {
        return Err(format!("{path} already has a .git that git can't read."));
    }
    Ok(())
}

/// The line for .gitignore that means this path and nothing else.
pub fn rule(path: &str) -> String {
    let plain: String = path.chars().flat_map(|c| r"\*?[ ".contains(c).then_some('\\').into_iter().chain([c])).collect();
    format!("/{plain}")
}

/// Asks git itself, so it reads every .gitignore the way a commit would.
fn plan(path: &str, git_dir: &str) -> Res<Plan> {
    let file = fs::read_to_string(Path::new(path).join(".gitignore")).ok();
    let theirs = file.as_ref().is_some_and(|file| file.lines().any(|line| line.trim_end() == BUILT));
    let usual: String = IGNORE.split_inclusive("\n\n").filter(|part| !(theirs && part.starts_with(BUILT))).collect();
    fn rules(text: &str) -> Vec<&str> {
        text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).flat_map(|l| ["-x", l]).collect()
    }
    let ask = |args: &[&str], input: &[u8]| feed(path, &[&["--git-dir", git_dir, "--work-tree", path], args].concat(), input);
    let list = |args: &[&str], text: &str| {
        let out = ask(&[&["ls-files", "-z", "-o"], args, &rules(text)].concat(), b"")?;
        Ok::<_, String>(out.split(|b| *b == 0).filter(|p| !p.is_empty()).map(<[u8]>::to_vec).collect::<Vec<_>>())
    };
    let show = |path: &[u8]| String::from_utf8_lossy(path).into_owned();
    let name = |path: &str| path.trim_end_matches('/').rsplit('/').next().unwrap_or_default().to_string();

    let matched = list(&["-i", "--directory"], &usual)?;
    // Exits 1 when it already ignores none of them.
    let ignored = |of: &[Vec<u8>]| {
        let known = ask(&["check-ignore", "-z", "--stdin"], &of.join(&0)).unwrap_or_default();
        known.split(|b| *b == 0).filter(|p| !p.is_empty()).map(<[u8]>::to_vec).collect::<Vec<_>>()
    };
    let known = ignored(&matched).len();
    let kept = if theirs { ignored(&list(&["-i", "--directory"], IGNORE)?) } else { vec![] };
    let mut ignore = if file.is_none() || known < matched.len() { usual.clone() } else { String::new() };

    let mut plan = Plan { go: vec![], bytes: 0, left: vec![], ignore: String::new() };
    let mut left: BTreeSet<String> = matched.iter().chain(&kept).map(|p| name(&show(p))).collect();
    left.retain(|name| name != ".DS_Store" && name != "Thumbs.db");
    for file in list(&["--exclude-standard"], &usual)? {
        let shown = show(&file);
        let size = fs::symlink_metadata(Path::new(path).join(&shown)).map_or(0, |m| m.len());
        // A repo of its own ends in a slash.
        if shown.ends_with('/') || size > BIGGEST {
            left.insert(name(&shown));
            ignore += &format!("{}\n", rule(&shown));
            continue;
        }
        plan.bytes += size;
        plan.go.push(file);
    }
    plan.left = left.into_iter().collect();
    plan.ignore = ignore;
    Ok(plan)
}

/// Looks without changing anything in the folder. `temp` holds an empty repo meanwhile, as git only lists files for one.
pub fn look(path: &str, temp: &Path) -> Res<Fresh> {
    let dir = temp.to_str().ok_or("Your home folder path isn't valid text.")?;
    let _ = fs::remove_dir_all(temp);
    let plan = git(None, &["init", "-q", "--bare", dir]).and_then(|_| plan(path, dir));
    let _ = fs::remove_dir_all(temp);
    let plan = plan?;
    let mut names: Vec<String> = Vec::new();
    for file in &plan.go {
        let file = String::from_utf8_lossy(file);
        let top = file.split('/').next().unwrap_or_default();
        if !top.starts_with('.') && !names.iter().any(|n| n == top) {
            names.push(top.into());
        }
        if names.len() == 3 {
            break;
        }
    }
    let added = !plan.ignore.is_empty() && !plan.go.iter().any(|p| p == b".gitignore");
    Ok(Fresh { files: plan.go.len() + usize::from(added), bytes: plan.bytes, names, left: plan.left, account: None })
}

/// Everything, or nothing: when a step fails the folder is as it was.
pub fn start(path: &str, commit: bool, set_account: impl FnOnce() -> Res<()>) -> Res<()> {
    let dot = Path::new(path).join(".git");
    init(path)
        .and_then(|_| set_account())
        .and_then(|_| save(path, commit))
        .inspect_err(|_| drop(fs::remove_dir_all(&dot))) // `check` made sure there was none
}

pub fn init(path: &str) -> Res<()> {
    let branch = git(None, &["config", "--get", "--default", "main", "init.defaultBranch"])?;
    git(Some(path), &["init", "-q", "-b", branch.trim()]).map(drop)
}

/// Lists what has to stay out in .gitignore, and with `commit` makes the first commit of all the rest.
pub fn save(path: &str, commit: bool) -> Res<()> {
    let read = |file: &Path| match fs::read(file) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Can't read {}: {e}", file.display())),
    };
    let dir = git(Some(path), &["rev-parse", "--absolute-git-dir"])?;
    let dir = dir.trim_end_matches(['\r', '\n']);
    let files = [Path::new(path).join(".gitignore"), Path::new(dir).join("index")];
    let before = [read(&files[0])?, read(&files[1])?];
    let work = || {
        if commit {
            git(Some(path), &["read-tree", "--empty"])?; // what was staged before is in the plan too
        }
        let mut plan = plan(path, dir)?;
        if !plan.ignore.is_empty() {
            append(&files[0], &before[0], &plan.ignore)?;
            plan.go.push(b".gitignore".to_vec());
        }
        if commit {
            // Only what was on the list, so nothing slips in that `look` didn't count.
            // In one go to the disk, five times as fast with thousands of files. Git before 2.36 doesn't know it and goes on.
            let fast = ["-c", "core.fsyncMethod=batch"];
            feed(path, &[&fast[..], &["update-index", "--add", "--remove", "-z", "--stdin"]].concat(), &plan.go.join(&0))?;
            git(Some(path), &[&fast[..], &["commit", "-q", "-m", "First commit"]].concat())?;
        }
        Ok(())
    };
    work().inspect_err(|_| {
        for (file, before) in files.iter().zip(&before) {
            let _ = match before {
                Some(bytes) => fs::write(file, bytes),
                None => fs::remove_file(file),
            };
        }
    })
}

fn append(file: &Path, before: &Option<Vec<u8>>, rules: &str) -> Res<()> {
    let mut all = before.clone().unwrap_or_default();
    if !all.is_empty() {
        all.extend_from_slice(if all.ends_with(b"\n") { b"\n" } else { b"\n\n" });
    }
    all.extend_from_slice(rules.as_bytes());
    fs::write(file, all).map_err(text)
}

/// After the .gitignore of a host came in: adds the passwords and dependencies in this folder that it doesn't know. Returns their names.
pub fn guard(path: &str) -> Res<Vec<String>> {
    let dir = git(Some(path), &["rev-parse", "--absolute-git-dir"])?;
    let plan = plan(path, dir.trim_end_matches(['\r', '\n']))?;
    if plan.left.is_empty() || plan.ignore.is_empty() {
        return Ok(vec![]);
    }
    let file = Path::new(path).join(".gitignore");
    append(&file, &fs::read(&file).ok(), &plan.ignore)?;
    Ok(plan.left)
}
