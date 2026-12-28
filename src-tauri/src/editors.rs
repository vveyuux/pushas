//! The app you write code in. Repos and files open there.

use crate::store::{command, output, Res};
use crate::sync::tag;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Those with a window, as others need a terminal: the name, the command, and the id on a Mac.
const KNOWN: [(&str, &str, &str); 25] = [
    ("VS Code", "code", "com.microsoft.VSCode"),
    ("Cursor", "cursor", "com.todesktop.230313mzl4w4u92"),
    ("Windsurf", "windsurf", "com.exafunction.windsurf"),
    ("Antigravity", "antigravity", "com.google.antigravity"),
    ("Zed", "zed", "dev.zed.Zed"),
    ("VS Code Insiders", "code-insiders", "com.microsoft.VSCodeInsiders"),
    ("VSCodium", "codium", "com.vscodium"),
    ("Sublime Text", "subl", "com.sublimetext.4"),
    ("Nova", "", "com.panic.Nova"),
    ("IntelliJ IDEA", "idea", "com.jetbrains.intellij"),
    ("IntelliJ IDEA CE", "intellij-idea-community", "com.jetbrains.intellij.ce"),
    ("WebStorm", "webstorm", "com.jetbrains.WebStorm"),
    ("PyCharm", "pycharm", "com.jetbrains.pycharm"),
    ("PyCharm CE", "pycharm-community", "com.jetbrains.pycharm.ce"),
    ("PhpStorm", "phpstorm", "com.jetbrains.PhpStorm"),
    ("GoLand", "goland", "com.jetbrains.goland"),
    ("RustRover", "rustrover", "com.jetbrains.rustrover"),
    ("Rider", "rider", "com.jetbrains.rider"),
    ("CLion", "clion", "com.jetbrains.CLion"),
    ("RubyMine", "rubymine", "com.jetbrains.rubymine"),
    ("Android Studio", "studio", "com.google.android.studio"),
    ("TextMate", "", "com.macromates.TextMate"),
    ("BBEdit", "", "com.barebones.bbedit"),
    ("MacVim", "", "org.vim.MacVim"),
    ("Xcode", "", "com.apple.dt.Xcode"),
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Editor {
    pub name: String,
    /// Its id on a Mac and its command elsewhere, or the path of an app you looked up yourself.
    pub app: String,
    /// The picture of the app, as a link with the PNG in it. Only a Mac hands it out.
    pub icon: Option<String>,
}

/// The ones to choose from, and the one you chose.
#[derive(Serialize)]
pub struct Editors {
    pub list: Vec<Editor>,
    pub now: Option<String>,
}

#[cfg(target_os = "macos")]
fn here(id: &str) -> bool {
    place(id).is_some()
}

#[cfg(target_os = "macos")]
fn place(id: &str) -> Option<objc2::rc::Retained<objc2_foundation::NSString>> {
    objc2_app_kit::NSWorkspace::sharedWorkspace().URLForApplicationWithBundleIdentifier(&objc2_foundation::NSString::from_str(id))?.path()
}

/// Sharp at 36 points on a screen with twice the pixels.
#[cfg(target_os = "macos")]
fn icon(app: &str) -> Option<String> {
    use objc2::AnyThread;
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSWorkspace};
    use objc2_foundation::{NSDataBase64EncodingOptions, NSDictionary, NSPoint, NSRect, NSSize, NSString};
    let path = if Path::new(app).is_absolute() { NSString::from_str(app) } else { place(app)? };
    let image = NSWorkspace::sharedWorkspace().iconForFile(&path);
    let mut size = NSRect::new(NSPoint::ZERO, NSSize::new(72.0, 72.0));
    let picture = unsafe { image.CGImageForProposedRect_context_hints(&mut size, None, None) }?;
    let bitmap = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &picture);
    let png = unsafe { bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
    Some(format!("data:image/png;base64,{}", png.base64EncodedStringWithOptions(NSDataBase64EncodingOptions(0))))
}

#[cfg(not(target_os = "macos"))]
fn icon(_: &str) -> Option<String> {
    None
}

#[cfg(not(target_os = "macos"))]
fn here(name: &str) -> bool {
    which(name).is_some()
}

/// The file of a command. Not by a shell, which would run what stands behind an & in the name of a file.
fn which(name: &str) -> Option<PathBuf> {
    let ends: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ".bat"] } else { &[""] };
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).flat_map(|dir| ends.iter().map(move |end| dir.join(format!("{name}{end}")))).find(|file| file.is_file())
}

/// The ones on this computer.
pub fn found() -> Vec<Editor> {
    let all = KNOWN.iter().map(|&(name, command, id)| Editor { name: name.into(), app: if cfg!(target_os = "macos") { id } else { command }.into(), icon: None });
    all.filter(|editor| here(&editor.app)).collect()
}

pub fn list(now: Option<String>) -> Editors {
    let mut list = found();
    if let Some(app) = now.as_ref().filter(|app| list.iter().all(|e| e.app != **app)) {
        list.push(Editor { name: name(app), app: app.clone(), icon: None });
    }
    for editor in &mut list {
        editor.icon = icon(&editor.app);
    }
    Editors { list, now }
}

fn name(app: &str) -> String {
    let known = KNOWN.iter().find(|(_, command, id)| [*command, *id].contains(&app)).map(|(name, ..)| name.to_string());
    known.unwrap_or_else(|| Path::new(app).file_stem().unwrap_or_default().to_string_lossy().into_owned())
}

/// The one git opens for a message, as in `code --wait`, when it is one of these.
fn of_git<'a>(editor: &str, found: &'a [Editor]) -> Option<&'a Editor> {
    let command = editor.split_whitespace().next()?.trim_matches(['"', '\'']).rsplit(['/', '\\']).next()?;
    let known = KNOWN.iter().find(|(_, name, _)| *name == command)?;
    found.iter().find(|e| e.name == known.0)
}

/// Which one to use: what you chose, then what git uses, then the only one there is. None of them is a guess.
fn choose(chosen: Option<&str>, git: &str, found: &[Editor]) -> Option<String> {
    let only = if let [one] = found { Some(one) } else { None };
    chosen.map(Into::into).or_else(|| of_git(git, found).or(only).map(|e| e.app.clone()))
}

pub fn open(path: &Path, chosen: Option<&str>, git: &str) -> Res<()> {
    let found = found();
    let Some(app) = choose(chosen, git, &found) else {
        return if found.is_empty() { plain(path) } else { Err(tag("editor", "")) };
    };
    let cant = || tag("editor", format!("Can't open {}. Choose another editor.", name(&app)));
    let own = Path::new(&app).is_absolute();
    if cfg!(target_os = "macos") {
        return output(command("open").args([if own { "-a" } else { "-b" }, &app]).arg(path)).map(drop).map_err(|_| cant());
    }
    let program = if own { Some(PathBuf::from(&app)) } else { which(&app) }.ok_or_else(cant)?;
    command(&program.to_string_lossy()).arg(path).spawn().map(drop).map_err(|_| cant())
}

/// The app that runs scripts when you open one, which is the terminal you chose for this Mac.
#[cfg(target_os = "macos")]
fn terminals() -> Vec<Vec<String>> {
    use objc2_foundation::{NSString, NSURL};
    let script = std::env::temp_dir().join(format!("pushas-{}.command", std::process::id()));
    let _ = std::fs::write(&script, "");
    let url = NSURL::fileURLWithPath(&NSString::from_str(&script.to_string_lossy()));
    let app = objc2_app_kit::NSWorkspace::sharedWorkspace().URLForApplicationToOpenURL(&url).and_then(|app| app.path());
    let _ = std::fs::remove_file(script);
    let open = |app: String| vec!["open".into(), "-a".into(), app];
    app.map(|app| open(app.to_string())).into_iter().chain([open("Terminal".into())]).collect()
}

/// The first one there is.
#[cfg(not(target_os = "macos"))]
fn terminals() -> Vec<Vec<String>> {
    let all: &[&[&str]] = if cfg!(windows) {
        &[&["wt", "-d", "."], &["cmd", "/C", "start", "powershell"]]
    } else {
        &[&["x-terminal-emulator"], &["gnome-terminal"], &["ptyxis", "--new-window"], &["konsole"], &["xfce4-terminal"], &["kitty"], &["alacritty"], &["xterm"]]
    };
    all.iter().map(|one| one.iter().map(|part| part.to_string()).collect()).collect()
}

/// Opens a folder in the terminal.
pub fn terminal(folder: &Path) -> Res<()> {
    for one in terminals() {
        let mut run = std::process::Command::new(&one[0]);
        run.args(&one[1..]).current_dir(folder);
        let there = if cfg!(target_os = "macos") { run.arg(folder).output().is_ok_and(|out| out.status.success()) } else { run.spawn().is_ok() };
        if there {
            return Ok(());
        }
    }
    Err("There is no terminal PushAs knows on this computer.".into())
}

/// Without any editor: what the system shows text and folders with.
fn plain(path: &Path) -> Res<()> {
    let folder = path.is_dir();
    let mut last = command(if cfg!(target_os = "macos") {
        "open"
    } else if !cfg!(windows) {
        "xdg-open"
    } else if folder {
        "explorer"
    } else {
        "notepad"
    });
    if cfg!(target_os = "macos") && !folder {
        last.arg("-t"); // as text, so a script doesn't run
    }
    last.arg(path).spawn().map(drop).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_editor_is_never_a_guess() {
        let some = |names: &[&str]| names.iter().map(|n| Editor { name: n.to_string(), app: format!("id of {n}"), icon: None }).collect::<Vec<_>>();
        let two = some(&["VS Code", "Cursor"]);
        assert_eq!(choose(None, "", &two), None, "it asks");
        assert_eq!(choose(None, "vim", &two), None);
        assert_eq!(choose(None, "cursor --wait", &two).unwrap(), "id of Cursor");
        assert_eq!(choose(None, "\"/usr/local/bin/code\" -w", &two).unwrap(), "id of VS Code");
        assert_eq!(choose(None, "zed --wait", &two), None, "it isn't here any more");
        assert_eq!(choose(Some("/Applications/My Editor.app"), "code", &two).unwrap(), "/Applications/My Editor.app");
        assert_eq!(choose(None, "", &some(&["Zed"])).unwrap(), "id of Zed", "there is only one");
        assert_eq!(choose(None, "", &[]), None);
        assert_eq!(name("/Applications/My Editor.app"), "My Editor");
        assert_eq!((name("code"), name("com.microsoft.VSCode")), ("VS Code".into(), "VS Code".into()));
    }

    #[test]
    fn one_you_looked_up_stays_in_the_list() {
        let Editors { list, now } = list(Some("/x/My Editor.app".into()));
        assert_eq!((list.last().unwrap().name.as_str(), now.as_deref()), ("My Editor", Some("/x/My Editor.app")));
        assert_eq!(list.len(), found().len() + 1);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_terminal_is_the_one_that_opens_scripts() {
        let all = terminals();
        assert_eq!(all.len(), 2, "{all:?}");
        assert!(all[0][2].ends_with(".app") && Path::new(&all[0][2]).is_dir(), "{all:?}");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn an_app_shows_its_own_icon() {
        for app in ["com.apple.TextEdit", "/System/Applications/TextEdit.app"] {
            let icon = icon(app).unwrap();
            assert!(icon.starts_with("data:image/png;base64,iVBOR") && icon.len() < 60_000, "{app}: {}", icon.len());
        }
        assert_eq!(icon("com.example.nobody"), None);
    }
}
