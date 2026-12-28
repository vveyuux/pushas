//! Changes as a file: commits and what isn't in one yet, to send to someone without a host, and what comes back that way.

use crate::{
    fix::{feed, halfway, pipe},
    store::{command, git, git_dirs, text, Res},
    sync::{hidden, names, on_branch},
    work::{ended, hex, known, run, Act, Done},
};
use std::{fs, path::Path};

/// Writes commits, from old to new, or without any what changed in these files. No files means all of them.
pub fn save(repo: &str, ids: &[String], files: &[String], to: &str) -> Res<()> {
    let target = Path::new(to);
    if !target.is_absolute() || !target.extension().is_some_and(|end| end == "patch" || end == "diff") {
        return Err("A patch is saved in a file that ends in .patch or .diff.".into());
    }
    let mut all = vec![];
    for id in ids {
        let one = feed(repo, &["format-patch", "--stdout", "--no-signature", "--binary", "-1", hex(id)?], b"")?;
        if one.is_empty() {
            return Err("A merge has no changes of its own, so it can't be in a patch.".into());
        }
        all.extend(one);
    }
    if ids.is_empty() {
        all = changes(repo, files)?;
    }
    fs::write(target, all).map_err(|e| format!("Can't write {to}: {e}"))
}

/// All that changed since the last commit, new files too. It adds them to a copy of the index, so what is staged stays that.
fn changes(repo: &str, files: &[String]) -> Res<Vec<u8>> {
    known(repo, "HEAD").map_err(|_| "Make a first commit here before you save a patch.")?;
    let dir = git_dirs(repo).0;
    let copy = dir.join("pushas-index");
    fs::copy(dir.join("index"), &copy).map_err(text)?;
    let all = [".".to_string()];
    let files = if files.is_empty() { &all[..] } else { files };
    let git = |args: &[&str]| {
        let mut git = command("git");
        git.args(["-C", repo, "--literal-pathspecs"]).args(args).env("GIT_INDEX_FILE", &copy);
        git
    };
    let done = pipe(git(&["add", "-A", "--pathspec-from-file=-", "--pathspec-file-nul"]).env("GIT_LITERAL_PATHSPECS", "1"), files.join("\0").as_bytes())
        .and_then(|_| pipe(git(&["diff", "--cached", "--binary", "--no-ext-diff", "--no-textconv", "--no-color", "--src-prefix=a/", "--dst-prefix=b/", "HEAD", "--"]).args(files), b""));
    let _ = fs::remove_file(&copy);
    match done? {
        none if none.is_empty() => Err("Nothing changed since the last commit.".into()),
        patch => Ok(patch),
    }
}

/// Takes a patch in: one of commits becomes those commits, any other changes the files.
pub fn receive(repo: &str, file: &str) -> Res<Done> {
    halfway([git_dirs(repo).0])?;
    let patch = fs::read(file).map_err(|e| format!("Can't read {file}: {e}"))?;
    let has = |words: &[u8]| patch.windows(words.len()).any(|part| part == words);
    if patch.starts_with(b"From ") && has(b"\nSubject: ") {
        on_branch(repo)?;
        let head = known(repo, "HEAD")?;
        // "<more>\t<less>\t<name>", or without the name and then the old and the new one. With --3way git writes over what it ignores.
        let files = names(repo, &["apply", "--numstat", "-z", file]).unwrap_or_default();
        let files: Vec<String> = files.iter().filter_map(|entry| entry.rsplit('\t').next()).filter(|name| !name.is_empty()).map(Into::into).collect();
        hidden(repo, &files).map_err(String::from)?;
        let mut done = ended(repo, run(repo, &["am", "-q", "--3way", "--keep-cr", "--keep-non-patch", file])).map_err(unfit)?;
        let now = known(repo, "HEAD")?;
        if !done.clash {
            if now == head {
                return Err("Those changes are here already.".into());
            }
            done.undo = Some(Act::Rewind { from: now, to: head, staged: false });
        }
        return Ok(done);
    }
    if !has(b"\n+++ ") && !has(b"diff --git ") && !patch.starts_with(b"--- ") {
        return Err("There are no changes in this file, so it is no patch.".into());
    }
    // Git changes all of the files or none.
    feed(repo, &["apply", "--whitespace=nowarn", "-"], &patch).map_err(unfit)?;
    let id = feed(repo, &["hash-object", "-w", "--stdin"], &patch)?;
    Ok(Done { undo: Some(Act::Patch { id: String::from_utf8_lossy(&id).trim().into(), back: true }), ..Default::default() })
}

fn unfit(e: String) -> String {
    if e.contains("Dirty index") {
        return crate::sync::Stopped::Dirty(vec![]).into();
    }
    let why = e.lines().map(|line| line.trim_start_matches("git failed: ")).find_map(|line| line.strip_prefix("error: "));
    if e.starts_with('[') { e } else { why.map_or(e.clone(), |why| format!("This patch doesn't fit the files here: {why}")) }
}

/// The name for a patch of this commit, as git would call it.
pub fn name(repo: &str, id: &str) -> Res<String> {
    Ok(git(Some(repo), &["log", "-1", "--no-show-signature", "--format=%f", hex(id)?])?.trim().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        clash,
        store::tests::{commit_file, fixture, read as content},
        work::{act, read},
    };

    #[test]
    fn commits_and_changes_go_through_a_file() {
        let f = fixture("parcel");
        let put = |file: &str, text: &str| fs::write(Path::new(&f.repo).join(file), text).unwrap();
        let path = |name: &str| f.root.join(name).to_str().unwrap().to_string();
        let run = |args: &[&str]| git(Some(&f.repo), args).unwrap().trim().to_string();
        let receive = |name: &str| act(&f.repo, Act::Receive { file: path(name) });
        commit_file(&f.repo, "a.txt", "1\n2\n3\n");
        let base = run(&["rev-parse", "HEAD"]);
        commit_file(&f.repo, "windows.txt", "one\r\ntwo\r\n");
        commit_file(&f.repo, "a.txt", "1\n2\nthree\n");
        let ids: Vec<String> = run(&["rev-list", "--reverse", &format!("{base}..HEAD")]).lines().map(Into::into).collect();
        assert!(save(&f.repo, &ids, &[], "out.patch").is_err() && save(&f.repo, &ids, &[], &path("out.sh")).is_err());
        save(&f.repo, &ids, &[], &path("two.patch")).unwrap();
        assert_eq!(name(&f.repo, &ids[0]).unwrap(), "windows.txt");

        run(&["reset", "-q", "--hard", &base]);
        let done = receive("two.patch").unwrap();
        assert_eq!((run(&["rev-list", "--count", &format!("{base}..HEAD")]).as_str(), content(&f.repo, "windows.txt").as_str()), ("2", "one\r\ntwo\r\n"));
        assert_eq!(receive("two.patch").unwrap_err(), "Those changes are here already.");
        act(&f.repo, done.undo.unwrap()).unwrap();
        assert_eq!(run(&["rev-parse", "HEAD"]), base);

        // Both sides changed the same line.
        commit_file(&f.repo, "a.txt", "1\n2\nDREI\n");
        assert!(receive("two.patch").unwrap().clash);
        let halfway = read(&f.repo).unwrap().halfway.unwrap();
        assert_eq!((halfway.what, halfway.theirs.as_str(), halfway.at, halfway.of, halfway.abort), ("patch", "a.txt", 2, 2, true));
        clash::take(&f.repo, "a.txt", "theirs").unwrap();
        assert!(!clash::go_on(&f.repo, false).unwrap().clash);
        assert_eq!((content(&f.repo, "a.txt").as_str(), read(&f.repo).unwrap().halfway), ("1\n2\nthree\n", None));
        run(&["reset", "-q", "--hard", "HEAD~2"]);
        assert!(receive("two.patch").unwrap().clash);
        clash::abort(&f.repo).unwrap();
        assert_eq!((content(&f.repo, "a.txt").as_str(), read(&f.repo).unwrap().halfway), ("1\n2\nDREI\n", None));

        // What isn't in a commit, a new file too, and what is staged stays that.
        put("a.txt", "0\n1\n2\nDREI\n");
        put("ร้าน กาแฟ.txt", "new\n");
        put("other.txt", "x\n");
        run(&["add", "other.txt"]);
        save(&f.repo, &[], &["a.txt".into(), "ร้าน กาแฟ.txt".into()], &path("now.diff")).unwrap();
        let work = read(&f.repo).unwrap();
        assert_eq!((work.staged.len(), work.changed.len()), (1, 2));
        assert!(!fs::read_to_string(path("now.diff")).unwrap().contains("other.txt"));
        assert!(receive("now.diff").unwrap_err().starts_with("This patch doesn't fit the files here: "));
        run(&["checkout", "-q", "a.txt"]);
        fs::remove_file(Path::new(&f.repo).join("ร้าน กาแฟ.txt")).unwrap();
        let done = receive("now.diff").unwrap();
        assert_eq!((content(&f.repo, "a.txt").as_str(), content(&f.repo, "ร้าน กาแฟ.txt").as_str()), ("0\n1\n2\nDREI\n", "new\n"));
        act(&f.repo, done.undo.unwrap()).unwrap();
        assert_eq!((content(&f.repo, "a.txt").as_str(), Path::new(&f.repo).join("ร้าน กาแฟ.txt").exists()), ("1\n2\nDREI\n", false));
        fs::write(path("no.patch"), "hello\n").unwrap();
        assert!(receive("no.patch").unwrap_err().contains("it is no patch"));
        save(&f.repo, &[], &[], &path("all.patch")).unwrap();
        assert!(fs::read_to_string(path("all.patch")).unwrap().contains("other.txt"));
    }

    #[test]
    fn a_patch_never_writes_over_what_git_ignores() {
        let f = fixture("parcel ignored");
        let run = |args: &[&str]| git(Some(&f.repo), args).unwrap().trim().to_string();
        commit_file(&f.repo, ".gitignore", ".env\n");
        commit_file(&f.repo, ".env", "theirs\n");
        let file = f.root.join("env.patch").to_str().unwrap().to_string();
        save(&f.repo, &[run(&["rev-parse", "HEAD"])], &[], &file).unwrap();
        run(&["reset", "-q", "--hard", "HEAD~1"]);
        fs::write(Path::new(&f.repo).join(".env"), "mine\n").unwrap();
        assert!(act(&f.repo, Act::Receive { file }).unwrap_err().starts_with("[ignored] .env would be written over"));
        assert_eq!((content(&f.repo, ".env").as_str(), read(&f.repo).unwrap().halfway), ("mine\n", None));
    }
}
