//! Independent custom dialogue packs for Lucia and Jason, with the original optional Vicki
//! fallback. See CUSTOM-VOICES.md and PACK-FORMAT.md. Reads of story000.rpf are changed
//! in memory only. All candidates share the upstream archive and read safety checks.

#![allow(clippy::missing_safety_doc, clippy::too_many_arguments)]

mod crc;
mod cutmap;
mod guard;
mod hooks;
mod ini;
pub(crate) mod logring;
// PRIVATE build: some of the pack's fields are read only by vicki-voice's own tests and
// parser checks; as a crate root vicki-voice exported them, nested here they would warn.
#[allow(dead_code)]
mod pack;
mod routes;
mod splice;
mod stats;
mod win;
#[cfg(test)]
mod xcheck_real;

use std::ffi::c_void;
use std::os::windows::fs::{FileExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicPtr, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering::*};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::Storage::FileSystem::QueryDosDeviceW;
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN};
use windows_sys::Win32::System::Memory::{VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_GUARD, PAGE_NOACCESS};
use windows_sys::Win32::System::ProcessStatus::K32GetMappedFileNameW;
use windows_sys::Win32::System::Threading::{CreateThread, GetCurrentProcess, GetCurrentProcessId};

use pack::Pack;
use routes::{Role, Tracks};
pub(crate) use routes::{CUSTOM, VICKI};
use win::FileId;

const DLL_VERSION: &str = "0.1.0";
const BUILD_ID: &str = env!("CARGO_PKG_VERSION");

/// The game: game_scarlett_master.exe of the Xbox version 1.0.2.1, by its PE header (as in
/// vicki-jumpsuit).
const GAME_MACHINE: u16 = 0x8664;
const GAME_TIMESTAMP: u32 = 0x6AF7_83D4;
pub(crate) const GAME_SIZE_OF_IMAGE: u32 = 0x0B06_D000;
/// Code that tells the mapped image from a copy of the file (whose bytes sit 0xC00 lower):
/// `mov r13, [rip+0x647F729]` at +0x314240 (the load of the ReadFile slot +0x6793970), and the
/// three prologues vicki-jumpsuit checks (another mod may have detoured those, hence "any").
const SIGS: [(usize, &[u8]); 4] = [
    (0x0031_4240, &[0x4C, 0x8B, 0x2D, 0x29, 0xF7, 0x47, 0x06, 0x4C, 0x89, 0xCF, 0x49, 0x89, 0xD6, 0x31, 0xF6]),
    (0x0277_8520, &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x08, 0x01, 0x00, 0x00]),
    (0x00dc_3fb0, &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x60]),
    (0x0267_38d0, &[0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xC0, 0x01, 0x00, 0x00]),
];

/// What the hooks read. Published once (CTX) after the pack and the guard; never freed.
pub struct Ctx {
    pub cfg: ini::Cfg,
    pub pack: Option<Tracks>,
    pub story_id: Option<FileId>,
    pub audio_id: Option<FileId>,
    /// SPLICE count per line (for "the first 3 per line" at log level 2).
    pub line_hits: Box<[AtomicU32]>,
    /// Distinct lines spliced.
    pub line_bits: Box<[AtomicU64]>,
    /// DECODER lines written per line and class.
    pub dec_written: Box<[AtomicU32]>,
}

static CTX: AtomicPtr<Ctx> = AtomicPtr::new(std::ptr::null_mut());
/// 0 OFF, 1 DRYRUN, 2 ARMED; OFF until the guard has passed.
pub(crate) static STATE: AtomicU8 = AtomicU8::new(splice::OFF);
pub(crate) static GAME_BASE: AtomicUsize = AtomicUsize::new(0);
static SELF_PATH: OnceLock<PathBuf> = OnceLock::new();
static CFG: OnceLock<ini::Cfg> = OnceLock::new();
static START: OnceLock<Instant> = OnceLock::new();
/// The game image (base, when found), set by the finder thread; GAME_SEARCH_DONE once it gave up
/// or found it.
static GAME_FOUND: OnceLock<(usize, Instant)> = OnceLock::new();
static GAME_SEARCH_DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[inline]
pub(crate) fn ctx() -> Option<&'static Ctx> {
    let p = CTX.load(Acquire);
    if p.is_null() {
        None
    } else {
        Some(unsafe { &*p })
    }
}

// ---- PRIVATE build: living inside protagonist_swap.dll ------------------------------------
//
// vicki-voice.dll had its own DllMain; here Protagonist Swap's worker thread (started by its
// DllMain, so it runs as soon as the loader lock is released, as vicki-voice's own worker did)
// calls `start` first thing. The ini, the pack and the log are still `vicki-voice.ini`,
// `vicki-voice.pack` and `vicki-voice.log` beside the DLL.

/// Settings are published independently of pack loading. Only Vicki depends on the model.
/// A single atomic snapshot prevents mixing two settings during the same write.
pub(crate) static GATE: AtomicU8 = AtomicU8::new(0);

#[inline]
fn active_ctx() -> Option<&'static Ctx> {
    let mask = GATE.load(Relaxed);
    if mask == 0 {
        return None;
    }
    ctx().filter(|c| c.pack.as_ref().is_some_and(|p| p.available & mask != 0))
}

pub(crate) fn vicki_available() -> bool {
    ctx().is_some_and(|c| c.pack.as_ref().is_some_and(|p| p.available & VICKI != 0))
}

/// A separate vicki-voice.dll in this process (by either of its file names): if so the built-in
/// voice places no hooks, so the two never splice the same read.
pub(crate) fn separate_dll() -> Option<&'static str> {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    ["vicki-voice.dll", "vicki_voice.dll"].into_iter().find(|n| {
        let w = win::wide(n);
        !unsafe { GetModuleHandleW(w.as_ptr()) }.is_null()
    })
}

/// Whether a file name is one of the known separate voice mods: vicki-voice.dll, vicki_voice.dll,
/// mandy-voice.dll or mandy-cutscenes.dll. Case does not matter. Only these exact names count, so
/// that an unrelated mod (skip-cutscenes.dll, say) never turns the built-in voice off.
fn is_separate_voice_file(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    ["vicki-voice.dll", "vicki_voice.dll", "mandy-voice.dll", "mandy-cutscenes.dll"].contains(&n.as_str())
}

/// The separate voice mod files lying in our own DLL's folder, found once. Looking at the files
/// on disk gives the same answer whatever order the DLLs load in, unlike `separate_dll`. If any
/// are there, the built-in voice stands down completely: no hooks, no ini read, no log, no pack.
/// Only when this DLL came in from a mods folder, where the host loads every DLL: as winmm.dll
/// the folder is the game's own, a leftover file there is loaded by nothing, and only a voice
/// DLL that is really loaded (`separate_dll`) keeps the voice's hooks out, as in 3.1. Our own
/// file is never counted, whatever it is named.
pub(crate) fn separate_files() -> &'static [String] {
    static FOUND: OnceLock<Vec<String>> = OnceLock::new();
    FOUND.get_or_init(|| {
        if unsafe { crate::AS_PROXY } {
            return Vec::new();
        }
        let Some(own) = crate::SELF_PATH.get() else { return Vec::new() };
        let own_name = own.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        let Some(dir) = own.parent() else { return Vec::new() };
        let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
        let mut names: Vec<String> = entries
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| is_separate_voice_file(n) && n.to_ascii_lowercase() != own_name)
            .collect();
        names.sort();
        names
    })
}

/// Called once by Protagonist Swap's worker: what vicki-voice's DllMain did on attach (pin the
/// module, note this DLL's path, start the clock, start the worker).
pub(crate) fn start(self_path: PathBuf, read_host: usize) {
    // Pinned: never unloaded while the slots and our threads point into it.
    let mut pinned: HMODULE = std::ptr::null_mut();
    unsafe {
        GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_PIN | GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, start as *const () as *const u16, &mut pinned);
    }
    let _ = SELF_PATH.set(self_path);
    let _ = START.set(Instant::now());
    unsafe {
        CreateThread(std::ptr::null(), 0, Some(worker), read_host as *const c_void, 0, std::ptr::null_mut());
    }
}

fn uptime() -> u64 {
    START.get().map_or(0, |s| s.elapsed().as_secs())
}

fn distinct(c: &Ctx) -> u64 {
    c.line_bits.iter().map(|w| w.load(Relaxed).count_ones() as u64).sum()
}

fn beside_dll(name: &str) -> PathBuf {
    match SELF_PATH.get() {
        Some(p) => p.with_file_name(name),
        None => PathBuf::from(name),
    }
}

fn resolve(p: &str) -> PathBuf {
    let pb = PathBuf::from(p);
    if pb.is_absolute() {
        pb
    } else {
        beside_dll(p)
    }
}

/// Unix seconds -> "YYYY-MM-DD HH:MM:SS" (UTC).
pub(crate) fn utc_text(secs: u64) -> String {
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", rem / 3600, rem / 60 % 60, rem % 60)
}

unsafe extern "system" fn worker(read_host: *mut c_void) -> u32 {
    // A separate voice mod in the same folder: stand down before touching its ini, log or pack.
    let others = separate_files();
    if !others.is_empty() {
        crate::log(&format!(
            "vicki voice: a separate voice mod is in the mods folder ({}): custom voices and the Vicki fallback stay off",
            others.join(", ")
        ));
        return 0;
    }
    let host = win::module_path(std::ptr::null_mut());
    let ini_path = beside_dll("vicki-voice.ini");
    let (cfg, warnings, ini_found) = match std::fs::read_to_string(&ini_path) {
        Ok(t) => {
            let (c, w) = ini::parse(&t);
            (c, w, true)
        }
        Err(_) => (ini::Cfg::default(), Vec::new(), false),
    };
    logring::init(&beside_dll("vicki-voice.log"), cfg.log_ring as usize);
    std::thread::spawn(logring::writer_thread);
    logring::text(format!(
        "VV {DLL_VERSION} build {BUILD_ID}-{} loaded; host {} (pid {})",
        option_env!("VV_BUILD_TAG").unwrap_or("dev"),
        host.display(),
        GetCurrentProcessId()
    ));
    logring::text("VV custom voices follow the protagonist slots. Only the Vicki fallback uses the Vicki model and vicki_voice switch.");
    if let Some(name) = separate_dll() {
        let line = format!("VV a separate {name} is loaded in this process: the built-in voice places NO hooks (remove one of the two)");
        logring::text(line.clone());
        crate::log(&format!("vicki voice: {line}"));
    }
    if !ini_found {
        logring::text(format!("INI {} not found: all defaults", ini_path.display()));
    }
    for w in warnings {
        logring::text(w);
    }
    if !cfg.enabled {
        logring::text("VV disabled by ini");
        return 0;
    }
    logring::text(format!(
        "INI enabled=1 dry_run={} h1={} h2={} h4={} log_level={} log_reads={} verify={} partial={} verify_ranges={} splice_async={} watchdog_max_reswaps={} pack={} archive={} pack_load={} verify_pack_blob={} xapu_layout={}",
        cfg.dry_run as u8,
        cfg.hook_h1 as u8,
        cfg.hook_h2 as u8,
        cfg.hook_h4 as u8,
        cfg.log_level,
        cfg.log_reads as u8,
        cfg.verify as u8,
        cfg.partial as u8,
        cfg.verify_ranges as u8,
        cfg.splice_async as u8,
        cfg.watchdog_max_reswaps,
        resolve(&cfg.pack).display(),
        if cfg.archive.is_empty() { "auto".to_string() } else { cfg.archive.clone() },
        if cfg.pack_ram { "ram" } else { "map" },
        cfg.verify_pack_blob as u8,
        cfg.xapu_layout.map_or("none".to_string(), |(a, b)| format!("0x{a:x},0x{b:x}"))
    ));
    // Phase 0 log build: cutscene read logging (off unless cut_window is set).
    match cfg.cut_window {
        None => logring::text("CUT logging off (cut_window not set)"),
        Some((lo, hi)) => {
            let map = if cfg.cut_map.is_empty() {
                "none".to_string()
            } else {
                let p = resolve(&cfg.cut_map);
                match cutmap::load(&p) {
                    Ok(n) => format!("{} ({n} rows)", p.display()),
                    Err(e) => format!("{} FAILED: {e} (scene names off)", p.display()),
                }
            };
            logring::text(format!(
                "CUT logging ON (log only, gate on or off): story000 window [0x{lo:x}, 0x{hi:x}) cut_log={} map={map}; CUTSTATS every {} s",
                cfg.cut_log, cfg.summary_secs
            ));
        }
    }
    let _ = CFG.set(cfg);
    let cfg: &'static ini::Cfg = CFG.get().unwrap();

    // The game image is looked for at once (the archive path may come from it); the hooks go in
    // only after the pack, the guard and the range check have armed splicing (no hooks at all
    // when the state stays OFF: the game runs untouched).
    std::thread::spawn(|| {
        if let Some(found) = find_game_logged(300_000) {
            let _ = GAME_FOUND.set(found);
        }
        GAME_SEARCH_DONE.store(true, Release);
    });
    logring::text(match cfg.xapu_layout {
        None => "DECODER layout unknown; dump only".to_string(),
        Some((a, b)) => format!("DECODER layout ptr_off=0x{a:x} len_off=0x{b:x}"),
    });

    // Validate each candidate against the same open archive before publishing any ranges.
    let mut pack = None;
    let mut state = splice::OFF;
    let mut off_reason = String::new();
    let mut story_id = None;
    let mut audio_id = None;
    match archive_path(cfg.archive.as_str(), r"pack\story000\story000.rpf") {
        None => {
            logring::text("ARCHIVE FAIL story000 auto: no game folder (set game_dir in protagonist-swap.ini to the folder that holds pack\\story000\\story000.rpf, or archive= in vicki-voice.ini)");
            off_reason = "no archive path".into();
        }
        Some(path) => match open_archive(&path) {
            Err(e) => {
                logring::text(format!("ARCHIVE FAIL story000 {} error {e}", path.display()));
                off_reason = "archive open".into();
            }
            Ok((file, size, id)) => {
                logring::text(format!("ARCHIVE story000 {} size {size} fileid {id}", path.display()));
                story_id = Some(id);
                match load_tracks(cfg, &file, size, &beside_dll(FEMALE), &beside_dll(MALE), &resolve(&cfg.pack),
                                  SELF_PATH.get().map(PathBuf::as_path)) {
                    Ok(Some(tracks)) => {
                        pack = Some(tracks);
                        state = if cfg.dry_run { splice::DRYRUN } else { splice::ARMED };
                    }
                    Ok(None) => off_reason = "no usable voice packs".into(),
                    Err(reason) => off_reason = reason,
                }
            }
        },
    }
    match archive_path(cfg.audio_archive.as_str(), "audio.rpf") {
        None => logring::text("ARCHIVE FAIL audio auto: no game folder (audio stats off)"),
        Some(path) => match open_archive(&path) {
            Ok((_f, size, id)) => {
                logring::text(format!("ARCHIVE audio {} size {size} fileid {id}", path.display()));
                audio_id = Some(id);
            }
            Err(e) => logring::text(format!("ARCHIVE FAIL audio {} error {e} (audio stats off)", path.display())),
        },
    }

    let lines = pack.as_ref().map_or(0, |p| p.lines.len());
    let boxed = Box::new(Ctx {
        cfg: cfg.clone(),
        pack,
        story_id,
        audio_id,
        line_hits: (0..lines).map(|_| AtomicU32::new(0)).collect(),
        line_bits: (0..lines.div_ceil(64)).map(|_| AtomicU64::new(0)).collect(),
        dec_written: (0..lines * 3).map(|_| AtomicU32::new(0)).collect(),
    });
    STATE.store(state, Release);
    CTX.store(Box::into_raw(boxed), Release);
    logring::text(match state {
        splice::ARMED => "STATE ARMED".to_string(),
        splice::DRYRUN => "STATE DRYRUN".to_string(),
        _ => format!("STATE OFF: {off_reason}"),
    });

    // The hooks, only now and only when armed (or a dry run).
    let separate = separate_dll();
    if state == splice::OFF {
        logring::text("HOOKS not installed (state OFF): the game runs untouched");
    } else if let Some(name) = separate {
        let line = format!("HOOKS not installed: a separate {name} is loaded in this process (the built-in voice stays inert)");
        logring::text(line.clone());
        crate::log(&format!("vicki voice: {line}"));
    } else if let crate::copies::Claim::Theirs(path) = crate::copies::claim() {
        // Another copy of Protagonist Swap claimed the hooks first: this copy's voice stays out.
        let line = format!("HOOKS not installed: another Protagonist Swap copy already placed its hooks: {path}");
        logring::text(line.clone());
        crate::log(&format!("vicki voice: {line}"));
    } else {
        if cfg.hook_h2 {
            hooks::install_h2(read_host as usize);
            // Hustler: its own reads of the game's files (overlapped ReadFile, then the wait).
            hooks::install_hustler_reads();
        } else {
            logring::text("HOOK H2 off by ini");
        }
        if cfg.hook_h1 || cfg.hook_h4 {
            let audio = read_host as usize;
            std::thread::spawn(move || game_and_slots(cfg, audio));
        } else {
            logring::text("HOOK H1 off by ini");
            logring::text("HOOK H4 off by ini");
        }
    }

    // Summaries and totals.
    let c = ctx().unwrap();
    let mut next_summary = cfg.summary_secs;
    let mut next_total = cfg.total_secs;
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let t = uptime();
        if t >= next_summary {
            next_summary = t + cfg.summary_secs;
            for l in stats::summary_lines(t) {
                logring::text(l);
            }
            if cfg.cut_window.is_some() {
                for l in stats::cut_lines(t) {
                    logring::text(l);
                }
            }
            for l in hooks::watchdog_lines() {
                logring::text(l);
            }
        }
        if t >= next_total {
            next_total = t + cfg.total_secs;
            logring::text(stats::total_line(t, distinct(c)));
        }
    }
}

const FEMALE: &str = "fem-protag-voice.pack";
const MALE: &str = "male-protag-voice.pack";

/// A missing female pack permits the legacy fallback. A broken or inaccessible custom pack
/// stays silent on the replacement side so we never unexpectedly substitute a different voice.
fn load_tracks(cfg: &ini::Cfg, file: &std::fs::File, size: u64, fem: &Path, male: &Path,
               legacy: &Path, own_dll: Option<&Path>) -> Result<Option<Tracks>, String> {
    let exists = |path: &Path| match path.try_exists() {
        Ok(b) => b,
        Err(e) => {
            logring::text(format!("PACK access error {} {e}", path.display()));
            true // Attempt this path and report failure. Never treat a permissions error as absence.
        }
    };
    let load = |role: Role, path: &Path, inside: bool| {
        let p = load_pack(cfg, path, inside)?;
        let t0 = Instant::now();
        if let Err(e) = guard::check(&p, size, cfg.dry_run, |off, b| read_full(file, off, b)) {
            logring::text(format!("VOICE {role:?} disabled ({}) {}", e.reason(), e.log_line()));
            return None;
        }
        if cfg.verify_ranges {
            if let Err(e) = guard::check_ranges(&p, |off, b| read_full(file, off, b)) {
                logring::text(format!("VOICE {role:?} disabled ({}) {}", e.reason(), e.log_line()));
                return None;
            }
        }
        logring::text(format!("VOICE {role:?} ready, {} lines, {} guards, {} ranges (verify_ranges={}) {} ms",
                              p.lines.len(), p.guards.len(), p.ranges.len(), cfg.verify_ranges, t0.elapsed().as_millis()));
        Some(p)
    };
    let female = if exists(fem) {
        load(Role::Lucia, fem, false).map(|p| (Role::Lucia, p))
    } else {
        let fallback = if exists(legacy) {
            load(Role::Vicki, legacy, false)
        } else {
            own_dll.and_then(|path| load(Role::Vicki, path, true))
        };
        fallback.map(|p| (Role::Vicki, p))
    };
    let male = if exists(male) { load(Role::Jason, male, false) } else { None };
    let selection = format!("VOICE Lucia={} Jason={}", match &female {
        Some((Role::Vicki, _)) => "Vicki fallback",
        Some(_) => "custom",
        None => "original",
    }, if male.is_some() { "custom" } else { "original" });
    let tracks = Tracks::join(female, male)?;
    logring::text(selection);
    Ok(tracks)
}

fn load_pack(cfg: &ini::Cfg, path: &Path, inside: bool) -> Option<Pack> {
    let t0 = Instant::now();
    let loaded = if inside { win::embedded_pack(path) } else { win::load_pack(path, cfg.pack_ram) };
    let data = match loaded {
        Ok(d) => d,
        Err(e) => {
            if inside && e == "no voice pack inside the DLL" {
                logring::text(format!("PACK {} has no embedded fallback", path.display()));
            } else {
                logring::text(format!("PACK FAIL {} {e}", path.display()));
            }
            return None;
        }
    };
    let p = match Pack::parse(data) {
        Ok(p) => p,
        Err(e) => {
            logring::text(format!("PACK FAIL {} {e}", path.display()));
            return None;
        }
    };
    if p.ranges.is_empty() || p.lines.is_empty() {
        logring::text(format!("PACK FAIL {} empty voice pack", path.display()));
        return None;
    }
    if !cfg.pack_ram || inside {
        win::prefault(data);
    }
    let h = &p.header;
    if h.flags != 0 {
        logring::text(format!("PACK flags 0x{:x} has bits this version does not know; carrying on", h.flags));
    }
    logring::text(format!(
        "PACK {}{} v1.{} id {:08x} lines {} ranges {} guards {} probes {} blob {} bytes built {}Z load {} {} ms",
        path.display(),
        if inside { " (inside the DLL)" } else { "" },
        h.ver_minor,
        h.header_crc32,
        p.lines.len(),
        p.ranges.len(),
        p.guards.len(),
        p.probes.len(),
        h.blob_size,
        utc_text(h.build_time as u64),
        if cfg.pack_ram { "ram" } else { "map" },
        t0.elapsed().as_millis()
    ));
    if cfg.verify_pack_blob {
        if let Err(e) = p.check_blob() {
            logring::text(format!("PACK FAIL {} {e}", path.display()));
            return None;
        }
        logring::text("PACK blob crc ok");
    }
    Some(p)
}

/// `explicit` if set; else `<game dir>\<rel>`, the game dir from `game_dir()`.
fn archive_path(explicit: &str, rel: &str) -> Option<PathBuf> {
    if !explicit.is_empty() {
        return Some(PathBuf::from(explicit));
    }
    game_dir().map(|d| d.join(rel))
}

/// The story archive, relative to the game folder.
const STORY: &str = r"pack\story000\story000.rpf";

/// Whether `d` is a game folder the voice can use: it holds the story archive.
fn has_story(d: &Path) -> bool {
    d.join(STORY).is_file()
}

/// A path as a person or a launcher writes it, with the BOM, spaces and quotes taken off. An
/// empty one gives None.
fn clean_path(s: &str) -> Option<PathBuf> {
    let s = s.trim_start_matches('\u{feff}').trim().trim_matches('"').trim();
    (!s.is_empty()).then(|| PathBuf::from(s))
}

/// A small text file read as the settings read theirs (UTF-8, UTF-16 with a BOM, else the ANSI
/// code page).
fn read_text(file: &Path) -> Option<String> {
    std::fs::read(file).ok().map(|b| crate::settings::decode(&b))
}

/// The first line of a game-dir.txt (VODKA, LMB and Hustler write one; LMB's setup may add a BOM).
fn dir_from_text(text: &str) -> Option<PathBuf> {
    clean_path(text.trim_start_matches('\u{feff}').lines().next()?)
}

/// The value of `"gameDir"` in a launcher-config.json (VODKA's launcher), unescaped. A plain
/// scan, no JSON library: the first `"gameDir"` key followed by a string.
fn json_game_dir(text: &str) -> Option<PathBuf> {
    let at = text.find("\"gameDir\"")?;
    let rest = &text[at + 9..];
    let rest = rest.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return (!out.is_empty()).then(|| PathBuf::from(out)),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

/// The value of the last `game_dir =` line of a protagonist-swap.ini, taken as settings.rs takes
/// it (a folder's name may hold a semicolon, so the line is not cut there).
fn ini_text_game_dir(text: &str) -> Option<PathBuf> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .filter(|(k, _)| k.trim().eq_ignore_ascii_case("game_dir"))
        .last()
        .and_then(|(_, v)| clean_path(v))
}

/// Whether a folder's own name is `name` (case ignored).
fn named(d: &Path, name: &str) -> bool {
    d.file_name().is_some_and(|n| n.eq_ignore_ascii_case(name))
}

/// The game dir from files, the environment and the command line (no waiting), looked up once.
fn game_dir_from_files() -> Option<(PathBuf, &'static str)> {
    static FOUND: OnceLock<Option<(PathBuf, &'static str)>> = OnceLock::new();
    FOUND.get_or_init(search_game_dir).clone()
}

/// Every place a runtime names the game folder, in order of trust: first what this process was
/// told (it names the copy of the game that is running), then what the player wrote, then the
/// files the runtimes leave beside themselves. The first folder that holds the story archive is
/// taken, and every place tried goes into one log line. Only the exact spots each runtime uses
/// are read, so a stray game-dir.txt higher up (for example in a folder that holds several test
/// copies) is never taken.
fn search_game_dir() -> Option<(PathBuf, &'static str)> {
    let host = win::module_path(std::ptr::null_mut());
    let host_dir = host.parent().map(Path::to_path_buf);
    let dll_dir = crate::SELF_PATH.get().and_then(|p| p.parent()).map(Path::to_path_buf);
    // Where it came from, the file or argument read (if any), and the folder or why there is none.
    let mut c: Vec<(&'static str, String, Result<PathBuf, &'static str>)> = Vec::new();
    let from_file = |f: &Path, parse: fn(&str) -> Option<PathBuf>, what: &'static str| match read_text(f) {
        None => Err("no file"),
        Some(t) => parse(&t).ok_or(what),
    };

    // 1. What this process was told: the VODKA launcher, larp and Hustler's START.cmd set
    //    LARP_GAME_DIR, Darner's start .cmd sets DARNER_GAME_DIR.
    for k in ["LARP_GAME_DIR", "DARNER_GAME_DIR"] {
        c.push((k, String::new(), std::env::var(k).ok().and_then(|v| clean_path(&v)).ok_or("not set")));
    }
    // 2. The command line: VODKA's launcher, LMB and Darner start `<runtime> run "<game>\<title>.exe"
    //    --execute` (the title's name varies). An argument that is a file gives its folder.
    for a in std::env::args_os().skip(1).take(64) {
        let p = PathBuf::from(&a);
        if p.is_absolute() && p.is_file() {
            if let Some(d) = p.parent() {
                c.push(("the command line", a.to_string_lossy().into_owned(), Ok(d.to_path_buf())));
            }
        }
    }
    // 3. The player's own word: game_dir in protagonist-swap.ini, read from the file because the
    //    settings are loaded only once the game is found, after the voice has looked. After what
    //    the process was told, because it goes stale when the game moves (and on VODKA the image
    //    check cannot correct it), but before the runtimes' files.
    match crate::settings::file() {
        Some(f) => c.push(("game_dir in protagonist-swap.ini", String::new(), from_file(&f, ini_text_game_dir, "not set"))),
        None => c.push(("game_dir in protagonist-swap.ini", String::new(), Err("no file"))),
    }
    // 4. game-dir.txt beside the host exe (VODKA portable), or in <root> when the exe is in
    //    <root>\bin (LMB, Hustler, CNF); then one folder above the DLL's mods folder (LMB
    //    <root>\mods).
    let mut txts: Vec<PathBuf> = Vec::new();
    if let Some(d) = &host_dir {
        txts.push(d.join("game-dir.txt"));
        if named(d, "bin") {
            if let Some(root) = d.parent() {
                txts.push(root.join("game-dir.txt"));
            }
        }
    }
    if let Some(up) = dll_dir.as_deref().filter(|d| named(d, "mods")).and_then(Path::parent) {
        txts.push(up.join("game-dir.txt"));
    }
    for (i, f) in txts.iter().enumerate() {
        if !txts[..i].contains(f) {
            c.push(("game-dir.txt", f.display().to_string(), from_file(f, dir_from_text, "empty")));
        }
    }
    // 5. The VODKA launcher's launcher-config.json, "gameDir": portable beside the exe or one
    //    folder up, else in the launcher's own folders.
    let mut cfgs: Vec<PathBuf> = Vec::new();
    for d in host_dir.iter().flat_map(|d| d.ancestors().take(2)) {
        cfgs.push(d.join("launcher-config.json"));
    }
    if let Some(a) = std::env::var_os("APPDATA") {
        cfgs.push(PathBuf::from(a).join(r"app.skuza.vodka\launcher-config.json"));
    }
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        let l = PathBuf::from(l);
        cfgs.push(l.join(r"vodka\launcher-config.json"));
        cfgs.push(l.join(r"app.skuza.vodka\launcher-config.json"));
    }
    for f in &cfgs {
        c.push(("gameDir in launcher-config.json", f.display().to_string(), from_file(f, json_game_dir, "no gameDir")));
    }
    // 6. The host exe's folder and the one above it (a game unpacked beside the runtime).
    for d in host_dir.iter().flat_map(|d| d.ancestors().take(2)) {
        c.push(("the folder of the host exe", String::new(), Ok(d.to_path_buf())));
    }

    let mut tried: Vec<String> = Vec::new();
    let mut found = None;
    for (from, src, d) in c {
        let at = if src.is_empty() { String::new() } else { format!(" {src}") };
        let d = match d {
            Ok(d) => d,
            Err(why) => {
                tried.push(format!("{from}{at}: {why}"));
                continue;
            }
        };
        let ok = has_story(&d);
        tried.push(format!("{from}{at}: {} ({})", d.display(), if ok { "story archive" } else { "no story archive" }));
        if ok {
            found = Some((d, from));
            break;
        }
    }
    logring::text(format!(
        "GAMEDIR {}: {}",
        if found.is_some() { "found" } else { "not found (the game image's folder is tried next)" },
        tried.join(" | ")
    ));
    found
}

/// For Protagonist Swap's host line: the game dir the voice will use, and where it came from.
/// archive= in vicki-voice.ini wins (the installer writes it); else the lookup above; else it is
/// taken from the game image once mapped (not known at this point).
/// With a separate voice mod in the folder, vicki-voice.ini is theirs and is not read.
pub(crate) fn game_dir_for_log() -> (Option<PathBuf>, &'static str) {
    if let Some(p) = crate::SELF_PATH.get().filter(|_| separate_files().is_empty()) {
        if let Ok(t) = std::fs::read_to_string(p.with_file_name("vicki-voice.ini")) {
            let (c, _) = ini::parse(&t);
            if !c.archive.is_empty() {
                // <game>\pack\story000\story000.rpf -> <game>
                let a = PathBuf::from(&c.archive);
                return (a.ancestors().nth(3).map(Path::to_path_buf), "archive= in vicki-voice.ini");
            }
        }
    }
    match game_dir_from_files() {
        Some((d, from)) => (Some(d), from),
        None => (None, "from the game image once it is mapped"),
    }
}

/// Darner Native runs file I/O in its already loaded runtime DLL. Older builds
/// use the executable. Leave the input and game image selectors independent.
pub(crate) fn read_host(runtime: &str) -> Option<usize> {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    let native = if runtime == "darner" {
        unsafe { GetModuleHandleW(win::wide("darner_native.dll").as_ptr()) as usize }
    } else {
        0
    };
    [native, crate::import_host()].into_iter().find(|&base| {
        base != 0 && win::import_slot(base, "ntdll.dll", "NtReadFile").is_some()
    })
}

/// The runtime settings that change how the game's files are read, when set (empty otherwise).
pub(crate) fn host_env_note() -> String {
    let mut s = String::new();
    for k in ["DARNER_DSTORAGE_IO", "LARP_DSTORAGE_CACHE_GB", "LARP_HOST_NAME"] {
        if let Ok(v) = std::env::var(k) {
            s.push_str(&format!("; {k}={v}"));
            if k == "DARNER_DSTORAGE_IO" && ["overlapped", "direct", "windows"].iter().any(|m| v.trim().eq_ignore_ascii_case(m)) {
                s.push_str(" (WARNING: the voice's read hook misses these reads; use handles)");
            }
        }
    }
    s
}

/// The game folder the voice reads the archives from, chosen once: the lookup above, checked
/// against the folder of the game image once it is mapped; else the image's folder, if it holds
/// the story archive (a runtime's cache copy of the image does not).
fn game_dir() -> Option<PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(choose_game_dir).clone()
}

fn choose_game_dir() -> Option<PathBuf> {
    let files = game_dir_from_files();
    // Wait for the game image: up to 5 s to check a folder already found, up to a minute when
    // the image's folder is the only place left.
    let waits = if files.is_some() { 20 } else { 240 };
    for _ in 0..waits {
        if GAME_BASE.load(Relaxed) != 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    let base = GAME_BASE.load(Relaxed);
    let image_dir = if base == 0 { None } else { mapped_path(base).and_then(|p| p.parent().map(Path::to_path_buf)) };
    match (files, image_dir) {
        (Some((d, from)), Some(img)) => {
            // The hooks know the archive by the file the voice opened: another copy of the same
            // game passes every check and is then never spliced. The copy that runs wins.
            if has_story(&img) && !same_dir(&d, &img) {
                logring::text(format!(
                    "GAMEDIR WARN the game image runs from {} but {from} gave {}: the image's folder is used, as it is the copy actually running",
                    img.display(),
                    d.display()
                ));
                return Some(img);
            }
            Some(d)
        }
        (Some((d, from)), None) => {
            logring::text(format!("GAMEDIR the game image's folder is not known yet: {} ({from}) is used unchecked", d.display()));
            Some(d)
        }
        (None, Some(img)) => {
            if has_story(&img) {
                logring::text(format!("GAMEDIR the game image's folder {} (story archive)", img.display()));
                return Some(img);
            }
            logring::text(format!(
                "GAMEDIR the game image's folder {} has no story archive: set game_dir in protagonist-swap.ini (or archive= in vicki-voice.ini)",
                img.display()
            ));
            None
        }
        (None, None) => None,
    }
}

/// Whether two paths name the same folder (through links and junctions when both exist).
fn same_dir(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => {
            let norm = |p: &Path| p.to_string_lossy().trim_end_matches(['\\', '/']).to_lowercase();
            norm(a) == norm(b)
        }
    }
}

/// The DOS path of the file mapped at `addr`, if it is a mapped file.
fn mapped_path(addr: usize) -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let n = unsafe { K32GetMappedFileNameW(GetCurrentProcess(), addr as *const c_void, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 {
        return None;
    }
    let dev = String::from_utf16_lossy(&buf[..n]);
    for letter in b'A'..=b'Z' {
        let drive = format!("{}:", letter as char);
        let w = win::wide(&drive);
        let mut target = [0u16; 512];
        let m = unsafe { QueryDosDeviceW(w.as_ptr(), target.as_mut_ptr(), target.len() as u32) } as usize;
        if m == 0 {
            continue;
        }
        let end = target[..m].iter().position(|&c| c == 0).unwrap_or(m);
        let t = String::from_utf16_lossy(&target[..end]);
        if !t.is_empty() && dev.len() > t.len() && dev[..t.len()].eq_ignore_ascii_case(&t) && dev.as_bytes()[t.len()] == b'\\' {
            return Some(PathBuf::from(format!("{drive}{}", &dev[t.len()..])));
        }
    }
    None
}

/// Our own read-only handle (sharing read, write and delete, random access), its size and its
/// identity.
fn open_archive(path: &Path) -> Result<(std::fs::File, u64, FileId), String> {
    const FILE_FLAG_RANDOM_ACCESS: u32 = 0x1000_0000;
    let f = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(7)
        .custom_flags(FILE_FLAG_RANDOM_ACCESS)
        .open(path)
        .map_err(|e| e.raw_os_error().map_or(e.to_string(), |c| c.to_string()))?;
    let size = f.metadata().map_err(|e| e.to_string())?.len();
    let id = win::file_id(f.as_raw_handle()).map_err(|e| format!("{e} (FileIdInfo)"))?;
    Ok((f, size, id))
}

/// Reads exactly `buf.len()` bytes at `off` (OVERLAPPED offset, our own handle).
fn read_full(f: &std::fs::File, off: u64, buf: &mut [u8]) -> Result<(), String> {
    let mut done = 0;
    while done < buf.len() {
        match f.seek_read(&mut buf[done..], off + done as u64) {
            Ok(0) => return Err("short read".into()),
            Ok(n) => done += n,
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(())
}

/// Waits for the finder thread, then H1/H4 (slot fill, settle, swap, watchdog). The slot wait
/// (h1_wait_ms) counts from now: the pack and the checks may have taken a while.
fn game_and_slots(cfg: &'static ini::Cfg, audio: usize) {
    loop {
        if let Some(&(game, _)) = GAME_FOUND.get() {
            // PRIVATE build: a separate vicki-voice.dll that came in meanwhile wins.
            if let Some(name) = separate_dll() {
                let line = format!("HOOK H1/H4 not installed: a separate {name} is loaded in this process");
                logring::text(line.clone());
                crate::log(&format!("vicki voice: {line}"));
                return;
            }
            hooks::slot_thread(cfg, game, Instant::now(), audio);
            return;
        }
        if GAME_SEARCH_DONE.load(Acquire) {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Looks for the game image every 0.25 s; logs the GAME line.
fn find_game_logged(limit_ms: u64) -> Option<(usize, Instant)> {
    let t0 = Instant::now();
    loop {
        if let Some(base) = unsafe { find_game() } {
            GAME_BASE.store(base, Relaxed);
            let image = mapped_path(base).map_or("unknown (not a mapped file)".to_string(), |p| p.display().to_string());
            logring::text(format!("GAME base 0x{base:x} image {image} found after {} ms", START.get().map_or(0, |s| s.elapsed().as_millis())));
            return Some((base, Instant::now()));
        }
        if t0.elapsed().as_millis() as u64 >= limit_ms {
            logring::text(format!("GAME NOT found within {} s (another game version?): H1/H4 not installed", limit_ms / 1000));
            return None;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// Walks this process's memory for a mapped image whose PE header is the game's (as in
/// vicki-jumpsuit), told from a copy of the file by code at known places. The base the swap's
/// hooks went in at comes first, so both halves use the same copy; until then, only a copy whose
/// code is live, executable code is taken.
unsafe fn find_game() -> Option<usize> {
    let chosen = crate::CHOSEN_GAME.load(Relaxed);
    if chosen != 0 {
        return Some(chosen);
    }
    let mut addr = 0x10000usize;
    let mut info: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
    while addr < 0x7FFF_FFFF_0000 {
        if VirtualQuery(addr as *const c_void, &mut info, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) == 0 {
            break;
        }
        let base = info.BaseAddress as usize;
        let size = info.RegionSize;
        if info.State == MEM_COMMIT && info.Protect & (PAGE_NOACCESS | PAGE_GUARD) == 0 && size >= 0x1000 && is_game_header(base)
            && crate::game_copy_check(base, SIGS[0].0).2.is_none()
            && is_mapped_image(base)
        {
            return Some(base);
        }
        let next = base.saturating_add(size);
        if next <= addr {
            break;
        }
        addr = next;
    }
    None
}

fn is_game_header(base: usize) -> bool {
    let mut h = [0u8; 0x400];
    if !win::bytes(base, &mut h) || &h[..2] != b"MZ" {
        return false;
    }
    let pe = u32::from_le_bytes([h[0x3c], h[0x3d], h[0x3e], h[0x3f]]) as usize;
    if pe + 24 + 60 > h.len() || &h[pe..pe + 4] != b"PE\0\0" {
        return false;
    }
    let u16_at = |o: usize| u16::from_le_bytes([h[o], h[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([h[o], h[o + 1], h[o + 2], h[o + 3]]);
    // Hustler's hustler.exe is the same game with two sections added (0x0B07_3000).
    u16_at(pe + 4) == GAME_MACHINE && u32_at(pe + 8) == GAME_TIMESTAMP && matches!(u32_at(pe + 24 + 56), GAME_SIZE_OF_IMAGE | 0x0B07_3000)
}

fn is_mapped_image(base: usize) -> bool {
    SIGS.iter().any(|(rva, sig)| {
        let mut b = [0u8; 32];
        let b = &mut b[..sig.len()];
        win::bytes(base + rva, b) && b == *sig
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn utc_text_known_dates() {
        assert_eq!(super::utc_text(0), "1970-01-01 00:00:00");
        assert_eq!(super::utc_text(951_782_400), "2000-02-29 00:00:00");
        assert_eq!(super::utc_text(1_765_584_000), "2025-12-13 00:00:00");
    }

    /// Separate voice mods are told apart from our own DLL and from unrelated files.
    #[test]
    fn separate_voice_file_names() {
        use super::is_separate_voice_file as m;
        for yes in ["vicki-voice.dll", "Mandy-Voice.DLL", "vicki_voice.dll", "VICKI_VOICE.DLL", "mandy-cutscenes.dll"] {
            assert!(m(yes), "{yes}");
        }
        for no in ["protagonist-swap.dll", "winmm.dll", "-voice.dll", "-cutscenes.dll", "vicki-voice.ini", "vicki-voice.pack", "mandy-voice.dll.bak", "voice.dll", "vickivoice.dll", "skip-cutscenes.dll", "no-cutscenes.dll", "other-voice.dll"] {
            assert!(!m(no), "{no}");
        }
    }

    /// The startup sequence on the real files, as the worker runs it: the DLL's own loader and
    /// parser (incl. the builder-parity checks) on the real pack, the guard, and the full range
    /// check (every range's original CRC) on the real story000.rpf, read-only. Ignored by
    /// default (reads ~550 MB): `cargo test --release --offline real_startup_checks -- --ignored
    /// --nocapture`. Set VV_PACK and VV_ARCHIVE for a local pack and its archive.
    #[test]
    #[ignore]
    fn real_startup_checks() {
        let pack = std::env::var("VV_PACK").expect("set VV_PACK to an absolute path");
        let archive = std::env::var("VV_ARCHIVE").expect("set VV_ARCHIVE to an absolute path");
        let rpf = std::path::Path::new(&archive);
        let t0 = std::time::Instant::now();
        let data = crate::voice::win::load_pack(std::path::Path::new(&pack), false).expect("load_pack");
        let p = crate::voice::pack::Pack::parse(data).expect("parse (incl. parity checks)");
        p.check_blob().expect("blob crc");
        eprintln!("PACK {pack} id {:08x} lines {} ranges {} parsed+blob crc in {} ms", p.header.header_crc32, p.lines.len(), p.ranges.len(), t0.elapsed().as_millis());
        let (f, size, id) = super::open_archive(rpf).expect("open");
        let t1 = std::time::Instant::now();
        let st = crate::voice::guard::check(&p, size, false, |o, b| super::read_full(&f, o, b)).unwrap_or_else(|e| panic!("{}", e.log_line()));
        assert_eq!(st, crate::voice::splice::ARMED);
        eprintln!("GUARD {n}/{n} ok in {} ms (fileid {id})", t1.elapsed().as_millis(), n = p.guards.len());
        let t2 = std::time::Instant::now();
        let bytes = crate::voice::guard::check_ranges(&p, |o, b| super::read_full(&f, o, b)).unwrap_or_else(|e| panic!("{}", e.log_line()));
        eprintln!("RANGES {n}/{n} original CRC ok ({bytes} bytes) in {} ms", t2.elapsed().as_millis(), n = p.ranges.len());
    }

    /// The guard's own handle on the real story000.rpf (read-only, sharing read/write/delete):
    /// size and identity, and one 4 KiB read at offset 0. Skipped when the file is not there.
    #[test]
    fn real_archive_open_read_only() {
        let Some(archive) = std::env::var_os("VV_ARCHIVE") else { return };
        let p = std::path::Path::new(&archive);
        if !p.exists() {
            eprintln!("skipped: story000.rpf not found");
            return;
        }
        let (f, size, id) = super::open_archive(p).expect("open");
        assert_eq!(size, 20_022_508_672);
        let mut b = vec![0u8; 4096];
        super::read_full(&f, 0, &mut b).expect("read");
        eprintln!("story000.rpf size {size} fileid {id} crc32[0,4096) 0x{:08x}", crate::voice::crc::crc32(&b));
    }
}

#[cfg(test)]
mod gamedir_tests {
    use super::{clean_path, dir_from_text, ini_text_game_dir, json_game_dir, read_text, same_dir};
    use std::path::PathBuf;

    #[test]
    fn launcher_config_game_dir_is_read() {
        let j = "{\"paths\":{\"gameDir\":\"D:\\\\Games\\\\GTA VI\",\"larpExe\":\"x\"}}";
        assert_eq!(json_game_dir(j), Some(PathBuf::from(r"D:\Games\GTA VI")));
        let spaced = "{ \"paths\" : { \"gameDir\" : \"C:\\\\G\\u00e9\" } }";
        assert_eq!(json_game_dir(spaced), Some(PathBuf::from("C:\\G\u{e9}")));
        assert_eq!(json_game_dir("{\"gameDir\":\"\"}"), None);
        assert_eq!(json_game_dir("{}"), None);
    }

    #[test]
    fn clean_path_takes_off_bom_spaces_and_quotes() {
        assert_eq!(clean_path("\u{feff}C:\\Game files\\GTA\r"), Some(PathBuf::from(r"C:\Game files\GTA")));
        assert_eq!(clean_path("  \"D:\\Jeux vid\u{e9}o\\GTA\"  "), Some(PathBuf::from("D:\\Jeux vid\u{e9}o\\GTA")));
        assert_eq!(clean_path("\" \""), None);
        assert_eq!(clean_path("   "), None);
    }

    #[test]
    fn game_dir_txt_first_line_only() {
        assert_eq!(dir_from_text("\u{feff}C:\\G\r\nsecond line\r\n"), Some(PathBuf::from(r"C:\G")));
        assert_eq!(dir_from_text("\"C:\\My Games\\GTA\"\n"), Some(PathBuf::from(r"C:\My Games\GTA")));
        assert_eq!(dir_from_text(""), None);
        assert_eq!(dir_from_text("\r\nC:\\G"), None);
    }

    /// game-dir.txt as files: UTF-8 with a BOM, UTF-16LE with a BOM (PowerShell 5's Out-File) and
    /// the ANSI code page, all read through the settings' own decoder.
    #[test]
    fn game_dir_txt_encodings() {
        let dir = std::env::temp_dir().join(format!("pswap-gamedir-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("game-dir.txt");
        std::fs::write(&f, b"\xEF\xBB\xBFC:\\Game files\\GTA\r\n").unwrap();
        assert_eq!(read_text(&f).as_deref().and_then(dir_from_text), Some(PathBuf::from(r"C:\Game files\GTA")));
        let mut wide = vec![0xFF, 0xFE];
        for u in "\"E:\\Jeux vid\u{e9}o\\GTA\"\r\n".encode_utf16() {
            wide.extend_from_slice(&u.to_le_bytes());
        }
        std::fs::write(&f, &wide).unwrap();
        assert_eq!(read_text(&f).as_deref().and_then(dir_from_text), Some(PathBuf::from("E:\\Jeux vid\u{e9}o\\GTA")));
        std::fs::write(&f, b"D:\\Jeux vid\xE9o\\GTA\r\n").unwrap();
        let d = read_text(&f).as_deref().and_then(dir_from_text).unwrap();
        let s = d.to_string_lossy();
        assert!(s.starts_with("D:\\Jeux vid") && s.ends_with("o\\GTA"), "{s}");
        assert_eq!(read_text(&dir.join("missing.txt")), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ini_game_dir_last_line_wins_and_comments_are_skipped() {
        let t = "mod = on\r\n; game_dir = no\r\ngame_dir = \"C:\\Old\"\r\nGame_Dir = C:\\My Games; Old\\GTA\r\nmenu_key = F8\r\n";
        assert_eq!(ini_text_game_dir(t), Some(PathBuf::from(r"C:\My Games; Old\GTA")));
        assert_eq!(ini_text_game_dir("mod = on\r\ngame_dir = \r\n"), None);
        assert_eq!(ini_text_game_dir("mod = on\r\n"), None);
    }

    #[test]
    fn same_dir_ignores_case_and_trailing_slash() {
        assert!(same_dir(&PathBuf::from(r"Z:\No Such\Game"), &PathBuf::from(r"z:\no such\game\")));
        assert!(!same_dir(&PathBuf::from(r"Z:\No Such\Game"), &PathBuf::from(r"Z:\No Such\Game2")));
        let t = std::env::temp_dir();
        assert!(same_dir(&t, &PathBuf::from(t.to_string_lossy().to_uppercase())));
    }
}
