//! Accounts and their folders in a file, for another computer. No key goes along: over there every account gets its own.

use crate::store::{text, Res};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Component, Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Packed {
    pub label: String,
    pub color: String,
    pub name: String,
    pub email: String,
    pub host: String,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub port: Option<u16>,
    /// With `~` for the home folder, which has another name over there.
    #[serde(default)]
    pub folders: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Pack {
    /// Another number once an older PushAs can't read it any more.
    pushas: u32,
    accounts: Vec<Packed>,
}

/// A folder as it would be on this computer.
#[derive(Debug, PartialEq, Serialize)]
pub struct Dir {
    pub path: String,
    pub there: bool,
    /// The account it has here already, which stays.
    pub taken: Option<String>,
}

/// An account from a file, before you take it in.
#[derive(Debug, Serialize)]
pub struct Offer {
    #[serde(flatten)]
    pub account: Packed,
    /// The one here with the same email on the same host. It only gets the folders.
    pub twin: Option<String>,
    pub dirs: Vec<Dir>,
}

/// `/Users/ann/code/work` as `~/code/work`.
pub fn away(path: &str, home: &Path) -> String {
    match Path::new(path).strip_prefix(home) {
        Ok(rest) => format!("~/{}", rest.to_string_lossy().replace('\\', "/")),
        Err(_) => path.into(),
    }
}

/// The other way around. None for what is no folder on this kind of computer.
pub fn back(path: &str, home: &Path) -> Option<PathBuf> {
    let full = match path.strip_prefix("~/") {
        Some(rest) => rest.split('/').filter(|part| !part.is_empty()).fold(home.to_path_buf(), |dir, part| dir.join(part)),
        None => path.into(),
    };
    let plain = full.is_absolute() && full != home && !full.components().any(|part| part == Component::ParentDir);
    plain.then_some(full)
}

pub fn save(to: &str, accounts: Vec<Packed>) -> Res<()> {
    let json = serde_json::to_vec_pretty(&Pack { pushas: 1, accounts }).map_err(text)?;
    fs::write(to, json).map_err(|e| format!("Can't write {to}: {e}"))
}

/// As the app writes them. It becomes a style of the page, so nothing else gets in.
fn is_color(text: &str) -> bool {
    let hex = text.strip_prefix('#').is_some_and(|hex| hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()));
    let lch = text.strip_prefix("oklch(").and_then(|rest| rest.strip_suffix(')'));
    hex || lch.is_some_and(|numbers| numbers.len() < 40 && numbers.chars().all(|c| c.is_ascii_digit() || " .".contains(c)))
}

pub fn read(file: &str) -> Res<Vec<Packed>> {
    let wrong = || "This file has no accounts of PushAs in it.".to_string();
    if fs::metadata(file).map_err(|e| format!("Can't read {file}: {e}"))?.len() > 1_000_000 {
        return Err(wrong());
    }
    let bytes = fs::read(file).map_err(|e| format!("Can't read {file}: {e}"))?;
    let json: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| wrong())?;
    match json["pushas"].as_u64() {
        None => return Err(wrong()),
        Some(2..) => return Err("This file is from a newer PushAs. Update this one first.".into()),
        _ => {}
    }
    let mut pack: Pack = serde_json::from_value(json).map_err(|_| wrong())?;
    if pack.accounts.is_empty() {
        return Err(wrong());
    }
    for account in &mut pack.accounts {
        if !is_color(&account.color) {
            account.color = "#3d6df2".into();
        }
    }
    Ok(pack.accounts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_has_another_home_over_there() {
        let (ann, bo) = if cfg!(windows) { (r"C:\Users\ann", r"D:\bo") } else { ("/Users/ann", "/home/bo") };
        let work = Path::new(ann).join("code").join("ร้าน");
        assert_eq!(away(work.to_str().unwrap(), Path::new(ann)), "~/code/ร้าน");
        assert_eq!(back("~/code/ร้าน", Path::new(bo)).unwrap(), Path::new(bo).join("code").join("ร้าน"));
        for odd in ["~/", "~/../x", "code", "", if cfg!(windows) { "/Users/ann" } else { r"C:\code" }] {
            assert_eq!(back(odd, Path::new(bo)), None, "{odd}");
        }
    }

    #[test]
    fn another_file_is_told_apart() {
        let dir = std::env::temp_dir().join(format!("pushas pack {}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.json");
        let said = |json: &str| {
            fs::write(&file, json).unwrap();
            read(file.to_str().unwrap()).map(|all| all[0].color.clone()).unwrap_or_else(|e| e)
        };
        for other in ["", "[]", "{}", r#"{"accounts":[]}"#, r#"{"pushas":1,"accounts":[]}"#, r#"{"pushas":1,"accounts":[{"label":"x"}]}"#] {
            assert!(said(other).contains("no accounts"), "{other}");
        }
        assert!(said(r#"{"pushas":2}"#).contains("newer"));
        let one = |color: &str| format!(r#"{{"pushas":1,"accounts":[{{"label":"W","color":"{color}","name":"a","email":"b","host":"c"}}]}}"#);
        assert_eq!(said(&one("#12aBcd")), "#12aBcd");
        assert_eq!(said(&one("oklch(0.615 0.190 264)")), "oklch(0.615 0.190 264)");
        assert_eq!(said(&one("oklch(0.6 0.1 url(x))")), "#3d6df2");
        assert_eq!(said(&one("red;background:url(x)")), "#3d6df2");
        fs::remove_dir_all(dir).unwrap();
    }
}
