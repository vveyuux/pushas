//! Looks for the commit that broke something: you say of one after another whether it works, and half of them drop out each time.

use crate::{
    fix::{feed, halfway},
    store::{git, git_dirs, Res},
    sync::{covered, names, stopped, tag},
    work::{hex, known, run, Done},
};
use serde::Serialize;
use std::{collections::HashSet, fs, path::Path};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Found {
    pub id: String,
    pub subject: String,
    pub name: String,
    pub email: String,
}

/// How far it is.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Hunt {
    /// What you said so far, a letter for each: `g`ood, `b`ad or `s`kipped.
    pub said: String,
    /// The commits it can still be. With 0 git doesn't know yet where to look.
    pub among: usize,
    /// About how many more to try. With 0 and more than one left, the others were all skipped.
    pub left: u32,
    pub found: Option<Found>,
}

/// The words somebody chose in a terminal for broken and for fine, as `git bisect start --term-new` does.
fn terms(dir: &Path) -> (String, String) {
    let words = fs::read_to_string(dir.join("BISECT_TERMS")).unwrap_or_default();
    let mut words = words.lines().map(String::from);
    (words.next().unwrap_or("bad".into()), words.next().unwrap_or("good".into()))
}

/// The broken commit, and all that are known to be fine.
fn marks(repo: &str) -> Res<(Option<String>, Vec<String>, HashSet<String>)> {
    let (bad, good) = terms(&git_dirs(repo).0);
    let all = git(Some(repo), &["for-each-ref", "--format=%(objectname) %(refname:strip=2)", "refs/bisect"])?;
    let of = |start: &str| all.lines().filter_map(|line| line.split_once(' ')).filter(|(_, name)| name.starts_with(start)).map(|(id, _)| id.to_string()).collect::<Vec<_>>();
    let broken = all.lines().find_map(|line| line.split_once(' ').filter(|(_, name)| *name == bad)).map(|(id, _)| id.into());
    Ok((broken, of(&format!("{good}-")), of("skip-").into_iter().collect()))
}

fn between(repo: &str, how: &[&str], bad: &str, good: &[String]) -> Res<Vec<String>> {
    let good: Vec<String> = good.iter().map(|id| format!("^{id}")).collect();
    let args = [&["rev-list"], how, &[bad], &good.iter().map(|id| &**id).collect::<Vec<_>>()].concat();
    Ok(git(Some(repo), &args)?.lines().map(Into::into).collect())
}

pub fn look(repo: &str) -> Res<Hunt> {
    let dir = git_dirs(repo).0;
    let (bad, good) = terms(&dir);
    let log = fs::read_to_string(dir.join("BISECT_LOG")).unwrap_or_default();
    let said = log.lines().filter_map(|line| {
        let word = line.strip_prefix("git bisect ")?.split(' ').next()?;
        [(&*bad, 'b'), (&*good, 'g'), ("skip", 's')].into_iter().find(|(known, _)| *known == word).map(|(_, letter)| letter)
    });
    let mut hunt = Hunt { said: said.collect(), ..Default::default() };
    let (Some(broken), good, skipped) = marks(repo)? else { return Ok(hunt) };
    if good.is_empty() {
        return Ok(hunt);
    }
    let all = between(repo, &[], &broken, &good)?;
    hunt.among = all.len();
    if all.len() == 1 {
        let about = git(Some(repo), &["log", "-1", "--no-show-signature", "--format=%H%x1f%s%x1f%an%x1f%ae", &broken])?;
        let mut parts = about.trim_end().split('\u{1f}').map(String::from);
        let mut next = || parts.next().unwrap_or_default();
        hunt.found = Some(Found { id: next(), subject: next(), name: next(), email: next().to_lowercase() });
    } else if all.iter().any(|id| *id != broken && !skipped.contains(id)) {
        hunt.left = usize::BITS - (all.len() - 1).leading_zeros();
    }
    Ok(hunt)
}

/// Git writes over what .gitignore keeps out, so that is asked before it goes to the next commit.
fn clear(repo: &str, bad: &str, good: &[String]) -> Res<()> {
    let next = between(repo, &["--bisect"], bad, good)?;
    next.first().map_or(Ok(()), |next| covered(repo, next, None).map_err(String::from))
}

/// After a skip git picks one by itself, so it is asked of all it can be. A file it would write over is in a commit that changed it, or in the one before that.
fn clear_all(repo: &str, bad: &str, good: &[String]) -> Res<()> {
    let hidden = names(repo, &["ls-files", "-o", "-i", "--exclude-standard", "--directory", "-z"])?;
    let mut asked = format!("{bad}\n");
    good.iter().for_each(|id| asked += &format!("^{id}\n"));
    asked += "--\n";
    hidden.iter().filter(|file| !file.contains('\n')).for_each(|file| asked += &format!("{}\n", file.trim_end_matches('/')));
    if hidden.is_empty() {
        return Ok(());
    }
    let all = feed(repo, &["--literal-pathspecs", "rev-list", "--parents", "--full-history", "--stdin"], asked.as_bytes())?;
    let all = String::from_utf8_lossy(&all).into_owned();
    let mut ids: Vec<&str> = all.split_whitespace().collect();
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter().try_for_each(|id| covered(repo, id, None).map_err(String::from))
}

pub fn begin(repo: &str, good: &str, bad: &str) -> Res<Done> {
    halfway([git_dirs(repo).0])?;
    let (good, bad) = (known(repo, hex(good)?)?, known(repo, hex(bad)?)?);
    if good == bad || git(Some(repo), &["merge-base", "--is-ancestor", &good, &bad]).is_err() {
        return Err("The commit that works has to come before the broken one.".into());
    }
    clear(repo, &bad, std::slice::from_ref(&good))?;
    run(repo, &["bisect", "start", &bad, &good]).map(|_| Done::default()).map_err(|e| {
        let e = stopped(repo, e).into();
        let _ = run(repo, &["bisect", "reset"]);
        e
    })
}

/// `good`, `bad` or `skip`, about the commit you are on.
pub fn say(repo: &str, how: &str) -> Res<Done> {
    let dir = git_dirs(repo).0;
    if !dir.join("BISECT_LOG").exists() {
        return Err("Nobody is looking for a broken commit here any more.".into());
    }
    let (bad, good) = terms(&dir);
    let head = known(repo, "HEAD")?;
    let (mut broken, mut fine, skipped) = marks(repo)?;
    let word = match how {
        "good" => {
            fine.push(head);
            &*good
        }
        "bad" => {
            broken = Some(head);
            &*bad
        }
        "skip" => "skip",
        _ => return Err(format!("{how} is no answer.")),
    };
    if let Some(broken) = broken.filter(|_| !fine.is_empty()) {
        if how == "skip" || !skipped.is_empty() { clear_all(repo, &broken, &fine)? } else { clear(repo, &broken, &fine)? }
    }
    match run(repo, &["bisect", word]) {
        // Git also calls it an error when only skipped ones are left.
        Err(e) if !look(repo).is_ok_and(|hunt| hunt.among > 1 && hunt.left == 0) => Err(if e.contains("would be overwritten") {
            tag("dirty", "What you changed here is in the way of the next commit. Stash or discard it first, then say it again.")
        } else {
            stopped(repo, e).into()
        }),
        _ => Ok(Done::default()),
    }
}

/// Back to where you were before it began.
pub fn end(repo: &str) -> Res<()> {
    let start = fs::read_to_string(git_dirs(repo).0.join("BISECT_START")).unwrap_or_default();
    if let Ok(start) = known(repo, start.trim()) {
        covered(repo, &start, None).map_err(String::from)?;
    }
    run(repo, &["bisect", "reset"]).map(drop).map_err(|e| stopped(repo, e).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        clash,
        store::tests::{commit_file, fixture},
        work::{act, read, Act},
    };

    #[test]
    fn it_finds_the_commit_that_broke_it() {
        let f = fixture("hunt");
        for n in 1..=12 {
            commit_file(&f.repo, "price", &format!("{n}\n"));
        }
        let ids: Vec<String> = git(Some(&f.repo), &["rev-list", "--reverse", "HEAD"]).unwrap().lines().map(Into::into).collect();
        let one = |do_it| act(&f.repo, do_it).unwrap();
        let state = || read(&f.repo).unwrap().halfway;
        let hunt = || state().unwrap().hunt.unwrap();
        let (first, last) = (ids[ids.len() - 12].clone(), ids[ids.len() - 1].clone());
        assert!(act(&f.repo, Act::Bisect { good: last.clone(), bad: first.clone() }).unwrap_err().contains("has to come before"));

        one(Act::Bisect { good: first.clone(), bad: last.clone() });
        assert_eq!((hunt().among, hunt().left, hunt().said.as_str()), (11, 4, ""));
        assert!(act(&f.repo, Act::Switch { name: "main".into() }).unwrap_err().starts_with("[halfway]"));
        // It broke at 9.
        for _ in 0..6 {
            if hunt().found.is_some() {
                break;
            }
            let now: u32 = crate::store::tests::read(&f.repo, "price").trim().parse().unwrap();
            one(Act::Verdict { how: if now >= 9 { "bad" } else { "good" }.into() });
        }
        let found = hunt().found.unwrap();
        assert_eq!(found.id, ids[ids.len() - 4]);
        assert!((3..=4).contains(&hunt().said.len()) && hunt().said.contains('g') && hunt().said.contains('b'), "{}", hunt().said);
        one(Act::Abort);
        assert_eq!((state(), read(&f.repo).unwrap().branch.as_str()), (None, "main"));

        // Only two in between, and both can't be tried.
        one(Act::Bisect { good: ids[ids.len() - 4].clone(), bad: last.clone() });
        one(Act::Verdict { how: "skip".into() });
        one(Act::Verdict { how: "skip".into() });
        assert_eq!((hunt().among, hunt().left, hunt().found), (3, 0, None));
        one(Act::Abort);

        // What you changed to try something is in the way.
        one(Act::Bisect { good: first, bad: last });
        fs::write(Path::new(&f.repo).join("price"), "mine\n").unwrap();
        assert!(act(&f.repo, Act::Verdict { how: "good".into() }).unwrap_err().starts_with("[dirty] What you changed here"));
        one(Act::Stash { message: String::new(), files: vec![] });
        one(Act::Verdict { how: "good".into() });
        clash::abort(&f.repo).unwrap();
        assert_eq!(read(&f.repo).unwrap().branch, "main");
    }

    #[test]
    fn a_skip_never_writes_over_what_git_ignores() {
        let f = fixture("hunt ignored");
        commit_file(&f.repo, ".gitignore", ".env\n");
        for n in 1..=8 {
            // Not in the one in the middle, where it begins.
            let has = [2, 3, 6, 7].contains(&n);
            if !has {
                let _ = git(Some(&f.repo), &["rm", "-q", "--ignore-unmatch", ".env"]);
            }
            commit_file(&f.repo, if has { ".env" } else { "price" }, &format!("theirs {n}"));
        }
        let ids: Vec<String> = git(Some(&f.repo), &["rev-list", "--reverse", "HEAD"]).unwrap().lines().map(Into::into).collect();
        fs::write(Path::new(&f.repo).join(".env"), "mine").unwrap();
        act(&f.repo, Act::Bisect { good: ids[0].clone(), bad: ids[8].clone() }).unwrap();
        assert!(act(&f.repo, Act::Verdict { how: "skip".into() }).unwrap_err().starts_with("[ignored] .env would be written over"));
        assert_eq!(crate::store::tests::read(&f.repo, ".env"), "mine");
    }
}
