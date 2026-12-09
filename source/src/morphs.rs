//! The 27 body-morph expressions, per lead and character: kept in `protagonist-swap.ini` and
//! written to the lead's ped when it is dressed or the values change.
//!
//! An expression is a key (namespace in the upper 32 bits, morph hash in the lower) written with
//! `SetPedMetaPedExpression`. `ApplyPedMetaPedExpressions` rebinds the graph and can restore the
//! model defaults, so the value is written again after it.
//!
//! Both leads are written, whether or not the game controls them, so each keeps its shape through
//! a switch. Nothing is written until a value is set.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};

use crate::settings;

/// One of the 27 native body morph expressions.
pub struct Morph {
    pub name: &'static str,
    pub hash: u32,
    pub min: f32,
    pub max: f32,
}

pub const COUNT: usize = 27;

/// Grouped for the menu: (name, first morph, how many). The order of `MORPHS` follows this.
pub const GROUPS: [(&str, usize, usize); 8] = [
    ("Bust / Chest", 0, 4),
    ("Glutes / Buttocks", 4, 3),
    ("Hips & Waist", 7, 4),
    ("Belly & Torso", 11, 2),
    ("Back & Shoulders", 13, 4),
    ("Neck", 17, 2),
    ("Arms", 19, 4),
    ("Legs", 23, 4),
];

/// The 27 values in file order. Names, hashes and ranges follow Menyoo DX12's names.json (MIT);
/// do not reorder, only append.
#[rustfmt::skip]
pub const MORPHS: [Morph; COUNT] = [
    Morph { name: "Breasts Size",           hash: 0x70b0_d600, min: -1.0, max: 1.5 },
    Morph { name: "Cleavage",              hash: 0x046f_c973, min: -1.0, max: 1.5 },
    Morph { name: "Chest Weight",          hash: 0x4c36_e931, min: -1.0, max: 1.5 },
    Morph { name: "Chest / Pecs Muscle",   hash: 0xacc9_e540, min: -0.5, max: 1.5 },

    Morph { name: "Buttocks Size",         hash: 0x6771_d74b, min: -1.0, max: 1.5 },
    Morph { name: "Buttocks Weight",       hash: 0x7d60_5fdc, min: -1.0, max: 1.5 },
    Morph { name: "Buttocks Muscle",       hash: 0x1342_f586, min: -0.5, max: 1.5 },

    Morph { name: "Hips Width",            hash: 0x15d0_a4a8, min: -1.0, max: 1.5 },
    Morph { name: "Hips Muscle",           hash: 0x2bae_83f2, min: -0.5, max: 1.5 },
    Morph { name: "Waist / Love Handles",  hash: 0xde96_eab6, min: -1.0, max: 1.5 },
    Morph { name: "Waist / Obliques",      hash: 0x020f_bae0, min: -0.5, max: 1.5 },

    Morph { name: "Belly / Stomach Size",  hash: 0x3ce4_43f0, min: -1.0, max: 1.5 },
    Morph { name: "Abs / Core Muscle",     hash: 0x9e38_a73e, min: -0.5, max: 1.5 },

    Morph { name: "Back Weight",           hash: 0x8d9f_6acf, min: -1.0, max: 1.5 },
    Morph { name: "Back / Lats Muscle",    hash: 0x9ce1_3ca4, min: -0.5, max: 1.5 },
    Morph { name: "Shoulders Width",       hash: 0x4fa3_7eea, min: -1.0, max: 1.5 },
    Morph { name: "Shoulders / Delts",     hash: 0xf499_2b1f, min: -0.5, max: 1.5 },

    Morph { name: "Neck Thickness",        hash: 0x9ced_fc34, min: -1.0, max: 1.5 },
    Morph { name: "Neck / Traps Muscle",   hash: 0xaf12_3d68, min: -0.5, max: 1.5 },

    Morph { name: "Upper Arms Weight",     hash: 0x488a_afc9, min: -1.0, max: 1.5 },
    Morph { name: "Upper Arms / Biceps",   hash: 0x7f76_781d, min: -0.5, max: 1.5 },
    Morph { name: "Forearms Weight",       hash: 0xd58e_f471, min: -1.0, max: 1.5 },
    Morph { name: "Forearms Muscle",       hash: 0x10e5_dba7, min: -0.5, max: 1.5 },

    Morph { name: "Thighs Weight",         hash: 0x8ab1_6cde, min: -1.0, max: 1.5 },
    Morph { name: "Thighs / Quads Muscle", hash: 0x5e04_6bf7, min: -0.5, max: 1.5 },
    Morph { name: "Calves Weight",         hash: 0x04c1_466f, min: -1.0, max: 1.5 },
    Morph { name: "Calves Muscle",         hash: 0x38e8_3680, min: -0.5, max: 1.5 },
];

/// The morph's own range, rounded to the menu's hundredth.
pub fn clamp(index: usize, value: f32) -> f32 {
    let (min, max) = MORPHS.get(index).map_or((-1.0, 1.5), |m| (m.min, m.max));
    (value.clamp(min, max) * 100.0).round() / 100.0
}

/// The group a morph belongs to.
pub fn region_of(index: usize) -> usize {
    GROUPS.iter().position(|&(_, first, count)| index >= first && index < first + count).unwrap_or(0)
}

// RVAs for this game build.
/// Where the game's expression namespace starts: the prefix in the upper 32 bits.
const NS_PREFIX: u64 = 0x8332_88fb;
/// `SetPedMetaPedExpression(CPed*, u64 key, f32 value)`.
const SET_EXPR: usize = 0x27ab_8d0;
/// `ApplyPedMetaPedExpressions(CPed*)`.
const APPLY_EXPRS: usize = 0x27ab_9e0;
/// `GetPedMetaPedData(u32 entity id)`: non-zero for a human MetaPed.
const CHECK_METAPED: usize = 0x0fe8_3b0;
/// The ped's entity id, which the MetaPed lookup takes.
const PED_ENTITY_ID: usize = 0x9c;
/// The byte whose bit 0 marks the expression graph dirty before a rebind.
const PED_EXPR_FLAGS: usize = 0x32;

/// The most peds of one lead's model to sculpt at once.
const MAX_PEDS: usize = crate::sculpt::MAX_PEDS_PER_LEAD;
const _: () = assert!(settings::LEADS * MAX_PEDS <= crate::sculpt::SLOTS);
/// A ped the dress hook saw, and the entity id that tells it from a later ped at the same address.
#[derive(Clone, Copy)]
struct NotedPed {
    ped: u64,
    entity: u32,
}
/// Peds of each lead's model seen this session. The sculpt goes on all of them, so the other
/// protagonist keeps its shape too.
static PEDS: [Mutex<Vec<NotedPed>>; settings::LEADS] =
    [const { Mutex::new(Vec::new()) }; settings::LEADS];
/// The values last applied for each lead.
static LAST_VALUES: Mutex<[[f32; COUNT]; settings::LEADS]> =
    Mutex::new([[f32::NAN; COUNT]; settings::LEADS]);
/// What this mod last wrote to each ped, so a value set back to 0.00 can be cleared without
/// touching expressions the mod never set.
#[derive(Clone, Copy)]
struct Applied {
    ped: u64,
    entity: u32,
    values: [f32; COUNT],
}
static APPLIED_ON_PED: Mutex<Vec<Applied>> = Mutex::new(Vec::new());
static LAST_PED: [AtomicU64; settings::LEADS] = [AtomicU64::new(0), AtomicU64::new(0)];
static ACTIVE: [AtomicBool; settings::LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
static DIRTY: [AtomicBool; settings::LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
static APPLIES: AtomicUsize = AtomicUsize::new(0);
/// Frames seen, so that a ped dressed every frame is not rebound on every one of them.
static FRAME: AtomicU64 = AtomicU64::new(0);

/// The dress hook saw a ped of this lead: apply the character's values on the next tick.
pub fn note_ped(lead: usize, ped: u64) {
    if lead >= settings::LEADS || ped <= 0x1_0000 || !crate::wears::is_ped_of(lead, ped) {
        return;
    }
    let Some(entity) = crate::mem::u32(ped as usize + PED_ENTITY_ID) else {
        return;
    };
    DIRTY[lead].store(true, Relaxed);
    if let Ok(mut peds) = PEDS[lead].lock() {
        if let Some(slot) = peds.iter_mut().find(|p| p.entity == entity) {
            slot.ped = ped;
        } else {
            if peds.len() >= MAX_PEDS {
                peds.remove(0);
            }
            peds.push(NotedPed { ped, entity });
        }
    }
}

/// A session starts: the ped is new, so the values are applied again.
pub fn session_reset() {
    for lead in 0..settings::LEADS {
        LAST_PED[lead].store(0, Relaxed);
        ACTIVE[lead].store(false, Relaxed);
        DIRTY[lead].store(true, Relaxed);
        if let Ok(mut peds) = PEDS[lead].lock() {
            peds.clear();
        }
    }
    if let Ok(mut last) = LAST_VALUES.lock() {
        *last = [[f32::NAN; COUNT]; settings::LEADS];
    }
    if let Ok(mut applied) = APPLIED_ON_PED.lock() {
        applied.clear();
    }
    crate::sculpt::clear();
}

/// Every frame: apply the values when the character, a value, the ped or the session changed.
pub fn tick() {
    if crate::wears::base() == 0 {
        return;
    }
    let frame = FRAME.fetch_add(1, Relaxed) + 1;
    if frame % 10 == 0 {
        crate::sculpt::note_view_mode();
    }
    // First person: put the sculpted pose back as early as this hook runs.
    crate::sculpt::reapply_active();
    for lead in 0..settings::LEADS {
        let mut values = settings::morphs(lead);
        if settings::restore() {
            values = [0.0; COUNT];
        }
        let any = values.iter().any(|v| v.abs() >= 0.005);
        // Both leads are sculpted, including the one the game is not controlling.
        let local = crate::wears::ped_of_lead(lead);
        let peds = live_peds(lead, local);
        let Some(&first) = peds.first() else {
            // No ped of this lead yet: drop its sculpt.
            clear_sculpt(lead);
            if LAST_PED[lead].load(Relaxed) != 0 {
                LAST_PED[lead].store(0, Relaxed);
                DIRTY[lead].store(true, Relaxed);
            }
            continue;
        };
        // The controlled ped, else the most recently noted one, gets the native expressions.
        let ped = local.unwrap_or_else(|| peds.last().unwrap_or(&first).ped);
        let target_changed = LAST_PED[lead].load(Relaxed) != ped;
        let dirty = DIRTY[lead].load(Relaxed);
        let changed = {
            let Ok(mut last) = LAST_VALUES.lock() else { continue };
            if last[lead] != values {
                last[lead] = values;
                true
            } else {
                false
            }
        };
        let was_active = ACTIVE[lead].load(Relaxed);
        if !any && !was_active {
            if dirty {
                DIRTY[lead].store(false, Relaxed);
            }
            LAST_PED[lead].store(ped, Relaxed);
            sync_sculpt(lead, &peds, &values);
            continue;
        }
        // Apply at once for a changed value, ped or character; a repeated dress waits for one
        // frame in six so a busy dress loop cannot rebind every frame.
        let urgent = changed || target_changed || (any && !was_active);
        if !urgent && (!dirty || frame % 6 != 0) {
            // A load or model change can rebuild the skeleton; re-attach the sculpt now and then.
            if frame % 30 == 0 {
                sync_sculpt(lead, &peds, &values);
            }
            continue;
        }
        if dirty {
            DIRTY[lead].store(false, Relaxed);
        }
        if !apply_to(ped, &values) {
            // Not a MetaPed yet: try again later.
            DIRTY[lead].store(true, Relaxed);
            continue;
        }
        // Sculpt every ped of the lead's model, like the swapped look itself.
        sync_sculpt(lead, &peds, &values);
        ACTIVE[lead].store(any, Relaxed);
        LAST_PED[lead].store(ped, Relaxed);
        let n = APPLIES.fetch_add(1, Relaxed) + 1;
        if n <= 500 {
            crate::log(&format!(
                "morphs: {}'s values applied to ped {ped:#x} ({}, {} set)",
                ["Lucia", "Jason"][lead],
                settings::character(lead).name,
                values.iter().filter(|v| v.abs() >= 0.005).count()
            ));
        }
    }
}

/// The peds of this lead's model that are alive now: the controlled one and the ones the dress
/// hook noted. The entity id keeps a ped apart from a later one at the same address.
fn live_peds(lead: usize, local: Option<u64>) -> Vec<NotedPed> {
    let mut out = Vec::with_capacity(MAX_PEDS);
    let mut controlled = None;
    if let Some(ped) = local {
        if let Some(entity) = crate::mem::u32(ped as usize + PED_ENTITY_ID) {
            out.push(NotedPed { ped, entity });
            controlled = Some(NotedPed { ped, entity });
        }
    }
    if let Ok(mut peds) = PEDS[lead].lock() {
        // Keep the controlled ped, so it is still known after a switch.
        if let Some(p) = controlled {
            if let Some(slot) = peds.iter_mut().find(|e| e.entity == p.entity) {
                slot.ped = p.ped;
            } else {
                if peds.len() >= MAX_PEDS {
                    peds.remove(0);
                }
                peds.push(p);
            }
        }
        peds.retain(|p| {
            p.ped > 0x1_0000
                && crate::wears::is_ped_of(lead, p.ped)
                && crate::mem::u32(p.ped as usize + PED_ENTITY_ID) == Some(p.entity)
        });
        for &p in peds.iter() {
            if out.len() >= MAX_PEDS {
                break;
            }
            if controlled.is_some_and(|c| c.ped == p.ped) {
                continue;
            }
            out.push(p);
        }
    }
    out
}

/// Puts the values on every ped of this lead's slots. Slots no ped uses are cleared.
fn sync_sculpt(lead: usize, peds: &[NotedPed], values: &[f32; COUNT]) {
    let base_slot = lead * crate::sculpt::MAX_PEDS_PER_LEAD;
    for (i, p) in peds.iter().take(crate::sculpt::MAX_PEDS_PER_LEAD).enumerate() {
        let slot = base_slot + i;
        if settings::sculpt() {
            crate::sculpt::sync(slot, p.ped, values);
        } else {
            crate::sculpt::clear_slot(slot);
        }
    }
    for i in peds.len().min(crate::sculpt::MAX_PEDS_PER_LEAD)..crate::sculpt::MAX_PEDS_PER_LEAD {
        crate::sculpt::clear_slot(base_slot + i);
    }
}

/// Clears every sculpt slot of one lead.
fn clear_sculpt(lead: usize) {
    let base_slot = lead * crate::sculpt::MAX_PEDS_PER_LEAD;
    for i in 0..crate::sculpt::MAX_PEDS_PER_LEAD {
        crate::sculpt::clear_slot(base_slot + i);
    }
}

/// Puts the 27 values on `ped` with the game's own sequence: write, rebind, write again.
fn apply_to(ped: u64, values: &[f32; COUNT]) -> bool {
    let base = crate::wears::base();
    if base == 0 || !has_metaped(ped) {
        return false;
    }
    let Some(entity) = crate::mem::u32(ped as usize + PED_ENTITY_ID) else {
        return false;
    };
    // Only values this mod had set are cleared when they go back to 0.00; unset expressions are
    // left to the game.
    let previous = {
        let Ok(mut applied) = APPLIED_ON_PED.lock() else {
            return false;
        };
        let at = applied.iter().position(|a| a.ped == ped && a.entity == entity);
        let previous = at.map_or([0.0; COUNT], |i| applied[i].values);
        if let Some(i) = at {
            applied[i].values = *values;
        } else {
            if applied.len() >= 16 {
                applied.remove(0);
            }
            applied.push(Applied { ped, entity, values: *values });
        }
        previous
    };
    type SetExpr = unsafe extern "system" fn(u64, u64, f32);
    type Apply = unsafe extern "system" fn(u64);
    // SAFETY: the game's routines this build has; the ped is one of a lead's, just read from the
    // game's own ped record, and this runs on the game's thread.
    let set: SetExpr = unsafe { std::mem::transmute(base + SET_EXPR) };
    let apply: Apply = unsafe { std::mem::transmute(base + APPLY_EXPRS) };
    // The game's own caller marks the graph dirty before the rebind; do the same.
    if let Some(flags) = crate::mem::u8(ped as usize + PED_EXPR_FLAGS) {
        let _ = crate::mem::write_u8(ped as usize + PED_EXPR_FLAGS, flags | 1);
    }
    let ns = NS_PREFIX << 32;
    let write = |set: &SetExpr| {
        for (i, morph) in MORPHS.iter().enumerate() {
            let value = values[i];
            if value.abs() >= 0.005 {
                // SAFETY: a morph value on the ped the game just dressed.
                unsafe { set(ped, ns | u64::from(morph.hash), value) };
            } else if previous[i].abs() >= 0.005 {
                // Ours before, 0.00 now: take it off again.
                // SAFETY: as above.
                unsafe { set(ped, ns | u64::from(morph.hash), 0.0) };
            }
        }
    };
    write(&set);
    // SAFETY: as above, on the game's own thread.
    unsafe { apply(ped) };
    write(&set);
    true
}

/// Whether `ped` has a live human MetaPed component (animals and some special peds do not).
fn has_metaped(ped: u64) -> bool {
    if ped <= 0x1_0000 {
        return false;
    }
    let Some(id) = crate::mem::u32(ped as usize + PED_ENTITY_ID) else {
        return false;
    };
    let base = crate::wears::base();
    if base == 0 {
        return false;
    }
    type Check = unsafe extern "system" fn(u32) -> u64;
    // SAFETY: the game's own MetaPed lookup, with the entity id read from the ped.
    let check: Check = unsafe { std::mem::transmute(base + CHECK_METAPED) };
    unsafe { check(id) > 0x1_0000 }
}
