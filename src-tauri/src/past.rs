//! What a repo remembers: who wrote a line, how two commits differ, when a piece of code came or went, and where you were.
//! Nothing here changes anything.

use crate::{
    fix::feed,
    lfs,
    store::{cant_run, changes, command, git, text, Change, Res, GRAPH},
    sync::apart,
    work::{hex, inside, is_image, known, MOST},
};
use serde::Serialize;
use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader},
    process::Stdio,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Mutex,
    },
    thread,
    time::{Duration, Instant},
};

// ---- All files of a commit

#[derive(Debug, PartialEq, Serialize)]
pub struct Files {
    /// The commit behind the name.
    pub id: String,
    /// One with a / at the end is a repo of its own.
    pub files: Vec<String>,
}

pub fn files(repo: &str, name: &str) -> Res<Files> {
    let id = known(repo, name)?;
    let raw = feed(repo, &["ls-tree", "-r", "-z", "--full-tree", &id], b"")?;
    // "100644 blob 1f3a…<tab>src/main.rs"
    let read = |entry: &str| entry.split_once('\t').map(|(about, path)| if about.contains(" commit ") { format!("{path}/") } else { path.into() });
    Ok(Files { files: String::from_utf8_lossy(&raw).split('\0').filter_map(read).collect(), id })
}

/// A file as it was in a commit.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Content {
    /// `text`, `image`, `lfs`, `binary` or `big`. Only the first has a text.
    pub kind: &'static str,
    pub text: String,
    pub size: u64,
}

pub fn content(repo: &str, id: &str, file: &str) -> Res<Content> {
    inside(repo, file)?;
    let at = format!("{}:{file}", hex(id)?);
    let gone = |_| "This file isn't there any more in that commit.".to_string();
    let size = git(Some(repo), &["cat-file", "-s", &at]).map_err(gone)?.trim().parse().unwrap_or(0);
    let only = |kind, size| Ok(Content { kind, size, ..Default::default() });
    if is_image(file) {
        return only("image", size);
    }
    if size > MOST as u64 {
        return only("big", size);
    }
    let raw = feed(repo, &["cat-file", "blob", &at], b"")?;
    if raw.contains(&0) {
        return only("binary", size);
    }
    let text = String::from_utf8_lossy(&raw).into_owned();
    match lfs::pointer(&text) {
        Some(it) => only("lfs", it.size),
        None => Ok(Content { kind: "text", text, size }),
    }
}

// ---- Who wrote a line

/// The commit some lines are from.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Source {
    /// Empty for what isn't in a commit yet.
    pub id: String,
    pub name: String,
    pub email: String,
    /// When it was written, in seconds.
    pub at: u64,
    pub subject: String,
    /// The commit that had the file before this one, and its name there.
    pub before: Option<(String, String)>,
}

/// Lines below each other that are from the same commit.
#[derive(Debug, PartialEq, Serialize)]
pub struct Stretch {
    /// Which of the sources.
    pub source: usize,
    pub lines: usize,
    /// Where they begin in that commit.
    pub from: usize,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Blame {
    /// `text`, `binary` or `big`.
    pub kind: &'static str,
    pub text: String,
    pub sources: Vec<Source>,
    pub stretches: Vec<Stretch>,
}

/// The file as it is on the disk, or as it was in a commit.
pub fn blame(repo: &str, file: &str, commit: Option<&str>) -> Res<Blame> {
    let path = inside(repo, file)?;
    let only = |kind| Ok(Blame { kind, ..Default::default() });
    if commit.is_none() && fs::metadata(&path).is_ok_and(|meta| meta.len() > MOST as u64) {
        return only("big");
    }
    let commit = commit.map(hex).transpose()?;
    let args = [&["--no-optional-locks", "-c", "core.quotePath=false", "blame", "--porcelain"], commit.as_slice(), &["--", file]].concat();
    let raw = feed(repo, &args, b"").map_err(|e| match commit {
        _ if !e.contains("no such path") => e,
        None => "This file isn't in a commit yet, so all of it is new.".into(),
        Some(_) => "This file isn't there any more in that commit.".into(),
    })?;
    if raw.len() > MOST * 4 {
        return only("big");
    }
    let mut blame = Blame { kind: "text", ..Default::default() };
    let mut known = HashMap::<String, usize>::new();
    let mut now = 0;
    for line in raw.split_inclusive(|b| *b == b'\n') {
        // Every line of the file has a tab before it, and what git says about it stands above.
        if let [b'\t', text @ ..] = line {
            if text.contains(&0) {
                return only("binary");
            }
            blame.text += &String::from_utf8_lossy(text);
            if let Some(last) = blame.stretches.last_mut() {
                last.lines += 1;
            }
            continue;
        }
        let line = String::from_utf8_lossy(line);
        let (word, rest) = line.trim_end_matches('\n').split_once(' ').unwrap_or((line.trim_end(), ""));
        if word.len() >= 40 && hex(word).is_ok() {
            now = *known.entry(word.into()).or_insert_with(|| {
                let id = if word.bytes().all(|b| b == b'0') { String::new() } else { word.into() };
                blame.sources.push(Source { id, ..Default::default() });
                blame.sources.len() - 1
            });
            let mut places = rest.split(' ').map(|n| n.parse().unwrap_or(1));
            let (from, _, starts) = (places.next().unwrap_or(1), places.next(), places.next().is_some());
            if starts {
                blame.stretches.push(Stretch { source: now, lines: 0, from });
            }
            continue;
        }
        let source = &mut blame.sources[now];
        match word {
            "author" => source.name = rest.into(),
            "author-mail" => source.email = rest.trim_matches(['<', '>']).to_lowercase(),
            "author-time" => source.at = rest.parse().unwrap_or(0),
            "summary" => source.subject = rest.into(),
            // One with a quote or a line break in its name comes in quotes. Nobody has those.
            "previous" => source.before = rest.split_once(' ').filter(|(_, file)| !file.starts_with('"')).map(|(id, file)| (id.into(), file.into())),
            _ => {}
        }
    }
    Ok(blame)
}

// ---- Two commits next to each other

/// All that is different between two points.
#[derive(Debug, PartialEq, Serialize)]
pub struct Compared {
    /// The commits that were compared. With `since`, the first is the one they both began from.
    pub from: String,
    pub to: String,
    pub files: Vec<Change>,
    /// Commits that only the second one has, and only the first.
    pub ahead: usize,
    pub behind: usize,
}

/// By an ID or the full name of a branch or tag. With `since` it is only what the second one did after they parted.
pub fn compare(repo: &str, from: &str, to: &str, since: bool) -> Res<Compared> {
    let (from, to) = (known(repo, from)?, known(repo, to)?);
    let (behind, ahead) = apart(repo, &from, &to)?;
    let base = if since { git(Some(repo), &["merge-base", &from, &to]).ok().map(|id| id.trim().to_string()) } else { None };
    let from = base.unwrap_or(from);
    let files = git(Some(repo), &["diff", "--numstat", "-z", "--find-renames", "--no-ext-diff", &from, &to])?;
    Ok(Compared { files: changes(&files), from, to, ahead, behind })
}

// ---- Where a file and a piece of code come from

/// Every commit of the branch you are on that changed a file, new to old, and the name it had there.
/// `commit` is one of another branch to begin from too.
pub fn trail(repo: &str, file: &str, commit: Option<&str>) -> Res<Vec<(String, String)>> {
    inside(repo, file)?;
    let commit = commit.map(hex).transpose()?;
    let args = ["-c", "core.quotePath=false", "log", "--follow", "-z", "--name-only", "--no-show-signature", "--no-color", "--format=%x1e%H%x1f", "HEAD"];
    let all = git(Some(repo), &[&args, commit.as_slice(), &["--", file]].concat())?;
    let mut name = file.to_string();
    let read = |entry: &str| {
        let (id, files) = entry.split_once('\u{1f}')?;
        if let Some(now) = files.split('\0').map(|file| file.trim_start_matches('\n')).find(|file| !file.is_empty()) {
            name = now.into();
        }
        Some((id.to_string(), name.clone()))
    };
    Ok(all.split('\u{1e}').filter_map(read).collect())
}

/// A commit that brought a piece of code or took it away.
#[derive(Debug, PartialEq, Serialize)]
pub struct Trace {
    pub id: String,
    /// The first file it was in.
    pub file: String,
    /// How many lines with it came, and how many went.
    pub added: usize,
    pub removed: usize,
}

/// The search that runs. Another one stops it, also one without a text.
static SEARCH: AtomicU64 = AtomicU64::new(0);
const PATIENCE: Duration = Duration::from_secs(90);
const TRACES: usize = 500;

/// Every commit after which a text is in the code more or less often. In small letters it finds big ones too.
pub fn code(repo: &str, wanted: &str) -> Res<Vec<Trace>> {
    let mine = SEARCH.fetch_add(1, Ordering::SeqCst) + 1;
    if wanted.is_empty() {
        return Ok(vec![]);
    }
    let any = wanted.to_lowercase() == wanted;
    let mut git = command("git");
    git.args(["-C", repo, "-c", "core.quotePath=false", "log", &format!("-S{wanted}"), "-p", "-U0", "--no-ext-diff", "--no-textconv", "--no-color", "--no-show-signature", "--format=%x1e%H"]);
    git.args(any.then_some("-i")).args(&GRAPH[2..]).arg("--");
    let mut child = git.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| cant_run("git", e))?;
    let out = child.stdout.take().ok_or("Can't read from git.")?;
    let (child, done, late) = (Mutex::new(child), AtomicBool::new(false), AtomicBool::new(false));
    let stop = || drop(child.lock().unwrap_or_else(|e| e.into_inner()).kill());
    let mut traces: Vec<Trace> = vec![];
    let result = thread::scope(|scope| {
        scope.spawn(|| {
            let start = Instant::now();
            while !done.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_millis(20));
                if start.elapsed() > PATIENCE || SEARCH.load(Ordering::SeqCst) != mine {
                    late.store(true, Ordering::SeqCst);
                    return stop();
                }
            }
        });
        let (mut lines, mut line, mut inside) = (BufReader::new(out), Vec::new(), false);
        let read = (|| {
            while { line.clear(); lines.read_until(b'\n', &mut line)? } > 0 {
                if let [0x1e, id @ ..] = &line[..] {
                    if traces.len() == TRACES {
                        break;
                    }
                    traces.push(Trace { id: String::from_utf8_lossy(id).trim().into(), file: String::new(), added: 0, removed: 0 });
                    inside = false;
                    continue;
                }
                let Some(trace) = traces.last_mut() else { continue };
                if line.starts_with(b"diff --git ") {
                    inside = false;
                } else if line.starts_with(b"@@ ") {
                    inside = true;
                } else if !inside {
                    let name = [&b"+++ b/"[..], b"--- a/"].iter().find_map(|start| line.strip_prefix(*start));
                    if let Some(name) = name.filter(|_| trace.file.is_empty() || line.starts_with(b"+++ ") && trace.added + trace.removed == 0) {
                        trace.file = String::from_utf8_lossy(name).trim_end().into();
                    }
                } else if let Some(count) = match line[0] { b'+' => Some(&mut trace.added), b'-' => Some(&mut trace.removed), _ => None } {
                    let said = String::from_utf8_lossy(&line[1..]);
                    *count += usize::from(if any { said.to_lowercase().contains(wanted) } else { said.contains(wanted) });
                }
            }
            Ok::<_, std::io::Error>(())
        })();
        done.store(true, Ordering::SeqCst);
        read
    });
    stop();
    let _ = child.lock().unwrap_or_else(|e| e.into_inner()).wait();
    result.map_err(text)?;
    if late.load(Ordering::SeqCst) && traces.is_empty() {
        return Err("That took too long, so PushAs stopped looking. Try a longer or rarer piece of code.".into());
    }
    Ok(traces)
}

// ---- Where you were

/// A commit the folder was on once.
#[derive(Debug, PartialEq, Serialize)]
pub struct Place {
    pub id: String,
    /// When you came there, in seconds.
    pub at: u64,
    /// What brought you there, as git calls it: `commit`, `checkout`, `reset`, `rebase` and so on. `amend` is a commit too.
    pub how: String,
    /// What it says after that.
    pub said: String,
    pub subject: String,
    /// No branch or tag has it any more.
    pub lost: bool,
}

/// The last places, new to old. The steps of a rebase are only its end.
pub fn places(repo: &str) -> Res<Vec<Place>> {
    let all = git(Some(repo), &["log", "-g", "-n600", "--no-show-signature", "--no-color", "--date=unix", "--format=%H%x1f%gd%x1f%gs%x1f%s", "HEAD"])?;
    let mut places: Vec<Place> = vec![];
    for line in all.lines() {
        let [id, when, said, subject] = line.splitn(4, '\u{1f}').collect::<Vec<_>>()[..] else { continue };
        let (how, said) = said.split_once(": ").unwrap_or((said, ""));
        let step = how.split_once(" (").map_or("", |(_, step)| step.trim_end_matches(')'));
        let how = if step == "amend" { "amend" } else { how.split(' ').next().unwrap_or_default() };
        if how == "rebase" && !["finish", ""].contains(&step) {
            continue;
        }
        // It only counts where you came from, as the stash does with a reset to the same commit.
        if places.last().is_some_and(|newer| newer.id == id) && how != "commit" && how != "amend" {
            continue;
        }
        let at = when.rsplit_once('{').and_then(|(_, at)| at.trim_end_matches('}').parse().ok()).unwrap_or(0);
        places.push(Place { id: id.into(), at, how: how.into(), said: said.into(), subject: subject.into(), lost: false });
        if places.len() == 200 {
            break;
        }
    }
    let ids: Vec<&str> = places.iter().map(|place| &*place.id).collect();
    let lost = git(Some(repo), &[&["rev-list", "--ignore-missing"], &ids[..], &["--not", "HEAD", "--branches", "--tags", "--remotes"]].concat())?;
    let lost: std::collections::HashSet<&str> = lost.lines().collect();
    for place in &mut places {
        place.lost = lost.contains(&*place.id);
    }
    Ok(places)
}

// ---- Who works on it

#[derive(Debug, PartialEq, Serialize)]
pub struct Person {
    pub name: String,
    pub email: String,
}

/// Who wrote the last commits, alone or with somebody, new to old.
pub fn people(repo: &str) -> Res<Vec<Person>> {
    let format = "--format=%aN <%aE>%n%(trailers:key=Co-authored-by,valueonly,only)";
    let all = git(Some(repo), &["log", "-n3000", "--no-show-signature", "--no-color", format, "--branches", "--remotes"])?;
    let mut seen = std::collections::HashSet::new();
    let known = all.lines().filter_map(|line| line.trim().strip_suffix('>')?.rsplit_once('<'));
    let known = known.filter(|(_, email)| email.contains('@') && seen.insert(email.to_lowercase()));
    Ok(known.map(|(name, email)| Person { name: name.trim().into(), email: email.into() }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{
        git,
        tests::{commit_file, fixture},
    };
    use std::path::Path;

    #[test]
    fn knows_who_wrote_the_commits_and_who_helped() {
        let f = fixture("people");
        commit_file(&f.repo, "a.txt", "1");
        let by = |who: &str, message: &str| git(Some(&f.repo), &["commit", "-q", "--allow-empty", "--author", who, "-m", message]).unwrap();
        by("Bo Chan <bo@acme.dev>", "One\n\nCo-authored-by: ซี มูน <cy@acme.dev>\nSigned-off-by: Nobody <no@acme.dev>");
        by("Dee <dee@acme.dev>", "Two\n\nCo-authored-by: Bo <BO@acme.dev>\nCo-authored-by: broken");
        let names: Vec<_> = people(&f.repo).unwrap().into_iter().map(|p| p.name).collect();
        assert_eq!(names[..3], ["Dee", "Bo", "ซี มูน"]);
        assert_eq!(names.len(), 4, "and whoever made the first one");
        git(Some(&f.repo), &["init", "-q", "new"]).unwrap();
        assert_eq!(people(Path::new(&f.repo).join("new").to_str().unwrap()).unwrap(), [], "without commits");
    }

    #[test]
    fn a_commit_shows_every_file_it_had() {
        let f = fixture("files");
        let put = |file: &str, bytes: &[u8]| {
            let path = Path::new(&f.repo).join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        };
        put("src/ร้าน กาแฟ.ts", b"old\n");
        put("logo.png", b"image");
        put("data.bin", b"a\0b");
        put("film.mp4", format!("version https://git-lfs.github.com/spec/v1\noid sha256:{}\nsize 1200\n", "a".repeat(64)).as_bytes());
        commit_file(&f.repo, "src/ร้าน กาแฟ.ts", "old\n");
        git(Some(&f.repo), &["add", "-A"]).unwrap();
        git(Some(&f.repo), &["update-index", "--add", "--cacheinfo", &format!("160000,{},vendor/lib", "b".repeat(40))]).unwrap();
        git(Some(&f.repo), &["commit", "-q", "-m", "all"]).unwrap();
        git(Some(&f.repo), &["tag", "v1"]).unwrap();
        fs::remove_file(Path::new(&f.repo).join("logo.png")).unwrap();
        put("src/ร้าน กาแฟ.ts", b"new\n");
        git(Some(&f.repo), &["commit", "-qam", "later"]).unwrap();

        let then = files(&f.repo, "refs/tags/v1").unwrap();
        assert_eq!(then.files, ["data.bin", "film.mp4", "logo.png", "src/ร้าน กาแฟ.ts", "vendor/lib/"]);
        assert_eq!(files(&f.repo, "HEAD").unwrap().files.len(), 3, "without the picture, and the repo that never came");
        assert!(files(&f.repo, "refs/heads/gone").unwrap_err().contains("isn't there"));
        let of = |file: &str| content(&f.repo, &then.id, file).map(|c| (c.kind, c.text, c.size));
        assert_eq!(of("src/ร้าน กาแฟ.ts"), Ok(("text", "old\n".into(), 4)));
        assert_eq!(of("logo.png"), Ok(("image", String::new(), 5)));
        assert_eq!(of("data.bin"), Ok(("binary", String::new(), 3)));
        assert_eq!(of("film.mp4"), Ok(("lfs", String::new(), 1200)));
        assert!(of("nope.txt").unwrap_err().contains("isn't there") && of("../x").is_err());
    }

    #[test]
    fn a_line_knows_its_commit_also_under_an_old_name() {
        let f = fixture("blame");
        let put = |file: &str, text: &str| fs::write(Path::new(&f.repo).join(file), text).unwrap();
        commit_file(&f.repo, "old name.ts", "one\ntwo\nthree\nfour\n");
        git(Some(&f.repo), &["mv", "old name.ts", "ราคา.ts"]).unwrap();
        git(Some(&f.repo), &["commit", "-q", "-m", "Rename it"]).unwrap();
        put("ราคา.ts", "one\nTWO\nthree\nfour\n");
        git(Some(&f.repo), &["commit", "-qa", "-m", "Say it louder", "--author=Bo <Bo@Acme.dev>"]).unwrap();
        put("ราคา.ts", "one\nTWO\nthree\nfour\nfive");

        let now = blame(&f.repo, "ราคา.ts", None).unwrap();
        assert_eq!(now.text, "one\nTWO\nthree\nfour\nfive\n", "git ends the last line");
        let says: Vec<_> = now.stretches.iter().map(|s| (now.sources[s.source].subject.as_str(), s.from, s.lines)).collect();
        assert_eq!(says[..3], [("old name.ts", 1, 1), ("Say it louder", 2, 1), ("old name.ts", 3, 2)]);
        let source = |text: &str| now.sources.iter().find(|s| s.subject.contains(text)).unwrap();
        assert_eq!((source("louder").email.as_str(), source("louder").name.as_str()), ("bo@acme.dev", "Bo"));
        assert_eq!(source("old name").before, None, "it began there");
        assert!(now.sources.iter().any(|s| s.id.is_empty() && s.before.is_some()), "the last line isn't in a commit");

        let (id, file) = source("louder").before.clone().unwrap();
        assert_eq!(file, "ราคา.ts");
        let then = blame(&f.repo, &file, Some(&id)).unwrap();
        assert_eq!((then.text.as_str(), then.sources.len(), then.stretches.len()), ("one\ntwo\nthree\nfour\n", 1, 1));

        put("new.ts", "x\n");
        assert!(blame(&f.repo, "new.ts", None).unwrap_err().contains("all of it is new"));
        assert!(blame(&f.repo, "../x", None).is_err() && blame(&f.repo, "ราคา.ts", Some("--contents")).is_err());
        fs::write(Path::new(&f.repo).join("a.bin"), [0, 1, b'\n']).unwrap();
        git(Some(&f.repo), &["add", "a.bin"]).unwrap();
        git(Some(&f.repo), &["commit", "-qm", "bin"]).unwrap();
        assert_eq!(blame(&f.repo, "a.bin", None).unwrap().kind, "binary");
    }

    #[test]
    fn two_points_are_compared_as_they_are_or_since_they_parted() {
        let f = fixture("compare");
        commit_file(&f.repo, "a.txt", "1\n");
        git(Some(&f.repo), &["switch", "-qc", "side"]).unwrap();
        commit_file(&f.repo, "side.txt", "s\n");
        commit_file(&f.repo, "a.txt", "1\n2\n");
        git(Some(&f.repo), &["switch", "-q", "main"]).unwrap();
        commit_file(&f.repo, "main.txt", "m\n");
        let names = |since| {
            let all = compare(&f.repo, "refs/heads/main", "refs/heads/side", since).unwrap();
            assert_eq!((all.ahead, all.behind), (2, 1));
            let of = crate::work::Of { file: "a.txt".into(), from: None, staged: false, new: false, commit: Some(all.to.clone()), base: Some(all.from.clone()), blind: false };
            assert_eq!(crate::work::diff(&f.repo, &of).unwrap().hunks[0].text, " 1\n+2\n");
            assert_eq!(crate::work::picture(&f.repo, &of, false).unwrap(), b"1\n");
            all.files.into_iter().map(|c| (c.path, c.added, c.removed)).collect::<Vec<_>>()
        };
        assert_eq!(names(true), [("a.txt".into(), Some(1), Some(0)), ("side.txt".into(), Some(1), Some(0))]);
        assert_eq!(names(false), [("a.txt".into(), Some(1), Some(0)), ("main.txt".into(), Some(0), Some(1)), ("side.txt".into(), Some(1), Some(0))]);
        assert!(compare(&f.repo, "refs/heads/main", "refs/heads/gone", true).is_err());
    }

    #[test]
    fn a_file_is_followed_and_a_piece_of_code_is_found() {
        let f = fixture("trail");
        commit_file(&f.repo, "sum.ts", "let Total = 1\nx\ny\nz\n");
        commit_file(&f.repo, "other.ts", "nothing\n");
        git(Some(&f.repo), &["mv", "sum.ts", "ยอด รวม.ts"]).unwrap();
        git(Some(&f.repo), &["commit", "-qm", "Rename"]).unwrap();
        commit_file(&f.repo, "ยอด รวม.ts", "x\ny\nz\n");
        let names: Vec<String> = trail(&f.repo, "ยอด รวม.ts", None).unwrap().into_iter().map(|(_, name)| name).collect();
        assert_eq!(names, ["ยอด รวม.ts", "ยอด รวม.ts", "sum.ts"]);

        let found = code(&f.repo, "total = ").unwrap();
        assert_eq!(found.iter().map(|t| (t.file.as_str(), t.added, t.removed)).collect::<Vec<_>>(), [("ยอด รวม.ts", 0, 1), ("sum.ts", 1, 0)], "the rename only moved it");
        assert_eq!(code(&f.repo, "TOTAL").unwrap(), []);
        assert_eq!(code(&f.repo, "--output=x").unwrap(), []);
    }

    #[test]
    fn a_commit_that_was_thrown_away_is_still_there() {
        use crate::work::{act, Act};
        let f = fixture("places");
        commit_file(&f.repo, "a", "1");
        commit_file(&f.repo, "a", "2");
        let git = |args: &[&str]| git(Some(&f.repo), args).unwrap().trim().to_string();
        let thrown = git(&["rev-parse", "HEAD"]);
        git(&["reset", "-q", "--hard", "HEAD^"]);
        commit_file(&f.repo, "b", "1");
        git(&["commit", "-q", "--amend", "-m", "Better"]);
        git(&["switch", "-q", "-c", "side"]);
        fs::write(Path::new(&f.repo).join("b"), "mine").unwrap();
        git(&["stash"]);
        let all = places(&f.repo).unwrap();
        assert_eq!(all.iter().map(|p| (&*p.how, p.lost)).collect::<Vec<_>>()[..5], [("reset", false), ("amend", false), ("commit", true), ("reset", false), ("commit", true)]);
        assert!(all[0].at > 1_600_000_000 && all[4].id == thrown);

        fs::write(Path::new(&f.repo).join("c"), "mine").unwrap();
        let done = act(&f.repo, Act::Return { id: thrown.clone() }).unwrap();
        assert_eq!((git(&["rev-parse", "HEAD"]), git(&["status", "--porcelain"])), (thrown.clone(), "?? c".into()));
        assert!(!places(&f.repo).unwrap().iter().any(|p| p.id == thrown && p.lost));
        act(&f.repo, done.undo.unwrap()).unwrap();
        assert_eq!(git(&["log", "-1", "--format=%s"]), "Better");
    }
}
