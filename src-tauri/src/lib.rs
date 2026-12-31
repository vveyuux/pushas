mod around;
#[cfg(target_os = "macos")]
mod bar;
mod begin;
mod clash;
mod editors;
#[cfg(target_os = "macos")]
mod bulk;
mod fix;
#[cfg(target_os = "macos")]
mod glide;
mod hosts;
mod hunt;
mod lfs;
mod lost;
mod pack;
mod parcel;
mod past;
mod rules;
mod shim;
mod sign;
mod store;
mod sync;
mod trash;
mod work;
#[cfg(target_os = "macos")]
mod zoom;

use around::Finished;
use begin::Fresh;
use clash::Clash;
use fix::Fixable;
use lfs::Lock;
use lost::{Losing, Moved};
use pack::Offer;
use past::{Blame, Compared, Content, Files, Person, Place as Been, Trace};
use rules::{Rules, Tried};
use shim::Shim;
use sign::{Gpg, Signed};
use store::{Account, Commit, Commits, Detail, Past, Place, Size, Snapshot, Store, Text};
use std::collections::BTreeMap;
use sync::{Forced, Joined, Much};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};
use work::{Act, Coming, Diff, Done, Draft, Of, Refs, Template, Work};

type Reply<T> = Result<T, String>;

// `async` moves each command off the main thread, so git and ssh never freeze the window.
#[tauri::command(async)]
fn load(store: State<Store>) -> Reply<Snapshot> {
    store.snapshot()
}

#[tauri::command(async)]
fn get_git() -> Reply<()> {
    store::get_git()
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
fn latest(store: State<Store>) -> Reply<BTreeMap<String, u64>> {
    store.latest()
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
fn signed(store: State<Store>, path: String, id: String) -> Reply<Option<Signed>> {
    store.signed(&path, &id)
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
fn browse(store: State<Store>, paths: Vec<String>) -> Reply<Place> {
    store.browse(&paths)
}

#[tauri::command(async)]
fn look(store: State<Store>, path: String) -> Reply<Fresh> {
    store.look(&path)
}

#[tauri::command(async)]
fn begin(store: State<Store>, path: String, account: String, commit: bool) -> Reply<()> {
    store.begin(&path, &account, commit)
}

#[tauri::command(async)]
fn first(store: State<Store>, path: String) -> Reply<Option<Fresh>> {
    store.first(&path)
}

#[tauri::command(async)]
fn publish(store: State<Store>, path: String, link: String, commit: bool) -> Reply<()> {
    store.publish(&path, &link, commit)
}

#[tauri::command(async)]
fn join(store: State<Store>, path: String, account: String, link: String) -> Reply<Joined> {
    store.join(&path, &account, &link)
}

/// Tells how far it is with `clone` events.
#[tauri::command(async)]
fn clone_repo(app: AppHandle, store: State<Store>, link: String, account: String, to: String, much: Much) -> Reply<bool> {
    store.clone_repo(&link, &account, &to, much, |progress| drop(app.emit("clone", progress)))
}

#[tauri::command(async)]
fn stop_clone(store: State<Store>) {
    store.stop_clone();
}

#[tauri::command(async)]
fn push(store: State<Store>, path: String, to: Option<String>) -> Reply<()> {
    store.push(&path, to.as_deref())
}

#[tauri::command(async)]
fn forced(store: State<Store>, path: String) -> Reply<Forced> {
    store.forced(&path)
}

#[tauri::command(async)]
fn replace(store: State<Store>, path: String, there: String, back: Option<String>) -> Reply<()> {
    store.replace(&path, &there, back.as_deref())
}

#[tauri::command(async)]
fn drafts(store: State<Store>, path: String) -> Reply<Vec<Draft>> {
    store.drafts(&path)
}

#[tauri::command(async)]
fn pull(store: State<Store>, path: String, stay: bool) -> Reply<Option<usize>> {
    store.pull(&path, stay)
}

#[tauri::command(async)]
fn fetch(store: State<Store>, paths: Vec<String>) -> BTreeMap<String, String> {
    store.fetch(&paths)
}

#[tauri::command(async)]
fn send(store: State<Store>, path: String, remote: String, name: String) -> Reply<()> {
    store.send(&path, &remote, &name)
}

#[tauri::command(async)]
fn unsend(store: State<Store>, path: String, remote: String, name: String) -> Reply<()> {
    store.unsend(&path, &remote, &name)
}

#[tauri::command(async)]
fn work(store: State<Store>, path: String) -> Reply<Work> {
    store.work(&path)
}

#[tauri::command(async)]
fn refs(store: State<Store>, path: String) -> Reply<Refs> {
    store.refs(&path)
}

#[tauri::command(async)]
fn diff(store: State<Store>, path: String, of: Of) -> Reply<Diff> {
    store.diff(&path, &of)
}

#[tauri::command(async)]
fn files(store: State<Store>, path: String, name: String) -> Reply<Files> {
    store.files(&path, &name)
}

#[tauri::command(async)]
fn content(store: State<Store>, path: String, id: String, file: String) -> Reply<Content> {
    store.content(&path, &id, &file)
}

#[tauri::command(async)]
fn blame(store: State<Store>, path: String, file: String, commit: Option<String>) -> Reply<Blame> {
    store.blame(&path, &file, commit.as_deref())
}

#[tauri::command(async)]
fn compare(store: State<Store>, path: String, from: String, to: String, since: bool) -> Reply<Compared> {
    store.compare(&path, &from, &to, since)
}

#[tauri::command(async)]
fn trail(store: State<Store>, path: String, file: String, commit: Option<String>) -> Reply<Vec<(String, String)>> {
    store.trail(&path, &file, commit.as_deref())
}

#[tauri::command(async)]
fn code(store: State<Store>, path: String, text: String) -> Reply<Vec<Trace>> {
    store.code(&path, &text)
}

/// The bytes as they are, without turning them into text on the way.
#[tauri::command(async)]
fn picture(store: State<Store>, path: String, of: Of, after: bool) -> Reply<tauri::ipc::Response> {
    store.picture(&path, &of, after).map(tauri::ipc::Response::new)
}

#[tauri::command(async)]
fn clash(store: State<Store>, path: String, file: String) -> Reply<Clash> {
    store.clash(&path, &file)
}

#[tauri::command(async)]
fn coming(store: State<Store>, path: String, name: String) -> Reply<Coming> {
    store.coming(&path, &name)
}

#[tauri::command(async)]
fn after(store: State<Store>, path: String, id: String) -> Reply<(usize, usize)> {
    store.after(&path, &id)
}

#[tauri::command(async)]
fn alone(store: State<Store>, path: String, name: String) -> Reply<usize> {
    store.alone(&path, &name)
}

#[tauri::command(async)]
fn edit(store: State<Store>, path: String, file: String) -> Reply<()> {
    store.edit(&path, &file)
}

/// On the main thread, as it moves the window.
#[cfg(target_os = "macos")]
#[tauri::command]
fn zoom(window: tauri::WebviewWindow) -> Reply<()> {
    let main = objc2::MainThreadMarker::new().ok_or("Not on the main thread.")?;
    let window = window.ns_window().map_err(|e| e.to_string())?;
    zoom::double_click(unsafe { &*window.cast::<objc2_app_kit::NSWindow>() }, main);
    Ok(())
}

#[tauri::command(async)]
fn editors(store: State<Store>) -> Reply<editors::Editors> {
    store.editors()
}

#[tauri::command(async)]
fn set_editor(store: State<Store>, app: String) -> Reply<()> {
    store.set_editor(app)
}

#[tauri::command(async)]
fn act(store: State<Store>, path: String, act: Act) -> Reply<Done> {
    store.act(&path, act)
}

#[tauri::command(async)]
fn rules(store: State<Store>, path: String) -> Reply<Rules> {
    store.rules(&path)
}

#[tauri::command(async)]
fn try_rules(store: State<Store>, path: String, text: String) -> Reply<Tried> {
    store.try_rules(&path, &text)
}

#[tauri::command(async)]
fn sort_accounts(store: State<Store>, ids: Vec<String>) -> Reply<()> {
    store.sort_accounts(&ids)
}

#[tauri::command(async)]
fn set_tags(store: State<Store>, tags: BTreeMap<String, Vec<String>>, colors: BTreeMap<String, String>) -> Reply<()> {
    store.set_tags(tags, colors)
}

#[tauri::command(async)]
fn finished(store: State<Store>, path: String) -> Reply<Vec<Finished>> {
    store.finished(&path)
}

#[tauri::command(async)]
fn terminal(store: State<Store>, path: String) -> Reply<()> {
    store.terminal(&path)
}

#[tauri::command(async)]
fn places(store: State<Store>, path: String) -> Reply<Vec<Been>> {
    store.places(&path)
}

/// Who wrote the last commits.
#[tauri::command(async)]
fn people(store: State<Store>, path: String) -> Reply<Vec<Person>> {
    store.people(&path)
}

#[tauri::command(async)]
fn template(store: State<Store>, path: String) -> Reply<Template> {
    store.template(&path)
}

/// Writes commits, or without any what changed in these files, to a file you chose.
#[tauri::command(async)]
fn save_patch(store: State<Store>, path: String, ids: Vec<String>, files: Vec<String>, to: String) -> Reply<()> {
    store.save_patch(&path, &ids, &files, &to)
}

#[tauri::command(async)]
fn patch_name(store: State<Store>, path: String, id: String) -> Reply<String> {
    store.patch_name(&path, &id)
}

#[tauri::command(async)]
fn modules(store: State<Store>, path: String, only: Option<String>) -> Reply<()> {
    store.modules(&path, only.as_deref())
}

#[tauri::command(async)]
fn unshallow(store: State<Store>, path: String) -> Reply<()> {
    store.unshallow(&path)
}

#[tauri::command(async)]
fn able(store: State<Store>, link: String, write: bool) -> Reply<Vec<String>> {
    store.able(&link, write)
}

#[tauri::command(async)]
fn use_ssh(store: State<Store>, path: String) -> Reply<()> {
    store.use_ssh(&path)
}

#[tauri::command(async)]
fn clear_own(store: State<Store>, path: String) -> Reply<()> {
    store.clear_own(&path)
}

#[tauri::command(async)]
fn trust(store: State<Store>, path: String) -> Reply<()> {
    store.trust(&path)
}

#[tauri::command(async)]
fn confirm_email(store: State<Store>, id: String) -> Reply<()> {
    store.confirm_email(&id)
}

#[tauri::command(async)]
fn add_repos(store: State<Store>, paths: Vec<String>) -> Reply<Vec<(String, String)>> {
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
fn follow(store: State<Store>) -> Reply<Vec<Moved>> {
    store.follow()
}

#[tauri::command(async)]
fn relink(store: State<Store>, from: String, to: String) -> Reply<()> {
    store.relink(&from, &to)
}

#[tauri::command(async)]
fn losing(store: State<Store>, path: String) -> Reply<Losing> {
    store.losing(&path)
}

#[tauri::command(async)]
fn discard(store: State<Store>, path: String, all: bool) -> Reply<()> {
    store.discard(&path, all)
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
fn set_sign(store: State<Store>, id: String, on: bool, gpg: Option<String>) -> Reply<()> {
    store.set_sign(&id, on, gpg)
}

#[tauri::command(async)]
fn locks(store: State<Store>, path: String) -> Reply<Vec<Lock>> {
    store.locks(&path)
}

#[tauri::command(async)]
fn lock_file(store: State<Store>, path: String, file: String) -> Reply<()> {
    store.lock_file(&path, &file)
}

#[tauri::command(async)]
fn unlock_file(store: State<Store>, path: String, id: String, file: String, force: bool) -> Reply<()> {
    store.unlock_file(&path, &id, &file, force)
}

#[tauri::command(async)]
fn gpg_keys() -> Reply<Vec<Gpg>> {
    Ok(sign::keys())
}

#[tauri::command(async)]
fn gpg_public(id: String) -> Reply<String> {
    sign::public_half(&id)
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

#[tauri::command(async)]
fn save_accounts(store: State<Store>, to: String) -> Reply<()> {
    store.save_accounts(&to)
}

#[tauri::command(async)]
fn read_accounts(store: State<Store>, file: String) -> Reply<Vec<Offer>> {
    store.read_accounts(&file)
}

#[tauri::command(async)]
fn take_accounts(store: State<Store>, file: String, chosen: Vec<usize>) -> Reply<usize> {
    store.take_accounts(&file, &chosen)
}

#[tauri::command(async)]
fn shim(store: State<Store>) -> Shim {
    store.shim()
}

#[tauri::command(async)]
fn set_shim(store: State<Store>, on: bool) -> Reply<Shim> {
    store.set_shim(on)
}

#[tauri::command(async)]
fn visit(store: State<Store>) -> Option<String> {
    store.visit()
}

/// The system and the git here, for somebody who reports a problem.
#[tauri::command(async)]
fn about() -> [String; 2] {
    let said = |program: &str, args: &[&str]| store::output(store::command(program).args(args)).unwrap_or_default().trim().to_string();
    let system = if cfg!(target_os = "macos") {
        format!("macOS {}", said("sw_vers", &["-productVersion"]))
    } else if cfg!(windows) {
        said("cmd", &["/C", "ver"])
    } else {
        let all = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
        let name = all.lines().find_map(|line| line.strip_prefix("PRETTY_NAME=")).unwrap_or("Linux").trim_matches('"').to_string();
        [name, std::env::var("XDG_SESSION_TYPE").unwrap_or_default()].join(" ").trim().into()
    };
    [format!("{system}, {}", std::env::consts::ARCH), said("git", &["version"])]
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
    let context = tauri::generate_context!();
    if shim::called(&context.config().identifier) {
        return;
    }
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
            // Elsewhere nobody brings this one to the front when the command starts another.
            #[cfg(not(target_os = "macos"))]
            {
                let (app, dir) = (app.handle().clone(), path.app_config_dir()?);
                std::thread::spawn(move || loop {
                    std::thread::sleep(std::time::Duration::from_millis(300));
                    let Some(folder) = shim::take(&dir) else { continue };
                    *shim::ASKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(folder);
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = (window.unminimize(), window.show(), window.set_focus());
                    }
                    let _ = app.emit("visit", ());
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load,
            get_git,
            stamp,
            commits,
            commits_on,
            latest,
            past,
            set_emails,
            graph,
            texts,
            detail,
            signed,
            save_account,
            delete_account,
            check_account,
            confirm_email,
            browse,
            look,
            begin,
            first,
            publish,
            join,
            clone_repo,
            stop_clone,
            push,
            forced,
            replace,
            drafts,
            pull,
            fetch,
            send,
            unsend,
            work,
            refs,
            diff,
            blame,
            files,
            content,
            compare,
            trail,
            code,
            picture,
            clash,
            after,
            coming,
            alone,
            edit,
            editors,
            set_editor,
            #[cfg(target_os = "macos")]
            zoom,
            act,
            finished,
            places,
            people,
            template,
            terminal,
            save_patch,
            patch_name,
            modules,
            unshallow,
            able,
            use_ssh,
            clear_own,
            trust,
            add_repos,
            measure,
            set_icon,
            set_bar,
            remove_repo,
            follow,
            relink,
            losing,
            discard,
            assign,
            set_folder,
            set_sign,
            locks,
            lock_file,
            unlock_file,
            gpg_keys,
            gpg_public,
            set_guard,
            fixable,
            fix,
            save_accounts,
            sort_accounts,
            set_tags,
            rules,
            try_rules,
            read_accounts,
            take_accounts,
            shim,
            set_shim,
            visit,
            about,
            find_update,
            install_update
        ])
        .build(context)
        .expect("PushAs failed to start")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { has_visible_windows, .. } = _event {
                if !has_visible_windows {
                    bar::show(_app);
                }
                let _ = _app.emit("visit", ());
            }
        });
}
