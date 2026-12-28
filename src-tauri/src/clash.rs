//! Files both sides changed: what each side says, choosing between them, and going on or back.

use crate::{
    fix::{feed, state, SQUASH},
    hunt,
    store::{command as program, git, git_dirs, text, Res},
    sync::{names, tag},
    trash,
    work::{self, clashing, hex, inside, notes, refused, run, unchecked, Done, Work},
};
use serde::Serialize;
use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
};

/// Something git waits for the end of.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Halfway {
    /// `merge`, `squash`, `rebase`, `tidy`, `cherry-pick`, `revert`, `stash`, `patch` or `bisect`.
    /// `tidy` is a rebase that began with `work::Act::Rewrite`.
    pub what: &'static str,
    /// What stands on each side. In a rebase your own commits are theirs, as git sees it.
    pub ours: String,
    pub theirs: String,
    /// Which commit of a rebase it is at, and how many there are.
    pub at: u32,
    pub of: u32,
    /// All of it can be taken back.
    pub abort: bool,
    /// Only for a bisect.
    pub hunt: Option<hunt::Hunt>,
}

/// Holds the stash that clashed when nothing else was changed, so it can be taken back.
pub fn marker(repo: &str) -> PathBuf {
    git_dirs(repo).0.join("pushas-stash")
}

/// Notes that a squash stopped halfway, which branch it takes in and what its commit says. Git itself only notes the last one.
pub fn squashing(repo: &str, name: &str, message: &str) -> Res<()> {
    let dir = git_dirs(repo).0;
    let name = name.trim_start_matches("refs/heads/").trim_start_matches("refs/remotes/").trim_start_matches("refs/tags/");
    fs::write(dir.join("SQUASH_MSG"), message).and_then(|_| fs::write(dir.join(SQUASH), name)).map_err(text)
}

/// A branch on this commit, else what the commit does.
fn name(repo: &str, id: &str) -> String {
    let refs = git(Some(repo), &["for-each-ref", "--count=1", "--format=%(refname:short)", &format!("--points-at={id}"), "refs/heads", "refs/remotes"]);
    let refs = refs.unwrap_or_default();
    if !refs.trim().is_empty() {
        return refs.trim().into();
    }
    git(Some(repo), &["log", "-1", "--no-show-signature", "--format=%s", id]).map(|subject| subject.trim().into()).unwrap_or_default()
}

pub fn halfway(repo: &str, work: &Work) -> Option<Halfway> {
    let dir = git_dirs(repo).0;
    let line = |file: &str| fs::read_to_string(dir.join(file)).map(|text| text.lines().next().unwrap_or_default().trim().to_string()).unwrap_or_default();
    let here = if work.branch.is_empty() { "HEAD".to_string() } else { work.branch.clone() };
    let Some(what) = state(&dir) else {
        let marker = marker(repo);
        if work.clash.is_empty() {
            let _ = fs::remove_file(marker);
            return None;
        }
        return Some(Halfway { what: "stash", ours: here, theirs: "Stash".into(), abort: marker.exists(), ..Default::default() });
    };
    let far = |file: &str| Some(line(file)).filter(|id| hex(id).is_ok()).map(|id| name(repo, &id)).unwrap_or_default();
    if what == "rebase" && work::noted(repo) {
        let branch = line("rebase-merge/head-name").trim_start_matches("refs/heads/").to_string();
        let theirs = git(Some(repo), &["log", "-1", "--no-show-signature", "--format=%s", "REBASE_HEAD"]).unwrap_or_default().trim().to_string();
        return Some(Halfway { what: "tidy", ours: branch, theirs, abort: true, ..Default::default() });
    }
    let (ours, theirs, steps) = match what {
        "merge" => (here, far("MERGE_HEAD"), None),
        "squash" => (here, line(SQUASH), None),
        "cherry-pick" => (here, far("CHERRY_PICK_HEAD"), None),
        "revert" => (here, far("REVERT_HEAD"), None),
        "rebase" => {
            let (state, at, of) = if dir.join("rebase-merge").exists() { ("rebase-merge", "msgnum", "end") } else { ("rebase-apply", "next", "last") };
            let branch = line(&format!("{state}/head-name")).trim_start_matches("refs/heads/").to_string();
            let step = |file: &str| line(&format!("{state}/{file}")).parse().unwrap_or(0);
            (far(&format!("{state}/onto")), branch, Some((step(at), step(of))))
        }
        "patch" => {
            let about = fs::read_to_string(dir.join("rebase-apply/info")).unwrap_or_default();
            let subject = about.lines().find_map(|line| line.strip_prefix("Subject: ")).unwrap_or_default();
            let step = |file: &str| line(&format!("rebase-apply/{file}")).parse().unwrap_or(0);
            (here, subject.into(), Some((step("next"), step("last"))))
        }
        _ => {
            let hunt = hunt::look(repo).unwrap_or_default();
            return Some(Halfway { what, ours: line("BISECT_START"), abort: true, hunt: Some(hunt), ..Default::default() });
        }
    };
    let (at, of) = steps.unwrap_or_default();
    Some(Halfway { what, ours, theirs, at, of, abort: true, hunt: None })
}

/// A piece of a file that clashes.
#[derive(Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Part {
    Same { same: String },
    /// `base` is how it was before both, when git wrote that down.
    Clash { ours: String, base: Option<String>, theirs: String },
}

#[derive(Debug, Serialize)]
pub struct Clash {
    /// `text`, `binary`, `big`, or `unclear` when a line looks like a mark. Only a text has parts.
    kind: &'static str,
    parts: Vec<Part>,
    /// Another one after the file changed.
    seen: String,
    /// The sides that still have the file. The other one deleted it.
    ours: bool,
    theirs: bool,
}

enum Raw {
    Same(Vec<u8>),
    Clash { ours: Vec<u8>, base: Option<Vec<u8>>, theirs: Vec<u8> },
}

/// How long the marks in a file are. A repo can set that, for files where seven of a sign mean something.
fn marked(repo: &str, file: &str) -> usize {
    let set = git(Some(repo), &["check-attr", "-z", "conflict-marker-size", "--", file]).unwrap_or_default();
    set.split('\0').nth(2).and_then(|size| size.parse().ok()).filter(|size| *size > 0).unwrap_or(7)
}

/// Whether a line between two sides is in there twice, as under a heading. Then nobody can tell where one ends.
fn unclear(parts: &[Raw], size: usize) -> bool {
    let line = |side: &[u8]| side.split(|b| *b == b'\n').any(|line| line.strip_suffix(b"\r").unwrap_or(line) == vec![b'='; size]);
    parts.iter().any(|part| matches!(part, Raw::Clash { ours, base, theirs } if line(ours) || line(theirs) || base.as_ref().is_some_and(|base| line(base))))
}

/// Reads the marks git leaves in a file. Without the last one of a clash, it's all text.
fn cut(bytes: &[u8], size: usize) -> Vec<Raw> {
    let mark = |line: &[u8], sign: u8| line.len() > size && line[..size].iter().all(|b| *b == sign) && matches!(line[size], b' ' | b'\r' | b'\n');
    let (mut parts, mut same) = (Vec::new(), Vec::new());
    let mut open: Option<([Vec<u8>; 3], usize, Vec<u8>)> = None; // the sides, which one it is in, and all of it as it was
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        let Some((sides, at, raw)) = &mut open else {
            if mark(line, b'<') {
                open = Some((Default::default(), 0, line.to_vec()));
            } else {
                same.extend_from_slice(line);
            }
            continue;
        };
        raw.extend_from_slice(line);
        if *at == 0 && mark(line, b'|') {
            *at = 1;
        } else if *at < 2 && mark(line, b'=') {
            (*at, sides[1]) = (2, if *at == 1 { [b"|", &sides[1][..]].concat() } else { vec![] });
        } else if *at == 2 && (mark(line, b'>') || line == vec![b'>'; size]) {
            let [ours, base, theirs] = std::mem::take(sides);
            if !same.is_empty() {
                parts.push(Raw::Same(std::mem::take(&mut same)));
            }
            parts.push(Raw::Clash { ours, base: base.strip_prefix(b"|").map(Into::into), theirs });
            open = None;
        } else {
            sides[*at].extend_from_slice(line);
        }
    }
    if let Some((.., raw)) = open {
        same.extend(raw);
    }
    if !same.is_empty() {
        parts.push(Raw::Same(same));
    }
    parts
}

fn hash(bytes: &[u8]) -> String {
    let mut hash = DefaultHasher::new();
    bytes.hash(&mut hash);
    format!("{:x}", hash.finish())
}

/// Which of the three versions there are: 1 is the one before both, 2 is ours and 3 is theirs.
fn stages(repo: &str, file: &str) -> Res<Vec<u8>> {
    let all = git(Some(repo), &["--literal-pathspecs", "ls-files", "-u", "-z", "--", file])?;
    let stages: Vec<u8> = all.split('\0').filter_map(|entry| entry.split_once('\t')?.0.rsplit(' ').next()?.parse().ok()).collect();
    if stages.is_empty() { Err(format!("{file} has no clash any more.")) } else { Ok(stages) }
}

pub fn read(repo: &str, file: &str) -> Res<Clash> {
    let path = inside(repo, file)?;
    let stages = stages(repo, file)?;
    let bytes = fs::read(path).unwrap_or_default();
    let sides = |kind, parts| Clash { kind, parts, seen: hash(&bytes), ours: stages.contains(&2), theirs: stages.contains(&3) };
    if bytes.contains(&0) {
        return Ok(sides("binary", vec![]));
    }
    if bytes.len() > 4 << 20 {
        return Ok(sides("big", vec![]));
    }
    let say = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
    let size = marked(repo, file);
    let parts = cut(&bytes, size);
    if unclear(&parts, size) {
        return Ok(sides("unclear", vec![]));
    }
    let parts = parts.into_iter().map(|part| match part {
        Raw::Same(same) => Part::Same { same: say(same) },
        Raw::Clash { ours, base, theirs } => Part::Clash { ours: say(ours), base: base.map(say), theirs: say(theirs) },
    });
    Ok(sides("text", parts.collect()))
}

/// Whether somebody worked on a file that clashes, in an editor. It compares with what git makes of the three versions.
fn worked_on(repo: &str, file: &str, path: &Path) -> bool {
    let Ok(now) = fs::read(path) else { return false };
    // The line ends can be others on the disk.
    let plain = |bytes: &[u8]| bytes.iter().copied().filter(|b| *b != b'\r').collect::<Vec<u8>>();
    let sides = [2, 1, 3].map(|stage| feed(repo, &["cat-file", "blob", &format!(":{stage}:{file}")], b"").ok());
    if [&sides[0], &sides[2]].into_iter().flatten().any(|side| plain(side) == plain(&now)) {
        return false;
    }
    let dir = git_dirs(repo).0;
    let copies = [0, 1, 2].map(|n| dir.join(format!("pushas-side-{n}")));
    let written = copies.iter().zip(&sides).try_for_each(|(copy, side)| fs::write(copy, side.as_deref().unwrap_or_default()));
    let size = marked(repo, file);
    // It ends with the number of clashes, so that is no error.
    let made = written.and_then(|_| program("git").args(["-C", repo, "merge-file", "-p", &format!("--marker-size={size}")]).args(&copies).output());
    copies.iter().for_each(|copy| drop(fs::remove_file(copy)));
    // The names behind the marks are others, so only what is between them counts.
    let shape = |bytes: &[u8]| -> Vec<Vec<u8>> {
        cut(&plain(bytes), size).into_iter().flat_map(|part| match part {
            Raw::Same(same) => vec![same],
            Raw::Clash { ours, theirs, .. } => vec![b"<".to_vec(), ours, theirs],
        }).collect()
    };
    !made.is_ok_and(|made| shape(&made.stdout) == shape(&now))
}

/// Takes the whole file from one side, also when that side deleted it. What you wrote in it goes to the trash.
pub fn take(repo: &str, file: &str, side: &str) -> Res<()> {
    let path = inside(repo, file)?;
    let (stage, option) = if side == "ours" { (2, "--ours") } else { (3, "--theirs") };
    let git = |args: &[&str]| run(repo, &[&["--literal-pathspecs"], args, &["--", file]].concat()).map(drop);
    let there = stages(repo, file)?.contains(&stage);
    if worked_on(repo, file, &path) {
        trash::put(&path).map_err(|e| format!("Can't move {file} to the trash: {e}. It stays as it is."))?;
    }
    if there {
        git(&["checkout", "-q", option])?;
        git(&["add", "-A"])
    } else {
        git(&["rm", "-q", "-f"])
    }
}

/// Writes the file with a choice for each clash, and tells git that it is done.
pub fn settle(repo: &str, file: &str, picks: &[String], seen: &str) -> Res<()> {
    let path = inside(repo, file)?;
    let bytes = fs::read(&path).map_err(text)?;
    if hash(&bytes) != seen {
        return Err("This file changed in the meantime. Look at it again, then choose.".into());
    }
    let mut picks = picks.iter();
    let mut all = Vec::new();
    for part in cut(&bytes, marked(repo, file)) {
        match part {
            Raw::Same(same) => all.extend(same),
            Raw::Clash { ours, theirs, .. } => match picks.next().map(|pick| &**pick) {
                Some("ours") => all.extend(ours),
                Some("theirs") => all.extend(theirs),
                Some("both") => {
                    all.extend(ours);
                    all.extend(theirs);
                }
                Some("none") => {}
                Some(own) if own.starts_with('=') => {
                    let ends = |side: &[u8]| side.ends_with(b"\r\n");
                    let mut own = own[1..].replace("\r\n", "\n");
                    if !own.is_empty() && !own.ends_with('\n') {
                        own.push('\n');
                    }
                    all.extend(if ends(&ours) || ends(&theirs) { own.replace('\n', "\r\n") } else { own }.into_bytes());
                }
                _ => return Err("Choose for every clash in this file first.".into()),
            },
        }
    }
    fs::write(&path, all).map_err(text)?;
    resolve(repo, &[file.to_string()])
}

/// Tells git that these are done, after someone changed them in an editor.
pub fn resolve(repo: &str, files: &[String]) -> Res<()> {
    for file in files {
        stages(repo, file)?;
        let left = cut(&fs::read(inside(repo, file)?).unwrap_or_default(), marked(repo, file)).iter().filter(|part| matches!(part, Raw::Clash { .. })).count();
        if left > 0 {
            return Err(tag("marks", format!("{file} still has {left} places with <<<<<<< and >>>>>>>. Choose what stays there first.")));
        }
    }
    for file in files {
        run(repo, &["--literal-pathspecs", "add", "-A", "--", file])?;
    }
    Ok(())
}

/// What git calls it.
fn command(what: &'static str) -> &'static str {
    if what == "patch" { "am" } else { what }
}

/// Goes on after every clash is settled. A rebase can stop again at the next commit.
pub fn go_on(repo: &str, free: bool) -> Res<Done> {
    let left = clashing(repo).len();
    if left > 0 {
        return Err(tag("marks", format!("{left} files still clash. Choose what stays in them first.")));
    }
    let mut step = match state(&git_dirs(repo).0) {
        // As if somebody closed the editor, so git leaves out what it notes there about the clash.
        Some("merge") => run(repo, &[&["commit", "-q"], unchecked(free)].concat()),
        Some("squash") => run(repo, &[&["commit", "-q", "-F", &git_dirs(repo).0.join("SQUASH_MSG").to_string_lossy()], unchecked(free)].concat()),
        // This one makes its commit as you would.
        Some(what) if free && ["CHERRY_PICK_HEAD", "REVERT_HEAD"].iter().any(|file| git_dirs(repo).0.join(file).exists()) => {
            run(repo, &["commit", "-q", "--no-verify"]).and_then(|said| if state(&git_dirs(repo).0).is_some() { run(repo, &[what, "--continue"]) } else { Ok(said) })
        }
        Some("bisect") => Err("Say whether this commit works first.".into()),
        Some(what) => match run(repo, &[command(what), "--continue"]) {
            // Nothing of this commit is left, the other side has it already.
            Err(e) if clashing(repo).is_empty() && ["No changes", "nothing to commit", "is now empty"].iter().any(|words| e.contains(words)) => run(repo, &[command(what), "--skip"]),
            other => other,
        },
        None => Ok(String::new()),
    };
    if step.is_err() && !clashing(repo).is_empty() {
        step = Ok(String::new());
    }
    tidied(repo);
    step.map(|_| Done { clash: !clashing(repo).is_empty(), ..Default::default() }).map_err(refused)
}

/// What a rewrite left for a rebase to read isn't needed after it, nor what a squash noted.
fn tidied(repo: &str) {
    let dir = git_dirs(repo).0;
    if state(&dir).is_none() {
        let _ = fs::remove_file(dir.join(SQUASH));
        let _ = fs::remove_dir_all(notes(repo));
    }
}

/// Puts everything back to before it began.
pub fn abort(repo: &str) -> Res<()> {
    match state(&git_dirs(repo).0) {
        Some("bisect") => hunt::end(repo),
        Some("squash") => run(repo, &["reset", "-q", "--merge"]).map(|_| tidied(repo)),
        Some(what) => {
            let before = work::before(repo);
            run(repo, &[command(what), "--abort"])?;
            tidied(repo);
            before.map_or(Ok(()), |id| work::unmade(repo, &id))
        }
        None => {
            let id = fs::read_to_string(marker(repo)).map_err(|_| "There were other changes here before the stash came, so PushAs can't take it back without those. Choose what stays instead.")?;
            run(repo, &["reset", "-q", "--merge"])?;
            // The new files it brought, when they are still as they came. The stash has them.
            let new = names(repo, &["ls-tree", "-r", "-z", &format!("{}^3", id.trim())]).unwrap_or_default();
            for (blob, file) in new.iter().filter_map(|entry| entry.split_once('\t')).filter_map(|(meta, file)| Some((meta.rsplit(' ').next()?, file))) {
                let path = inside(repo, file)?;
                let now = fs::read(&path).ok().and_then(|bytes| feed(repo, &["hash-object", "--stdin"], &bytes).ok());
                if now.is_some_and(|now| String::from_utf8_lossy(&now).trim() == blob) {
                    fs::remove_file(path).map_err(text)?;
                }
            }
            fs::remove_file(marker(repo)).map_err(text)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        store::tests::{commit_file, fixture, merging, read as content, Fixture},
        work::{act, Act},
    };

    /// main and side both changed a.txt, in two places.
    fn apart(name: &str) -> Fixture {
        let f = fixture(name);
        let lines = |first: &str, last: &str| format!("{first}\n1\n2\n3\n4\n5\n6\n7\n8\n{last}\n");
        commit_file(&f.repo, "a.txt", &lines("top", "end"));
        act(&f.repo, Act::Branch { name: "side".into(), at: "HEAD".into(), switch: true }).unwrap();
        commit_file(&f.repo, "a.txt", &lines("side top", "side end"));
        act(&f.repo, Act::Switch { name: "main".into() }).unwrap();
        commit_file(&f.repo, "a.txt", &lines("main top", "main end"));
        f
    }

    fn now(f: &Fixture) -> Option<Halfway> {
        work::read(&f.repo).unwrap().halfway
    }

    fn subjects(f: &Fixture) -> usize {
        git(Some(&f.repo), &["log", "--format=%s"]).unwrap().lines().count()
    }

    fn pick(f: &Fixture, picks: &[&str]) -> Res<()> {
        let seen = read(&f.repo, "a.txt")?.seen;
        settle(&f.repo, "a.txt", &picks.iter().map(|p| p.to_string()).collect::<Vec<_>>(), &seen)
    }

    #[test]
    fn each_clash_gets_its_own_choice_and_the_merge_goes_on() {
        let f = apart("choose");
        assert!(act(&f.repo, merging("refs/heads/side")).unwrap().clash);
        assert_eq!(now(&f).map(|h| (h.what, h.ours, h.theirs)), Some(("merge", "main".into(), "side".into())));
        let clash = read(&f.repo, "a.txt").unwrap();
        assert_eq!(clash.parts.len(), 3);
        assert_eq!(clash.parts[0], Part::Clash { ours: "main top\n".into(), base: None, theirs: "side top\n".into() });
        assert!(act(&f.repo, Act::Continue).unwrap_err().starts_with("[marks]"));
        assert!(act(&f.repo, Act::Resolve { files: vec!["a.txt".into()] }).unwrap_err().starts_with("[marks]"));
        assert!(act(&f.repo, Act::Commit { message: "x".into(), amend: false }).unwrap_err().starts_with("[halfway]"));
        assert!(pick(&f, &["ours"]).unwrap_err().contains("every clash"));
        pick(&f, &["theirs", "both"]).unwrap();
        assert_eq!(content(&f.repo, "a.txt"), "side top\n1\n2\n3\n4\n5\n6\n7\n8\nmain end\nside end\n");
        assert_eq!(act(&f.repo, Act::Continue).unwrap(), Done::default());
        assert!(now(&f).is_none());
        assert_eq!(git(Some(&f.repo), &["log", "-1", "--format=%B"]).unwrap().trim(), "Merge branch 'side'");
    }

    #[test]
    fn what_you_write_yourself_stays() {
        let f = apart("own");
        act(&f.repo, merging("refs/heads/side")).unwrap();
        pick(&f, &["=mine\nand yours", "="]).unwrap();
        assert_eq!(content(&f.repo, "a.txt"), "mine\nand yours\n1\n2\n3\n4\n5\n6\n7\n8\n");
        act(&f.repo, Act::Abort).unwrap();
        act(&f.repo, merging("refs/heads/side")).unwrap();
        let file = inside(&f.repo, "a.txt").unwrap();
        fs::write(&file, content(&f.repo, "a.txt").replace('\n', "\r\n")).unwrap();
        pick(&f, &["=a\nb", "ours"]).unwrap();
        assert!(content(&f.repo, "a.txt").starts_with("a\r\nb\r\n1\r\n"));
    }

    #[test]
    fn a_file_that_changed_meanwhile_is_not_written_over() {
        let f = apart("meanwhile");
        act(&f.repo, merging("refs/heads/side")).unwrap();
        let seen = read(&f.repo, "a.txt").unwrap().seen;
        fs::write(inside(&f.repo, "a.txt").unwrap(), "done by hand\n").unwrap();
        assert!(settle(&f.repo, "a.txt", &["ours".into(), "ours".into()], &seen).unwrap_err().contains("meantime"));
        act(&f.repo, Act::Resolve { files: vec!["a.txt".into()] }).unwrap();
        act(&f.repo, Act::Continue).unwrap();
        assert_eq!(content(&f.repo, "a.txt"), "done by hand\n");
    }

    #[test]
    fn every_kind_can_be_taken_back() {
        let f = apart("abort");
        let head = || work::read(&f.repo).unwrap().head;
        let (before, side) = (head(), git(Some(&f.repo), &["rev-parse", "side"]).unwrap().trim().to_string());
        let first = git(Some(&f.repo), &["rev-parse", "HEAD~1"]).unwrap().trim().to_string();
        for (what, todo) in [
            ("merge", merging("refs/heads/side")),
            ("rebase", Act::Rebase { name: "refs/heads/side".into() }),
            ("cherry-pick", Act::Pick { ids: vec![side] }),
        ] {
            assert!(act(&f.repo, todo).unwrap().clash, "{what}");
            assert_eq!(now(&f).unwrap().what, what);
            act(&f.repo, Act::Abort).unwrap();
            assert!(now(&f).is_none(), "{what}");
            assert_eq!((head(), content(&f.repo, "a.txt").lines().next()), (before.clone(), Some("main top")));
        }
        let _ = first;
    }

    #[test]
    fn a_rebase_goes_on_until_the_last_commit() {
        let f = apart("rebase");
        commit_file(&f.repo, "b.txt", "b\n");
        assert!(act(&f.repo, Act::Rebase { name: "refs/heads/side".into() }).unwrap().clash);
        let half = now(&f).unwrap();
        assert_eq!((half.ours.as_str(), half.theirs.as_str(), half.at, half.of), ("side", "main", 1, 2));
        pick(&f, &["ours", "ours"]).unwrap(); // nothing of this commit is left, so it is skipped
        assert_eq!(act(&f.repo, Act::Continue).unwrap(), Done::default());
        assert!(now(&f).is_none());
        assert_eq!((content(&f.repo, "a.txt").lines().next(), content(&f.repo, "b.txt").as_str()), (Some("side top"), "b\n"));
        assert_eq!(subjects(&f), 3);
    }

    #[test]
    fn a_file_one_side_deleted_stays_or_goes() {
        for (side, stays) in [("ours", true), ("theirs", false)] {
            let f = apart(&format!("deleted {side}"));
            act(&f.repo, Act::Switch { name: "side".into() }).unwrap();
            git(Some(&f.repo), &["rm", "-q", "a.txt"]).unwrap();
            git(Some(&f.repo), &["commit", "-q", "-m", "gone"]).unwrap();
            act(&f.repo, Act::Switch { name: "main".into() }).unwrap();
            assert!(act(&f.repo, merging("refs/heads/side")).unwrap().clash);
            let clash = read(&f.repo, "a.txt").unwrap();
            assert_eq!((clash.ours, clash.theirs), (true, false));
            act(&f.repo, Act::Take { file: "a.txt".into(), side: side.into() }).unwrap();
            assert_eq!(inside(&f.repo, "a.txt").unwrap().exists(), stays);
            act(&f.repo, Act::Continue).unwrap();
        }
    }

    #[test]
    fn marks_are_read_as_git_writes_them() {
        let shape = |text: &str| cut(text.as_bytes(), 7).iter().map(|part| if matches!(part, Raw::Clash { .. }) { 'x' } else { '-' }).collect::<String>();
        assert_eq!(shape("a\n<<<<<<< HEAD\nb\n||||||| base\nc\n=======\nd\n>>>>>>> side\ne"), "-x-");
        assert_eq!(shape("<<<<<<< HEAD\r\nb\r\n=======\r\n>>>>>>> side\r\n"), "x");
        assert_eq!(shape("<<<<<<< HEAD\nb\n=======\nno end\n"), "-");
        assert_eq!(shape("Title\n=======\ntext <<<<<<< HEAD\n"), "-");
        let Raw::Clash { ours, base, theirs } = cut(b"<<<<<<< a\n1\n||||||| b\n0\n=======\n2\n>>>>>>> c", 7).remove(0) else { panic!() };
        assert_eq!((&*ours, base.as_deref(), &*theirs), (&b"1\n"[..], Some(&b"0\n"[..]), &b"2\n"[..]));
    }

    #[test]
    fn a_line_that_looks_like_a_mark_is_not_guessed_at() {
        for (name, size) in [("heading", None), ("long marks", Some("12"))] {
            let f = fixture(name);
            commit_file(&f.repo, "a.txt", "Title\n");
            if let Some(size) = size {
                commit_file(&f.repo, ".gitattributes", &format!("*.txt conflict-marker-size={size}\n"));
            }
            act(&f.repo, Act::Branch { name: "side".into(), at: "HEAD".into(), switch: true }).unwrap();
            commit_file(&f.repo, "a.txt", "Theirs\n=======\nnew\n");
            act(&f.repo, Act::Switch { name: "main".into() }).unwrap();
            commit_file(&f.repo, "a.txt", "Ours\n=======\nold\n");
            assert!(act(&f.repo, merging("refs/heads/side")).unwrap().clash);
            let clash = read(&f.repo, "a.txt").unwrap();
            if size.is_none() {
                assert_eq!((clash.kind, clash.parts.len()), ("unclear", 0));
                act(&f.repo, Act::Take { file: "a.txt".into(), side: "theirs".into() }).unwrap();
            } else {
                // With longer marks it is clear what belongs to which side.
                assert_eq!(clash.kind, "text");
                assert!(act(&f.repo, Act::Resolve { files: vec!["a.txt".into()] }).unwrap_err().starts_with("[marks]"));
                let all = vec!["theirs".to_string(); clash.parts.iter().filter(|part| matches!(part, Part::Clash { .. })).count()];
                settle(&f.repo, "a.txt", &all, &clash.seen).unwrap();
            }
            assert_eq!(content(&f.repo, "a.txt"), "Theirs\n=======\nnew\n");
        }
    }

    #[test]
    fn what_you_wrote_in_an_editor_goes_to_the_trash() {
        let f = apart("take");
        let (file, kept) = (inside(&f.repo, "a.txt").unwrap(), trash::kept(&inside(&f.repo, "a.txt").unwrap()));
        let take = |side: &str| act(&f.repo, Act::Take { file: "a.txt".into(), side: side.into() }).unwrap();
        act(&f.repo, merging("refs/heads/side")).unwrap();
        take("ours");
        assert_eq!((content(&f.repo, "a.txt").lines().next(), kept.exists()), (Some("main top"), false), "as git left it, nobody misses it");
        act(&f.repo, Act::Abort).unwrap();
        act(&f.repo, merging("refs/heads/side")).unwrap();
        fs::write(&file, content(&f.repo, "a.txt").replace("5\n", "five\n")).unwrap();
        take("theirs");
        assert_eq!(content(&f.repo, "a.txt").lines().next(), Some("side top"));
        assert!(fs::read_to_string(kept).unwrap().contains("five\n"));
        assert!(!git_dirs(&f.repo).0.join("pushas-side-0").exists());
    }
}
