//! WebAssembly build of the machine design library.
//!
//! The file has the named exports of `capi/` (`rm_machdesign_<name>`: the plain, `_with`, `_u`,
//! `_budget` and batch calls, and the settings calls with config text in and written text out).
//! A pointer is an offset in the linear memory of the module; a text is a pointer and a byte length.
//! The calls give the same bits as the Rust functions. The caller gets memory with
//! [`rm_wasm_alloc`] and gives it back with [`rm_wasm_free`]. No `wasm-bindgen` is used.
//!
//! A wrong length or a wrong pointer in [`rm_wasm_free`] gives an error status and not a trap.
#![expect(clippy::std_instead_of_core, reason = "the test uses the standard library")]

#![expect(clippy::cast_ptr_alignment, reason = "alignment of the pointer is checked before the cast")]
#![expect(clippy::multiple_unsafe_ops_per_block, reason = "one block reads the pointers of a call together")]
#![expect(clippy::undocumented_unsafe_blocks, reason = "each unsafe block is a call across the C interface; the module doc states the pointer rules")]

#![deny(unsafe_op_in_unsafe_fn)]

pub use ricemath_machdesign_capi::*;

use std::alloc::{Layout, alloc, dealloc};

/// Size and alignment of the header before each block.
const HEADER: usize = 16;
/// Marks a block of [`rm_wasm_alloc`] in its header.
const MAGIC: u64 = 0x524d_5741_4c4c_4f43;
/// Status: success.
pub const RM_WASM_OK: i32 = 0;
/// Status: a null pointer.
pub const RM_WASM_NULL_POINTER: i32 = 1;
/// Status: the block is not from `rm_wasm_alloc`, or the length is not its length.
pub const RM_WASM_BAD_BLOCK: i32 = 4;

fn layout(len: usize) -> Option<Layout> {
    Layout::from_size_align(len.checked_add(HEADER)?, HEADER).ok()
}

/// True when `HEADER` bytes before `ptr` and `len` bytes after it are inside the memory.
#[cfg(target_arch = "wasm32")]
fn in_memory(ptr: usize, len: usize) -> bool {
    let size = core::arch::wasm32::memory_size(0) * 65536;
    ptr >= HEADER && ptr.checked_add(len).is_some_and(|end| end <= size)
}

#[cfg(not(target_arch = "wasm32"))]
fn in_memory(ptr: usize, _len: usize) -> bool {
    ptr >= HEADER
}

/// Give a block of `len` bytes (aligned to 16) to the caller; 0 when the memory is not available.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_alloc(len: usize) -> *mut u8 {
    let Some(l) = layout(len) else {
        return core::ptr::null_mut();
    };
    // SAFETY: the layout has a non-zero size (at least the header).
    let base = unsafe { alloc(l) };
    if base.is_null() {
        return base;
    }
    // SAFETY: `base` has `len + HEADER` bytes, aligned to 16: the header and the block are inside.
    unsafe {
        base.cast::<u64>().write(MAGIC);
        base.cast::<u64>().add(1).write(len as u64);
        base.add(HEADER)
    }
}

/// Take back a block of `rm_wasm_alloc`. `len` must be the length that the block had.
///
/// Returns 0, or 1 for a null pointer, or 4 when the pointer is not a live block or the length differs.
/// The block stays valid after an error.
///
/// # Safety
///
/// `ptr` is an address of this module memory. A pointer that was not given by `rm_wasm_alloc` and
/// points to memory that holds the header by chance is not detected.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_free(ptr: *mut u8, len: usize) -> i32 {
    if ptr.is_null() {
        return RM_WASM_NULL_POINTER;
    }
    let addr = ptr as usize;
    if addr % HEADER != 0 || !in_memory(addr, len) {
        return RM_WASM_BAD_BLOCK;
    }
    // SAFETY: the header is inside the memory (checked); the words are read as plain integers.
    let base = unsafe { ptr.sub(HEADER) };
    let (magic, stored) = unsafe { (base.cast::<u64>().read(), base.cast::<u64>().add(1).read()) };
    if magic != MAGIC || stored != len as u64 {
        return RM_WASM_BAD_BLOCK;
    }
    let Some(l) = layout(len) else {
        return RM_WASM_BAD_BLOCK;
    };
    // SAFETY: the header shows a live block of this layout; the mark is cleared so a second free fails.
    unsafe {
        base.cast::<u64>().write(0);
        dealloc(base, l);
    }
    RM_WASM_OK
}
