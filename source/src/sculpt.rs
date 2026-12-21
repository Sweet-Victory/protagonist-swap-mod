//! The render-time bone sculpt behind the granular morphs. The native expressions alone do not
//! reshape the borrowed character body; scaling the rendered skinning matrices does, on any body
//! and outfit.
//!
//! Ported from Menyoo DX12's granular body sculpt (GPL-3.0-or-later, the same licence as this
//! mod). The bone scales are written into the skin matrices around the game's upload calls and
//! put back immediately, so animation, physics and the saved game are untouched.

use std::sync::Mutex;
use std::sync::atomic::{
    AtomicBool, AtomicI16, AtomicU16, AtomicU32, AtomicU64, AtomicUsize, Ordering::AcqRel,
    Ordering::Acquire, Ordering::Relaxed, Ordering::Release,
};

use crate::hook;
use crate::mem;
use crate::morphs::{self, COUNT};

/// The most bones one ped's skeleton can have in the sculpt lists.
const MAX_BODY_BONES: usize = 1024;

/// `GetPedExpressionSlot(u32 entity id) -> u64`.
const GET_PED_EXPR_SLOT: usize = 0x04d9_fa40;
/// `GetPedAnimationOwner(u64 expression slot table) -> u64`.
const GET_PED_ANIM_OWNER: usize = 0x04db_7870;
/// `SkeletonBoneIdToIndex(crSkeleton*, u32 bone hash, i32* out) -> bool`.
const SKEL_BONE_ID_TO_IDX: usize = 0x0007_46e0;
/// `CPed::m_entityId`.
const PED_ENTITY_ID: usize = 0x9c;
/// The game's view-state accessor (no arguments; returns the object) and the view mode in it,
/// from the translation layer's hook data for this build. Mode 2 is first person.
const VIEW_STATE: usize = 0x0507_3c20;
const VIEW_MODE_AT: usize = 0x98;
const VIEW_FIRST_PERSON: u32 = 2;

// Skin-matrix upload call sites and their routines for this build. Each wrapper calls the
// original and changes the matrices it produced.
const SKIN_MTX_SITE: usize = 0x4e3_334b;
const SKIN_MTX_TARGET: usize = 0x4e3_33f0;
const SKIN_MTX_LOD_SITES: [usize; 2] = [0x338_19ef, 0x0446_f31];
const SKIN_MTX_LOD_TARGET: usize = 0x534_dba0;
const SKIN_MTX_MP_SITES: [usize; 5] = [0x39e_31e8, 0x39e_3254, 0x03b_1a18, 0x03b_1d47, 0x133_a798];
const SKIN_MTX_MP_TARGET: usize = 0x534_d620;
const SKIN_MTX_PED_SITE: usize = 0x35a_c160;
const SKIN_MTX_PED_TARGET: usize = 0x355_b170;
static ORIG_SKIN: AtomicU64 = AtomicU64::new(0);
static ORIG_LOD: AtomicU64 = AtomicU64::new(0);
static ORIG_MP: AtomicU64 = AtomicU64::new(0);
static ORIG_PED: AtomicU64 = AtomicU64::new(0);

/// The most peds of one lead's model that can be sculpted at once.
pub const MAX_PEDS_PER_LEAD: usize = 8;
/// One sculpt slot per tracked ped of each lead (two leads).
pub const SLOTS: usize = 2 * MAX_PEDS_PER_LEAD;

static ACTIVE: [AtomicBool; SLOTS] = [const { AtomicBool::new(false) }; SLOTS];
static SPIN: AtomicBool = AtomicBool::new(false);
static TARGET_PED: [AtomicU64; SLOTS] = [const { AtomicU64::new(0) }; SLOTS];
static TARGET_SKEL: [AtomicU64; SLOTS] = [const { AtomicU64::new(0) }; SLOTS];
static BONE_COUNT: [AtomicUsize; SLOTS] = [const { AtomicUsize::new(0) }; SLOTS];
static BONE_IDX: [[AtomicU16; MAX_BODY_BONES]; SLOTS] =
    [const { [const { AtomicU16::new(0) }; MAX_BODY_BONES] }; SLOTS];
static PARENT_ENTRY: [[AtomicI16; MAX_BODY_BONES]; SLOTS] =
    [const { [const { AtomicI16::new(-1) }; MAX_BODY_BONES] }; SLOTS];
static SX: [[AtomicU32; MAX_BODY_BONES]; SLOTS] =
    [const { [const { AtomicU32::new(0x3f80_0000) }; MAX_BODY_BONES] }; SLOTS];
static SY: [[AtomicU32; MAX_BODY_BONES]; SLOTS] =
    [const { [const { AtomicU32::new(0x3f80_0000) }; MAX_BODY_BONES] }; SLOTS];
static SZ: [[AtomicU32; MAX_BODY_BONES]; SLOTS] =
    [const { [const { AtomicU32::new(0x3f80_0000) }; MAX_BODY_BONES] }; SLOTS];

/// The last computed sculpt signature of one slot. Repeated re-applies after an outfit change
/// use it without walking the whole skeleton again.
#[derive(Clone, Copy)]
struct Cached {
    ped: u64,
    skel: u64,
    part0_bones: i32,
    total_bones: i32,
    values: [f32; COUNT],
}

static CACHE: Mutex<[Option<Cached>; SLOTS]> = Mutex::new([None; SLOTS]);
/// The view mode last written down, so a change (in or out of first person) is said once.
static SAID_VIEW_MODE: AtomicU32 = AtomicU32::new(u32::MAX);
/// In first person, keep the sculpted bone transforms on the skeleton between uploads instead of
/// restoring them, so a skinning pass that runs after the upload (the reflection's) sees them.
static PERSIST: AtomicBool = AtomicBool::new(false);
static PERSIST_APPLIED: [AtomicUsize; SLOTS] = [const { AtomicUsize::new(0) }; SLOTS];
static PERSIST_SKEL: [AtomicU64; SLOTS] = [const { AtomicU64::new(0) }; SLOTS];
/// The skeleton's palette buffer the saved pointers belong to; a rebuilt palette invalidates them.
static PERSIST_BUF: [AtomicU64; SLOTS] = [const { AtomicU64::new(0) }; SLOTS];

/// The game's view mode now, or `None` before its view state exists: `None` is first person.
fn view_mode() -> Option<u32> {
    let base = crate::wears::base();
    if base == 0 {
        return None;
    }
    type Accessor = unsafe extern "system" fn() -> u64;
    // SAFETY: the game's own accessor, as the translation layer calls it.
    let get: Accessor = unsafe { std::mem::transmute(base + VIEW_STATE) };
    let state = unsafe { get() };
    if state <= 0x1_0000 || state >= 0x0000_7FFF_FFFF_FFFF {
        return None;
    }
    mem::u32(state as usize + VIEW_MODE_AT)
}

/// Writes down a change of the game's view mode, so a test can say when first person began, and
/// turns the persistent palette on while first person is up.
pub fn note_view_mode() {
    let Some(mode) = view_mode() else {
        return;
    };
    let last = SAID_VIEW_MODE.swap(mode, Relaxed);
    if last != mode {
        let what = if mode == VIEW_FIRST_PERSON { " (first person)" } else { "" };
        crate::log(&format!("sculpt: game view mode is now {mode}{what}"));
    }
    set_persist(mode == VIEW_FIRST_PERSON && crate::settings::sculpt());
}

/// The scratch is used only while `SPIN` is held, by one upload at a time.
struct Scratch {
    valid: [bool; MAX_BODY_BONES],
    orig_q: [[f32; 4]; MAX_BODY_BONES],
    orig_pos: [[f32; 3]; MAX_BODY_BONES],
    new_pos: [[f32; 3]; MAX_BODY_BONES],
    mul: [[f32; 3]; MAX_BODY_BONES],
    saved_ptr: [usize; MAX_BODY_BONES],
    saved_pos: [[f32; 3]; MAX_BODY_BONES],
    saved_scale: [[f32; 3]; MAX_BODY_BONES],
    /// What the last apply wrote, so a persistent apply can tell a fresh animation pose from
    /// the values it left behind and restore only the ones the game has not replaced.
    written_pos: [[f32; 3]; MAX_BODY_BONES],
    written_scale: [[f32; 3]; MAX_BODY_BONES],
}

impl Scratch {
    const fn new() -> Self {
        // Zero-filled: every field is written before it is read.
        Self {
            valid: [false; MAX_BODY_BONES],
            orig_q: [[0.0; 4]; MAX_BODY_BONES],
            orig_pos: [[0.0; 3]; MAX_BODY_BONES],
            new_pos: [[0.0; 3]; MAX_BODY_BONES],
            mul: [[0.0; 3]; MAX_BODY_BONES],
            saved_ptr: [0; MAX_BODY_BONES],
            saved_pos: [[0.0; 3]; MAX_BODY_BONES],
            saved_scale: [[0.0; 3]; MAX_BODY_BONES],
            written_pos: [[0.0; 3]; MAX_BODY_BONES],
            written_scale: [[0.0; 3]; MAX_BODY_BONES],
        }
    }
}

static mut SCRATCH: [Scratch; SLOTS] = [const { Scratch::new() }; SLOTS];

thread_local! {
    static IN_WRAP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[derive(Clone, Copy, Default)]
struct Sculpt {
    bust_w: f32,
    bust_d: f32,
    glutes_w: f32,
    glutes_d: f32,
    hips_w: f32,
    hips_d: f32,
    waist_w: f32,
    waist_d: f32,
    belly_w: f32,
    belly_d: f32,
    back_w: f32,
    back_d: f32,
    shoulders_w: f32,
    shoulders_r: f32,
    neck_r: f32,
    upper_arm_r: f32,
    forearm_r: f32,
    thigh_r: f32,
    calf_r: f32,
}

impl Sculpt {
    fn any(&self) -> bool {
        [
            self.bust_w,
            self.bust_d,
            self.glutes_w,
            self.glutes_d,
            self.hips_w,
            self.hips_d,
            self.waist_w,
            self.waist_d,
            self.belly_w,
            self.belly_d,
            self.back_w,
            self.back_d,
            self.shoulders_w,
            self.shoulders_r,
            self.neck_r,
            self.upper_arm_r,
            self.forearm_r,
            self.thigh_r,
            self.calf_r,
        ]
        .iter()
        .any(|v| v.abs() >= 0.005)
    }
}

/// Maps one morph to the body regions it changes.
fn accumulate(s: &mut Sculpt, region: &str, name: &str, raw: f32) {
    let val = raw.clamp(-2.0, 2.5);
    if val.abs() < 0.005 {
        return;
    }
    let reg = region.to_ascii_lowercase();
    let nm = name.to_ascii_lowercase();

    if nm.contains("breast") {
        s.bust_d += val * 0.44;
        s.bust_w += val * 0.16;
    } else if nm.contains("cleavage") {
        s.bust_d += val * 0.24;
        s.bust_w += val * 0.18;
    } else if nm.contains("chest") || nm.contains("pec") || reg.contains("bust") || reg.contains("chest") {
        if nm.contains("muscle") || nm.contains("pec") {
            s.bust_w += val * 0.32;
            s.bust_d += val * 0.28;
        } else {
            s.bust_w += val * 0.28;
            s.bust_d += val * 0.30;
        }
    } else if nm.contains("buttock") || nm.contains("glute") || reg.contains("glute") || reg.contains("buttock") {
        if nm.contains("size") {
            s.glutes_d += val * 0.44;
            s.glutes_w += val * 0.22;
        } else if nm.contains("muscle") {
            s.glutes_d += val * 0.34;
            s.glutes_w += val * 0.18;
        } else {
            s.glutes_d += val * 0.36;
            s.glutes_w += val * 0.26;
        }
    } else if nm.contains("hip") {
        if nm.contains("muscle") {
            s.hips_w += val * 0.30;
            s.hips_d += val * 0.16;
        } else {
            s.hips_w += val * 0.40;
            s.hips_d += val * 0.14;
        }
    } else if nm.contains("waist") || nm.contains("oblique") || nm.contains("love handle") || reg.contains("hip") || reg.contains("waist") {
        if nm.contains("oblique") {
            s.waist_w += val * 0.26;
            s.waist_d += val * 0.18;
        } else {
            s.waist_w += val * 0.34;
            s.waist_d += val * 0.26;
        }
    } else if nm.contains("belly") || nm.contains("stomach") {
        s.belly_d += val * 0.46;
        s.belly_w += val * 0.24;
    } else if nm.contains("abs") || nm.contains("core") || reg.contains("belly") || reg.contains("torso") {
        s.belly_d += val * 0.22;
        s.belly_w += val * 0.24;
    } else if nm.contains("shoulder") || nm.contains("delt") {
        if nm.contains("width") {
            s.shoulders_w += val * 0.40;
            s.shoulders_r += val * 0.28;
        } else {
            s.shoulders_w += val * 0.26;
            s.shoulders_r += val * 0.36;
        }
    } else if nm.contains("back") || nm.contains("lat") || reg.contains("back") || reg.contains("shoulder") {
        if nm.contains("lat") || nm.contains("muscle") {
            s.back_w += val * 0.38;
            s.back_d += val * 0.20;
        } else {
            s.back_w += val * 0.28;
            s.back_d += val * 0.24;
        }
    } else if nm.contains("trap") {
        s.neck_r += val * 0.28;
        s.shoulders_w += val * 0.14;
        s.shoulders_r += val * 0.18;
    } else if nm.contains("neck") || reg.contains("neck") {
        s.neck_r += val * 0.34;
    } else if nm.contains("forearm") {
        s.forearm_r += val * if nm.contains("muscle") { 0.34 } else { 0.30 };
    } else if nm.contains("upper arm") || nm.contains("bicep") || reg.contains("arm") {
        s.upper_arm_r += val * if nm.contains("bicep") || nm.contains("muscle") { 0.38 } else { 0.34 };
    } else if nm.contains("calf") || nm.contains("calves") {
        s.calf_r += val * if nm.contains("muscle") { 0.34 } else { 0.30 };
    } else if nm.contains("thigh") || nm.contains("quad") || reg.contains("leg") {
        s.thigh_r += val * if nm.contains("quad") || nm.contains("muscle") { 0.34 } else { 0.30 };
    }
}

fn from_values(values: &[f32; COUNT]) -> Sculpt {
    let mut sculpt = Sculpt::default();
    for (i, value) in values.iter().enumerate() {
        let region = morphs::GROUPS[morphs::region_of(i)].0;
        accumulate(&mut sculpt, region, morphs::MORPHS[i].name, *value);
    }
    sculpt
}

#[derive(Clone, Copy)]
enum BoneScaleRule {
    Torso { w: f32, d: f32 },
    Limb { radial: f32, l_ped: [f32; 3] },
}

fn read_inv_bind_cols(array: u64, index: usize) -> Option<([f32; 3], [f32; 3], [f32; 3], [f32; 3])> {
    let at = (array as usize).checked_add(index * 64)?;
    // One 64-byte read instead of twelve small ones: this runs per bone and per value change.
    let mut raw = [0u8; 64];
    if !mem::bytes(at, &mut raw) {
        return None;
    }
    let f = |o: usize| f32::from_le_bytes([raw[o], raw[o + 1], raw[o + 2], raw[o + 3]]);
    let c0 = [f(0), f(4), f(8)];
    let c1 = [f(0x10), f(0x14), f(0x18)];
    let c2 = [f(0x20), f(0x24), f(0x28)];
    let c3 = [f(0x30), f(0x34), f(0x38)];
    if c0.iter().chain(&c1).chain(&c2).chain(&c3).all(|v| v.is_finite()) {
        Some((c0, c1, c2, c3))
    } else {
        None
    }
}

fn bind_pos_from_inv(c0: [f32; 3], c1: [f32; 3], c2: [f32; 3], c3: [f32; 3]) -> [f32; 3] {
    [
        -(c0[0] * c3[0] + c0[1] * c3[1] + c0[2] * c3[2]),
        -(c1[0] * c3[0] + c1[1] * c3[1] + c1[2] * c3[2]),
        -(c2[0] * c3[0] + c2[1] * c3[1] + c2[2] * c3[2]),
    ]
}

fn project_rule_to_bone_local(rule: BoneScaleRule, c0: [f32; 3], c1: [f32; 3], c2: [f32; 3]) -> [f32; 3] {
    let mut out = [1.0f32; 3];
    match rule {
        BoneScaleRule::Torso { w, d } => {
            for a in 0..3 {
                let x2 = c0[a] * c0[a];
                let y2 = c1[a] * c1[a];
                let z2 = c2[a] * c2[a];
                let sum = (x2 + y2 + z2).max(1e-4);
                out[a] = ((x2 * w + y2 * d + z2 * 1.0) / sum).clamp(0.76, 1.42);
            }
        }
        BoneScaleRule::Limb { radial, l_ped } => {
            let lx = c0[0] * l_ped[0] + c1[0] * l_ped[1] + c2[0] * l_ped[2];
            let ly = c0[1] * l_ped[0] + c1[1] * l_ped[1] + c2[1] * l_ped[2];
            let lz = c0[2] * l_ped[0] + c1[2] * l_ped[1] + c2[2] * l_ped[2];
            let norm2 = (lx * lx + ly * ly + lz * lz).max(1e-4);
            let loc = [lx, ly, lz];
            for a in 0..3 {
                let proj2 = (loc[a] * loc[a] / norm2).clamp(0.0, 1.0);
                out[a] = (radial + (1.0 - radial) * proj2).clamp(0.76, 1.40);
            }
        }
    }
    out
}

fn quat_rot(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let tx = 2.0 * (q[1] * v[2] - q[2] * v[1]);
    let ty = 2.0 * (q[2] * v[0] - q[0] * v[2]);
    let tz = 2.0 * (q[0] * v[1] - q[1] * v[0]);
    [
        v[0] + q[3] * tx + (q[1] * tz - q[2] * ty),
        v[1] + q[3] * ty + (q[2] * tx - q[0] * tz),
        v[2] + q[3] * tz + (q[0] * ty - q[1] * tx),
    ]
}

fn quat_rot_inv(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    quat_rot([-q[0], -q[1], -q[2], q[3]], v)
}

fn joaat_lower(name: &[u8]) -> u32 {
    let mut h = 0u32;
    for &b in name {
        h = h.wrapping_add(u32::from(b.to_ascii_lowercase()));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h = h.wrapping_add(h << 15);
    h
}

fn skeleton_of(ped: u64) -> Option<u64> {
    if ped <= 0x1_0000 {
        return None;
    }
    let base = crate::wears::base();
    if base == 0 {
        return None;
    }
    let id = mem::u32(ped as usize + PED_ENTITY_ID)?;
    type GetSlot = unsafe extern "system" fn(u32) -> u64;
    type GetAnim = unsafe extern "system" fn(u64) -> u64;
    // SAFETY: the game's own lookups, with the entity id read from the ped.
    let get_slot: GetSlot = unsafe { std::mem::transmute(base + GET_PED_EXPR_SLOT) };
    let slot = unsafe { get_slot(id) };
    if slot <= 0x1_0000 {
        return None;
    }
    let get_anim: GetAnim = unsafe { std::mem::transmute(base + GET_PED_ANIM_OWNER) };
    let anim = unsafe { get_anim(slot) };
    if anim <= 0x1_0000 {
        return None;
    }
    let wrap = mem::u64(anim as usize + 0x80).filter(|&p| p > 0x1_0000)?;
    mem::u64(wrap as usize + 0x40).filter(|&p| p > 0x1_0000)
}

/// Puts the sculpt for `values` on `ped`'s skeleton in `slot`; all zero clears it.
pub fn sync(slot: usize, ped: u64, values: &[f32; COUNT]) {
    if slot >= SLOTS {
        return;
    }
    let sculpt = from_values(values);
    if !sculpt.any() {
        clear_slot(slot);
        return;
    }
    let Some(skel) = skeleton_of(ped) else {
        // The skeleton is not ready yet; try again on the next tick.
        return;
    };
    sync_skeleton(slot, ped, skel, values);
}

fn sync_skeleton(slot: usize, ped: u64, skel: u64, values: &[f32; COUNT]) {
    if slot >= SLOTS || skel <= 0x1_0000 {
        return;
    }
    let sculpt = from_values(values);
    let base = crate::wears::base();
    if base == 0 {
        return;
    }
    let part0 = mem::u64(skel as usize + 0x18).filter(|&p| p > 0x1_0000);
    let part0_bones = mem::u32(skel as usize + 0x1d0).unwrap_or(0) as i32;
    let total_bones = mem::u32(skel as usize + 0x1d4).unwrap_or(part0_bones.max(0) as u32) as i32;
    if let Ok(cache) = CACHE.lock() {
        if ACTIVE[slot].load(Relaxed)
            && cache[slot].is_some_and(|c| {
                c.ped == ped
                    && c.skel == skel
                    && c.part0_bones == part0_bones
                    && c.total_bones == total_bones
                    && c.values == *values
            })
        {
            return;
        }
    }
    let inv_bind_p0 = part0.and_then(|p0| mem::u64(p0 as usize + 0x30)).filter(|&p| p > 0x1_0000);
    let inv_bind_sub = mem::u64(skel as usize + 0x1a0).unwrap_or(0);
    let parents_p0 = part0.and_then(|p0| mem::u64(p0 as usize + 0x40)).unwrap_or(0);
    let parents_sub = mem::u64(skel as usize + 0x198).unwrap_or(0);
    let valid_part0 = part0.is_some()
        && (16..=1024).contains(&part0_bones)
        && (16..=1536).contains(&total_bones)
        && inv_bind_p0.is_some();
    if !valid_part0 {
        crate::log(&format!(
            "sculpt: skeleton {skel:#x} of ped {ped:#x} has no usable body bones ({part0_bones} + {total_bones})"
        ));
        return;
    }
    let Some(inv_bind_p0) = inv_bind_p0 else { return };
    let p0_nb = part0_bones as usize;
    let nb = (total_bones as usize).max(p0_nb);

    let read_bone_inv_bind = |b_idx: usize| -> Option<([f32; 3], [f32; 3], [f32; 3], [f32; 3])> {
        if b_idx < p0_nb {
            read_inv_bind_cols(inv_bind_p0, b_idx)
        } else if inv_bind_sub > 0x1_0000 {
            read_inv_bind_cols(inv_bind_sub, b_idx - p0_nb)
        } else {
            None
        }
    };

    type BoneLookup = unsafe extern "system" fn(u64, u32, *mut i32) -> bool;
    // SAFETY: the game's own skeleton bone lookup.
    let lookup: BoneLookup = unsafe { std::mem::transmute(base + SKEL_BONE_ID_TO_IDX) };
    let find_bone = |name: &[u8]| -> Option<usize> {
        let mut out = -1i32;
        // SAFETY: as above, with a scratch output of ours.
        if unsafe { lookup(skel, joaat_lower(name), &mut out) } && out >= 0 && (out as usize) < nb {
            Some(out as usize)
        } else {
            None
        }
    };

    let excluded_roots: [Option<usize>; 7] = [
        find_bone(b"SKEL_Head"),
        find_bone(b"SKEL_L_Hand"),
        find_bone(b"SKEL_R_Hand"),
        find_bone(b"SKEL_L_Foot"),
        find_bone(b"SKEL_R_Foot"),
        find_bone(b"PH_L_Hand"),
        find_bone(b"PH_R_Hand"),
    ];
    let mut parents = vec![-1i16; nb];
    if parents_p0 > 0x1_0000 && p0_nb > 0 {
        let mut raw = vec![0u8; p0_nb * 2];
        if mem::bytes(parents_p0 as usize, &mut raw) {
            for i in 0..p0_nb {
                parents[i] = i16::from_le_bytes([raw[i * 2], raw[i * 2 + 1]]);
            }
        }
    }
    if parents_sub > 0x1_0000 && nb > p0_nb {
        let n = nb - p0_nb;
        let mut raw = vec![0u8; n * 2];
        if mem::bytes(parents_sub as usize, &mut raw) {
            for i in 0..n {
                parents[p0_nb + i] = i16::from_le_bytes([raw[i * 2], raw[i * 2 + 1]]);
            }
        }
    }
    let mut is_excluded = vec![false; nb];
    for root in excluded_roots.into_iter().flatten() {
        is_excluded[root] = true;
    }
    for i in 0..nb {
        let mut cur = i as i32;
        for _ in 0..32 {
            if cur < 0 || (cur as usize) >= nb {
                break;
            }
            if is_excluded[cur as usize] {
                is_excluded[i] = true;
                break;
            }
            let p = parents[cur as usize] as i32;
            if p == cur {
                break;
            }
            cur = p;
        }
    }

    let mut rules: Vec<Option<BoneScaleRule>> = vec![None; nb];
    let torso_specs: [(&[u8], f32, f32, f32, f32, f32, f32, f32); 10] = [
        (b"SKEL_Pelvis", 0.10, 0.02, 0.11, 0.02, 0.86, sculpt.glutes_w + sculpt.hips_w, sculpt.glutes_d + sculpt.hips_d),
        (b"SKEL_Spine_Root", 0.12, 0.03, 0.14, 0.03, 0.85, 0.65 * (sculpt.glutes_w + sculpt.hips_w) + 0.35 * sculpt.waist_w, 0.65 * (sculpt.glutes_d + sculpt.hips_d) + 0.35 * (sculpt.waist_d + sculpt.belly_d)),
        (b"SKEL_Spine0", 0.14, 0.03, 0.17, 0.03, 0.84, sculpt.waist_w + 0.65 * sculpt.belly_w + 0.30 * sculpt.hips_w, sculpt.waist_d + 0.85 * sculpt.belly_d + 0.25 * sculpt.glutes_d),
        (b"SKEL_Spine1", 0.15, 0.05, 0.18, 0.05, 0.84, 0.85 * sculpt.waist_w + sculpt.belly_w + 0.25 * sculpt.bust_w, 0.70 * sculpt.waist_d + sculpt.belly_d + 0.30 * sculpt.bust_d),
        (b"SKEL_Spine2", 0.14, 0.09, 0.16, 0.09, 0.85, 0.40 * sculpt.waist_w + 0.65 * sculpt.belly_w + 0.70 * sculpt.bust_w + 0.45 * sculpt.back_w, 0.65 * sculpt.belly_d + 0.75 * sculpt.bust_d + 0.45 * sculpt.back_d),
        (b"SKEL_Spine3", 0.12, 0.13, 0.13, 0.12, 0.85, sculpt.bust_w + 0.85 * sculpt.back_w + 0.45 * sculpt.shoulders_w, sculpt.bust_d + 0.75 * sculpt.back_d),
        (b"SKEL_Spine4", 0.10, 0.12, 0.11, 0.11, 0.86, 0.90 * sculpt.bust_w + sculpt.back_w + 0.80 * sculpt.shoulders_w, 0.95 * sculpt.bust_d + 0.85 * sculpt.back_d),
        (b"SKEL_Spine5", 0.09, 0.10, 0.09, 0.09, 0.88, 0.55 * sculpt.bust_w + 0.80 * sculpt.back_w + sculpt.shoulders_w, 0.55 * sculpt.bust_d + 0.75 * sculpt.back_d),
        (b"SKEL_Spine6", 0.07, 0.08, 0.08, 0.08, 0.90, 0.25 * sculpt.bust_w + 0.55 * sculpt.back_w + 0.85 * sculpt.shoulders_w + 0.30 * sculpt.neck_r, 0.25 * sculpt.bust_d + 0.55 * sculpt.back_d + 0.30 * sculpt.neck_r),
        (b"SKEL_Neck0", 0.05, 0.07, 0.06, 0.07, 0.90, sculpt.neck_r, sculpt.neck_r),
    ];
    let mut no_pos_shift = vec![false; nb];
    for (name, _fw, _mw, _fd, _md, min_s, sw, sd) in torso_specs {
        if let Some(b) = find_bone(name) {
            if !is_excluded[b] {
                let eff_min = (min_s - 0.08).max(0.76);
                let w = (1.0 + sw).clamp(eff_min, 1.40);
                let d = (1.0 + sd).clamp(eff_min, 1.40);
                rules[b] = Some(BoneScaleRule::Torso { w, d });
                no_pos_shift[b] = true;
            }
        }
    }
    if let Some(head) = find_bone(b"SKEL_Head") {
        no_pos_shift[head] = true;
    }

    let thigh_max = if sculpt.thigh_r.abs() > 0.01 { 1.32 } else { 1.09 };
    let calf_max = if sculpt.calf_r.abs() > 0.01 { 1.32 } else { 1.14 };
    // The slimming floor is lower than the ported values so negative morphs visibly move; the
    // ceiling stays, so limbs cannot become stick-thin.
    let limb_specs: [(&[u8], &[u8], f32, f32, f32, f32, bool, [f32; 3]); 10] = [
        (b"SKEL_L_Clavicle", b"SKEL_L_UpperArm", 0.07, 0.10, sculpt.shoulders_r, 0.84, false, [1.0, 0.0, 0.0]),
        (b"SKEL_R_Clavicle", b"SKEL_R_UpperArm", 0.07, 0.10, sculpt.shoulders_r, 0.84, false, [-1.0, 0.0, 0.0]),
        (b"SKEL_L_UpperArm", b"SKEL_L_Forearm", 0.10, 0.15, sculpt.upper_arm_r, 0.82, false, [1.0, 0.0, 0.0]),
        (b"SKEL_R_UpperArm", b"SKEL_R_Forearm", 0.10, 0.15, sculpt.upper_arm_r, 0.82, false, [-1.0, 0.0, 0.0]),
        (b"SKEL_L_Forearm", b"SKEL_L_Hand", 0.07, 0.10, sculpt.forearm_r, 0.84, false, [1.0, 0.0, 0.0]),
        (b"SKEL_R_Forearm", b"SKEL_R_Hand", 0.07, 0.10, sculpt.forearm_r, 0.84, false, [-1.0, 0.0, 0.0]),
        (b"SKEL_L_Thigh", b"SKEL_L_Calf", 0.05, 0.06, sculpt.thigh_r, 0.78, true, [0.0, 0.0, -1.0]),
        (b"SKEL_R_Thigh", b"SKEL_R_Calf", 0.05, 0.06, sculpt.thigh_r, 0.78, true, [0.0, 0.0, -1.0]),
        (b"SKEL_L_Calf", b"SKEL_L_Foot", 0.06, 0.08, sculpt.calf_r, 0.80, false, [0.0, 0.0, -1.0]),
        (b"SKEL_R_Calf", b"SKEL_R_Foot", 0.06, 0.08, sculpt.calf_r, 0.80, false, [0.0, 0.0, -1.0]),
    ];
    for (name, child_name, _fr, _mr, sr, min_r, lock_socket, fallback_dir) in limb_specs {
        if let Some(b) = find_bone(name) {
            if !is_excluded[b] {
                let mut l_ped = fallback_dir;
                if let (Some((c0, c1, c2, c3)), Some(child)) = (read_bone_inv_bind(b), find_bone(child_name)) {
                    if let Some((cc0, cc1, cc2, cc3)) = read_bone_inv_bind(child) {
                        let p0 = bind_pos_from_inv(c0, c1, c2, c3);
                        let p1 = bind_pos_from_inv(cc0, cc1, cc2, cc3);
                        let d = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
                        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                        if len > 0.02 {
                            l_ped = [d[0] / len, d[1] / len, d[2] / len];
                        }
                    }
                }
                let max_r = match name {
                    b"SKEL_L_Thigh" | b"SKEL_R_Thigh" => thigh_max,
                    b"SKEL_L_Calf" | b"SKEL_R_Calf" => calf_max,
                    b"SKEL_L_Clavicle" | b"SKEL_R_Clavicle" | b"SKEL_L_Forearm" | b"SKEL_R_Forearm" => 1.32,
                    _ => 1.38,
                };
                let radial = (1.0 + sr).clamp(min_r, max_r);
                rules[b] = Some(BoneScaleRule::Limb { radial, l_ped });
                if lock_socket {
                    no_pos_shift[b] = true;
                }
            }
        }
    }

    let base_rules = rules.clone();
    for b in 0..nb {
        if rules[b].is_some() || is_excluded[b] {
            continue;
        }
        let mut cur = parents[b] as i32;
        for _ in 0..12 {
            if cur < 0 || (cur as usize) >= nb {
                break;
            }
            let ci = cur as usize;
            if is_excluded[ci] {
                break;
            }
            if let Some(rule) = base_rules[ci] {
                rules[b] = Some(rule);
                break;
            }
            let next = parents[ci] as i32;
            if next == cur {
                break;
            }
            cur = next;
        }
    }

    let mut depth = vec![0u16; nb];
    let mut has_scaled_ancestor = vec![false; nb];
    for b in 0..nb {
        let mut cur = b as i32;
        let mut d = 0u16;
        let mut scaled = rules[b].is_some();
        for _ in 0..48 {
            let p = parents[cur as usize] as i32;
            if p < 0 || (p as usize) >= nb || p == cur {
                break;
            }
            d += 1;
            if rules[p as usize].is_some() {
                scaled = true;
            }
            cur = p;
        }
        depth[b] = d;
        has_scaled_ancestor[b] = scaled;
    }
    let mut order: Vec<usize> = (0..nb).filter(|&b| has_scaled_ancestor[b]).collect();
    order.sort_by_key(|&b| (depth[b], b));

    let mut bone_to_entry = vec![-1i16; nb];
    let mut entries: Vec<(u16, i16, [f32; 3])> = Vec::with_capacity(order.len().min(MAX_BODY_BONES));
    for b in order {
        if entries.len() >= MAX_BODY_BONES {
            break;
        }
        let scale = if let Some(rule) = rules[b] {
            if let Some((c0, c1, c2, _)) = read_bone_inv_bind(b) {
                project_rule_to_bone_local(rule, c0, c1, c2)
            } else {
                [1.0; 3]
            }
        } else {
            [1.0; 3]
        };
        let p = parents[b] as i32;
        let parent_entry = if !no_pos_shift[b] && p >= 0 && (p as usize) < nb {
            bone_to_entry[p as usize]
        } else {
            -1
        };
        bone_to_entry[b] = entries.len() as i16;
        entries.push((b as u16, parent_entry, scale));
    }
    if entries.is_empty() {
        crate::log(&format!("sculpt: no sculpt bones matched on ped {ped:#x}"));
        clear_slot(slot);
        return;
    }

    while SPIN.compare_exchange_weak(false, true, Acquire, Relaxed).is_err() {
        std::hint::spin_loop();
    }
    for (i, &(bone, parent, scale)) in entries.iter().enumerate() {
        BONE_IDX[slot][i].store(bone, Relaxed);
        PARENT_ENTRY[slot][i].store(parent, Relaxed);
        SX[slot][i].store(scale[0].to_bits(), Relaxed);
        SY[slot][i].store(scale[1].to_bits(), Relaxed);
        SZ[slot][i].store(scale[2].to_bits(), Relaxed);
    }
    // A different skeleton: the saved pointers of a persistent apply belong to the old one.
    if PERSIST_SKEL[slot].load(Relaxed) != 0 && PERSIST_SKEL[slot].load(Relaxed) != skel {
        PERSIST_APPLIED[slot].store(0, Relaxed);
        PERSIST_SKEL[slot].store(0, Relaxed);
        PERSIST_BUF[slot].store(0, Relaxed);
    }
    TARGET_PED[slot].store(ped, Release);
    TARGET_SKEL[slot].store(skel, Release);
    BONE_COUNT[slot].store(entries.len(), Release);
    ACTIVE[slot].store(true, Release);
    SPIN.store(false, Release);
    if let Ok(mut cache) = CACHE.lock() {
        cache[slot] = Some(Cached { ped, skel, part0_bones, total_bones, values: *values });
    }
    crate::log(&format!(
        "sculpt: {} bones on the skeleton {skel:#x} for ped {ped:#x} (slot {slot})",
        entries.len()
    ));
}

/// Removes one slot's render-time sculpt: its next uploads use the game's matrices untouched.
pub fn clear_slot(slot: usize) {
    // Keep the inactive path lock-free.
    if slot >= SLOTS || !ACTIVE[slot].load(Acquire) {
        return;
    }
    while SPIN.compare_exchange_weak(false, true, Acquire, Relaxed).is_err() {
        std::hint::spin_loop();
    }
    // If the slot still targets the skeleton a persistent apply left scaled, let it go now.
    let old = PERSIST_SKEL[slot].load(Relaxed);
    if old != 0 && old == TARGET_SKEL[slot].load(Relaxed) {
        // SAFETY: SPIN held; the slot's target skeleton is still alive.
        unsafe { undo_persistent(slot, old) };
    }
    PERSIST_APPLIED[slot].store(0, Relaxed);
    PERSIST_SKEL[slot].store(0, Relaxed);
    PERSIST_BUF[slot].store(0, Relaxed);
    ACTIVE[slot].store(false, Release);
    BONE_COUNT[slot].store(0, Release);
    TARGET_PED[slot].store(0, Release);
    TARGET_SKEL[slot].store(0, Release);
    SPIN.store(false, Release);
    if let Ok(mut cache) = CACHE.lock() {
        cache[slot] = None;
    }
}

/// Removes every render-time sculpt.
pub fn clear() {
    for slot in 0..SLOTS {
        clear_slot(slot);
    }
}

/// Restores the bones a slot's last persistent apply wrote, where the game has not replaced them
/// since with a new animation pose. Must be called with `SPIN` held and only while `skel` is a
/// live skeleton.
unsafe fn undo_persistent(slot: usize, skel: u64) {
    // SAFETY: the caller says `skel` is a live skeleton for this upload.
    let buf = unsafe { std::ptr::read_unaligned(skel as *const u64) };
    if PERSIST_SKEL[slot].load(Relaxed) != skel || PERSIST_BUF[slot].load(Relaxed) != buf {
        PERSIST_APPLIED[slot].store(0, Relaxed);
        return;
    }
    let n = PERSIST_APPLIED[slot].load(Relaxed).min(MAX_BODY_BONES);
    // SAFETY: the caller holds SPIN and the slot's own scratch; the pointers were saved from this
    // skeleton's palette on the last apply.
    let scratch = unsafe { &mut *std::ptr::addr_of_mut!(SCRATCH).cast::<Scratch>().add(slot) };
    let same = |a: f32, b: f32| (a - b).abs() <= 1e-4 * (1.0 + b.abs());
    for k in 0..n {
        let target = scratch.saved_ptr[k];
        if target == 0 {
            continue;
        }
        let pptr = (target + 0x10) as *mut f32;
        let sptr = (target + 0x20) as *mut f32;
        // Per field: the game may have replaced the pose's scale but not its position, or the
        // other way round. Restoring only what we still own keeps the next apply off a base that
        // already has our scale on it.
        for axis in 0..3 {
            if same(unsafe { *pptr.add(axis) }, scratch.written_pos[k][axis]) {
                // SAFETY: as above: the game has not touched this entry since we wrote it.
                unsafe { *pptr.add(axis) = scratch.saved_pos[k][axis] };
            }
            if same(unsafe { *sptr.add(axis) }, scratch.written_scale[k][axis]) {
                // SAFETY: as above.
                unsafe { *sptr.add(axis) = scratch.saved_scale[k][axis] };
            }
        }
    }
    PERSIST_APPLIED[slot].store(0, Relaxed);
}

/// Turns persistent first-person sculpting on or off. Switching it off restores everything it
/// left on the skeleton, so the body is the game's again.
pub fn set_persist(on: bool) {
    if PERSIST.swap(on, AcqRel) == on {
        return;
    }
    crate::log(&format!(
        "sculpt: persistent palette {} (so skinning after the upload sees the sculpt)",
        if on { "on" } else { "off" }
    ));
    if !on {
        while SPIN.compare_exchange_weak(false, true, Acquire, Relaxed).is_err() {
            std::hint::spin_loop();
        }
        for slot in 0..SLOTS {
            let skel = PERSIST_SKEL[slot].load(Relaxed);
            if skel != 0 {
                // SAFETY: SPIN held; the skeleton was the slot's target on the last apply.
                unsafe { undo_persistent(slot, skel) };
                PERSIST_SKEL[slot].store(0, Relaxed);
                PERSIST_BUF[slot].store(0, Relaxed);
            }
        }
        SPIN.store(false, Release);
    }
}

/// First person: re-applies the sculpted pose from the every-frame hook, before the frame's draws
/// and ray-traced structures are built, so a skinning pass that reads the live pose earlier than
/// the raster upload sees the sculpt. Called every frame while [`set_persist`] is on.
pub fn reapply_active() {
    if !PERSIST.load(Acquire) {
        return;
    }
    for slot in 0..SLOTS {
        if !ACTIVE[slot].load(Acquire) {
            continue;
        }
        let skel = TARGET_SKEL[slot].load(Acquire);
        if skel > 0x1_0000 {
            with_scaled_skeleton(skel, || {});
        }
    }
}

/// The live-pose array of a skeleton: `(obj_base, map_base, n_bones)`, laid out as in the write
/// below ([`with_scaled_skeleton`]).
fn live_pose_layout(skel: u64) -> Option<(u64, u64, i32)> {
    let buf = mem::u64(skel as usize)?;
    let n_bones = mem::u32(skel as usize + 0x1d4)? as i32;
    let n_slots = mem::u32(skel as usize + 0x1d8)? as i32;
    if buf <= 0x1_0000
        || buf >= 0x0000_7FFF_FFFF_FFFF
        || n_bones <= 0
        || n_bones > 4096
        || n_slots <= 0
        || n_slots > 4096
    {
        return None;
    }
    let obj = buf + (n_slots as u64 + 1) * 0x30;
    let map = buf + n_slots as u64 * 0x60 + 0x30;
    Some((obj, map, n_bones))
}

/// The live-pose rotation of `bone` in a skeleton laid out by [`live_pose_layout`].
fn live_bone_quat(obj: u64, map: u64, bone: usize, n_bones: i32) -> Option<[f32; 4]> {
    if bone >= n_bones as usize {
        return None;
    }
    let mut raw = [0u8; 2];
    if !mem::bytes((map + bone as u64 * 2) as usize, &mut raw) {
        return None;
    }
    let palette_slot = i16::from_le_bytes(raw);
    if palette_slot < 0 {
        return None;
    }
    let mut raw = [0u8; 16];
    if !mem::bytes((obj + palette_slot as u64 * 0x30) as usize, &mut raw) {
        return None;
    }
    let mut q = [0f32; 4];
    for (i, v) in q.iter_mut().enumerate() {
        *v = f32::from_le_bytes([raw[i * 4], raw[i * 4 + 1], raw[i * 4 + 2], raw[i * 4 + 3]]);
    }
    Some(q)
}

/// Whether two skeletons are in the same animation pose: same rig size and the live-pose rotations
/// of a sample of bones agree. In first person the game drives a second body for the reflection and
/// shadow from the same animation; this finds it even though it is not the ped's main skeleton.
fn same_pose(a: u64, b: u64) -> bool {
    let (Some((ao, am, an)), Some((bo, bm, bn))) = (live_pose_layout(a), live_pose_layout(b)) else {
        return false;
    };
    let n = an.min(bn) as usize;
    if n < 16 || (an - bn).abs() > 2 {
        return false;
    }
    let step = (n / 24).max(1);
    let mut checked = 0usize;
    let mut same = 0usize;
    let mut bone = 0usize;
    while bone < n && checked < 24 {
        if let (Some(qa), Some(qb)) = (
            live_bone_quat(ao, am, bone, an),
            live_bone_quat(bo, bm, bone, bn),
        ) {
            checked += 1;
            let mut dot = qa[0] * qb[0] + qa[1] * qb[1] + qa[2] * qb[2] + qa[3] * qb[3];
            if dot < 0.0 {
                dot = -dot;
            }
            if dot > 0.9995 {
                same += 1;
            }
        }
        bone += step;
    }
    checked >= 12 && same * 10 >= checked * 9
}

static ALIAS_SAID: AtomicUsize = AtomicUsize::new(0);
static ALIAS_SKELS: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];

fn note_alias(skel: u64, target: u64) {
    let n = ALIAS_SAID.load(Relaxed).min(ALIAS_SKELS.len());
    for said in ALIAS_SKELS.iter().take(n) {
        if said.load(Relaxed) == skel {
            return;
        }
    }
    let at = ALIAS_SAID.fetch_add(1, Relaxed);
    if at < ALIAS_SKELS.len() {
        ALIAS_SKELS[at].store(skel, Relaxed);
        crate::log(&format!(
            "sculpt: first-person reflection/shadow skeleton {skel:#x} follows the player's pose (target {target:#x}); sculpting it too"
        ));
    }
}

/// A second skeleton driven by the player's animation, while in first person.
fn alias_slot_for(skel: u64) -> Option<usize> {
    for slot in 0..SLOTS {
        if !ACTIVE[slot].load(Acquire) {
            continue;
        }
        let target = TARGET_SKEL[slot].load(Acquire);
        if target > 0x1_0000 && target != skel && same_pose(skel, target) {
            return Some(slot);
        }
    }
    None
}

fn with_scaled_skeleton<F: FnOnce()>(skel: u64, f: F) {
    if skel == 0 || IN_WRAP.with(|c| c.get()) {
        f();
        return;
    }
    let direct = (0..SLOTS).find(|&s| {
        ACTIVE[s].load(Acquire) && TARGET_SKEL[s].load(Acquire) == skel
    });
    let (slot, alias) = match direct {
        Some(s) => (s, false),
        None => match if PERSIST.load(Acquire) { alias_slot_for(skel) } else { None } {
            Some(s) => {
                note_alias(skel, TARGET_SKEL[s].load(Relaxed));
                (s, true)
            }
            None => {
                f();
                return;
            }
        },
    };
    IN_WRAP.with(|c| c.set(true));
    while SPIN.compare_exchange_weak(false, true, Acquire, Relaxed).is_err() {
        std::hint::spin_loop();
    }
    let count = BONE_COUNT[slot].load(Relaxed).min(MAX_BODY_BONES);
    let mut applied = 0usize;
    // The target can have changed while this upload waited for the lock. Check again under it.
    let still_matched = if alias {
        ACTIVE[slot].load(Relaxed) && TARGET_SKEL[slot].load(Relaxed) > 0x1_0000
    } else {
        ACTIVE[slot].load(Relaxed) && skel == TARGET_SKEL[slot].load(Relaxed)
    };
    // Only the player's own skeleton is left scaled between uploads; the found reflection/shadow
    // skeleton is scaled just around its own upload.
    let persist = PERSIST.load(Acquire) && !alias;
    if still_matched && !alias {
        // SAFETY: SPIN is held and `skel` is this upload's live skeleton. A no-op unless a
        // persistent first-person apply left values on it.
        unsafe { undo_persistent(slot, skel) };
    }
    if still_matched && count > 0 && skel > 0x1_0000 && skel < 0x0000_7FFF_FFFF_FFFF {
        // SAFETY: the skin matrix object and the skeleton were produced by the game for this
        // upload; they are read and written only while the spin lock is held. All reads past the
        // header are bounded by the counts checked below.
        unsafe {
            let scratch = &mut *std::ptr::addr_of_mut!(SCRATCH).cast::<Scratch>().add(slot);
            let buf = std::ptr::read_unaligned(skel as *const u64) as usize;
            let n_bones = std::ptr::read_unaligned((skel + 0x1d4) as *const i32);
            let n_slots = std::ptr::read_unaligned((skel + 0x1d8) as *const i32);
            if buf > 0x1_0000
                && buf < 0x0000_7FFF_FFFF_FFFF
                && n_bones > 0
                && n_bones <= 4096
                && n_slots > 0
                && n_slots <= 4096
            {
                let obj_base = buf + (n_slots as usize + 1) * 0x30;
                let map_base = buf + (n_slots as usize) * 0x60 + 0x30;
                let mut slot_seen = [0u64; 64];
                for i in 0..count {
                    scratch.valid[i] = false;
                    let bone = BONE_IDX[slot][i].load(Relaxed) as usize;
                    if bone >= n_bones as usize {
                        continue;
                    }
                    let skin_slot = std::ptr::read_unaligned((map_base + bone * 2) as *const i16);
                    if skin_slot < 0 || (skin_slot as i32) >= n_slots {
                        continue;
                    }
                    let su = skin_slot as usize;
                    let target = obj_base + su * 0x30;
                    let qptr = target as *const f32;
                    let pptr = (target + 0x10) as *mut f32;
                    let sptr = (target + 0x20) as *mut f32;

                    let mut q = [*qptr, *qptr.add(1), *qptr.add(2), *qptr.add(3)];
                    let qlen2 = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
                    if !qlen2.is_finite() || qlen2 < 1e-6 {
                        q = [0.0, 0.0, 0.0, 1.0];
                    } else if (qlen2 - 1.0).abs() > 0.02 {
                        let inv = qlen2.sqrt().recip();
                        q = [q[0] * inv, q[1] * inv, q[2] * inv, q[3] * inv];
                    }
                    let pos0 = [*pptr, *pptr.add(1), *pptr.add(2)];
                    let sc0 = [*sptr, *sptr.add(1), *sptr.add(2)];
                    let mul = [
                        f32::from_bits(SX[slot][i].load(Relaxed)),
                        f32::from_bits(SY[slot][i].load(Relaxed)),
                        f32::from_bits(SZ[slot][i].load(Relaxed)),
                    ];
                    scratch.orig_q[i] = q;
                    scratch.orig_pos[i] = pos0;
                    scratch.mul[i] = mul;

                    let mut pos_new = pos0;
                    let parent = PARENT_ENTRY[slot][i].load(Relaxed);
                    if parent >= 0 && (parent as usize) < i && scratch.valid[parent as usize] {
                        let pi = parent as usize;
                        let v = [
                            pos0[0] - scratch.orig_pos[pi][0],
                            pos0[1] - scratch.orig_pos[pi][1],
                            pos0[2] - scratch.orig_pos[pi][2],
                        ];
                        let pm = scratch.mul[pi];
                        let parent_scaled = (pm[0] - 1.0).abs() > 0.002
                            || (pm[1] - 1.0).abs() > 0.002
                            || (pm[2] - 1.0).abs() > 0.002;
                        let out = if parent_scaled {
                            let local = quat_rot_inv(scratch.orig_q[pi], v);
                            quat_rot(scratch.orig_q[pi], [local[0] * pm[0], local[1] * pm[1], local[2] * pm[2]])
                        } else {
                            v
                        };
                        pos_new = [
                            scratch.new_pos[pi][0] + out[0],
                            scratch.new_pos[pi][1] + out[1],
                            scratch.new_pos[pi][2] + out[2],
                        ];
                    }
                    scratch.new_pos[i] = pos_new;
                    scratch.valid[i] = true;

                    let word = su >> 6;
                    let bit = 1u64 << (su & 63);
                    if word < slot_seen.len() && (slot_seen[word] & bit) == 0 {
                        let sc_new = [sc0[0] * mul[0], sc0[1] * mul[1], sc0[2] * mul[2]];
                        let changed = (pos_new[0] - pos0[0]).abs() > 1e-5
                            || (pos_new[1] - pos0[1]).abs() > 1e-5
                            || (pos_new[2] - pos0[2]).abs() > 1e-5
                            || (sc_new[0] - sc0[0]).abs() > 1e-5
                            || (sc_new[1] - sc0[1]).abs() > 1e-5
                            || (sc_new[2] - sc0[2]).abs() > 1e-5;
                        if changed && applied < MAX_BODY_BONES {
                            slot_seen[word] |= bit;
                            scratch.saved_ptr[applied] = target;
                            scratch.saved_pos[applied] = pos0;
                            scratch.saved_scale[applied] = sc0;
                            scratch.written_pos[applied] = pos_new;
                            scratch.written_scale[applied] = sc_new;
                            applied += 1;
                            *pptr = pos_new[0];
                            *pptr.add(1) = pos_new[1];
                            *pptr.add(2) = pos_new[2];
                            *sptr = sc_new[0];
                            *sptr.add(1) = sc_new[1];
                            *sptr.add(2) = sc_new[2];
                        }
                    }
                }
            }
        }
    }
    f();
    if persist && still_matched {
        // First person: leave the sculpted values in place for the skinning that runs after the
        // upload (the reflected body). `undo_persistent` puts them back before the next apply.
        PERSIST_APPLIED[slot].store(applied, Release);
        PERSIST_SKEL[slot].store(if applied > 0 { skel } else { 0 }, Release);
        let buf = unsafe { std::ptr::read_unaligned(skel as *const u64) };
        PERSIST_BUF[slot].store(if applied > 0 { buf } else { 0 }, Release);
    } else {
        // SAFETY: putting back exactly the values saved above, while the spin lock is still held.
        unsafe {
            let scratch = &*std::ptr::addr_of!(SCRATCH).cast::<Scratch>().add(slot);
            for k in 0..applied {
                let target = scratch.saved_ptr[k];
                let pptr = (target + 0x10) as *mut f32;
                let sptr = (target + 0x20) as *mut f32;
                *pptr = scratch.saved_pos[k][0];
                *pptr.add(1) = scratch.saved_pos[k][1];
                *pptr.add(2) = scratch.saved_pos[k][2];
                *sptr = scratch.saved_scale[k][0];
                *sptr.add(1) = scratch.saved_scale[k][1];
                *sptr.add(2) = scratch.saved_scale[k][2];
            }
        }
        if !alias {
            PERSIST_APPLIED[slot].store(0, Relaxed);
            PERSIST_SKEL[slot].store(0, Relaxed);
            PERSIST_BUF[slot].store(0, Relaxed);
        }
    }
    SPIN.store(false, Release);
    IN_WRAP.with(|c| c.set(false));
}

// The four skin-matrix upload paths. Each calls the game's own routine, with the body matrices
// scaled around it, and the original values restored straight afterwards.

unsafe extern "system" fn skin_wrapper(job: *mut u8) {
    let orig = ORIG_SKIN.load(Acquire) as usize;
    if orig == 0 {
        return;
    }
    // SAFETY: the game's routine this call was made for.
    let orig: unsafe extern "system" fn(*mut u8) = unsafe { std::mem::transmute(orig) };
    let at = job as usize;
    if at <= 0x1_0000 || at >= 0x0000_7FFF_FFFF_FFFF {
        unsafe { orig(job) };
        return;
    }
    // SAFETY: the job begins with the skeleton pointer, as the game's own job does.
    let skel = unsafe { std::ptr::read_unaligned(job as *const u64) };
    with_scaled_skeleton(skel, || unsafe { orig(job) });
}

unsafe extern "system" fn lod_wrapper(skel: u64, out: u64, count: u32, remap: u64) {
    let orig = ORIG_LOD.load(Acquire) as usize;
    if orig == 0 {
        return;
    }
    // SAFETY: the game's routine this call was made for.
    let orig: unsafe extern "system" fn(u64, u64, u32, u64) = unsafe { std::mem::transmute(orig) };
    with_scaled_skeleton(skel, || unsafe { orig(skel, out, count, remap) });
}

unsafe extern "system" fn mp_wrapper(out: u64, skel: u64, remap: u64, count: u32, dq: u8) {
    let orig = ORIG_MP.load(Acquire) as usize;
    if orig == 0 {
        return;
    }
    // SAFETY: the game's routine this call was made for.
    let orig: unsafe extern "system" fn(u64, u64, u64, u32, u8) = unsafe { std::mem::transmute(orig) };
    with_scaled_skeleton(skel, || unsafe { orig(out, skel, remap, count, dq) });
}

unsafe extern "system" fn ped_wrapper(draw: u64, ped: u64, mode: u32, frame: u32, flag: u8) {
    let orig = ORIG_PED.load(Acquire) as usize;
    if orig == 0 {
        return;
    }
    // SAFETY: the game's routine this call was made for.
    let orig: unsafe extern "system" fn(u64, u64, u32, u32, u8) = unsafe { std::mem::transmute(orig) };
    let skel = if ped != 0 {
        (0..SLOTS)
            .find(|&s| {
                ACTIVE[s].load(Acquire) && TARGET_PED[s].load(Acquire) == ped
            })
            .map(|s| TARGET_SKEL[s].load(Acquire))
            .unwrap_or(0)
    } else {
        0
    };
    if skel != 0 {
        with_scaled_skeleton(skel, || unsafe {
            orig(draw, ped, mode, frame, flag)
        });
    } else {
        unsafe { orig(draw, ped, mode, frame, flag) };
    }
}

fn hook_one(
    site: usize,
    target: usize,
    wrapper: usize,
    orig: &AtomicU64,
    what: &'static str,
    placed: &mut usize,
    failed: &mut Vec<String>,
) {
    match hook::tail_call_chain(site, wrapper, what) {
        Ok((patch, actual)) => {
            if actual != target {
                crate::log(&format!(
                    "{what}: chaining in front of the existing call target {actual:#x} (expected {target:#x})"
                ));
            }
            orig.store(actual as u64, Release);
            match hook::write_live(&[patch]) {
                Ok(()) => *placed += 1,
                Err(e) => {
                    orig.store(0, Release);
                    failed.push(format!("{what}: {e}"));
                }
            }
        }
        Err(e) => failed.push(e),
    }
}

/// Places the skin-matrix hooks, best effort: without them only the visible sculpt is missing.
pub fn install(base: usize) -> String {
    let mut placed = 0usize;
    let mut failed = Vec::new();
    let total = 1 + SKIN_MTX_LOD_SITES.len() + SKIN_MTX_MP_SITES.len() + 1;
    hook_one(
        base + SKIN_MTX_SITE,
        base + SKIN_MTX_TARGET,
        skin_wrapper as *const () as usize,
        &ORIG_SKIN,
        "skin matrices",
        &mut placed,
        &mut failed,
    );
    for &site in &SKIN_MTX_LOD_SITES {
        hook_one(
            base + site,
            base + SKIN_MTX_LOD_TARGET,
            lod_wrapper as *const () as usize,
            &ORIG_LOD,
            "skin matrices (LOD)",
            &mut placed,
            &mut failed,
        );
    }
    for &site in &SKIN_MTX_MP_SITES {
        hook_one(
            base + site,
            base + SKIN_MTX_MP_TARGET,
            mp_wrapper as *const () as usize,
            &ORIG_MP,
            "skin matrices (MetaPed)",
            &mut placed,
            &mut failed,
        );
    }
    hook_one(
        base + SKIN_MTX_PED_SITE,
        base + SKIN_MTX_PED_TARGET,
        ped_wrapper as *const () as usize,
        &ORIG_PED,
        "skin matrices (ped)",
        &mut placed,
        &mut failed,
    );
    if failed.is_empty() {
        format!("morph skeleton hooks placed ({placed} of {total})")
    } else {
        format!(
            "morph skeleton hooks placed {placed} of {total}; not placed: {}",
            failed.join("; ")
        )
    }
}
