//! Reads of the game's memory that fail instead of faulting (as in the Vicky mod's playermodel.rs).

use std::ffi::c_void;

use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows_sys::Win32::System::Memory::{
    MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD,
    PAGE_NOACCESS, PAGE_READWRITE, PAGE_WRITECOPY, VirtualQuery,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

pub fn bytes(address: usize, out: &mut [u8]) -> bool {
    if address < 0x1_0000 {
        return false;
    }
    let mut read = 0;
    // SAFETY: our own process and a buffer of ours of that size; an unreadable address makes
    // the call fail.
    let ok = unsafe {
        ReadProcessMemory(GetCurrentProcess(), address as *const c_void, out.as_mut_ptr().cast(), out.len(), &mut read)
    };
    ok != 0 && read == out.len()
}

pub fn u8(address: usize) -> Option<u8> {
    let mut b = [0; 1];
    bytes(address, &mut b).then(|| b[0])
}

pub fn u32(address: usize) -> Option<u32> {
    let mut b = [0; 4];
    bytes(address, &mut b).then(|| u32::from_le_bytes(b))
}

/// Writes `value` at `address` in our own process; false when the place cannot be written (a
/// write that fails instead of faulting).
pub fn write_u32(address: usize, value: u32) -> bool {
    let mut done = 0usize;
    // SAFETY: a write within our own process, of four bytes of ours.
    unsafe {
        windows_sys::Win32::System::Diagnostics::Debug::WriteProcessMemory(GetCurrentProcess(), address as *const c_void, std::ptr::addr_of!(value).cast(), 4, &mut done) != 0
            && done == 4
    }
}

pub fn u64(address: usize) -> Option<u64> {
    let mut b = [0; 8];
    bytes(address, &mut b).then(|| u64::from_le_bytes(b))
}

/// Writes one byte if the page is committed and writable. Used for the ped's expression-graph
/// flag, which the game's own expression rebind expects to be set.
pub fn write_u8(address: usize, value: u8) -> bool {
    if address < 0x1_0000 {
        return false;
    }
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a query of our own address space.
    if unsafe { VirtualQuery(address as *const c_void, &mut info, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) } == 0 {
        return false;
    }
    if info.State != MEM_COMMIT
        || info.Protect & (PAGE_NOACCESS | PAGE_GUARD) != 0
        || info.Protect & (PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY) == 0
    {
        return false;
    }
    // SAFETY: the page was just seen committed and writable.
    unsafe { std::ptr::write_unaligned(address as *mut u8, value) };
    true
}
