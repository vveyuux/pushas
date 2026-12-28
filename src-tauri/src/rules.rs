//! The .gitignore of a repo as one text to write in, and what every version of it would keep out.

use crate::{
    begin,
    store::{text, Res},
    sync::names,
    work::{on_files, put_back, Act, Done},
};
use serde::Serialize;
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

const MOST: usize = 200; // more than that nobody reads

#[derive(Debug, Serialize)]
pub struct Rules {
    /// None when there is no such file yet.
    text: Option<String>,
    /// What a new project begins with.
    usual: &'static str,
}

/// Some paths, and how many there are of them. A folder ends in a slash.
#[derive(Debug, PartialEq, Serialize)]
pub struct Few {
    pub list: Vec<String>,
    pub count: usize,
}

impl From<Vec<String>> for Few {
    fn from(mut list: Vec<String>) -> Self {
        let count = list.len();
        list.truncate(MOST);
        Self { list, count }
    }
}

/// What a text would do as .gitignore.
#[derive(Debug, Serialize)]
pub struct Tried {
    pub out: Few,
    /// Not in git and not kept out.
    pub loose: Few,
    /// It would keep these out, but git has them already. All of them, to take them out.
    pub known: Vec<String>,
}

const NAME: &str = ".gitignore";

/// As a page writes it, with only \n at the end of a line.
fn read(repo: &str) -> Res<Option<String>> {
    match fs::read(Path::new(repo).join(NAME)) {
        Ok(bytes) => String::from_utf8(bytes).map(Some).map_err(|_| format!("{NAME} isn't valid text.")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Can't read {NAME}: {e}")),
    }
}
fn plain(text: &str) -> String {
    text.replace("\r\n", "\n")
}

pub fn rules(repo: &str) -> Res<Rules> {
    Ok(Rules { text: read(repo)?.as_deref().map(plain), usual: begin::IGNORE })
}

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Changes nothing. Git itself says what the text means.
pub fn try_out(repo: &str, rules: &str) -> Res<Tried> {
    static TURN: AtomicUsize = AtomicUsize::new(0);
    let temp = Temp(std::env::temp_dir().join(format!("pushas-{}-{}.gitignore", std::process::id(), TURN.fetch_add(1, Ordering::Relaxed))));
    fs::write(&temp.0, rules).map_err(text)?;
    let from = format!("--exclude-from={}", temp.0.display());
    let list = |args: &[&str]| names(repo, &[&["ls-files", "-z"], args, &[&from]].concat());
    // Without a line nothing is out, and git would go through all of node_modules to say so.
    let blank = rules.lines().all(|line| line.trim().is_empty() || line.starts_with('#'));
    let said = |args: &[&str]| if blank { Ok(vec![]) } else { list(args) };
    // Other files keep things out too: one in a folder, the one for all your repos, or .git/info/exclude.
    // Those are out now, and not because of this file.
    let standard = || names(repo, &["ls-files", "-z", "-o", "--directory", "--no-empty-directory", "--exclude-standard"]);
    let file = Path::new(repo).join(NAME);
    let own = || if file.exists() { names(repo, &["ls-files", "-z", "-o", "-i", "--directory", &format!("--exclude-from={}", file.display())]) } else { Ok(vec![]) };
    // All at once, as in a big repo each of them takes a while.
    let (loose, now, mine, out, known) = std::thread::scope(|all| {
        let now = all.spawn(standard);
        let mine = all.spawn(own);
        let out = all.spawn(|| said(&["-o", "-i", "--directory"]));
        let known = all.spawn(|| said(&["-c", "-i"]));
        (list(&["-o", "--directory", "--no-empty-directory"]), now.join().unwrap(), mine.join().unwrap(), out.join().unwrap(), known.join().unwrap())
    });
    let (mut loose, now, mine) = (loose?, now?, mine?);
    loose.retain(|path| now.contains(path) || now.iter().chain(&mine).any(|it| it.starts_with(path) || path.starts_with(it)));
    Ok(Tried { out: out?.into(), loose: loose.into(), known: known? })
}

/// `seen` is what it was when it was opened, so nobody's lines get lost. `out` goes out of git and stays on the disk, `back` comes back.
pub fn write(repo: &str, text: Option<String>, seen: Option<String>, out: Vec<String>, back: &[String]) -> Res<Done> {
    let raw = read(repo)?;
    let before = raw.as_deref().map(plain);
    if before != seen {
        return Err(format!("{NAME} was changed in the meantime. Open it again to see how it is now."));
    }
    let text = text.map(|text| plain(&text)).filter(|text| !text.trim().is_empty()).map(|text| if text.ends_with('\n') { text } else { text + "\n" });
    on_files(repo, &["rm", "-q", "--cached"], &out)?;
    let file = Path::new(repo).join(NAME);
    let done = match &text {
        Some(text) => fs::write(&file, if raw.is_some_and(|raw| raw.contains("\r\n")) { text.replace('\n', "\r\n") } else { text.clone() }),
        None if before.is_some() => fs::remove_file(&file),
        None => Ok(()),
    };
    done.map_err(|e| {
        let _ = put_back(repo, &out);
        format!("Can't write {NAME}: {e}")
    })?;
    put_back(repo, back)?;
    Ok(Done { undo: Some(Act::Rules { text: before, seen: text, out: vec![], back: out }), ..Default::default() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{git, tests::{commit_file, fixture}};

    #[test]
    fn a_text_says_what_it_would_keep_out() {
        let f = fixture("rules try");
        let put = |name: &str| {
            let file = Path::new(&f.repo).join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "x\n").unwrap();
        };
        for name in ["logs/new.log", "build/deep/a.o", "notes.txt", "web/in/b.map"] {
            put(name);
        }
        commit_file(&f.repo, "logs/kept.log", "x\n");
        commit_file(&f.repo, "web/.gitignore", "*.map\n");
        let all = |list: &[&str]| Few::from(list.iter().map(|s| s.to_string()).collect::<Vec<_>>());

        let none = try_out(&f.repo, "").unwrap();
        assert_eq!((none.out, none.known.len()), (all(&[]), 0));
        assert_eq!(none.loose, all(&["build/", "logs/new.log", "notes.txt"]), "a file in web/ keeps the map out");
        let some = try_out(&f.repo, "build/\n*.log").unwrap();
        assert_eq!((some.out, some.loose, some.known), (all(&["build/", "logs/new.log"]), all(&["notes.txt"]), vec!["logs/kept.log".to_string()]));

        // What is in the file now doesn't count, only the text.
        fs::write(Path::new(&f.repo).join(NAME), "notes.txt\n").unwrap();
        assert!(try_out(&f.repo, "build/").unwrap().loose.list.contains(&"notes.txt".to_string()));
    }

    #[test]
    fn it_is_written_and_taken_back() {
        let f = fixture("rules write");
        let file = Path::new(&f.repo).join(NAME);
        let now = || fs::read_to_string(&file).unwrap();
        fs::create_dir(Path::new(&f.repo).join("logs")).unwrap();
        commit_file(&f.repo, "logs/kept.log", "x\n");
        let act = |act: Act| f.store.act(&f.repo, act);
        let write = |text: &str, seen: Option<&str>, out: &[&str]| act(Act::Rules { text: Some(text.into()), seen: seen.map(Into::into), out: out.iter().map(|s| s.to_string()).collect(), back: vec![] });
        let known = || git(Some(&f.repo), &["ls-files"]).unwrap();

        let undo = write("*.log", None, &["logs/kept.log"]).unwrap().undo.unwrap();
        assert_eq!((now().as_str(), known().as_str()), ("*.log\n", ""));
        assert!(Path::new(&f.repo).join("logs/kept.log").exists());
        act(undo).unwrap();
        assert_eq!((file.exists(), known().as_str()), (false, "logs/kept.log\n"));
        assert_eq!(git(Some(&f.repo), &["status", "--short"]).unwrap(), "");

        // The page has no \r, the file keeps its own.
        fs::write(&file, "a\r\nb\r\n").unwrap();
        assert_eq!(rules(&f.repo).unwrap().text.as_deref(), Some("a\nb\n"));
        let undo = write("a\nb\nc", Some("a\nb\n"), &[]).unwrap().undo.unwrap();
        assert_eq!(now(), "a\r\nb\r\nc\r\n");
        assert!(write("d", Some("a\nb\n"), &[]).unwrap_err().contains("in the meantime"));
        act(undo).unwrap();
        assert_eq!(now(), "a\r\nb\r\n");
        let undo = write(" \n", Some("a\nb\n"), &[]).unwrap().undo.unwrap();
        assert!(!file.exists(), "an empty one is none");
        act(undo).unwrap();
        assert_eq!(now(), "a\nb\n");
    }
}
