mod store;

use store::{Account, Commit, Commits, Detail, Folder, Size, Snapshot, Store, Text};
use std::collections::BTreeMap;
use tauri::{Manager, State};

type Reply<T> = Result<T, String>;

// `async` moves each command off the main thread, so git and ssh never freeze the window.
#[tauri::command(async)]
fn load(store: State<Store>) -> Reply<Snapshot> {
    store.snapshot()
}

#[tauri::command(async)]
fn commits(store: State<Store>, days: u32) -> Reply<Commits> {
    store.commits(days)
}

#[tauri::command(async)]
fn commits_on(store: State<Store>, day: String) -> Reply<BTreeMap<String, Vec<Commit>>> {
    store.commits_on(&day)
}

#[tauri::command(async)]
fn graph(store: State<Store>, path: String) -> Reply<Vec<Commit>> {
    store.graph(&path)
}

#[tauri::command(async)]
fn texts(store: State<Store>, path: String) -> Reply<BTreeMap<String, Text>> {
    store.texts(&path)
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

/// Not `async`: macOS only lets the main thread touch the Dock icon.
#[tauri::command]
fn set_icon(#[allow(unused)] window: tauri::Window, png: Vec<u8>) -> Reply<()> {
    #[cfg(target_os = "macos")]
    {
        use objc2::{AllocAnyThread, MainThreadMarker};
        use objc2_app_kit::{NSApplication, NSImage};
        use objc2_foundation::NSData;
        let main = MainThreadMarker::new().ok_or("The icon can only change on the main thread.")?;
        let image =
            NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&png)).ok_or("That icon can't be read.")?;
        unsafe { NSApplication::sharedApplication(main).setApplicationIconImage(Some(&image)) };
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    window.set_icon(tauri::image::Image::from_bytes(&png).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let path = app.path();
            app.manage(Store::new(path.app_config_dir()?, path.home_dir()?.join(".ssh")));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load,
            commits,
            commits_on,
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
            remove_repo,
            assign
        ])
        .run(tauri::generate_context!())
        .expect("PushAs failed to start");
}
