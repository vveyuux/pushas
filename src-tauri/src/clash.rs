//! Files both sides changed: what each side says, choosing between them, and going on or back.

use crate::{
    fix::{feed, state},
    store::{git, git_dirs, text, Res},
    sync::{names, tag},
    work::{clashing, hex, inside, refused, run, Done, Work},
};
use serde::Serialize;
use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::PathBuf,
};

/// Something git waits for the end of.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Halfway {
    /// `merge`, `rebase`, `cherry-pick`, `revert`, `stash`, or `patch` and `bisect`, which PushAs leaves alone.
    pub what: &'static str,
    /// What stands on each side. In a rebase your own commits are theirs, as git sees it.
    pub ours: String,
    pub theirs: String,
    /// Which commit of a rebase it is at, and how many there are.
    pub at: u32,
    pub of: u32,
    /// All of it can be taken back.
    pub abort: bool,
}

/// Holds the stash that clashed when nothing else was changed, so it can be taken back.
pub fn marker(repo: &str) -> PathBuf {
    git_dirs(repo).0.join("pushas-stash")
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
    let Some((what, _)) = state(&dir) else {
        let marker = marker(repo);
        if work.clash.is_empty() {
            let _ = fs::remove_file(marker);
            return None;
        }
        return Some(Halfway { what: "stash", ours: here, theirs: "Stash".into(), abort: marker.exists(), ..Default::default() });
    };
    let far = |file: &str| Some(line(file)).filter(|id| hex(id).is_ok()).map(|id| name(repo, &id)).unwrap_or_default();
    let (ours, theirs, steps) = match what {
        "merge" => (here, far("MERGE_HEAD"), None),
        "cherry-pick" => (here, far("CHERRY_PICK_HEAD"), None),
        "revert" => (here, far("REVERT_HEAD"), None),
        "rebase" => {
            let (state, at, of) = if dir.join("rebase-merge").exists() { ("rebase-merge", "msgnum", "end") } else { ("rebase-apply", "next", "last") };
            let branch = line(&format!("{state}/head-name")).trim_start_matches("refs/heads/").to_string();
            let step = |file: &str| line(&format!("{state}/{file}")).parse().unwrap_or(0);
            (far(&format!("{state}/onto")), branch, Some((step(at), step(of))))
        }
        _ => (here, String::new(), None),
    };
    let (at, of) = steps.unwrap_or_default();
    Some(Halfway { what, ours, theirs, at, of, abort: !["patch", "bisect"].contains(&what) })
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
    /// `text`, `binary` or `big`. Only a text has parts.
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

/// Reads the marks git leaves in a file. Without the last one of a clash, it's all text.
fn cut(bytes: &[u8]) -> Vec<Raw> {
    let mark = |line: &[u8], sign: u8| line.len() > 7 && line[..7].iter().all(|b| *b == sign) && matches!(line[7], b' ' | b'\r' | b'\n');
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
        } else if *at == 2 && (mark(line, b'>') || line == b">>>>>>>") {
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
    let parts = cut(&bytes).into_iter().map(|part| match part {
        Raw::Same(same) => Part::Same { same: say(same) },
        Raw::Clash { ours, base, theirs } => Part::Clash { ours: say(ours), base: base.map(say), theirs: say(theirs) },
    });
    Ok(sides("text", parts.collect()))
}

/// Takes the whole file from one side, also when that side deleted it.
pub fn take(repo: &str, file: &str, side: &str) -> Res<()> {
    inside(repo, file)?;
    let (stage, option) = if side == "ours" { (2, "--ours") } else { (3, "--theirs") };
    let git = |args: &[&str]| run(repo, &[&["--literal-pathspecs"], args, &["--", file]].concat()).map(drop);
    if stages(repo, file)?.contains(&stage) {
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
    for part in cut(&bytes) {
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
        let left = cut(&fs::read(inside(repo, file)?).unwrap_or_default()).iter().filter(|part| matches!(part, Raw::Clash { .. })).count();
        if left > 0 {
            return Err(tag("marks", format!("{file} still has {left} places with <<<<<<< and >>>>>>>. Choose what stays there first.")));
        }
    }
    for file in files {
        run(repo, &["--literal-pathspecs", "add", "-A", "--", file])?;
    }
    Ok(())
}

/// Goes on after every clash is settled. A rebase can stop again at the next commit.
pub fn go_on(repo: &str) -> Res<Done> {
    let left = clashing(repo).len();
    if left > 0 {
        return Err(tag("marks", format!("{left} files still clash. Choose what stays in them first.")));
    }
    let mut step = match state(&git_dirs(repo).0) {
        Some(("merge", _)) => run(repo, &["commit", "-q", "--no-edit"]),
        Some((what @ ("rebase" | "cherry-pick" | "revert"), _)) => match run(repo, &[what, "--continue"]) {
            // Nothing of this commit is left, the other side has it already.
            Err(e) if clashing(repo).is_empty() && ["No changes", "nothing to commit", "is now empty"].iter().any(|words| e.contains(words)) => run(repo, &[what, "--skip"]),
            other => other,
        },
        Some((what, stop)) => Err(format!("A {what} is halfway in this repo. Finish it in a terminal, or stop it with {stop}.")),
        None => Ok(String::new()),
    };
    if step.is_err() && !clashing(repo).is_empty() {
        step = Ok(String::new());
    }
    step.map(|_| Done { clash: !clashing(repo).is_empty(), ..Default::default() }).map_err(refused)
}

/// Puts everything back to before it began.
pub fn abort(repo: &str) -> Res<()> {
    match state(&git_dirs(repo).0) {
        Some((what @ ("merge" | "rebase" | "cherry-pick" | "revert"), _)) => run(repo, &[what, "--abort"]).map(drop),
        Some((what, stop)) => Err(format!("A {what} is halfway in this repo. Finish it in a terminal, or stop it with {stop}.")),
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
        store::tests::{commit_file, fixture, read as content, Fixture},
        work::{self, act, Act},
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
        assert!(act(&f.repo, Act::Merge { name: "refs/heads/side".into() }).unwrap().clash);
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
        assert_eq!(git(Some(&f.repo), &["log", "-1", "--format=%s"]).unwrap().trim(), "Merge branch 'side'");
    }

    #[test]
    fn a_file_that_changed_meanwhile_is_not_written_over() {
        let f = apart("meanwhile");
        act(&f.repo, Act::Merge { name: "refs/heads/side".into() }).unwrap();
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
            ("merge", Act::Merge { name: "refs/heads/side".into() }),
            ("rebase", Act::Rebase { name: "refs/heads/side".into() }),
            ("cherry-pick", Act::Pick { id: side }),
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
            assert!(act(&f.repo, Act::Merge { name: "refs/heads/side".into() }).unwrap().clash);
            let clash = read(&f.repo, "a.txt").unwrap();
            assert_eq!((clash.ours, clash.theirs), (true, false));
            act(&f.repo, Act::Take { file: "a.txt".into(), side: side.into() }).unwrap();
            assert_eq!(inside(&f.repo, "a.txt").unwrap().exists(), stays);
            act(&f.repo, Act::Continue).unwrap();
        }
    }

    #[test]
    fn marks_are_read_as_git_writes_them() {
        let shape = |text: &str| cut(text.as_bytes()).iter().map(|part| if matches!(part, Raw::Clash { .. }) { 'x' } else { '-' }).collect::<String>();
        assert_eq!(shape("a\n<<<<<<< HEAD\nb\n||||||| base\nc\n=======\nd\n>>>>>>> side\ne"), "-x-");
        assert_eq!(shape("<<<<<<< HEAD\r\nb\r\n=======\r\n>>>>>>> side\r\n"), "x");
        assert_eq!(shape("<<<<<<< HEAD\nb\n=======\nno end\n"), "-");
        assert_eq!(shape("Title\n=======\ntext <<<<<<< HEAD\n"), "-");
        let Raw::Clash { ours, base, theirs } = cut(b"<<<<<<< a\n1\n||||||| b\n0\n=======\n2\n>>>>>>> c").remove(0) else { panic!() };
        assert_eq!((&*ours, base.as_deref(), &*theirs), (&b"1\n"[..], Some(&b"0\n"[..]), &b"2\n"[..]));
    }
}
