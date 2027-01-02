//! The game folder from the running process itself, for hosts that name it nowhere (no
//! LARP_GAME_DIR, no ini game_dir, no game-dir.txt): the folder that holds
//! `pack\story000\story000.rpf`, found from
//! 1. the file the game image is mapped from (when the runtime maps it from the file; a PRIVATE
//!    copy has no file),
//! 2. the host exe's folder, the one above it, and `<root>` when the exe is in `<root>\bin`,
//! 3. every file mapped into this process (images and mapped views, e.g. a runtime's own view of
//!    game_scarlett_master.exe),
//! 4. the files this process has open (its own handle table: an opened `...\pack\...\*.rpf` or
//!    game_scarlett_master.exe).
//! Each found file's folder and up to five folders above it are checked for the story archive.
//! These come AFTER every source the mod already had (environment, ini, launcher files), which the
//! callers try first. What was found, and by which source, is logged by the callers.

use std::collections::HashSet;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, DuplicateHandle, DUPLICATE_SAME_ACCESS, HANDLE};
use windows_sys::Win32::Storage::FileSystem::{GetFileType, GetFinalPathNameByHandleW, QueryDosDeviceW, FILE_TYPE_DISK};
use windows_sys::Win32::System::Memory::{VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT, MEM_IMAGE, MEM_MAPPED};
use windows_sys::Win32::System::ProcessStatus::K32GetMappedFileNameW;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// The story archive, relative to the game folder.
pub const STORY: &str = r"pack\story000\story000.rpf";

/// Whether `d` is a game folder: it holds the story archive.
pub fn has_story(d: &Path) -> bool {
    d.join(STORY).is_file()
}

/// The folder found from the process, and by which source (kept once found).
static FOUND: Mutex<Option<(PathBuf, String)>> = Mutex::new(None);
/// Handle values already looked at without a hit (each is queried once).
static SEEN_HANDLES: Mutex<Option<HashSet<usize>>> = Mutex::new(None);

/// What was found so far, if anything.
pub fn cached() -> Option<(PathBuf, String)> {
    FOUND.lock().ok().and_then(|f| f.clone())
}

/// One look at the running process (sources 1-4 above). Cheap except the handle scan, which
/// queries each disk-file handle once.
pub fn from_process() -> Option<(PathBuf, String)> {
    if let Some(f) = cached() {
        return Some(f);
    }
    let found = look();
    if let Some((d, from)) = &found {
        if let Ok(mut f) = FOUND.lock() {
            *f = Some((d.clone(), from.clone()));
        }
        crate::log(&format!("game dir found from the running process: {} (by {from})", d.display()));
    }
    found
}

/// [`from_process`] every second until found or `limit` is up (the runtime opens the archives a
/// little after it maps the image).
pub fn wait_from_process(limit: Duration) -> Option<(PathBuf, String)> {
    let until = Instant::now() + limit;
    loop {
        if let Some(f) = from_process() {
            return Some(f);
        }
        if Instant::now() >= until {
            return None;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// The game folder at or above `file` (its folder and up to five above), if any.
fn game_dir_above(file: &Path) -> Option<PathBuf> {
    file.ancestors().skip(1).take(6).find(|d| has_story(d)).map(Path::to_path_buf)
}

fn look() -> Option<(PathBuf, String)> {
    // 1. The game image's file.
    let base = {
        let chosen = crate::CHOSEN_GAME.load(std::sync::atomic::Ordering::Relaxed);
        if chosen != 0 { chosen } else { crate::voice::GAME_BASE.load(std::sync::atomic::Ordering::Relaxed) }
    };
    if base != 0 {
        if let Some(p) = mapped_path(base) {
            if let Some(d) = game_dir_above(&p) {
                return Some((d, format!("the game image's file {}", p.display())));
            }
        }
    }
    // 2. The host exe's folder, the one above, <root> of <root>\bin.
    let host = std::env::current_exe().ok();
    if let Some(d) = host.as_deref().and_then(game_dir_above) {
        return Some((d, format!("the host exe's folder ({})", host.as_deref().map_or(String::new(), |h| h.display().to_string()))));
    }
    // 3. Files mapped into this process.
    for p in mapped_files() {
        if let Some(d) = game_dir_above(&p) {
            return Some((d, format!("a file mapped in the process: {}", p.display())));
        }
    }
    // 4. Files this process has open.
    if let Some((d, p)) = open_files_scan() {
        return Some((d, format!("a file the process has open: {}", p.display())));
    }
    None
}

/// The DOS path of the file mapped at `addr`, if it is a mapped file (an image or a view).
pub fn mapped_path(addr: usize) -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let n = unsafe { K32GetMappedFileNameW(GetCurrentProcess(), addr as *const c_void, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 {
        return None;
    }
    device_to_dos(&String::from_utf16_lossy(&buf[..n]))
}

/// `\Device\HarddiskVolume3\x` -> `C:\x`.
fn device_to_dos(dev: &str) -> Option<PathBuf> {
    for letter in b'A'..=b'Z' {
        let drive = format!("{}:", letter as char);
        let w: Vec<u16> = drive.encode_utf16().chain(std::iter::once(0)).collect();
        let mut target = [0u16; 512];
        let m = unsafe { QueryDosDeviceW(w.as_ptr(), target.as_mut_ptr(), target.len() as u32) } as usize;
        if m == 0 {
            continue;
        }
        let end = target[..m].iter().position(|&c| c == 0).unwrap_or(m);
        let t = String::from_utf16_lossy(&target[..end]);
        if !t.is_empty() && dev.len() > t.len() && dev.is_char_boundary(t.len()) && dev[..t.len()].eq_ignore_ascii_case(&t) && dev.as_bytes()[t.len()] == b'\\' {
            return Some(PathBuf::from(format!("{drive}{}", &dev[t.len()..])));
        }
    }
    None
}

/// Every distinct file mapped into this process (images and views), Windows' own left out.
fn mapped_files() -> Vec<PathBuf> {
    let windows = std::env::var("SystemRoot").unwrap_or_default().to_lowercase();
    let mut out: Vec<PathBuf> = Vec::new();
    let mut last_alloc = 0usize;
    let mut addr = 0x10000usize;
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    while addr < 0x7FFF_FFFF_0000 && out.len() < 4000 {
        if unsafe { VirtualQuery(addr as *const c_void, &mut info, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) } == 0 {
            break;
        }
        let base = info.BaseAddress as usize;
        let alloc = info.AllocationBase as usize;
        if info.State == MEM_COMMIT && (info.Type == MEM_IMAGE || info.Type == MEM_MAPPED) && alloc != last_alloc {
            last_alloc = alloc;
            if let Some(p) = mapped_path(base) {
                let of_windows = !windows.is_empty() && p.to_string_lossy().to_lowercase().starts_with(&windows);
                if !of_windows && !out.contains(&p) {
                    out.push(p);
                }
            }
        }
        let next = base.saturating_add(info.RegionSize);
        if next <= addr {
            break;
        }
        addr = next;
    }
    out
}

#[link(name = "ntdll", kind = "raw-dylib")]
extern "system" {
    fn NtQueryInformationProcess(h: HANDLE, class: u32, info: *mut c_void, len: u32, ret: *mut u32) -> i32;
}

/// ProcessHandleInformation (Windows 8 and later): this process's own handle table.
const PROCESS_HANDLE_INFORMATION: u32 = 51;
const STATUS_INFO_LENGTH_MISMATCH: i32 = 0xC000_0004_u32 as i32;

/// PROCESS_HANDLE_TABLE_ENTRY_INFO (40 bytes on x64).
#[repr(C)]
#[derive(Clone, Copy)]
struct HandleEntry {
    handle: usize,
    handle_count: usize,
    pointer_count: usize,
    granted_access: u32,
    object_type_index: u32,
    handle_attributes: u32,
    reserved: u32,
}

/// This process's handles, as (value, object type index).
fn own_handles() -> Vec<(usize, u32)> {
    let mut size: u32 = 64 * 1024;
    for _ in 0..8 {
        let mut buf = vec![0u8; size as usize];
        let mut need = 0u32;
        let st = unsafe { NtQueryInformationProcess(GetCurrentProcess(), PROCESS_HANDLE_INFORMATION, buf.as_mut_ptr().cast(), size, &mut need) };
        if st == STATUS_INFO_LENGTH_MISMATCH {
            size = need.max(size.saturating_mul(2)).saturating_add(64 * 1024).min(64 * 1024 * 1024);
            continue;
        }
        if st < 0 || buf.len() < 16 {
            return Vec::new();
        }
        let count = usize::from_le_bytes(buf[..8].try_into().unwrap_or_default());
        let entry = std::mem::size_of::<HandleEntry>();
        let fit = (buf.len() - 16) / entry;
        return (0..count.min(fit))
            .map(|i| unsafe { std::ptr::read_unaligned(buf.as_ptr().add(16 + i * entry) as *const HandleEntry) })
            .map(|e| (e.handle, e.object_type_index))
            .collect();
    }
    Vec::new()
}

/// The full DOS path of a file handle (through a duplicate of ours, so a handle closed and reused
/// meanwhile is never asked about as something else); only disk files are asked for their name.
fn handle_path(h: usize) -> Option<PathBuf> {
    let me = unsafe { GetCurrentProcess() };
    let mut dup: HANDLE = std::ptr::null_mut();
    if unsafe { DuplicateHandle(me, h as HANDLE, me, &mut dup, 0, 0, DUPLICATE_SAME_ACCESS) } == 0 || dup.is_null() {
        return None;
    }
    let mut out = None;
    if unsafe { GetFileType(dup) } == FILE_TYPE_DISK {
        let mut buf = [0u16; 1024];
        let n = unsafe { GetFinalPathNameByHandleW(dup, buf.as_mut_ptr(), buf.len() as u32, 0) } as usize;
        if n > 0 && n < buf.len() {
            let s = String::from_utf16_lossy(&buf[..n]);
            let s = if let Some(unc) = s.strip_prefix(r"\\?\UNC\") { format!(r"\\{unc}") } else { s.strip_prefix(r"\\?\").unwrap_or(&s).to_string() };
            out = Some(PathBuf::from(s));
        }
    }
    unsafe { CloseHandle(dup) };
    out
}

/// The handle scan: the File type's index is learnt from a file of our own (this DLL, opened for
/// a moment), then each File handle not looked at before is asked for its path; the first that
/// lies in a game folder gives it.
fn open_files_scan() -> Option<(PathBuf, PathBuf)> {
    let me = crate::SELF_PATH.get().cloned().or_else(|| std::env::current_exe().ok())?;
    open_files_scan_with(&me)
}

fn open_files_scan_with(me: &Path) -> Option<(PathBuf, PathBuf)> {
    let probe = std::fs::File::open(me).ok()?;
    let probe_h = std::os::windows::io::AsRawHandle::as_raw_handle(&probe) as usize;
    let handles = own_handles();
    let file_type = handles.iter().find(|(h, _)| *h == probe_h).map(|(_, t)| *t)?;
    drop(probe);
    let mut seen = SEEN_HANDLES.lock().ok()?;
    let seen = seen.get_or_insert_with(HashSet::new);
    for (h, t) in handles {
        if t != file_type || h == probe_h || seen.contains(&h) {
            continue;
        }
        seen.insert(h);
        let Some(p) = handle_path(h) else { continue };
        if let Some(d) = game_dir_above(&p) {
            return Some((d, p));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_dir_is_found_above_an_open_archive() {
        let dir = std::env::temp_dir().join(format!("pswap-gamedir-{}", std::process::id()));
        let story = dir.join(STORY);
        std::fs::create_dir_all(story.parent().unwrap()).unwrap();
        std::fs::write(&story, b"x").unwrap();
        let other = dir.join("pack").join("audio").join("a.rpf");
        std::fs::create_dir_all(other.parent().unwrap()).unwrap();
        std::fs::write(&other, b"y").unwrap();
        // Above a file of the game folder (several levels down).
        assert_eq!(game_dir_above(&other), Some(dir.clone()));
        // From this process's open handles: the file is held open as a runtime would.
        let held = std::fs::File::open(&other).unwrap();
        let h = std::os::windows::io::AsRawHandle::as_raw_handle(&held) as usize;
        assert!(own_handles().iter().any(|(v, _)| *v == h), "own handle table lists the open file");
        let p = handle_path(h).unwrap();
        assert!(p.to_string_lossy().to_lowercase().ends_with(r"pack\audio\a.rpf"), "{}", p.display());
        let found = open_files_scan_with(&std::env::current_exe().unwrap()).map(|f| f.0);
        drop(held);
        std::fs::remove_dir_all(&dir).unwrap();
        let found = found.expect("game dir from the open handle");
        assert!(found.join(STORY).to_string_lossy().to_lowercase().ends_with(r"pack\story000\story000.rpf"));
    }
}
