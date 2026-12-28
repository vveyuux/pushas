//! Signatures on commits, made with the SSH key an account pushes with or a GPG key of yours. Git does the signing, this only tells it how.

use crate::{
    fix::{feed, header, pipe},
    lost::same_key,
    store::{cant_run, command, finish_within, git, output_within, public_key, slashes, text, Account, Res},
    sync::tag,
    work::hex,
};
use serde::Serialize;
use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};

/// What a signature on a commit says.
#[derive(Debug, PartialEq, Serialize)]
pub struct Signed {
    /// `good`, `bad` when it doesn't belong to what is in the commit, or `unknown` when only another program can tell.
    pub state: &'static str,
    /// Whose key it is. None for a key no account here has.
    pub account: Option<String>,
}

/// What makes git sign with the key of an account. The program is in it because others, as 1Password, only know keys of their own.
/// For GnuPG it isn't, as that is where yours are. `tag.gpgsign` isn't either, as it asks for a message with every plain tag.
pub fn settings(account: &Account) -> Vec<(&'static str, String)> {
    let mut all = match &account.gpg {
        Some(id) => vec![("gpg.format", "openpgp".into()), ("user.signingkey", id.clone())],
        None => vec![("gpg.format", "ssh".into()), ("gpg.ssh.program", "ssh-keygen".into()), ("user.signingkey", slashes(Path::new(&account.key)))],
    };
    all.extend([("commit.gpgsign", "true".into()), ("tag.forceSignAnnotated", "true".into())]);
    all
}

/// A GPG key of yours that can sign.
#[derive(Debug, PartialEq, Serialize)]
pub struct Gpg {
    /// Its whole fingerprint.
    pub id: String,
    /// Everyone it says it belongs to, as `Ann Lee <ann@example.com>`.
    pub who: Vec<String>,
}

/// The GnuPG git signs with: the one in its settings, or the first there is.
fn gpg() -> Command {
    let set = ["gpg.openpgp.program", "gpg.program"].iter().find_map(|name| git(None, &["config", "--type=path", name]).ok());
    match set.as_deref().map(|path| path.trim_end_matches(['\r', '\n'])).filter(|path| !path.is_empty()) {
        Some(path) => command(path),
        // Git for Windows brings one along that only git can find, and takes it before any other.
        None if cfg!(windows) => {
            let mut git = command("git");
            git.args(["-c", "alias.its-gpg=!gpg", "its-gpg"]);
            git
        }
        None => command("gpg"),
    }
}

/// Long enough for GnuPG to start its agent.
const ASKING: Duration = Duration::from_secs(20);

/// Your GPG keys that can sign. None without GnuPG.
pub fn keys() -> Vec<Gpg> {
    output_within(gpg().env("LC_ALL", "C").args(["--batch", "--with-colons", "--fingerprint", "--list-secret-keys"]), ASKING).map(|list| listed(&list)).unwrap_or_default()
}

/// Reads the lines GnuPG makes for programs: `sec` begins a key, then its `fpr`, a `uid` for each name, and `ssb` for the keys below it.
fn listed(list: &str) -> Vec<Gpg> {
    let mut keys: Vec<(Gpg, bool)> = vec![];
    for line in list.lines() {
        let part: Vec<&str> = line.trim_end().split(':').collect();
        let get = |n: usize| part.get(n).copied().unwrap_or_default();
        let gone = ["r", "e", "d", "i"].contains(&get(1)); // revoked, expired, disabled or invalid
        match (part[0], keys.last_mut()) {
            // A capital says what the key can do with all that is below it.
            ("sec", _) => keys.push((Gpg { id: String::new(), who: vec![] }, !gone && get(11).contains('S'))),
            ("fpr", Some((key, _))) if key.id.is_empty() => key.id = get(9).into(),
            ("uid", Some((key, _))) if !gone => key.who.push(unescape(get(9))),
            _ => {}
        }
    }
    keys.into_iter().filter(|(key, signs)| *signs && !key.id.is_empty()).map(|(key, _)| key).collect()
}

/// A name as it is. GnuPG writes a colon in it as `\x3a`.
fn unescape(name: &str) -> String {
    let mut parts = name.split("\\x");
    let first = parts.next().unwrap_or_default().to_string();
    parts.fold(first, |all, part| match part.get(..2).and_then(|code| u8::from_str_radix(code, 16).ok()) {
        Some(code) => all + &char::from(code).to_string() + &part[2..],
        None => all + "\\x" + part,
    })
}

/// The half of a GPG key a host wants to have.
pub fn public_half(id: &str) -> Res<String> {
    let said = output_within(gpg().args(["--batch", "--armor", "--export", hex(id)?]), ASKING)?;
    if said.contains("BEGIN PGP PUBLIC KEY") { Ok(said) } else { Err(GONE.into()) }
}

const CLOSED: &str = "GnuPG didn't get the passphrase of this key, so nothing is signed. Try again.";
const GONE: &str = "This GPG key isn't on this computer any more. Choose another one under Signature.";

/// What GnuPG means when it didn't sign, in the words of someone who only wanted to commit.
pub fn why(said: &str) -> Option<String> {
    let has = |words: &[&str]| words.iter().any(|word| said.contains(word));
    match () {
        _ if !said.contains("gpg") => None,
        _ if has(&["No secret key", "No public key"]) => Some(tag("sign", GONE)),
        _ if has(&["Inappropriate ioctl", "No pinentry", "cannot open '/dev/tty'"]) => {
            let name = if cfg!(target_os = "macos") { "pinentry-mac" } else if cfg!(windows) { "Gpg4win" } else { "pinentry-gnome3" };
            Some(tag("sign", format!("This GPG key has a passphrase, and GnuPG has no window to ask you for it. Install one, like {name}, and try again.")))
        }
        _ if has(&["cancelled", "canceled", "Bad passphrase", "Timeout"]) => Some(tag("sign", CLOSED)),
        _ => None,
    }
}

/// Signs a commit nobody sees. When that fails, so would every real one. `temp` holds its repo meanwhile.
pub fn attempt(account: &Account, temp: &Path) -> Res<()> {
    if let Some(id) = &account.gpg {
        return try_gpg(hex(id)?);
    }
    let key = &account.key;
    // It would sign, but nobody could tell whose signature it is, and there is nothing to give the host.
    if public_key(key).is_none() {
        return Err(format!("The public half of this key is missing: {key}.pub. Make it with ssh-keygen -y, or choose another key for this account."));
    }
    let dir = temp.to_str().ok_or("Your home folder path isn't valid text.")?;
    let _ = fs::remove_dir_all(temp);
    let done = git(None, &["init", "-q", "--bare", dir]).and_then(|_| try_in(dir, account));
    let _ = fs::remove_dir_all(temp);
    done
}

/// What git would start, but without git, as an older one keeps to itself why it failed. GnuPG opens a window when it needs a passphrase.
fn try_gpg(id: &str) -> Res<()> {
    let mut gpg = gpg();
    gpg.env("LC_ALL", "C").args(["-bsau", id]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    let child = gpg.spawn().map_err(|e| cant_run("gpg", e))?;
    let out = finish_within(child, Duration::from_secs(120)).map_err(text)?;
    let said = String::from_utf8_lossy(&out.stderr);
    match said.trim() {
        _ if out.status.success() => Ok(()),
        "" => Err(tag("sign", CLOSED)), // its window was still open after all that time
        said => Err(why(said).unwrap_or_else(|| format!("Git can't sign with this key: {said}"))),
    }
}

fn try_in(dir: &str, account: &Account) -> Res<()> {
    let tree = feed(dir, &["hash-object", "-t", "tree", "-w", "--stdin"], b"")?;
    let mut git = command("git");
    git.args(["-C", dir, "-c", "user.name=x", "-c", "user.email=x"]);
    for (name, value) in settings(account) {
        git.args(["-c", &format!("{name}={value}")]);
    }
    git.args(["commit-tree", "-S", "-m", "x", String::from_utf8_lossy(&tree).trim()]);
    // Nobody is there to type a passphrase.
    git.env("LC_ALL", "C").env("SSH_ASKPASS_REQUIRE", "never").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let child = git.spawn().map_err(|e| cant_run("git", e))?;
    let out = finish_within(child, Duration::from_secs(20)).map_err(text)?;
    let said = String::from_utf8_lossy(&out.stderr);
    match () {
        _ if out.status.success() => Ok(()),
        _ if said.contains("gpg.format") => Err(tag("old", "The git on this computer is too old to sign with an SSH key. Update it to 2.34 or newer, then try again.")),
        _ if said.contains("passphrase") => Err(tag("locked", "This key has a passphrase, so git can't sign with it by itself. Add it to ssh-agent, or choose another key for this account.")),
        _ => Err(format!("Git can't sign with this key: {}", said.trim())),
    }
}

/// The account whose key git signs with, by the settings that count in a repo. The first one, when several have the same key.
pub fn signer<'a, 'b>(value: impl Fn(&str) -> Option<&'a str>, mut accounts: impl Iterator<Item = &'b Account>, home: &Path) -> Option<String> {
    let on = value("commit.gpgsign").is_some_and(|on| ["true", "yes", "on", "1"].contains(&on.to_lowercase().as_str()));
    let key = value("user.signingkey").filter(|_| on)?;
    match value("gpg.format").unwrap_or("openpgp") {
        "ssh" => {}
        // Any end of the fingerprint names it.
        "openpgp" => {
            let end = key.trim_start_matches("0x").trim_end_matches('!').to_uppercase();
            return accounts.find(|a| end.len() >= 8 && a.gpg.as_ref().is_some_and(|id| id.ends_with(&end))).map(|a| a.id.clone());
        }
        _ => return None,
    }
    // It is a path to either half of the key, or the public half itself.
    let line = Some(key.strip_prefix("key::").unwrap_or(key));
    let path = key.strip_prefix("~/").map_or(slashes(Path::new(key)), |rest| slashes(&home.join(rest)));
    let path = path.strip_suffix(".pub").unwrap_or(&path);
    accounts.find(|a| slashes(Path::new(&a.key)) == path || public_key(&a.key).is_some_and(|public| same_key(line, Some(&public)))).map(|a| a.id.clone())
}

/// Every account with its key, the way git wants to know whose signature is whose.
pub fn known(accounts: &[Account]) -> String {
    let line = |a: &Account| Some(format!("{} namespaces=\"git\" {}\n", a.id, public_key(&a.key)?.lines().next()?));
    accounts.iter().filter_map(line).collect()
}

/// Who signed a commit. None when nobody did. `known` is a file with what `known` says of these accounts.
pub fn signed(repo: &str, id: &str, known: &str, accounts: &[Account]) -> Res<Option<Signed>> {
    let raw = feed(repo, &["cat-file", "commit", id], b"")?;
    let Some(line) = header(&raw).split(|b| *b == b'\n').find(|line| line.starts_with(b"gpgsig")) else { return Ok(None) };
    let is = |state, account| Ok(Some(Signed { state, account }));
    if line.ends_with(b"BEGIN PGP SIGNATURE-----") {
        // Without GnuPG, or without this key, git says there is no signature or that it can't tell.
        let said = git(Some(repo), &["log", "-1", "--no-show-signature", "--format=%G?%GP", id])?;
        return match said.trim().split_at_checked(1) {
            // An old signature stays good after its key expired. Nobody has to trust the key for that either.
            Some(("G" | "U" | "X" | "Y" | "R", key)) => is("good", accounts.iter().find(|a| a.gpg.as_deref() == Some(key)).map(|a| a.id.clone())),
            Some(("B", _)) => is("bad", None),
            _ => is("unknown", None),
        };
    }
    if !line.ends_with(b"BEGIN SSH SIGNATURE-----") {
        return is("unknown", None);
    }
    let list = format!("gpg.ssh.allowedSignersFile={known}");
    let said = git(Some(repo), &["-c", &list, "-c", "gpg.ssh.program=ssh-keygen", "log", "-1", "--no-show-signature", "--format=%G?%GS", id])?;
    match said.trim().split_at_checked(1) {
        Some(("G", account)) => is("good", Some(account.into())),
        Some(("U", _)) => is("good", None),
        Some(("B", _)) => is("bad", None),
        _ => is("unknown", None), // a git from before 2.34
    }
}

/// Puts a signature on a commit that has none, the way git does.
pub fn add(raw: &[u8], account: &Account, sha256: bool) -> Res<Vec<u8>> {
    let mut tool = if account.gpg.is_some() { gpg() } else { command("ssh-keygen") };
    match &account.gpg {
        Some(id) => tool.env("LC_ALL", "C").args(["-bsau", id]),
        None => tool.args(["-Y", "sign", "-n", "git", "-f", &account.key]).env("SSH_ASKPASS_REQUIRE", "never"),
    };
    let signature = pipe(&mut tool, raw).map_err(|e| why(&e).unwrap_or(e))?;
    let signature = String::from_utf8(signature).map_err(text)?.replace('\r', "");
    let name = if sha256 { "gpgsig-sha256" } else { "gpgsig" };
    let line = format!("\n{name} {}", signature.trim_end().replace('\n', "\n "));
    let (head, rest) = raw.split_at(header(raw).len());
    Ok([head, line.as_bytes(), rest].concat())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{
        output,
        tests::{account, fixture, Fixture},
    };
    use std::time::Instant;

    fn commit(f: &Fixture, options: &[&str]) -> String {
        git(Some(&f.repo), &[options, &["commit", "-q", "--allow-empty", "-m", "x"]].concat()).unwrap();
        git(Some(&f.repo), &["rev-parse", "HEAD"]).unwrap().trim().into()
    }

    fn by(f: &Fixture, id: &str) -> Option<Signed> {
        f.store.signed(&f.repo, id).unwrap()
    }

    fn good(account: Option<&str>) -> Option<Signed> {
        Some(Signed { state: "good", account: account.map(Into::into) })
    }

    fn key(f: &Fixture, id: &str) -> String {
        f.store.account(id).unwrap().key
    }

    /// Two accounts, and the repo uses the first.
    fn two(test: &str) -> (Fixture, String, String) {
        let f = fixture(test);
        let work = f.store.save_account(account("work")).unwrap();
        let home = f.store.save_account(account("home")).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&work)).unwrap();
        (f, work, home)
    }

    #[test]
    fn an_account_signs_with_its_own_key_once_it_is_on() {
        let (f, work, home) = two("sign");
        assert_eq!(by(&f, &commit(&f, &[])), None);
        // Set up for another program and key, as with 1Password.
        for (name, value) in [("gpg.ssh.program", "no-such-program"), ("user.signingkey", &key(&f, &home)), ("gpg.format", "openpgp")] {
            git(None, &["config", "--file", &format!("{}/before", f.root.display()), name, value]).unwrap();
        }
        f.store.assign(&[f.repo.clone()], None).unwrap();
        git(Some(&f.repo), &["config", "include.path", &format!("{}/before", f.root.display())]).unwrap();
        f.store.assign(&[f.repo.clone()], Some(&work)).unwrap();

        f.store.set_sign(&work, true, None).unwrap();
        assert_eq!(by(&f, &commit(&f, &[])), good(Some(&work)));
        // A tag with a message gets one too, a plain one stays plain.
        f.store.act(&f.repo, crate::work::Act::Tag { name: "v1".into(), at: "HEAD".into(), message: "x".into() }).unwrap();
        git(Some(&f.repo), &["tag", "plain"]).unwrap();
        assert!(git(Some(&f.repo), &["cat-file", "tag", "v1"]).unwrap().contains("BEGIN SSH SIGNATURE"));
        assert_eq!(git(Some(&f.repo), &["cat-file", "-t", "plain"]).unwrap().trim(), "commit");

        f.store.set_sign(&work, false, None).unwrap();
        assert_eq!(by(&f, &commit(&f, &[])), None);
        let include = git(None, &["config", "--file", &f.store.include_file(&work), "--list"]).unwrap();
        assert!(!include.contains("gpg"), "{include}");
    }

    #[test]
    fn editing_an_account_keeps_its_signature() {
        let (f, work, _) = two("sign edit");
        f.store.set_sign(&work, true, None).unwrap();
        // The form knows nothing about it.
        f.store.save_account(Account { sign: false, name: "Ann".into(), ..f.store.account(&work).unwrap() }).unwrap();
        assert!(f.store.account(&work).unwrap().sign);
        assert_eq!(by(&f, &commit(&f, &[])), good(Some(&work)));

        // With a key that can't sign, no commit would work anymore.
        let locked = locked(&f);
        f.store.save_account(Account { key: locked, ..f.store.account(&work).unwrap() }).unwrap();
        assert!(!f.store.account(&work).unwrap().sign);
        assert_eq!(by(&f, &commit(&f, &[])), None);
    }

    /// The tests with GPG share one agent, and one of them stops it.
    static AGENT: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Makes a GPG key and gives back its fingerprint. None without GnuPG.
    fn gpg_key(who: &str, passphrase: &str) -> Option<String> {
        if output(gpg().arg("--version")).is_err() {
            eprintln!("skipped, there is no GnuPG here");
            return None;
        }
        output_within(gpg().args(["--batch", "--quiet", "--pinentry-mode", "loopback", "--passphrase", passphrase, "--quick-generate-key", who, "ed25519", "sign", "never"]), ASKING).unwrap();
        Some(keys().into_iter().find(|key| key.who == [who]).unwrap().id)
    }

    #[test]
    fn an_account_signs_with_a_gpg_key_instead() {
        let (f, work, home) = two("sign gpg");
        let _alone = AGENT.lock().unwrap_or_else(|e| e.into_inner());
        let Some(id) = gpg_key("Ann: at work <work@example.com>", "") else { return };
        f.store.set_sign(&work, true, Some(id.clone())).unwrap();
        let first = commit(&f, &["-c", "user.email=home@example.com"]);
        assert_eq!(by(&f, &first), good(Some(&work)));
        f.store.act(&f.repo, crate::work::Act::Tag { name: "v1".into(), at: "HEAD".into(), message: "x".into() }).unwrap();
        assert!(git(Some(&f.repo), &["cat-file", "tag", "v1"]).unwrap().contains("BEGIN PGP SIGNATURE"));
        git(Some(&f.repo), &["tag", "-d", "v1"]).unwrap();
        let repo = f.store.snapshot().unwrap().repos.remove(0);
        assert_eq!((repo.signer.as_ref(), repo.problem), (Some(&work), None));
        assert!(public_half(&id).unwrap().starts_with("-----BEGIN PGP PUBLIC KEY BLOCK-----"));

        // Nobody may copy it onto something else.
        let raw = git(Some(&f.repo), &["cat-file", "commit", &first]).unwrap().replace("\n\nx", "\n\nsomething else");
        let copy = crate::fix::feed(&f.repo, &["hash-object", "-t", "commit", "-w", "--stdin"], raw.as_bytes()).unwrap();
        assert_eq!(by(&f, String::from_utf8(copy).unwrap().trim()).unwrap().state, "bad");

        // A fixed commit gets a new one with the same key, also after the account was edited.
        f.store.save_account(Account { gpg: None, sign: false, ..f.store.account(&work).unwrap() }).unwrap();
        assert_eq!(f.store.account(&work).unwrap().gpg, Some(id.clone()));
        assert_eq!(f.store.fix(&f.repo), Ok(1));
        let fixed = git(Some(&f.repo), &["rev-parse", "HEAD"]).unwrap();
        assert_eq!(by(&f, fixed.trim()), good(Some(&work)));
        git(Some(&f.repo), &["fsck", "--strict"]).unwrap();

        // The key of another account, or of nobody here.
        f.store.set_sign(&work, false, Some(id.clone())).unwrap();
        f.store.set_sign(&home, true, Some(id.clone())).unwrap();
        let last = git(Some(&f.repo), &["rev-parse", "HEAD"]).unwrap();
        assert_eq!(by(&f, last.trim()), good(Some(&work)), "the first one with it");
        f.store.set_sign(&work, true, None).unwrap();
        assert_eq!(by(&f, last.trim()), good(Some(&home)));
        f.store.set_sign(&home, true, None).unwrap();
        assert_eq!(by(&f, last.trim()), good(None));
        assert_eq!(by(&f, &commit(&f, &[])), good(Some(&work)), "with its SSH key again");
    }

    #[test]
    fn a_gpg_key_that_can_not_sign_is_refused() {
        let (f, work, _) = two("sign gpg locked");
        let _alone = AGENT.lock().unwrap_or_else(|e| e.into_inner());
        let Some(id) = gpg_key("Locked <locked@example.com>", "a secret") else { return };
        output_within(command("git").args(["-c", "alias.its-conf=!gpgconf", "its-conf", "--kill", "gpg-agent"]), ASKING).unwrap(); // it knows the passphrase
        let start = Instant::now();
        let e = f.store.set_sign(&work, true, Some(id)).unwrap_err();
        assert!(e.starts_with("[sign] This GPG key has a passphrase") && start.elapsed() < Duration::from_secs(10), "{e}");
        let e = f.store.set_sign(&work, true, Some("AB".repeat(20))).unwrap_err();
        assert_eq!(e, format!("[sign] {GONE}"));
        assert!(f.store.set_sign(&work, true, Some("--output=x".into())).is_err());
        assert!(public_half(&"AB".repeat(20)).is_err());
        let account = f.store.account(&work).unwrap();
        assert_eq!((account.sign, account.gpg), (false, None));

        // A key that was taken away later says so instead of what GnuPG says.
        let repo = &f.repo;
        for (name, value) in [("gpg.format", "openpgp"), ("commit.gpgsign", "true"), ("user.signingkey", &"AB".repeat(20))] {
            git(Some(repo), &["config", name, value]).unwrap();
        }
        let e = crate::work::refused(git(Some(repo), &["commit", "-q", "--allow-empty", "-m", "x"]).unwrap_err());
        assert!(e.starts_with("[sign] "), "{e}"); // an older git doesn't say why
    }

    #[test]
    fn says_what_gnupg_means() {
        let git = |line: &str| crate::work::refused(format!("git failed: error: gpg failed to sign the data:\n[GNUPG:] KEY_CONSIDERED AB 2\n{line}\nfatal: failed to write commit object"));
        assert_eq!(git("gpg: skipped \"AB\": No secret key\ngpg: signing failed: No secret key"), format!("[sign] {GONE}"));
        assert_eq!(git("gpg: signing failed: Operation cancelled"), format!("[sign] {CLOSED}"));
        assert!(git("gpg: signing failed: Inappropriate ioctl for device").starts_with("[sign] This GPG key has a passphrase"));
        assert!(git("gpg: signing failed: Something new").contains("Something new"));
    }

    #[test]
    fn reads_which_gpg_keys_there_are() {
        let list = "sec:u:255:22:1111111111111111:1700000000:::u:::scESC:::+::ed25519:::0:\n\
            fpr:::::::::AAAA1111:\ngrp:::::::::BBBB:\n\
            uid:u::::1700000000::HASH::Ann \\x3a Lee <ann@example.com>::::::::::0:\n\
            uid:r::::1700000000::HASH::Old <old@example.com>::::::::::0:\n\
            uid:u::::1700000000::HASH::Ann <ann@home.example>::::::::::0:\r\n\
            ssb:u:255:18:2222222222222222:1700000000::::::e:::+::cv25519::\nfpr:::::::::CCCC2222:\n\
            sec:e:255:22:3333333333333333:1500000000:1600000000::u:::sc:::+::ed25519:::0:\nfpr:::::::::DDDD3333:\nuid:e::::1::H::Late <late@example.com>::::::::::0:\n\
            sec:u:255:22:4444444444444444:1700000000:::u:::cC:::+::ed25519:::0:\nfpr:::::::::EEEE4444:\nuid:u::::1::H::Never <never@example.com>::::::::::0:\n";
        assert_eq!(listed(list), [Gpg { id: "AAAA1111".into(), who: vec!["Ann : Lee <ann@example.com>".into(), "Ann <ann@home.example>".into()] }]);
        assert_eq!(listed(""), []);
    }

    #[test]
    fn a_key_without_its_public_half_cant_sign() {
        let (f, work, _) = two("sign half");
        std::fs::remove_file(format!("{}.pub", key(&f, &work))).unwrap();
        assert!(f.store.set_sign(&work, true, None).unwrap_err().starts_with("The public half of this key is missing"));
        assert_eq!(by(&f, &commit(&f, &[])), None);
    }

    fn locked(f: &Fixture) -> String {
        let path = f.root.join("locked").display().to_string();
        output(command("ssh-keygen").args(["-q", "-t", "ed25519", "-N", "a secret", "-f", &path])).unwrap();
        path
    }

    #[test]
    fn a_key_that_can_not_sign_is_refused_at_once() {
        let (f, work, _) = two("sign locked");
        let locked = locked(&f);
        f.store.save_account(Account { key: locked, ..f.store.account(&work).unwrap() }).unwrap();
        let start = Instant::now();
        let e = f.store.set_sign(&work, true, None).unwrap_err();
        assert!(e.starts_with("[locked] ") && start.elapsed() < Duration::from_secs(5), "{e}");
        assert!(!f.store.account(&work).unwrap().sign);
        assert_eq!(by(&f, &commit(&f, &[])), None); // and commits go on without
        assert!(!f.root.join("config/sign.git").exists());
    }

    #[test]
    fn says_whose_signature_is_on_a_commit() {
        let (f, work, home) = two("signed by");
        let with = |key: &str| ["-c".into(), "gpg.format=ssh".into(), "-c".into(), format!("user.signingkey={key}"), "-c".into(), "commit.gpgsign=true".into()];
        let sign = |key: &str| commit(&f, &with(key).iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(by(&f, &sign(&key(&f, &home))), good(Some(&home)));
        let stranger = f.root.join("stranger").display().to_string();
        output(command("ssh-keygen").args(["-q", "-t", "ed25519", "-N", "", "-f", &stranger])).unwrap();
        assert_eq!(by(&f, &sign(&stranger)), good(None));

        let mine = sign(&key(&f, &work));
        assert_eq!(by(&f, &mine), good(Some(&work)));
        let raw = git(Some(&f.repo), &["cat-file", "commit", &mine]).unwrap();
        let write = |raw: String| {
            let id = crate::fix::feed(&f.repo, &["hash-object", "-t", "commit", "-w", "--stdin"], raw.as_bytes()).unwrap();
            by(&f, String::from_utf8(id).unwrap().trim()).unwrap().state
        };
        assert_eq!(write(raw.replace("\n\nx", "\n\nsomething else")), "bad");
        // Only GnuPG can read these, and it may not be here.
        assert_eq!(write(raw.replace("SSH SIGNATURE", "PGP SIGNATURE")), "unknown");
    }

    #[test]
    fn tells_whose_key_git_signs_with() {
        let (f, work, home) = two("signer");
        let signer = || f.store.snapshot().unwrap().repos.remove(0);
        assert_eq!(signer().signer, None);
        // Someone who set it up for everything on this computer, in each way git takes a key.
        let run = |args: &[&str]| git(Some(&f.repo), &[&["config", "--local"], args].concat()).unwrap();
        run(&["gpg.format", "ssh"]);
        run(&["commit.gpgsign", "yes"]);
        let public = fs::read_to_string(format!("{}.pub", key(&f, &home))).unwrap();
        for value in [key(&f, &home), format!("{}.pub", key(&f, &home)), "~/ssh/pushas_home".into(), format!("key::{}", public.trim())] {
            run(&["user.signingkey", &value]);
            let repo = signer();
            assert_eq!((repo.signer.as_ref(), repo.problem), (Some(&home), None), "{value}");
        }
        run(&["commit.gpgsign", "false"]);
        assert_eq!(signer().signer, None);

        // Its own settings come after those of the account, so they win.
        f.store.set_sign(&work, true, None).unwrap();
        let repo = signer();
        assert_eq!((repo.signer, repo.remedy), (None, Some("own")));
        assert!(repo.own.contains(&"commit.gpgsign = false".into()), "{:?}", repo.own);
        f.store.clear_own(&f.repo).unwrap();
        let repo = signer();
        assert_eq!((repo.signer, repo.problem), (Some(work), None));
    }

    #[test]
    fn fixed_commits_are_signed_again_but_not_those_of_others() {
        let (f, work, _) = two("sign fix");
        f.store.set_sign(&work, true, None).unwrap();
        let first = commit(&f, &["-c", "user.email=home@example.com"]);
        let theirs = commit(&f, &["-c", "user.name=Ben", "-c", "user.email=ben@example.com"]);
        assert_eq!((by(&f, &first), by(&f, &theirs)), (good(Some(&work)), good(Some(&work))));
        // Only the one of Ben loses it: the key of this account says nothing about them.
        assert_eq!(serde_json::to_value(f.store.fixable(&f.repo).unwrap()).unwrap()["signed"], 1);
        assert_eq!(f.store.fix(&f.repo), Ok(1));
        let ids = git(Some(&f.repo), &["rev-parse", "HEAD~1", "HEAD"]).unwrap();
        let ids: Vec<_> = ids.lines().map(|id| by(&f, id)).collect();
        assert_eq!(ids, [good(Some(&work)), None]);
        git(Some(&f.repo), &["fsck", "--strict"]).unwrap();
    }
}
