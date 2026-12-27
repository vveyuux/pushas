//! Reads a folder on a Mac together with the sizes of what is in it. Asking for every file on its own takes twice as long.

use crate::store::File;
use std::{ffi::OsStr, fs, mem, os::fd::AsRawFd, os::unix::ffi::OsStrExt, path::Path};

const COMMON: u32 = libc::ATTR_CMN_RETURNED_ATTRS | libc::ATTR_CMN_NAME | libc::ATTR_CMN_DEVID | libc::ATTR_CMN_OBJTYPE | libc::ATTR_CMN_FILEID;
const FILE: u32 = libc::ATTR_FILE_LINKCOUNT | libc::ATTR_FILE_ALLOCSIZE;
const FOLDER: u32 = 2; // VDIR

/// False if this disk can't do it, and then nothing was read.
pub fn entries(dir: &Path, each: &mut dyn FnMut(&OsStr, Option<File>)) -> bool {
    let Ok(folder) = fs::File::open(dir) else { return false };
    let mut ask = libc::attrlist { bitmapcount: libc::ATTR_BIT_MAP_COUNT, reserved: 0, commonattr: COMMON, volattr: 0, dirattr: 0, fileattr: FILE, forkattr: 0 };
    let mut buffer = [0u64; 4096]; // the kernel wants it aligned
    let mut first = true;
    loop {
        // SAFETY: `ask` and `buffer` outlive the call, and it is told how big the buffer is.
        let count = unsafe {
            libc::getattrlistbulk(folder.as_raw_fd(), (&raw mut ask).cast(), buffer.as_mut_ptr().cast(), mem::size_of_val(&buffer), 0)
        };
        if count <= 0 {
            return count == 0 || !first;
        }
        first = false;
        // SAFETY: any bytes are fine as u8.
        let mut rest = unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), mem::size_of_val(&buffer)) };
        for _ in 0..count {
            let (entry, after) = rest.split_at(u32_at(rest, 0) as usize);
            rest = after;
            one(entry, each);
        }
    }
}

/// Length, which attributes came (5 numbers), and then those, in the order of their bits.
fn one(entry: &[u8], each: &mut dyn FnMut(&OsStr, Option<File>)) {
    if u32_at(entry, 4) & COMMON != COMMON {
        return; // it can't be read
    }
    let start = 24 + u32_at(entry, 24) as usize;
    let name = OsStr::from_bytes(&entry[start..start + u32_at(entry, 28) as usize - 1]); // ends with a zero
    if u32_at(entry, 36) == FOLDER {
        return each(name, None);
    }
    if u32_at(entry, 16) & FILE == FILE {
        let id = (u32_at(entry, 32).into(), u64_at(entry, 40));
        each(name, Some(File { links: u32_at(entry, 48).into(), bytes: u64_at(entry, 52), id }));
    }
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_ne_bytes(bytes[at..at + 4].try_into().unwrap())
}

fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from_ne_bytes(bytes[at..at + 8].try_into().unwrap())
}
