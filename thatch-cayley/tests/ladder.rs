// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0

//! The property ladder and its counterexamples: the laws each rung keeps, the basis-unit
//! counterexamples, and the mixed-element witnesses where basis units do not suffice.

use thatch_cayley::{CayleyDickson, Property, Rung};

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

/// The loss table: the properties each rung has lost.
#[test]
fn property_table() {
    use Property as P;

    let boundary = P::ORDERED
        | P::COMMUTATIVE
        | P::ASSOCIATIVE
        | P::ALTERNATIVE
        | P::MOUFANG
        | P::NORMED
        | P::DIVISION
        | P::INVERSE_PROPERTY;

    let expected = [
        (Rung::Real, P::ALL.difference(P::ALL)),
        (Rung::Complex, P::ORDERED),
        (Rung::Quaternion, P::ORDERED | P::COMMUTATIVE),
        (Rung::Octonion, P::ORDERED | P::COMMUTATIVE | P::ASSOCIATIVE),
        (Rung::Sedenion, boundary),
        (Rung::Trigintaduonion, boundary),
        (Rung::Sexagintaquattuorion, boundary),
    ];

    assert_eq!(Rung::ALL.len(), 7);
    for (index, (rung, lost)) in expected.iter().enumerate() {
        assert_eq!(Rung::ALL[index], *rung);
        assert_eq!(rung.lost(), *lost, "lost at {:?}", rung);
        // `kept` is the complement of `lost`; `properties` is the same set.
        assert_eq!(rung.kept(), P::ALL.difference(*lost));
        assert_eq!(rung.properties(), rung.kept());
        assert_eq!(rung.lost().union(rung.kept()), P::ALL);
        assert!(rung.lost().intersection(rung.kept()).is_empty());
        // Never lost: flexibility and power associativity.
        assert!(!rung.lost().contains(P::FLEXIBLE));
        assert!(!rung.lost().contains(P::POWER_ASSOCIATIVE));
        assert!(rung.kept().contains(P::FLEXIBLE));
        assert!(rung.kept().contains(P::POWER_ASSOCIATIVE));
        // Dimensions round-trip through `from_dimension`.
        assert_eq!(Rung::from_dimension(rung.dimension()), Some(*rung));
        assert_eq!(rung.dimension(), 1 << index);
    }
    for n in [0usize, 3, 5, 6, 7, 9, 15, 17, 31, 63, 128] {
        assert_eq!(Rung::from_dimension(n), None);
    }
    // The base field has lost nothing; the complex plane has lost order only.
    assert!(Rung::Real.lost().is_empty());
    assert_eq!(Rung::Complex.dimension(), 2);
    assert_eq!(Rung::Sedenion.dimension(), 16);
    assert_eq!(Rung::Sexagintaquattuorion.dimension(), 64);
}

/// T4 — commutativity fails at dimension 4.
#[test]
fn t4_commutativity_fails_at_quaternions() {
    assert_eq!(e::<4>(1).product(e(2)), e::<4>(3));
    assert_eq!(e::<4>(2).product(e(1)), neg(e::<4>(3)));
}

/// T5 — associativity fails at dimension 8.
#[test]
fn t5_associativity_fails_at_octonions() {
    let lhs = e::<8>(1).product(e(2)).product(e(4));
    let rhs = e::<8>(1).product(e::<8>(2).product(e(4)));
    assert_eq!(lhs, e::<8>(7));
    assert_eq!(rhs, neg(e::<8>(7)));
}

/// T6 — alternativity fails at dimension 16, both laws.
#[test]
fn t6_alternativity_fails_at_sedenions() {
    let x = e::<16>(1) + e(10);
    let y = e::<16>(4);
    let xx = x.product(x);
    let xy = x.product(y);
    assert_eq!(xx, neg(e::<16>(0)) * 2.0);
    assert_eq!(xy, e::<16>(5) - e(14));
    assert_eq!(xx.product(y), neg(e::<16>(4)) * 2.0);
    assert_eq!(x.product(xy), (neg(e::<16>(4)) - e(15)) * 2.0);
    assert_eq!(y.product(xx), neg(e::<16>(4)) * 2.0);
    assert_eq!(y.product(x).product(x), (neg(e::<16>(4)) - e(15)) * 2.0);
}

/// T7 — the 1-based trap passes: with the same shape on shifted indices, the alternative law
/// holds, which is why the fixture uses 0-based coordinates.
#[test]
fn t7_one_based_trap_passes() {
    let x = e::<16>(0) + e(9);
    let y = e::<16>(3);
    let xx = x.product(x);
    let xy = x.product(y);
    assert_eq!(xx.product(y), e::<16>(10) * 2.0);
    assert_eq!(x.product(xy), e::<16>(10) * 2.0);
}

/// T8 — basis units cannot see the failure: all 256 basis pairs satisfy both alternative laws,
/// and the mixed element with a basis unit does too.
#[test]
fn t8_basis_units_cannot_see_it() {
    let mut checked = 0;
    for i in 0..16usize {
        for j in 0..16usize {
            let left = e::<16>(i);
            let right = e::<16>(j);
            // Left law: (e e) f = e (e f).
            let lhs = left.product(left).product(right);
            let rhs = left.product(left.product(right));
            assert_eq!(lhs, rhs, "left alternative law at ({i}, {j})");
            // Right law: (e f) f = e (f f).
            let lhs = left.product(right).product(right);
            let rhs = left.product(right.product(right));
            assert_eq!(lhs, rhs, "right alternative law at ({i}, {j})");
            checked += 1;
        }
    }
    assert_eq!(checked, 256);

    let x = e::<16>(1) + e(10);
    let y = e::<16>(2);
    let xx = x.product(x);
    let xy = x.product(y);
    assert_eq!(xx.product(y), neg(e::<16>(2)) * 2.0);
    assert_eq!(x.product(xy), neg(e::<16>(2)) * 2.0);
    assert_eq!(y.product(xx), neg(e::<16>(2)) * 2.0);
    assert_eq!(y.product(x).product(x), neg(e::<16>(2)) * 2.0);
}

/// T9 — the Moufang identities fail at dimension 16.
#[test]
fn t9_moufang_fails_at_sedenions() {
    let x = e::<16>(1);
    let y = e::<16>(2);
    let z = e::<16>(12);
    assert_eq!(x.product(y).product(z.product(x)), e::<16>(14));
    assert_eq!(x.product(y.product(z).product(x)), neg(e::<16>(14)));
    assert_eq!(x.product(y.product(z.product(x))), e::<16>(14));
}

/// T10 — the inverse property fails at dimension 16 and holds at dimension 8.
#[test]
fn t10_inverse_property_fails_at_sedenions() {
    let x = e::<16>(1) + e(10);
    let y = e::<16>(4);
    let inverse = x.inverse().expect("norm 2");
    let expected = (neg(e::<16>(1)) - e(10)) * 0.5;
    assert_eq!(inverse, expected);
    let image = inverse.product(x.product(y));
    assert_eq!(image, e::<16>(4) + e(15));
    assert_ne!(image, y);
    assert_eq!(x.product(inverse), e::<16>(0));
    assert_eq!(inverse.product(x), e::<16>(0));

    // At dimension 8 the same shape keeps the inverse property.
    let x = e::<8>(1) + e(4);
    let y = e::<8>(2);
    let inverse = x.inverse().expect("norm 2");
    assert_eq!(inverse.product(x.product(y)), y);
}

/// T11 — the composition of the quadratic form fails at dimension 16.
#[test]
fn t11_normed_fails_at_sedenions() {
    let x = e::<16>(3) + e(10);
    let y = e::<16>(6) - e(15);
    let product = x.product(y);
    assert!(product.is_zero());
    assert_eq!(x.norm(), 2.0);
    assert_eq!(y.norm(), 2.0);
    assert_eq!(x.norm() * y.norm(), 4.0);
    assert_eq!(product.norm(), 0.0);
    assert_ne!(product.norm(), x.norm() * y.norm());
}

/// Whether the cubic and quartic power laws hold for `x`.
fn power_laws_hold<const N: usize>(x: CayleyDickson<N>) -> bool {
    let xx = x.product(x);
    let cube_left = xx.product(x);
    let cube_right = x.product(xx);
    let quartic_a = cube_left.product(x);
    let quartic_b = x.product(cube_right);
    let quartic_c = xx.product(xx);
    cube_left == cube_right && quartic_a == quartic_b && quartic_b == quartic_c
}

/// T12 — the cubic and quartic regression over unit-coordinate subsets (not the theorem).
#[test]
fn t12_cubic_and_quartic_regression() {
    fn scan<const N: usize>(triples: bool) -> (usize, usize) {
        let mut cases = 0;
        let mut failures = 0;
        for a in 0..N {
            for b in (a + 1)..N {
                let x = e::<N>(a) + e::<N>(b);
                if !power_laws_hold(x) {
                    failures += 1;
                }
                cases += 1;
                if triples {
                    for c in (b + 1)..N {
                        let x = e::<N>(a) + e::<N>(b) + e::<N>(c);
                        if !power_laws_hold(x) {
                            failures += 1;
                        }
                        cases += 1;
                    }
                }
            }
        }
        (cases, failures)
    }

    let (cases, failures) = scan::<16>(true);
    assert_eq!(cases, 680);
    assert_eq!(failures, 0);

    let (cases, failures) = scan::<32>(true);
    assert_eq!(cases, 5456);
    assert_eq!(failures, 0);

    let (cases, failures) = scan::<64>(false);
    assert_eq!(cases, 2016);
    assert_eq!(failures, 0);
}

/// The quadratic law `x² − 2x₀x + N(x)e₀ = 0`.
fn quadratic_law<const N: usize>() -> (usize, usize) {
    let mut state = 12345u64;
    let mut cases = 0;
    let mut failures = 0;
    for _ in 0..192 {
        let mut coords = [0.0f64; N];
        for slot in coords.iter_mut() {
            *slot = (((splitmix64(&mut state) >> 33) % 7) as i32 - 3) as f64;
        }
        let x = CayleyDickson::<N>::new(coords);
        let law = x.product(x) - x * (2.0 * coords[0]) + e::<N>(0) * x.norm();
        if law != CayleyDickson::<N>::zero() {
            failures += 1;
        }
        cases += 1;
    }
    (cases, failures)
}

/// T13 — the quadratic law on 192 sampled elements per dimension.
#[test]
fn t13_quadratic_law() {
    let (cases, failures) = quadratic_law::<16>();
    assert_eq!(cases, 192);
    assert_eq!(failures, 0);
    let (cases, failures) = quadratic_law::<32>();
    assert_eq!(cases, 192);
    assert_eq!(failures, 0);
}

/// `cᵢ = ½[eⱼ, e_{i⊕j}]` with `j = 2` for `i = 1` and `j = 1` otherwise.
fn commutator_half<const N: usize>(i: usize) -> CayleyDickson<N> {
    let j = if i == 1 { 2 } else { 1 };
    let a = e::<N>(j);
    let b = e::<N>(i ^ j);
    (a.product(b) - b.product(a)) * 0.5
}

/// `[eⱼ, e_{i⊕j}]` — the same commutator without the halving.
fn commutator<const N: usize>(i: usize) -> CayleyDickson<N> {
    let j = if i == 1 { 2 } else { 1 };
    let a = e::<N>(j);
    let b = e::<N>(i ^ j);
    a.product(b) - b.product(a)
}

/// The Gram matrix of the given vectors, exactly (their coordinates are small integers).
fn gram<const N: usize>(vectors: &[CayleyDickson<N>]) -> Vec<Vec<i128>> {
    let m = vectors.len();
    let mut matrix = vec![vec![0i128; m]; m];
    for i in 0..m {
        let a = vectors[i].coords();
        for j in 0..m {
            let b = vectors[j].coords();
            let mut total = 0i128;
            for k in 0..N {
                total += (a[k] as i128) * (b[k] as i128);
            }
            matrix[i][j] = total;
        }
    }
    matrix
}

/// The supports of the given vectors.
fn supports<const N: usize>(vectors: &[CayleyDickson<N>]) -> Vec<Vec<usize>> {
    vectors
        .iter()
        .map(|v| {
            let coords = v.coords();
            (0..N).filter(|&k| coords[k] != 0.0).collect()
        })
        .collect()
}

/// Bareiss fraction-free elimination in `i128`: the determinant and the largest absolute raw
/// numerator seen before a division.
fn bareiss(mut a: Vec<Vec<i128>>) -> (i128, i128) {
    let n = a.len();
    let mut max_numerator = 0i128;
    let mut previous = 1i128;
    let mut sign = 1i128;
    for k in 0..n.saturating_sub(1) {
        if a[k][k] == 0 {
            let mut row = k + 1;
            while row < n && a[row][k] == 0 {
                row += 1;
            }
            if row == n {
                return (0, max_numerator);
            }
            a.swap(k, row);
            sign = -sign;
        }
        for i in (k + 1)..n {
            for j in (k + 1)..n {
                let numerator = a[k][k] * a[i][j] - a[i][k] * a[k][j];
                if numerator.abs() > max_numerator {
                    max_numerator = numerator.abs();
                }
                a[i][j] = numerator / previous;
            }
        }
        for row in a.iter_mut().skip(k + 1) {
            row[k] = 0;
        }
        previous = a[k][k];
    }
    (sign * a[n - 1][n - 1], max_numerator)
}

/// The `n × n` identity matrix.
fn identity(n: usize) -> Vec<Vec<i128>> {
    let mut matrix = vec![vec![0i128; n]; n];
    for (index, row) in matrix.iter_mut().enumerate() {
        row[index] = 1;
    }
    matrix
}

/// T14 upper — the normalized commutators are orthonormal at dimensions 32 and 64.
#[test]
fn t14_commutator_gram_upper() {
    fn check<const N: usize>(n: usize, det_units: i128, max_numerator: i128) {
        let mut halves: Vec<CayleyDickson<N>> = Vec::new();
        let mut units: Vec<CayleyDickson<N>> = Vec::new();
        for i in 1..=n {
            let half = commutator_half::<N>(i);
            // cᵢ = ±eᵢ exactly.
            let coords = half.coords();
            let support: Vec<usize> = (0..N).filter(|&k| coords[k] != 0.0).collect();
            assert_eq!(support, vec![i], "c{i} = ±e{i} at N = {N}");
            assert!(coords[i] == 1.0 || coords[i] == -1.0, "c{i} = ±e{i}");
            halves.push(half);
            units.push(commutator::<N>(i));
        }
        assert_eq!(halves.len(), n);

        let matrix = gram(&halves);
        assert_eq!(matrix, identity(n), "Gram == I at N = {N}");
        let (det, _) = bareiss(matrix);
        assert_eq!(det, 1, "det I at N = {N}");

        let (det, observed) = bareiss(gram(&units));
        assert_eq!(det, det_units, "unit commutator det at N = {N}");
        assert_eq!(observed, max_numerator, "raw numerator at N = {N}");
    }

    // n = 16 at dimension 32 and n = 32 at dimension 64.
    check::<32>(16, 4_294_967_296, 1_152_921_504_606_846_976);
    check::<64>(
        32,
        18_446_744_073_709_551_616,
        21_267_647_932_558_653_966_460_912_964_485_513_216,
    );
}

/// T14 lower — adding `[e₁, e₂+e₃]` to the usual commutators makes the Gram determinant zero.
#[test]
fn t14_commutator_gram_lower() {
    fn check<const N: usize>() {
        let mut halves: Vec<CayleyDickson<N>> = Vec::new();
        for i in 1..N {
            halves.push(commutator_half::<N>(i));
        }
        let a = e::<N>(1);
        let b = e::<N>(2) + e::<N>(3);
        halves.push(a.product(b) - b.product(a));
        assert_eq!(halves.len(), N);

        let all_supports = supports(&halves);
        for (index, support) in all_supports.iter().enumerate() {
            assert!(!support.is_empty(), "commutator {index} is nonzero");
        }
        let mut sorted = all_supports.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), N, "supports are distinct at N = {N}");

        let (det, _) = bareiss(gram(&halves));
        assert_eq!(det, 0, "Gram det 0 at N = {N}");
    }

    check::<16>();
    check::<32>();
}
