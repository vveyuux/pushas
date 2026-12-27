//! What some git hosts do in their own way. The others take `git@host:path.git` on port 22, with any kind of key.
//! Checked in December 2026, in what they write about it and with what their servers answer.

use crate::store::{Account, Remote};

pub struct Way {
    /// Where ssh goes, when that isn't the name of the website.
    ssh: Option<&'static str>,
    /// Goes before the path.
    before: &'static str,
    /// Knows a repo with `.git` after its name too.
    git: bool,
    /// Takes no other keys than RSA.
    pub rsa: bool,
    /// Lets in every key, and only says at a repo that it doesn't know it.
    pub blind: bool,
    /// Wants a name of your own where others want `git`.
    pub named: bool,
}

pub fn way(host: &str) -> Way {
    let plain = Way { ssh: None, before: "", git: true, rsa: false, blind: false, named: false };
    match host.to_ascii_lowercase().as_str() {
        "dev.azure.com" => Way { ssh: Some("ssh.dev.azure.com"), before: "v3/", git: false, rsa: true, blind: true, ..plain },
        "huggingface.co" => Way { ssh: Some("hf.co"), git: false, ..plain },
        "git.sr.ht" => Way { git: false, ..plain },
        "git.launchpad.net" | "git.code.sf.net" => Way { git: false, named: true, ..plain },
        host if host.starts_with("git-codecommit.") => Way { git: false, rsa: true, named: true, ..plain },
        _ => plain,
    }
}

/// The port of Bitbucket on a server of your own, unless someone changed it.
const BITBUCKET: u16 = 7999;

impl Account {
    /// The name ssh logs in with.
    pub fn login(&self) -> &str {
        if self.user.is_empty() { "git" } else { &self.user }
    }

    pub fn ssh_host(&self) -> &str {
        way(&self.host).ssh.unwrap_or(&self.host)
    }

    /// What every link to this host starts with. The short form has no room for a port, and some hosts only write the long one.
    pub fn base(&self) -> String {
        let (login, host, before) = (self.login(), self.ssh_host(), way(&self.host).before);
        match self.port {
            None if self.user.is_empty() => format!("{login}@{host}:{before}"),
            port => format!("ssh://{login}@{host}{}/{before}", port.map_or(String::new(), |port| format!(":{port}"))),
        }
    }

    /// Where git finds a repo of this host.
    pub fn address(&self, path: &str) -> String {
        format!("{}{path}{}", self.base(), if way(&self.host).git { ".git" } else { "" })
    }

    /// Other ways to write `base`, which git swaps for it. Without this HTTPS remotes skip the key.
    pub fn others(&self) -> Vec<String> {
        let host = &self.host;
        // Its web links have more in them than a path, see `known`.
        if !way(host).before.is_empty() {
            return Vec::new();
        }
        let mut all = vec![format!("https://{host}/")];
        if self.port == Some(BITBUCKET) {
            all.push(format!("https://{host}/scm/"));
        }
        if self.port.is_some() || !self.user.is_empty() {
            all.extend([format!("git@{host}:"), format!("ssh://git@{host}/"), format!("ssh://{host}/")]);
            if self.port.is_some() {
                all.push(format!("{}@{host}:", self.login()));
            }
        }
        all.sort();
        all.dedup();
        all
    }

    /// The path of a repo in a link to its page on this host.
    pub fn path(&self, path: &str) -> String {
        let parts: Vec<&str> = path.split('/').collect();
        match parts[..] {
            ["scm", owner, name] | ["projects", owner, "repos", name, ..] if self.port == Some(BITBUCKET) => format!("{owner}/{name}"),
            ["users", owner, "repos", name, ..] if self.port == Some(BITBUCKET) => format!("~{owner}/{name}"),
            _ => path.into(),
        }
    }
}

/// A remote under the name and path people know it by, whichever way it was written.
pub fn known(remote: Remote) -> Remote {
    let low = remote.host.to_ascii_lowercase();
    let parts: Vec<&str> = remote.path.split('/').collect();
    let (host, path) = match (low.as_str(), &parts[..]) {
        ("ssh.dev.azure.com" | "vs-ssh.visualstudio.com", ["v3", rest @ ..]) => ("dev.azure.com", rest.join("/")),
        ("dev.azure.com", [org, project, "_git", name, ..]) => ("dev.azure.com", format!("{org}/{project}/{name}")),
        // A project whose first repo has its name.
        ("dev.azure.com", [org, "_git", name, ..]) => ("dev.azure.com", format!("{org}/{name}/{name}")),
        (old, rest) if old.ends_with(".visualstudio.com") => {
            let org = &old[..old.len() - ".visualstudio.com".len()];
            match rest.strip_prefix(&["DefaultCollection"]).unwrap_or(rest) {
                [project, "_git", name, ..] => ("dev.azure.com", format!("{org}/{project}/{name}")),
                ["_git", name, ..] => ("dev.azure.com", format!("{org}/{name}/{name}")),
                _ => return remote,
            }
        }
        ("hf.co", _) => ("huggingface.co", remote.path.clone()),
        ("code.launchpad.net", _) => ("git.launchpad.net", remote.path.clone()),
        _ => return remote,
    };
    Remote { host: host.into(), path, ..remote }
}

/// Who the host says the key belongs to.
/// GitHub: "Hi ann! You've…", Gitea: "Hi there, ann! You've…", GitLab: "Welcome to GitLab, @ann!", Hugging Face: "Hi ann, welcome…"
pub fn greeting(reply: &str) -> Option<String> {
    reply.lines().find_map(|line| {
        let rest = line
            .strip_prefix("Hi there, ")
            .or_else(|| line.strip_prefix("Hi "))
            .or_else(|| line.strip_prefix("Welcome to GitLab, @"))?;
        let name = rest.split_once(['!', ','])?.0;
        // "Hi there!" is for anyone.
        (name != "there").then(|| name.to_string())
    })
}

/// The program a host runs, for the links to its pages. Many have a name of their own that doesn't tell.
pub fn runs(reply: &str) -> Option<&'static str> {
    let says = |words: &[&str]| words.iter().any(|w| reply.contains(w));
    match () {
        _ if says(&["Welcome to GitLab"]) => Some("gitlab"),
        _ if says(&["Gitea", "Forgejo", "Gogs"]) => Some("gitea"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::parse_remote;

    fn on(host: &str, user: &str, port: Option<u16>) -> Account {
        Account { host: host.into(), user: user.into(), port, ..Default::default() }
    }

    #[test]
    fn every_host_gets_links_the_way_it_writes_them() {
        for (account, path, link) in [
            (on("github.com", "", None), "acme/shop", "git@github.com:acme/shop.git"),
            (on("git.sr.ht", "", None), "~ann/shop", "git@git.sr.ht:~ann/shop"),
            (on("dev.azure.com", "", None), "acme/My%20Shop/api", "git@ssh.dev.azure.com:v3/acme/My%20Shop/api"),
            (on("huggingface.co", "", None), "datasets/ann/words", "git@hf.co:datasets/ann/words"),
            (on("git.launchpad.net", "ann", None), "~ann/shop/+git/shop", "ssh://ann@git.launchpad.net/~ann/shop/+git/shop"),
            (on("git-codecommit.us-east-2.amazonaws.com", "APKAEXAMPLE", None), "v1/repos/Shop", "ssh://APKAEXAMPLE@git-codecommit.us-east-2.amazonaws.com/v1/repos/Shop"),
            (on("git.code.sf.net", "ann", None), "p/shop/code", "ssh://ann@git.code.sf.net/p/shop/code"),
            (on("code.acme.example", "", Some(7999)), "SHOP/api", "ssh://git@code.acme.example:7999/SHOP/api.git"),
            (on("git.acme.example", "forgejo", Some(2222)), "ann/shop", "ssh://forgejo@git.acme.example:2222/ann/shop.git"),
        ] {
            assert_eq!(account.address(path), link);
            // And read again it is the same repo.
            let back = parse_remote(link).unwrap();
            assert_eq!((back.host.as_str(), back.path.as_str()), (account.host.as_str(), path), "{link}");
        }
    }

    #[test]
    fn links_people_copy_from_a_page_are_the_same_repo() {
        for link in [
            "https://acme@dev.azure.com/acme/Shop/_git/api",
            "https://dev.azure.com/acme/Shop/_git/api?path=/src",
            "https://acme.visualstudio.com/Shop/_git/api",
            "https://acme.visualstudio.com/DefaultCollection/Shop/_git/api",
            "acme@vs-ssh.visualstudio.com:v3/acme/Shop/api",
        ] {
            let remote = parse_remote(link.split('?').next().unwrap()).unwrap();
            assert_eq!((remote.host.as_str(), remote.path.as_str()), ("dev.azure.com", "acme/Shop/api"), "{link}");
        }
        assert_eq!(parse_remote("https://dev.azure.com/acme/_git/shop").unwrap().path, "acme/shop/shop");
        assert_eq!(parse_remote("https://hf.co/ann/words").unwrap().host, "huggingface.co");
        let bitbucket = on("code.acme.example", "", Some(7999));
        for path in ["scm/SHOP/api", "projects/SHOP/repos/api", "projects/SHOP/repos/api/browse", "SHOP/api"] {
            assert_eq!(bitbucket.path(path), "SHOP/api");
        }
        assert_eq!(on("gitlab.acme.example", "", None).path("scm/shop/api"), "scm/shop/api", "a group can have this name");
    }

    #[test]
    fn a_greeting_only_counts_when_it_has_a_name() {
        for (reply, name) in [
            ("Hi ann! You've successfully authenticated, but GitHub does not provide shell access.", Some("ann")),
            ("Hi there, ann! You've successfully authenticated with the key named x, but Forgejo does not provide shell access.", Some("ann")),
            ("Welcome to GitLab, @ann!", Some("ann")),
            ("Hi ann-lee, welcome to Hugging Face.", Some("ann-lee")),
            ("Hi there! You've successfully authenticated with the deploy key named x, but Gitea does not provide shell access.", None),
            ("remote: Shell access is not supported.", None),
        ] {
            assert_eq!(greeting(reply).as_deref(), name, "{reply}");
        }
        assert_eq!(runs("Welcome to GitLab, @ann!"), Some("gitlab"));
        assert_eq!(runs("Hi there, ann! … but Forgejo does not provide shell access."), Some("gitea"));
    }
}
