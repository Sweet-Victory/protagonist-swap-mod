//! Voice packs: `voices\<character id>.pack` beside the DLL, one per voice, each with that voice's
//! versions of Lucia's and Jason's lines. The voice's worker loads a pack only when a lead plays as
//! that character, and publishes what the hooks read; until then that lead's lines stay as they are.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use super::pack::{Pack, JASON, LUCIA};
use super::{GATE, OWNERS};
use std::sync::atomic::Ordering::*;

/// Per lead (Lucia, Jason): the character id whose voice their lines get.
pub type Voices = [Option<&'static str>; 2];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub id: String,
    pub path: PathBuf,
    /// Carried inside the DLL (the one-file build).
    pub inside: bool,
}

static FOUND: OnceLock<Vec<Found>> = OnceLock::new();
/// (what the settings ask for, what the hooks have).
static NOW: Mutex<(Voices, Voices)> = Mutex::new(([None; 2], [None; 2]));

/// The packs in `<dir>\voices`, by id (the file's name in lower case).
pub fn scan(dir: &Path) -> Vec<Found> {
    let mut list: Vec<Found> = std::fs::read_dir(dir.join("voices"))
        .map(|d| {
            d.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("pack")))
                .filter_map(|p| Some(Found { id: p.file_stem()?.to_string_lossy().to_ascii_lowercase(), path: p, inside: false }))
                .collect()
        })
        .unwrap_or_default();
    list.sort_by(|a, b| a.id.cmp(&b.id));
    list
}

/// Set once by the voice's worker, before the hooks go in.
pub fn set_found(list: Vec<Found>) {
    let _ = FOUND.set(list);
    refresh();
}

pub fn found() -> &'static [Found] {
    FOUND.get().map_or(&[], |v| v.as_slice())
}

/// Whether there is a voice for this character.
pub fn has(id: &str) -> bool {
    found().iter().any(|f| f.id == id)
}

/// What the settings ask for. A lead whose voice is not the published one goes back to their own
/// voice at once; the worker loads and publishes the new one.
pub fn want(v: Voices) {
    NOW.lock().unwrap_or_else(|e| e.into_inner()).0 = v;
    refresh();
}

/// Bits of the leads whose published voice is the wanted one.
fn owners(want: Voices, have: Voices) -> u8 {
    let on = |k: usize| want[k].is_some() && want[k] == have[k];
    (if on(0) { LUCIA } else { 0 }) | (if on(1) { JASON } else { 0 })
}

fn refresh() {
    let n = NOW.lock().unwrap_or_else(|e| e.into_inner());
    let o = owners(n.0, n.1);
    OWNERS.store(o, Relaxed);
    GATE.store(o != 0, Release);
}

/// What still has to be published (None: nothing). Voices without a pack are left out.
pub fn pending() -> Option<Voices> {
    let n = NOW.lock().unwrap_or_else(|e| e.into_inner());
    let w = n.0.map(|v| v.filter(|id| has(id)));
    // A lead who needs no voice keeps whatever is published: nothing to do for them.
    let next: Voices = [w[0].or(n.1[0]), w[1].or(n.1[1])];
    (next != n.1).then_some(next)
}

/// Before the published pack changes: nobody's lines are spliced.
pub fn unpublish() {
    NOW.lock().unwrap_or_else(|e| e.into_inner()).1 = [None; 2];
    refresh();
}

pub fn published(v: Voices) {
    NOW.lock().unwrap_or_else(|e| e.into_inner()).1 = v;
    refresh();
}

/// The packs loaded so far; None: that one failed (it is not tried again).
#[derive(Default)]
pub struct Loaded(HashMap<String, Option<&'static Pack>>);

impl Loaded {
    pub fn get(&mut self, id: &str, load: impl FnOnce(&Found) -> Option<Pack>) -> Option<&'static Pack> {
        if let Some(p) = self.0.get(id) {
            return *p;
        }
        let p = found().iter().find(|f| f.id == id).and_then(load).map(|p| &*Box::leak(Box::new(p)));
        self.0.insert(id.to_string(), p);
        p
    }
}

/// One table for the hooks: Lucia's ranges of `lucia` and Jason's of `jason`. The same pack twice, or
/// only one: that pack itself. Returns the ranges left out because the two overlapped there.
pub fn combine(lucia: Option<&'static Pack>, jason: Option<&'static Pack>) -> (Option<&'static Pack>, usize) {
    match (lucia, jason) {
        (Some(a), Some(b)) if !std::ptr::eq(a, b) => {
            let (p, dropped) = Pack::join(a, b);
            (Some(Box::leak(Box::new(p))), dropped)
        }
        (a, b) => (a.or(b), 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::pack::build::{leak, pack, RangeIn};
    use crate::voice::splice::{apply_owned, first_overlap, Cfg, ARMED};

    fn one(byte: u8) -> &'static Pack {
        let r = |abs: u64, id: u32| RangeIn { abs, orig: vec![id as u8; 32], repl: vec![byte + id as u8; 32], line_id: id };
        let mut p = Pack::parse(leak(pack(0x10000, &[(0, 16, 0)], &[r(0x1000, 1), r(0x1020, 2), r(0x1040, 3), r(0x1060, 4)], &[]))).unwrap();
        p.ranges[1].owner = JASON;
        p.ranges[3].owner = JASON;
        Box::leak(Box::new(p))
    }

    #[test]
    fn two_voices_at_once() {
        let (vicki, raul) = (one(0x40), one(0x80));
        let (p, dropped) = combine(Some(raul), Some(vicki));
        let p = p.unwrap();
        assert_eq!((dropped, p.ranges.len(), p.lines.len()), (0, 4, 8));
        assert!(p.ranges.windows(2).all(|w| w[0].end() <= w[1].abs));
        let orig: Vec<u8> = (1..=4u8).flat_map(|b| [b; 32]).collect();
        let mut buf = orig.clone();
        let i = first_overlap(&p.ranges, p.last_end, 0x1000, 128).unwrap();
        apply_owned(p, i, 0x1000, &mut buf, ARMED, Cfg { verify: true, partial: true }, LUCIA | JASON, |_| {});
        assert_eq!([buf[0], buf[32], buf[64], buf[96]], [0x81, 0x42, 0x83, 0x44], "Lucia as Raul, Jason as Vicki");
        for (r, id) in p.ranges.iter().zip([1u32, 2, 3, 4]) {
            assert_eq!(p.lines[r.line as usize].line_id, id);
        }
        assert!(std::ptr::eq(combine(Some(vicki), Some(vicki)).0.unwrap(), vicki));
        assert!(std::ptr::eq(combine(None, Some(raul)).0.unwrap(), raul));
        assert!(combine(None, None).0.is_none());
    }

    #[test]
    fn overlapping_ranges_are_left_out() {
        let (a, b) = (one(0x40), one(0x80));
        let mut c = Pack::parse(leak(pack(0x10000, &[(0, 16, 0)], &[RangeIn { abs: 0x1010, orig: vec![0; 32], repl: vec![9; 32], line_id: 9 }], &[]))).unwrap();
        c.ranges[0].owner = JASON;
        let (p, dropped) = combine(Some(a), Some(Box::leak(Box::new(c))));
        assert_eq!((dropped, p.unwrap().ranges.len()), (1, 2));
        let _ = b;
    }

    #[test]
    fn only_the_published_voice_plays() {
        let v = [Some("vicki"), Some("raul")];
        assert_eq!(owners(v, [None, None]), 0);
        assert_eq!(owners(v, [Some("vicki"), Some("vicki")]), LUCIA, "Jason's raul not loaded yet");
        assert_eq!(owners(v, v), LUCIA | JASON);
        assert_eq!(owners([None, Some("raul")], v), JASON);
        assert_eq!(owners([None, None], [None, None]), 0);
    }

    #[test]
    fn scan_finds_packs_by_name() {
        let d = std::env::temp_dir().join(format!("pswap-packs-{}", std::process::id()));
        std::fs::create_dir_all(d.join("voices").join("x.pack")).unwrap();
        for n in ["Raul.pack", "vicki.PACK", "notes.txt", "mandy.pack.bak"] {
            std::fs::write(d.join("voices").join(n), b"").unwrap();
        }
        let ids: Vec<String> = scan(&d).into_iter().map(|f| f.id).collect();
        std::fs::remove_dir_all(&d).unwrap();
        assert_eq!(ids, ["raul", "vicki"]);
        assert!(scan(&d).is_empty(), "no voices folder");
    }
}
