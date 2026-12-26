//! Scalar kernel of the batch calls: it applies the plain function to each element, in order.

#![expect(
    clippy::indexing_slicing,
    reason = "array indices are checked or fixed by the formula"
)]
use super::{BatchError, Elements};
use crate::Error;

/// Number of elements that one chunk holds on the stack.
pub(super) const CHUNK: usize = 64;

/// Name of the kernel in use.
pub(super) const NAME: &str = "scalar";

/// Run `f` on each element. `inputs` are the argument slices (with their names) and `out` is the result slice.
pub(super) fn run<const N: usize>(
    names: [&'static str; N],
    inputs: [&[f64]; N],
    out: &mut [f64],
    f: impl Fn(&[f64; N]) -> Result<f64, Error>,
) -> Result<Elements, BatchError> {
    let len = out.len();
    for (name, input) in names.iter().zip(inputs.iter()) {
        if input.len() != len {
            return Err(BatchError::LengthMismatch {
                argument: name,
                expected: len,
                found: input.len(),
            });
        }
    }
    let mut first: Elements = None;
    let mut start = 0;
    while start < len {
        let end = if len - start > CHUNK {
            start + CHUNK
        } else {
            len
        };
        let mut cols = [[0.0_f64; CHUNK]; N];
        for (col, input) in cols.iter_mut().zip(inputs.iter()) {
            col[..end - start].copy_from_slice(&input[start..end]);
        }
        for j in 0..end - start {
            let mut x = [0.0_f64; N];
            for (xk, col) in x.iter_mut().zip(cols.iter()) {
                *xk = col[j];
            }
            match f(&x) {
                Ok(v) => out[start + j] = v,
                Err(e) => {
                    out[start + j] = f64::NAN;
                    if first.is_none() {
                        first = Some((start + j, e));
                    }
                }
            }
        }
        start = end;
    }
    Ok(first)
}
