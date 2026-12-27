#[cfg(target_os = "macos")]
mod bar;
#[cfg(target_os = "macos")]
mod bulk;
mod fix;
#[cfg(target_os = "macos")]
mod glide;
mod store;

use fix::Fixable;
use store::{Account, Commit, Commits, Detail, Folder, Past, Size, Snapshot, Store, Text};
use std::collections::BTreeMap;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

type Reply<T> = Result<T, String>;

// `async` moves each command off the main thread, so git and ssh never freeze the window.
#[tauri::command(async)]
fn load(store: State<Store>) -> Reply<Snapshot> {
    store.snapshot()
}

#[tauri::command(async)]
fn stamp(store: State<Store>) -> Reply<String> {
    store.stamp()
}

#[tauri::command(async)]
fn commits(store: State<Store>, days: u32) -> Reply<Commits> {
    store.commits(days)
}

#[tauri::command(async)]
fn past(store: State<Store>) -> Reply<Past> {
    store.past()
}

#[tauri::command(async)]
fn set_emails(store: State<Store>, emails: BTreeMap<String, bool>) -> Reply<()> {
    store.set_emails(emails)
}

#[tauri::command(async)]
fn commits_on(store: State<Store>, day: String) -> Reply<BTreeMap<String, Vec<Commit>>> {
    store.commits_on(&day)
}

#[tauri::command(async)]
fn graph(store: State<Store>, path: String, skip: u32) -> Reply<Vec<Commit>> {
    store.graph(&path, skip)
}

#[tauri::command(async)]
fn texts(store: State<Store>, path: String, skip: u32) -> Reply<BTreeMap<String, Text>> {
    store.texts(&path, skip)
}

#[tauri::command(async)]
fn detail(store: State<Store>, path: String, id: String) -> Reply<Detail> {
    store.detail(&path, &id)
}

#[tauri::command(async)]
fn save_account(store: State<Store>, account: Account) -> Reply<String> {
    store.save_account(account)
}

#[tauri::command(async)]
fn delete_account(store: State<Store>, id: String) -> Reply<()> {
    store.delete_account(&id)
}

#[tauri::command(async)]
fn check_account(store: State<Store>, id: String) -> Reply<String> {
    store.check_account(&id)
}

#[tauri::command(async)]
fn scan(store: State<Store>, path: String) -> Reply<Vec<Folder>> {
    store.scan(&path)
}

#[tauri::command(async)]
fn confirm_email(store: State<Store>, id: String) -> Reply<()> {
    store.confirm_email(&id)
}

#[tauri::command(async)]
fn add_repos(store: State<Store>, paths: Vec<String>) -> Reply<()> {
    store.add_repos(paths)
}

#[tauri::command(async)]
fn measure(store: State<Store>, path: String) -> Reply<Size> {
    store.measure(&path)
}

#[tauri::command(async)]
fn remove_repo(store: State<Store>, path: String) -> Reply<()> {
    store.remove_repo(&path)
}

#[tauri::command(async)]
fn assign(store: State<Store>, paths: Vec<String>, account: Option<String>) -> Reply<()> {
    store.assign(&paths, account.as_deref())
}

#[tauri::command(async)]
fn set_folder(store: State<Store>, path: String, account: Option<String>) -> Reply<()> {
    store.set_folder(&path, account.as_deref())
}

#[tauri::command(async)]
fn set_guard(store: State<Store>, on: bool) -> Reply<()> {
    store.set_guard(on)
}

#[tauri::command(async)]
fn fixable(store: State<Store>, path: String) -> Reply<Fixable> {
    store.fixable(&path)
}

#[tauri::command(async)]
fn fix(store: State<Store>, path: String) -> Reply<usize> {
    store.fix(&path)
}

async fn newer(app: &AppHandle) -> Reply<Option<Update>> {
    let failed = |e| format!("Can't update: {e}");
    app.updater().map_err(failed)?.check().await.map_err(failed)
}

#[tauri::command]
async fn find_update(app: AppHandle) -> Reply<Option<String>> {
    Ok(newer(&app).await?.map(|update| update.version))
}

/// Only takes what our own key signed, then starts the new version.
#[tauri::command]
async fn install_update(app: AppHandle) -> Reply<()> {
    let update = newer(&app).await?.ok_or("There's no newer version any more.")?;
    update.download_and_install(|_, _| {}, || {}).await.map_err(|e| format!("Can't update: {e}"))?;
    #[cfg(target_os = "macos")]
    if bundle().is_some_and(|app| reopen_when_closed(&app).is_ok()) {
        app.cleanup_before_exit();
        std::process::exit(0);
    }
    app.restart()
}

/// The app this runs from, none in development.
#[cfg(target_os = "macos")]
fn bundle() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?; // PushAs.app/Contents/MacOS/pushas
    exe.ancestors().nth(3).filter(|app| app.extension().is_some_and(|e| e == "app")).map(Into::into)
}

/// `restart` opens the new version while this one still runs, so the Dock gives it an icon of its own.
#[cfg(target_os = "macos")]
fn reopen_when_closed(app: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::process::CommandExt;
    let script = r#"while kill -0 "$0" 2>/dev/null; do sleep 0.1; done; open "$1" || { sleep 1; open "$1"; }"#;
    let pid = std::process::id().to_string();
    std::process::Command::new("/bin/sh").args(["-c", script, &pid]).arg(app).process_group(0).spawn()?;
    Ok(())
}

/// Not `async`: macOS only lets the main thread touch the Dock icon.
#[tauri::command]
fn set_icon(window: tauri::Window, png: Vec<u8>) -> Reply<()> {
    #[cfg(target_os = "macos")]
    {
        use objc2::{AllocAnyThread, MainThreadMarker};
        use objc2_app_kit::{NSApplication, NSImage};
        use objc2_foundation::{NSData, NSDistributedNotificationCenter, NSString};
        let main = MainThreadMarker::new().ok_or("The icon can only change on the main thread.")?;
        let image =
            NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&png)).ok_or("That icon can't be read.")?;
        unsafe { NSApplication::sharedApplication(main).setApplicationIconImage(Some(&image)) };
        // For dock/tile.m, which shows it when PushAs is closed.
        let dir = window.path().app_config_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join("icon.png"), &png)).map_err(|e| e.to_string())?;
        let changed = NSString::from_str(&format!("{}.icon", window.config().identifier));
        unsafe { NSDistributedNotificationCenter::defaultCenter().postNotificationName_object(&changed, None) };
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    window.set_icon(tauri::image::Image::from_bytes(&png).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

/// What the menu bar of a Mac shows, see `bar`. Not `async`: only the main thread can change it.
#[tauri::command]
fn set_bar(app: AppHandle, items: serde_json::Value, alert: bool, song: serde_json::Value) -> Reply<()> {
    #[cfg(target_os = "macos")]
    {
        let main = objc2::MainThreadMarker::new().ok_or("The menu bar can only change on the main thread.")?;
        let wrong = |e: serde_json::Error| e.to_string();
        bar::set(app, serde_json::from_value(items).map_err(wrong)?, alert, &serde_json::from_value(song).map_err(wrong)?, main);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (app, items, alert, song);
    Ok(())
}

pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.on_window_event(bar::closing);
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let path = app.path();
            app.manage(Store::new(path.app_config_dir()?, path.home_dir()?.join(".ssh")));
            #[cfg(target_os = "macos")]
            if let Some(main) = objc2::MainThreadMarker::new() {
                glide::start(main);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load,
            stamp,
            commits,
            commits_on,
            past,
            set_emails,
            graph,
            texts,
            detail,
            save_account,
            delete_account,
            check_account,
            confirm_email,
            scan,
            add_repos,
            measure,
            set_icon,
            set_bar,
            remove_repo,
            assign,
            set_folder,
            set_guard,
            fixable,
            fix,
            find_update,
            install_update
        ])
        .build(tauri::generate_context!())
        .expect("PushAs failed to start")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { has_visible_windows: false, .. } = _event {
                bar::show(_app);
            }
        });
}
