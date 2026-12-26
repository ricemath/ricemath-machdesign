//! Prints `id<TAB>hex bits` of the Rust call `von_mises_stress` for each row of tests/data/stress.tsv.
//! The Node script of tools/wasm_replay.mjs compares these bits with the bits of the wasm call.
#![expect(clippy::doc_markdown, reason = "the docs name C identifiers")]
#![expect(clippy::expect_used, reason = "the form of the formula is kept")]
#![expect(
    clippy::indexing_slicing,
    reason = "array indices are checked or fixed by the formula"
)]
#![expect(clippy::print_stdout, reason = "the form of the formula is kept")]

use ricemath_machdesign::stress::{StressTensor3D, von_mises_stress};

fn main() {
    let text = std::fs::read_to_string("tests/data/stress.tsv").expect("tests/data/stress.tsv");
    for line in text.lines().filter(|l| l.starts_with("von_mises_stress")) {
        let f: Vec<&str> = line.split('\t').collect();
        let v: Vec<f64> = f[1]
            .split(',')
            .map(|x| x.parse().expect("number"))
            .collect();
        let r = von_mises_stress(&StressTensor3D {
            xx: v[0],
            yy: v[1],
            zz: v[2],
            xy: v[3],
            yz: v[4],
            zx: v[5],
        })
        .expect("call");
        println!("{}\t{:016x}", f[0], r.to_bits());
    }
}
