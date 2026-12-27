//! Moves a file or folder to the trash of the system, where you can still get it back.

use std::path::Path;

#[cfg(not(test))]
pub fn put(path: &Path) -> Result<(), String> {
    system(path)
}

/// The tests keep out of the real trash.
#[cfg(test)]
pub fn put(path: &Path) -> Result<(), String> {
    std::fs::rename(path, kept(path)).map_err(|e| e.to_string())
}

#[cfg(test)]
pub fn kept(path: &Path) -> std::path::PathBuf {
    path.parent().unwrap().join(format!(".trash {}", path.file_name().unwrap().to_string_lossy()))
}

#[cfg(target_os = "macos")]
fn system(path: &Path) -> Result<(), String> {
    use objc2_foundation::{NSFileManager, NSURL};
    let url = NSURL::from_file_path(path).ok_or("the path isn't valid")?;
    NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&url, None).map_err(|e| e.localizedDescription().to_string())
}

#[cfg(target_os = "linux")]
fn system(path: &Path) -> Result<(), String> {
    use gio::prelude::FileExt;
    gio::File::for_path(path).trash(gio::Cancellable::NONE).map_err(|e| e.to_string())
}

#[cfg(windows)]
fn system(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::{
        core::PCWSTR,
        Win32::UI::Shell::{SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_WANTNUKEWARNING, FO_DELETE, SHFILEOPSTRUCTW},
    };
    // A list of paths that ends with an empty one.
    let list: Vec<u16> = path.as_os_str().encode_wide().chain([0, 0]).collect();
    let mut job = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(list.as_ptr()),
        // Windows asks by itself when something is too big for the Recycle Bin and would be gone for good.
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING).0 as u16,
        ..Default::default()
    };
    // SAFETY: `list` lives until the call is over, and nothing else in `job` is a pointer we set.
    match unsafe { SHFileOperationW(&mut job) } {
        0 if !job.fAnyOperationsAborted.as_bool() => Ok(()),
        0 => Err("it was cancelled".into()),
        code => Err(format!("Windows said {code:#x}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Puts an empty folder in your trash, so it only runs when asked, as CI does.
    #[ignore]
    #[test]
    fn the_real_one_takes_a_folder() {
        let folder = std::env::current_exe().unwrap().with_file_name("pushas trash test ร้าน");
        std::fs::create_dir_all(folder.join("inside")).unwrap();
        system(&folder).unwrap();
        assert!(!folder.exists());
        assert!(system(&folder).is_err(), "it is gone already");
    }
}
