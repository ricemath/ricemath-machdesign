//! The C batch calls give the bits of the plain calls; a length error leaves the output as it was;
//! four threads with their own settings blocks give the result of one thread.


use core::ptr::{null, null_mut};
use ricemath_machdesign_capi::*;

#[repr(C, align(16))]
struct Block([u8; 512]);

fn block() -> Block {
    let mut b = Block([0; 512]);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let st = unsafe { rm_machdesign_settings_default(b.0.as_mut_ptr(), null_mut()) };
    assert_eq!(st, RM_MACHDESIGN_OK);
    b
}

fn inputs(n: usize, shift: f64) -> Vec<f64> {
    (0..n)
        .map(|i| 1.0e6 * (1.0 + f64::from(u32::try_from(i).unwrap()) * 0.37 + shift))
        .collect()
}

fn run_endurance(settings: &Block, sut: &[f64]) -> Vec<u64> {
    let mut out = vec![0.0; sut.len()];
    let (mut idx, mut st) = (0usize, -1i32);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let r = unsafe {
        rm_machdesign_endurance_limit_estimate_batch(
            settings.0.as_ptr(),
            sut.as_ptr(),
            sut.len(),
            out.as_mut_ptr(),
            out.len(),
            &raw mut idx,
            &raw mut st,
            null_mut(),
        )
    };
    assert_eq!(r, RM_MACHDESIGN_OK);
    assert_eq!((idx, st), (usize::MAX, RM_MACHDESIGN_OK));
    out.iter().map(|v| v.to_bits()).collect()
}

#[test]
fn batch_equals_plain_calls() {
    let (a, b, c) = (inputs(150, 0.0), inputs(150, 1.0), inputs(150, -0.5));
    let mut out = vec![0.0; 150];
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let r = unsafe {
        rm_machdesign_tresca_stress_batch(
            a.as_ptr(),
            b.as_ptr(),
            c.as_ptr(),
            150,
            out.as_mut_ptr(),
            150,
            null_mut(),
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(r, RM_MACHDESIGN_OK);
    for i in 0..150 {
        let mut one = 0.0;
        // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
        let r = unsafe { rm_machdesign_tresca_stress(a[i], b[i], c[i], &raw mut one, null_mut()) };
        assert_eq!(r, RM_MACHDESIGN_OK);
        assert_eq!(one.to_bits(), out[i].to_bits());
    }
}

#[test]
fn length_error_leaves_output() {
    let a = [1.0, 2.0];
    let mut out = [7.0; 3];
    let mut d = core::mem::MaybeUninit::<rm_machdesign_detail>::uninit();
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let r = unsafe {
        rm_machdesign_tresca_stress_batch(
            a.as_ptr(),
            a.as_ptr(),
            a.as_ptr(),
            2,
            out.as_mut_ptr(),
            3,
            null_mut(),
            null_mut(),
            d.as_mut_ptr(),
        )
    };
    assert_eq!(r, RM_MACHDESIGN_LENGTH_MISMATCH);
    assert_eq!(out, [7.0; 3]);
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let r = unsafe {
        rm_machdesign_tresca_stress_batch(
            null(),
            a.as_ptr(),
            a.as_ptr(),
            2,
            out.as_mut_ptr(),
            2,
            null_mut(),
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(r, RM_MACHDESIGN_NULL_POINTER);
    assert_eq!(out, [7.0; 3]);
}

#[test]
fn bad_element_is_reported() {
    let sut = [600e6, -1.0, 700e6];
    let mut out = [0.0; 3];
    let (mut idx, mut st) = (0usize, 0i32);
    let s = block();
    // SAFETY: pointers refer to live, correctly sized local buffers or are null to test rejection.
    let r = unsafe {
        rm_machdesign_endurance_limit_estimate_batch(
            s.0.as_ptr(),
            sut.as_ptr(),
            3,
            out.as_mut_ptr(),
            3,
            &raw mut idx,
            &raw mut st,
            null_mut(),
        )
    };
    assert_eq!(r, RM_MACHDESIGN_OK);
    assert_eq!(idx, 1);
    assert_ne!(st, RM_MACHDESIGN_OK);
    assert!(out[1].is_nan() && out[0] > 0.0 && out[2] > 0.0);
}

#[test]
fn four_threads_get_the_single_thread_result() {
    let sut = inputs(500, 100.0);
    let expect = run_endurance(&block(), &sut);
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let sut = sut.clone();
            std::thread::spawn(move || {
                let own = block();
                (0..20)
                    .map(|_| run_endurance(&own, &sut))
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    for h in handles {
        for got in h.join().unwrap() {
            assert_eq!(got, expect);
        }
    }
}
