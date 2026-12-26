//! The block calls of the caller memory: a wrong length gives an error and not a trap.
#![expect(
    clippy::undocumented_unsafe_blocks,
    reason = "each unsafe block is a call across the C interface; the module doc states the pointer rules"
)]

use ricemath_machdesign_wasm::*;

#[test]
fn block_goes_out_and_comes_back() {
    let p = rm_wasm_alloc(100);
    assert!(!p.is_null() && (p as usize) % 16 == 0);
    // SAFETY: the block has 100 bytes.
    unsafe { p.write_bytes(7, 100) };
    assert_eq!(unsafe { rm_wasm_free(p, 100) }, RM_WASM_OK);
}

#[test]
fn wrong_length_is_an_error_and_block_stays_valid() {
    let p = rm_wasm_alloc(64);
    assert_eq!(unsafe { rm_wasm_free(p, 65) }, RM_WASM_BAD_BLOCK);
    assert_eq!(unsafe { rm_wasm_free(p, 0) }, RM_WASM_BAD_BLOCK);
    assert_eq!(unsafe { rm_wasm_free(p, 64) }, RM_WASM_OK);
}

#[test]
fn null_and_zero_length_and_huge_length() {
    assert_eq!(
        unsafe { rm_wasm_free(core::ptr::null_mut(), 0) },
        RM_WASM_NULL_POINTER
    );
    let p = rm_wasm_alloc(0);
    assert!(!p.is_null());
    assert_eq!(unsafe { rm_wasm_free(p, 0) }, RM_WASM_OK);
    assert!(rm_wasm_alloc(usize::MAX).is_null());
}

#[test]
fn settings_block_works_in_an_allocated_block() {
    let n = rm_machdesign_settings_size();
    let p = rm_wasm_alloc(n);
    assert_eq!(
        unsafe { rm_machdesign_settings_default(p, core::ptr::null_mut()) },
        0
    );
    assert_eq!(unsafe { rm_wasm_free(p, n) }, RM_WASM_OK);
}
