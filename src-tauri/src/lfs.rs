//! Big files that Git LFS keeps beside git. Git itself only has a few lines that say which one it is.

use crate::{
    store::{command, git, git_dirs, output, text, Account, Res},
    sync::{call, explain, names, shut, tag},
    work::{inside, on_files, strike, Act},
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

const FIRST: &str = "version https://git-lfs.github.com/spec/v1";

#[derive(Debug, PartialEq)]
pub struct Pointer {
    oid: String,
    pub size: u64,
}

pub fn pointer(text: &str) -> Option<Pointer> {
    let mut lines = text.lines();
    if text.len() > 1024 || lines.next() != Some(FIRST) {
        return None;
    }
    let value = |key: &str| text.lines().find_map(|line| line.strip_prefix(key));
    let oid = value("oid sha256:")?.trim();
    let fine = oid.len() == 64 && oid.chars().all(|c| c.is_ascii_hexdigit());
    Some(Pointer { oid: oid.into(), size: value("size ")?.trim().parse().ok()? }).filter(|_| fine)
}

/// The size before and after, for a change of such a file. `text` has lines that start with a space, + or -.
pub fn sizes(text: &str) -> Option<[Option<u64>; 2]> {
    if !text.contains(FIRST) {
        return None;
    }
    let side = |sign: char| {
        let lines: Vec<&str> = text.lines().filter(|line| line.starts_with([' ', sign])).map(|line| &line[1..]).collect();
        pointer(&lines.join("\n")).map(|p| p.size)
    };
    Some([side('-'), side('+')]).filter(|sizes| sizes.iter().any(Option::is_some))
}

/// The patterns of the files a repo keeps there, as `*.mp4`, without asking git.
pub fn kinds(repo: &str) -> Vec<String> {
    let files = [Path::new(repo).join(".gitattributes"), git_dirs(repo).1.join("info/attributes")];
    let all = files.iter().filter_map(|file| fs::read_to_string(file).ok()).collect::<Vec<_>>().join("\n");
    all.lines().filter(|line| line.contains("filter=lfs")).filter_map(|line| line.split_whitespace().next()).map(Into::into).collect()
}

/// Whether it has any.
pub fn used(repo: &str) -> bool {
    !kinds(repo).is_empty()
}

/// Whether this one is or will be one.
pub fn keeps(repo: &str, file: &str) -> bool {
    used(repo) && git(Some(repo), &["check-attr", "-z", "filter", "--", file]).is_ok_and(|said| said.split('\0').nth(2) == Some("lfs"))
}

/// Without it git puts the whole file in the repo, or only the lines about it in your folder.
pub fn installed() -> bool {
    static THERE: AtomicBool = AtomicBool::new(false);
    if !THERE.load(Ordering::Relaxed) && output(command("git").args(["lfs", "version"])).is_ok() {
        THERE.store(true, Ordering::Relaxed);
    }
    THERE.load(Ordering::Relaxed)
}

/// The file itself, when it is on this computer.
pub fn whole(repo: &str, bytes: Vec<u8>) -> Res<Vec<u8>> {
    let Some(Pointer { oid, .. }) = std::str::from_utf8(&bytes).ok().and_then(pointer) else { return Ok(bytes) };
    let file = git_dirs(repo).1.join("lfs/objects").join(&oid[..2]).join(&oid[2..4]).join(&oid);
    fs::read(file).map_err(|_| "This one is in Git LFS and isn't on this computer yet.".into())
}

/// Has Git LFS keep a file from the next commit on, or with `kind` every file that ends like it. Gives back what undoes that.
/// Those in older commits stay in git, as only new commits instead of all of them could change that.
pub fn track(repo: &str, file: &str, kind: bool) -> Res<Act> {
    inside(repo, file)?;
    if !installed() {
        return Err(tag("lfs", "Git LFS isn't on this computer. Get it first, then try again."));
    }
    // It goes along with a push in this hook. Git LFS leaves one of your own as it is and says nothing.
    let hook = git(Some(repo), &["rev-parse", "--git-path", "hooks/pre-push"])?;
    if fs::read_to_string(Path::new(repo).join(hook.trim_end_matches(['\r', '\n']))).is_ok_and(|hook| !hook.contains("lfs")) {
        return Err("This repo has a pre-push hook of its own, so big files would never get to the host. Add this line to it first: git lfs pre-push \"$@\"".into());
    }
    if git(Some(repo), &["config", "filter.lfs.clean"]).is_err() {
        git(Some(repo), &["lfs", "install", "--local"])?;
    }
    let end = Path::new(file).extension().and_then(|end| end.to_str()).filter(|_| kind);
    let (name, known) = match end {
        Some(end) if end.chars().all(|c| c.is_alphanumeric() || "-_".contains(c)) => (format!("*.{end}"), format!(":(top,glob)**/*.{end}")),
        Some(end) => return Err(format!("{end} isn't the end of a file name.")),
        None => (file.into(), format!(":(top,literal){file}")),
    };

    let list = Path::new(repo).join(".gitattributes");
    let before = if list.exists() { fs::read_to_string(&list).map_err(text)? } else { String::new() };
    let same = |file: &str| names(repo, &["diff", "--name-only", "-z", "--", file]).is_ok_and(|all| all.is_empty());
    let staged = !list.exists() || (same(".gitattributes") && !names(repo, &["ls-files", "-z", "--", ".gitattributes"])?.is_empty());
    // What is staged is the whole file until now. One that changed again since then stays, as this would take that too.
    let files: Vec<String> = names(repo, &["diff", "--cached", "--name-only", "--diff-filter=ACMR", "-z", "--", &known])?.into_iter().filter(|file| same(&format!(":(top,literal){file}"))).collect();

    git(Some(repo), &[&["lfs", "track"][..], if end.is_some() { &[] } else { &["--filename"] }, &["--", &name]].concat())?;
    let after = fs::read_to_string(&list).map_err(text)?;
    let lines: Vec<String> = after.lines().filter(|line| !before.lines().any(|old| old == *line)).map(Into::into).collect();
    if lines.is_empty() {
        return Err(format!("Git LFS keeps {name} already."));
    }
    // Git LFS ends every line the way this computer does, also those of your own.
    let end = if before.contains("\r\n") { "\r\n" } else { "\n" };
    fs::write(&list, after.lines().flat_map(|line| [line, end]).collect::<String>()).map_err(text)?;
    let undo = Act::Small { lines, files, staged };
    settle(repo, &undo).map(|_| undo)
}

/// Takes that back.
pub fn untrack(repo: &str, undo: &Act) -> Res<()> {
    if let Act::Small { lines, .. } = undo {
        strike(&Path::new(repo).join(".gitattributes"), lines)?;
    }
    settle(repo, undo)
}

/// Stages again what depends on that file, and the file itself, or others would only get the lines about a big one.
fn settle(repo: &str, undo: &Act) -> Res<()> {
    let Act::Small { files, staged, .. } = undo else { return Ok(()) };
    if *staged {
        git(Some(repo), &["add", "-A", "--", ".gitattributes"])?;
    }
    on_files(repo, &["add", "--renormalize"], files)
}

/// A file somebody keeps for themselves on the host, so nobody else pushes changes to it.
#[derive(Debug, PartialEq, Serialize)]
pub struct Lock {
    id: String,
    path: String,
    who: String,
    mine: bool,
}

#[derive(Deserialize)]
struct Owner {
    name: String,
}

#[derive(Deserialize)]
struct Held {
    id: String,
    path: String,
    owner: Option<Owner>,
}

#[derive(Deserialize)]
struct Page {
    ours: Option<Vec<Held>>,
    theirs: Option<Vec<Held>>,
}

pub fn locks(repo: &str, account: &Account) -> Res<Vec<Lock>> {
    let said = call(Some(repo), &["lfs", "locks", "--verify", "--json"], account).map_err(|e| explain(e, account, shut(account)))?;
    let Page { ours, theirs } = serde_json::from_str(&said).map_err(text)?;
    let all = |list: Option<Vec<Held>>, mine| list.unwrap_or_default().into_iter().map(move |it| Lock { id: it.id, path: it.path, who: it.owner.map(|o| o.name).unwrap_or_default(), mine });
    let mut locks: Vec<Lock> = all(ours, true).chain(all(theirs, false)).collect();
    locks.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(locks)
}

pub fn lock(repo: &str, account: &Account, file: &str) -> Res<()> {
    inside(repo, file)?;
    call(Some(repo), &["lfs", "lock", "--", file], account).map(drop).map_err(|e| match e.to_lowercase() {
        low if low.contains("already") => format!("Somebody has locked {file} already."),
        low if ["not support", "not implemented", "status 404", "status 501"].iter().any(|words| low.contains(words)) => format!("{} can't lock files.", account.host),
        _ => explain(e, account, shut(account)),
    })
}

/// With `force` it takes away the lock of somebody else.
pub fn unlock(repo: &str, account: &Account, id: &str, file: &str, force: bool) -> Res<()> {
    // Git LFS only looks at this when it gets the name instead of the ID, and by name it can take the wrong one.
    if !force && !git(Some(repo), &["--literal-pathspecs", "status", "--porcelain", "--", file])?.is_empty() {
        return Err(format!("You changed {file}. Commit or discard that first, then unlock it."));
    }
    let id = format!("--id={id}");
    call(Some(repo), &[&["lfs", "unlock", &id][..], if force { &["--force"] } else { &[] }].concat(), account).map(drop).map_err(|e| match e.to_lowercase() {
        low if low.contains("admin") || low.contains("must own") => "Only an admin of this repo can take away the lock of somebody else.".into(),
        _ => explain(e, account, shut(account)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        store::tests::{account, commit_file, fixture},
        work::{self, Of},
    };

    #[test]
    fn a_kind_of_file_goes_into_git_lfs_and_back() {
        let f = fixture("lfs track");
        let track = |file: &str, kind| f.store.act(&f.repo, Act::Big { file: file.into(), kind });
        if !installed() {
            eprintln!("skipped, there is no Git LFS here");
            assert!(track("film.mp4", true).unwrap_err().starts_with("[lfs] "));
            return;
        }
        let run = |args: &[&str]| git(Some(&f.repo), args).unwrap();
        let write = |name: &str, what: &str| fs::write(Path::new(&f.repo).join(name), what).unwrap();
        let staged = |name: &str| run(&["cat-file", "blob", &format!(":{name}")]);
        commit_file(&f.repo, "old.mp4", "old film");
        write("film.mp4", "a film");
        write("twice.mp4", "first");
        run(&["add", "."]);
        write("twice.mp4", "second");

        let undo = track("film.mp4", true).unwrap().undo.unwrap();
        assert_eq!(run(&["show", ":.gitattributes"]), "*.mp4 filter=lfs diff=lfs merge=lfs -text\n", "it goes along with the commit");
        assert_eq!(kinds(&f.repo), ["*.mp4"]);
        assert_eq!(pointer(&staged("film.mp4")).map(|p| p.size), Some(6));
        assert_eq!(staged("twice.mp4"), "first", "it changed since then");
        assert!(track("film.mp4", true).unwrap_err().contains("already"));
        f.store.act(&f.repo, undo).unwrap();
        assert_eq!(staged("film.mp4"), "a film");
        assert!(git(Some(&f.repo), &["cat-file", "-e", ":.gitattributes"]).is_err() && !Path::new(&f.repo).join(".gitattributes").exists());
        assert_eq!(run(&["status", "--short"]), "A  film.mp4\nAM twice.mp4\n");

        // One file by its name, below lines of your own that aren't staged.
        for own in ["*.txt text\n", "*.txt text\r\n"] {
            write(".gitattributes", own);
            let undo = track("my film [1].mp4", false).unwrap().undo.unwrap();
            assert!(keeps(&f.repo, "my film [1].mp4") && !keeps(&f.repo, "my film 1.mp4"));
            assert!(git(Some(&f.repo), &["cat-file", "-e", ":.gitattributes"]).is_err());
            let now = || fs::read_to_string(Path::new(&f.repo).join(".gitattributes")).unwrap();
            assert!(now().starts_with(own), "{:?}", now());
            f.store.act(&f.repo, undo).unwrap();
            assert_eq!(now(), own);
        }

        fs::write(Path::new(&f.repo).join(".git/hooks/pre-push"), "#!/bin/sh\nmake test\n").unwrap();
        assert!(track("film.mp4", true).unwrap_err().contains("git lfs pre-push"));
        assert!(track("../film.mp4", true).is_err());
    }

    /// A host that only knows locks, and who asks by what `ssh` got from it.
    #[cfg(unix)]
    #[test]
    fn files_are_locked_on_the_host() {
        use std::{io::{BufRead, BufReader, Read, Write}, net::TcpListener};
        if !installed() {
            return eprintln!("skipped, there is no Git LFS here");
        }
        let f = fixture("lfs lock");
        let id = f.store.save_account(account("work")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&id)).unwrap();
        commit_file(&f.repo, "logo.psd", "a logo");
        let host = TcpListener::bind("127.0.0.1:0").unwrap();
        let fake = format!(
            r#"f() {{ [ "$1" = -G ] && return 0; case "$*" in *git-lfs-authenticate*) echo '{{"href":"http://127.0.0.1:{}/lfs"}}';; *) return 1;; esac; }}; f"#,
            host.local_addr().unwrap().port()
        );
        crate::sync::FAKES.lock().unwrap().insert(f.root.clone(), fake);
        std::thread::spawn(move || {
            let mut held = vec![("7".to_string(), "art/film.mp4".to_string(), "ben")];
            for stream in host.incoming() {
                let mut stream = BufReader::new(stream.unwrap());
                let (mut first, mut size) = (String::new(), 0);
                stream.read_line(&mut first).unwrap();
                loop {
                    let mut line = String::new();
                    stream.read_line(&mut line).unwrap();
                    size = line.to_lowercase().strip_prefix("content-length:").map_or(size, |n| n.trim().parse().unwrap());
                    if line.trim().is_empty() {
                        break;
                    }
                }
                let mut body = vec![0; size];
                stream.read_exact(&mut body).unwrap();
                let body: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
                let one = |(id, path, who): &(String, String, &str)| serde_json::json!({ "id": id, "path": path, "locked_at": "2026-12-20T08:00:00Z", "owner": { "name": who } });
                let of = |mine: bool| held.iter().filter(|it| (it.2 == "ann") == mine).map(one).collect::<Vec<_>>();
                let (code, said) = if first.contains("/verify") {
                    (200, serde_json::json!({ "ours": of(true), "theirs": of(false) }))
                } else if let Some(id) = first.split("/locks/").nth(1).and_then(|rest| rest.strip_suffix("/unlock HTTP/1.1\r\n")) {
                    let at = held.iter().position(|it| it.0 == id).unwrap();
                    if held[at].2 == "ann" || body["force"] == true {
                        (200, serde_json::json!({ "lock": one(&held.remove(at)) }))
                    } else {
                        (403, serde_json::json!({ "message": "You must have admin access to force delete a lock" }))
                    }
                } else if let Some(path) = body["path"].as_str() {
                    match held.iter().find(|it| it.1 == path) {
                        Some(it) => (409, serde_json::json!({ "lock": one(it), "message": "already created lock" })),
                        None => {
                            held.push((format!("{}", 10 + held.len()), path.into(), "ann"));
                            (201, serde_json::json!({ "lock": one(&held[held.len() - 1]) }))
                        }
                    }
                } else {
                    (200, serde_json::json!({ "locks": held.iter().map(one).collect::<Vec<_>>() }))
                };
                let said = said.to_string();
                write!(stream.get_mut(), "HTTP/1.1 {code} x\r\nContent-Type: application/vnd.git-lfs+json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{said}", said.len()).unwrap();
            }
        });
        let all = || f.store.locks(&f.repo).unwrap().into_iter().map(|it| (it.path, it.who, it.mine)).collect::<Vec<_>>();
        let film = || ("art/film.mp4".to_string(), "ben".to_string(), false);
        assert_eq!(all(), [film()]);
        f.store.lock_file(&f.repo, "logo.psd").unwrap();
        assert_eq!(all(), [film(), ("logo.psd".into(), "ann".into(), true)]);
        assert_eq!(f.store.lock_file(&f.repo, "art/film.mp4"), Err("Somebody has locked art/film.mp4 already.".into()));

        let ids: Vec<String> = f.store.locks(&f.repo).unwrap().into_iter().map(|it| it.id).collect();
        assert!(f.store.unlock_file(&f.repo, &ids[0], "art/film.mp4", false).unwrap_err().starts_with("Only an admin"));
        fs::write(Path::new(&f.repo).join("logo.psd"), "another").unwrap();
        assert!(f.store.unlock_file(&f.repo, &ids[1], "logo.psd", false).unwrap_err().starts_with("You changed logo.psd"));
        git(Some(&f.repo), &["checkout", "-q", "logo.psd"]).unwrap();
        f.store.unlock_file(&f.repo, &ids[1], "logo.psd", false).unwrap();
        f.store.unlock_file(&f.repo, &ids[0], "art/film.mp4", true).unwrap();
        assert_eq!(all(), []);
    }

    #[test]
    fn a_big_file_shows_its_size_and_not_the_lines_about_it() {
        let f = fixture("lfs");
        let about = |letter: &str, size: u32| format!("{FIRST}\noid sha256:{}\nsize {size}\n", letter.repeat(64));
        // As they are in git, without the program that turns them into the file.
        commit_file(&f.repo, "film.mp4", &about("a", 1200));
        commit_file(&f.repo, "logo.png", &about("b", 5));
        commit_file(&f.repo, "film.mp4", &about("c", 3400));
        let id = git(Some(&f.repo), &["rev-parse", "HEAD"]).unwrap().trim().to_string();
        let of = |file: &str, commit: &str| Of { file: file.into(), from: None, staged: false, new: false, commit: Some(commit.into()), base: None, blind: false };
        let diff = work::diff(&f.repo, &of("film.mp4", &id)).unwrap();
        assert_eq!((diff.kind, diff.lfs, diff.hunks.len()), ("lfs", Some([Some(1200), Some(3400)]), 0));

        let before = git(Some(&f.repo), &["rev-parse", "HEAD^"]).unwrap().trim().to_string();
        let logo = work::diff(&f.repo, &of("logo.png", &before)).unwrap();
        assert_eq!((logo.kind, logo.lfs), ("image", Some([None, Some(5)])));
        assert!(work::picture(&f.repo, &of("logo.png", &before), true).unwrap_err().contains("isn't on this computer yet"));
        let dir = Path::new(&f.repo).join(".git/lfs/objects/bb/bb");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("b".repeat(64)), "image").unwrap();
        assert_eq!(work::picture(&f.repo, &of("logo.png", &before), true).unwrap(), b"image");

        assert!(!keeps(&f.repo, "new.mp4"));
        fs::write(Path::new(&f.repo).join(".gitattributes"), "*.mp4 filter=lfs diff=lfs merge=lfs -text\n").unwrap();
        assert!(keeps(&f.repo, "new.mp4") && !keeps(&f.repo, "new.txt"));
        fs::write(Path::new(&f.repo).join("new.mp4"), "0123456789").unwrap();
        let new = work::diff(&f.repo, &Of { commit: None, new: true, ..of("new.mp4", "") }).unwrap();
        assert_eq!((new.kind, new.lfs), ("lfs", Some([None, Some(10)])));
        assert!(pointer("version https://git-lfs.github.com/spec/v1\noid sha256:../../x\nsize 1\n").is_none());
    }
}
