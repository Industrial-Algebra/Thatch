// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0

//! Oracle tests: the product against the Hamilton quaternion formula, the octonion
//! multiplication table, and conjugation and the units.

use thatch_cayley::CayleyDickson;

fn e<const N: usize>(i: usize) -> CayleyDickson<N> {
    CayleyDickson::unit(i).expect("index in range")
}

fn neg<const N: usize>(v: CayleyDickson<N>) -> CayleyDickson<N> {
    CayleyDickson::zero() - v
}

/// SplitMix64: the generator behind every seeded fixture.
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// T1 — the quaternion product is the Hamilton coordinate product.
#[test]
fn t1_hamilton_oracle() {
    let mut pairs = 0;
    let mut mismatches = 0;
    for seed in [21u64, 22, 23] {
        let mut state = seed;
        for _ in 0..200 {
            let mut p = [0i32; 4];
            let mut q = [0i32; 4];
            for slot in p.iter_mut() {
                *slot = ((splitmix64(&mut state) >> 33) % 19) as i32 - 9;
            }
            for slot in q.iter_mut() {
                *slot = ((splitmix64(&mut state) >> 33) % 19) as i32 - 9;
            }
            let (p0, p1, p2, p3) = (p[0], p[1], p[2], p[3]);
            let (q0, q1, q2, q3) = (q[0], q[1], q[2], q[3]);
            let expected = [
                p0 * q0 - p1 * q1 - p2 * q2 - p3 * q3,
                p0 * q1 + p1 * q0 + p2 * q3 - p3 * q2,
                p0 * q2 - p1 * q3 + p2 * q0 + p3 * q1,
                p0 * q3 + p1 * q2 - p2 * q1 + p3 * q0,
            ];
            let lhs = CayleyDickson::<4>::new([p0 as f64, p1 as f64, p2 as f64, p3 as f64]);
            let rhs = CayleyDickson::<4>::new([q0 as f64, q1 as f64, q2 as f64, q3 as f64]);
            let got = lhs.product(rhs).coords();
            let want = [
                expected[0] as f64,
                expected[1] as f64,
                expected[2] as f64,
                expected[3] as f64,
            ];
            if got != want {
                mismatches += 1;
            }
            pairs += 1;
        }
    }
    // 600 quaternion pairs (seeds 21, 22, 23 × 200): mismatches 0.
    assert_eq!(pairs, 600);
    assert_eq!(mismatches, 0);
}

/// The signed index of `eᵢ eⱼ` for `i < j` at dimension 8: rows `i = 0..6`, columns `i+1..7`.
const OCTONION: [[i8; 8]; 7] = [
    [0, 1, 2, 3, 4, 5, 6, 7],
    [0, 0, 3, -2, 5, -4, -7, 6],
    [0, 0, 0, 1, 6, 7, -4, -5],
    [0, 0, 0, 0, 7, -6, 5, -4],
    [0, 0, 0, 0, 0, 1, 2, 3],
    [0, 0, 0, 0, 0, 0, -3, 2],
    [0, 0, 0, 0, 0, 0, 0, -1],
];

fn signed(index: i8) -> CayleyDickson<8> {
    if index > 0 {
        e(index as usize)
    } else {
        neg(e((-index) as usize))
    }
}

/// T2 — the octonion table, every entry.
#[test]
fn t2_octonion_table() {
    for (i, row) in OCTONION.iter().enumerate() {
        for (j, &entry) in row.iter().enumerate().skip(i + 1) {
            assert_eq!(e::<8>(i).product(e(j)), signed(entry), "e{i} e{j}");
        }
    }
    // The spots named by the fixture.
    assert_eq!(e::<8>(5).product(e(6)), neg(e(3)));
    assert_eq!(e::<8>(6).product(e(7)), neg(e(1)));
    assert_eq!(e::<8>(4).product(e(5)), e(1));
}

fn conjugation_and_units<const N: usize>() {
    assert_eq!(e::<N>(0).conj(), e::<N>(0));
    for i in 1..N {
        assert_eq!(e::<N>(i).conj(), neg(e::<N>(i)), "conj(e{i}) at N = {N}");
        assert_eq!(
            e::<N>(i).product(e::<N>(i)),
            neg(e::<N>(0)),
            "e{i} e{i} at N = {N}"
        );
    }
    assert!(CayleyDickson::<N>::unit(N).is_none());
    assert!(CayleyDickson::<N>::unit(N - 1).is_some());
}

/// T3 — conjugation, the units, and right distributivity.
#[test]
fn t3_conjugation_and_units() {
    conjugation_and_units::<2>();
    conjugation_and_units::<4>();
    conjugation_and_units::<8>();
    conjugation_and_units::<16>();
    conjugation_and_units::<32>();
    conjugation_and_units::<64>();

    // (x + y) z = x z + y z on 50 seeded integer pairs at N = 16.
    let mut state = 7u64;
    for _ in 0..50 {
        let mut xs = [0.0f64; 16];
        let mut ys = [0.0f64; 16];
        for slot in xs.iter_mut() {
            *slot = (((splitmix64(&mut state) >> 33) % 11) as i32 - 5) as f64;
        }
        for slot in ys.iter_mut() {
            *slot = (((splitmix64(&mut state) >> 33) % 11) as i32 - 5) as f64;
        }
        let x = CayleyDickson::<16>::new(xs);
        let y = CayleyDickson::<16>::new(ys);
        let z = e::<16>(((splitmix64(&mut state) >> 33) % 16) as usize);
        assert_eq!((x + y).product(z), x.product(z) + y.product(z));
    }
}
