//! The command `pushas`: opens a folder in this app from a terminal, as `pushas .` does.
//! The command is a small file that starts the app with that folder. When one runs already, that one gets the folder.

use crate::store::{command, text, Res};
use serde::Serialize;
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Stdio,
    sync::Mutex,
    thread::sleep,
    time::{Duration, Instant},
};

const NAME: &str = if cfg!(windows) { "pushas.cmd" } else { "pushas" };
const MARK: &str = "Made by PushAs";

/// The folder somebody asked for, until the window is ready for it.
pub static ASKED: Mutex<Option<String>> = Mutex::new(None);

/// Where the folder waits for the app that runs.
fn note(dir: &Path) -> PathBuf {
    dir.join("visit")
}

/// The folder somebody asked for in a terminal, once.
pub fn take(dir: &Path) -> Option<String> {
    let path = fs::read_to_string(note(dir)).ok()?;
    let _ = fs::remove_file(note(dir));
    Some(path).filter(|path| Path::new(path).is_dir())
}

/// What stands behind the command. Everything that starts with a dash is from the system, or a question.
fn wanted(mut args: impl Iterator<Item = OsString>) -> Option<OsString> {
    args.nth(1).filter(|arg| !arg.to_string_lossy().starts_with('-'))
}

/// The folder as the app knows it, or the one a file is in.
fn folder(path: &Path) -> Option<String> {
    let full = fs::canonicalize(path).ok()?;
    let full = if full.is_dir() { full.as_path() } else { full.parent()? };
    let name = full.to_str()?;
    // Windows puts this before a path that goes past its own limits.
    Some(match name.strip_prefix(r"\\?\UNC\") {
        Some(rest) => format!(r"\\{rest}"),
        None => name.strip_prefix(r"\\?\").unwrap_or(name).into(),
    })
}

/// Hands a folder from the command line to the app. True when that was all there was to do.
pub fn called(identifier: &str) -> bool {
    let first = std::env::args().nth(1).unwrap_or_default();
    if ["--version", "-v"].contains(&&*first) {
        println!("PushAs {}", env!("CARGO_PKG_VERSION"));
        return true;
    }
    if ["--help", "-h"].contains(&&*first) {
        println!("pushas          opens PushAs\npushas <folder> opens the repo in that folder, as in: pushas .");
        return true;
    }
    let Some(path) = wanted(std::env::args_os()) else { return false };
    let Some(folder) = folder(Path::new(&path)) else {
        eprintln!("There's nothing at {}.", path.to_string_lossy());
        std::process::exit(1);
    };
    let Some(dir) = config().map(|dir| dir.join(identifier)) else { return false };
    if let Err(e) = fs::create_dir_all(&dir).and_then(|_| fs::write(note(&dir), folder)) {
        eprintln!("Can't tell PushAs: {e}");
        std::process::exit(1);
    }
    // A Mac brings the one that runs to the front, or starts it. That one looks for the note.
    #[cfg(target_os = "macos")]
    if let Some(app) = crate::bundle() {
        let _ = command("open").arg(app).status();
        return true;
    }
    let until = Instant::now() + Duration::from_millis(1500);
    while Instant::now() < until {
        sleep(Duration::from_millis(40));
        if !note(&dir).exists() {
            return true;
        }
    }
    // None runs, so this starts one that doesn't hold the terminal.
    let mut app = command(&this().to_string_lossy());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut app, 0);
    let _ = app.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    true
}

/// Where apps keep their settings, as Tauri has it.
fn config() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|dir| dir.is_absolute());
    if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|home| home.join(".config")))
    }
}

/// The file of this app. An AppImage runs from a place that is gone when it closes.
fn this() -> PathBuf {
    std::env::var_os("APPIMAGE").map(PathBuf::from).or_else(|| std::env::current_exe().ok()).unwrap_or_default()
}

/// If the command is there, and where.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Shim {
    pub file: Option<String>,
    /// It came with the app, so there is nothing to switch.
    pub fixed: bool,
    /// What to add to the settings of your shell, when it doesn't look in that folder.
    pub line: Option<String>,
}

/// The folders it can be in, the best first. Those in your own home need no password.
fn places(home: &Path) -> Vec<PathBuf> {
    if cfg!(windows) {
        return vec![home.join(r"AppData\Local\Microsoft\WindowsApps")];
    }
    vec![home.join(".local/bin"), home.join("bin"), "/opt/homebrew/bin".into(), "/usr/local/bin".into()]
}

fn script(app: &Path) -> String {
    let app = app.to_string_lossy();
    if cfg!(windows) {
        format!("@rem {MARK}\r\n@\"{app}\" %*\r\n")
    } else {
        format!("#!/bin/sh\n# {MARK}. Opens a folder in it, as in: pushas .\nexec '{}' \"$@\"\n", app.replace('\'', r"'\''"))
    }
}

/// The folders your shell looks in, as an app that isn't started from one doesn't know them.
#[cfg(unix)]
fn shell_path() -> String {
    use std::io::Read;
    let own = std::env::var("PATH").unwrap_or_default();
    let shell = std::env::var("SHELL").unwrap_or("/bin/sh".into());
    let mut ask = command(&shell);
    ask.args(["-ilc", "printf '\\n[%s]\\n' \"$PATH\""]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    std::os::unix::process::CommandExt::process_group(&mut ask, 0); // or it takes the terminal away from us
    let Ok(mut child) = ask.spawn() else { return own };
    let until = Instant::now() + Duration::from_secs(4);
    while Instant::now() < until && matches!(child.try_wait(), Ok(None)) {
        sleep(Duration::from_millis(20));
    }
    let _ = child.kill();
    let _ = child.wait();
    let mut said = String::new();
    let _ = child.stdout.take().map(|mut out| out.read_to_string(&mut said));
    said.lines().rev().find_map(|line| line.strip_prefix('[')?.strip_suffix(']')).map_or(own, Into::into)
}

#[cfg(windows)]
fn shell_path() -> String {
    std::env::var("PATH").unwrap_or_default()
}

pub fn state(home: &Path) -> Shim {
    look(&places(home), &this(), &shell_path())
}

fn look(places: &[PathBuf], app: &Path, path: &str) -> Shim {
    let known: Vec<PathBuf> = std::env::split_paths(path).collect();
    if cfg!(target_os = "linux") && known.iter().any(|dir| fs::canonicalize(dir.join("pushas")).is_ok_and(|file| file == app)) {
        return Shim { file: Some(app.to_string_lossy().into()), fixed: true, line: None };
    }
    let mine = |dir: &&PathBuf| fs::read_to_string(dir.join(NAME)).is_ok_and(|said| said == script(app));
    let Some(dir) = places.iter().find(mine) else { return Shim::default() };
    let line = (!cfg!(windows) && !known.contains(dir)).then(|| format!("export PATH=\"{}:$PATH\"", dir.display()));
    Shim { file: Some(dir.join(NAME).to_string_lossy().into()), fixed: false, line }
}

pub fn set(home: &Path, on: bool) -> Res<Shim> {
    let (places, path) = (places(home), shell_path());
    if on { put(&places, &this(), &path)? } else { clear(&places)? }
    Ok(look(&places, &this(), &path))
}

fn ours(file: &Path) -> bool {
    fs::read_to_string(file).is_ok_and(|said| said.contains(MARK))
}

fn put(places: &[PathBuf], app: &Path, path: &str) -> Res<()> {
    let known: Vec<PathBuf> = std::env::split_paths(path).collect();
    let mut last = Err("There's no folder to put it in.".to_string());
    // First where your shell looks already, and else in the first one, which it gets told about.
    for dir in places.iter().filter(|dir| known.contains(dir)).chain(&places[..1]) {
        let file = dir.join(NAME);
        if file.exists() && !ours(&file) {
            return Err(format!("There's another {} already, and that one stays.", file.display()));
        }
        last = fs::create_dir_all(dir).and_then(|_| fs::write(&file, script(app))).map_err(text);
        #[cfg(unix)]
        if last.is_ok() {
            use std::os::unix::fs::PermissionsExt;
            last = fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).map_err(text);
        }
        if last.is_ok() {
            break;
        }
    }
    last
}

fn clear(places: &[PathBuf]) -> Res<()> {
    places.iter().map(|dir| dir.join(NAME)).filter(|file| ours(file)).try_for_each(|file| fs::remove_file(file).map_err(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pushas it's {test} {}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::canonicalize(dir).unwrap()
    }

    #[test]
    fn a_folder_is_handed_over_once() {
        let dir = room("visit");
        assert_eq!(take(&dir), None);
        let inner = dir.join("ร้าน กาแฟ");
        fs::create_dir(&inner).unwrap();
        fs::write(inner.join("a.txt"), "").unwrap();
        let name = folder(&inner).unwrap();
        assert!(!name.starts_with(r"\\?\"));
        assert_eq!(folder(&inner.join("a.txt")).unwrap(), name, "a file stands for its folder");
        assert_eq!(folder(&dir.join("nothing")), None);
        fs::write(note(&dir), &name).unwrap();
        assert_eq!((take(&dir), take(&dir)), (Some(name), None));
        fs::write(note(&dir), "/not/there").unwrap();
        assert_eq!(take(&dir), None);
        let args = |all: &[&str]| wanted(all.iter().map(OsString::from)).map(|arg| arg.to_string_lossy().into_owned());
        assert_eq!((args(&["pushas"]), args(&["pushas", "-psn_0_1"]), args(&["pushas", "."])), (None, None, Some(".".into())));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_command_comes_and_goes_and_leaves_others_alone() {
        let dir = room("shim");
        let (one, two, app) = (dir.join("one"), dir.join("two"), dir.join("app it's"));
        let all = [one.clone(), two.clone()];
        let path = std::env::join_paths([&two]).unwrap().into_string().unwrap();
        assert_eq!(look(&all, &app, &path), Shim::default());
        put(&all, &app, &path).unwrap();
        assert_eq!(look(&all, &app, &path).file.as_deref(), two.join(NAME).to_str(), "where the shell looks");
        assert_eq!(look(&all, &app, &path).line, None);
        assert_eq!(look(&all, &dir.join("moved"), &path), Shim::default(), "it starts another app");
        clear(&all).unwrap();
        assert_eq!(look(&all, &app, &path), Shim::default());

        put(&all, &app, "").unwrap();
        let shim = look(&all, &app, "");
        assert_eq!(shim.file.as_deref(), one.join(NAME).to_str());
        assert_eq!(shim.line.is_some(), cfg!(unix), "the shell has to hear of it");
        clear(&all).unwrap();

        fs::write(one.join(NAME), "something else").unwrap();
        assert!(put(&all, &app, "").unwrap_err().contains("another"));
        clear(&all).unwrap();
        assert_eq!(fs::read_to_string(one.join(NAME)).unwrap(), "something else");
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_command_starts_the_app_with_what_stands_behind_it() {
        use std::os::unix::fs::PermissionsExt;
        let dir = room("start");
        let app = dir.join("app it's");
        fs::write(&app, "#!/bin/sh\nprintf '%s|' \"$@\"").unwrap();
        fs::set_permissions(&app, fs::Permissions::from_mode(0o755)).unwrap();
        put(std::slice::from_ref(&dir), &app, "").unwrap();
        let said = crate::store::output(command(dir.join(NAME).to_str().unwrap()).args([".", "ร้าน กาแฟ"])).unwrap();
        assert_eq!(said, ".|ร้าน กาแฟ|");
        assert!(shell_path().contains("/bin"));
        fs::remove_dir_all(dir).unwrap();
    }
}
