// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0

//! Numerics: the dyadic lift is exact and honest, the extremal finite suite, non-finite inputs
//! and shapes, and inverses.

use thatch_cayley::{
    classify_product, is_zero_divisor_pair, zero_divisor_pair_exact, CayleyDickson, CayleyError,
};
use thatch_core::OmegaValue;

fn e<const N: usize>(i: usize) -> CayleyDickson<N> {
    CayleyDickson::unit(i).expect("index in range")
}

/// T15 — the dyadic lift is exact about the values that are stored, not about the values that
/// were meant.
#[test]
fn t15_dyadic_lift_is_exact_and_honest() {
    let mut xc = [0.0f64; 16];
    xc[1] = 1.0;
    xc[2] = 2.0;
    xc[3] = 3.0;
    xc[12] = 1.0;
    xc[13] = 2.0;
    xc[14] = 3.0;
    let x = CayleyDickson::<16>::new(xc);

    let mut vc = [0.0f64; 16];
    vc[4] = -12.0;
    vc[5] = -6.0;
    vc[6] = 8.0;
    vc[7] = -1.0;
    vc[9] = -14.0;
    vc[10] = 7.0;

    // y = v / 3, stored in binary64: the ideal v/3 would annihilate x exactly, the stored values
    // do not. The exact product of the stored values is
    // 2^-54 (7e4 - 14e5 + 3e6 + 24e7 - 8e8 + 9e9 + 18e10 - 19e11), which is nonzero — the
    // classifier must therefore say so. (The exact product is not observable from this test:
    // the exact arithmetic is private, and no rounded path reproduces it — see below.)
    let mut yc = [0.0f64; 16];
    for i in 0..16 {
        yc[i] = vc[i] / 3.0;
    }
    let y = CayleyDickson::<16>::new(yc);
    assert_eq!(is_zero_divisor_pair(&x, &y), Ok(false));
    assert_eq!(classify_product(&x, &y), Ok(OmegaValue::Positive));

    // A rounded product is not the exact one. The exact product has mass at e4..e11
    // (2^-54 times 7, -14, 3, 24, -8, 9, 18, -19); the f64 product has nonzero coordinates
    // only at 4, 5 and 11 — in particular it drops e6, where the exact residual is 3·2^-54.
    // So no tolerance can be honest: the rounded path says nothing about the exact one.
    let rounded = x.product(y).coords();
    for i in (0..4).chain(12..16) {
        assert_eq!(rounded[i], 0.0, "rounded e{i}");
    }
    assert_ne!(rounded[4], 0.0);
    assert_ne!(rounded[5], 0.0);
    assert_ne!(rounded[11], 0.0);
    assert_eq!(rounded[6], 0.0);
    assert_eq!(rounded[7], 0.0);
    assert_eq!(rounded[8], 0.0);
    assert_eq!(rounded[9], 0.0);
    assert_eq!(rounded[10], 0.0);

    // y' = 643371375338641 · v: every coordinate exactly representable.
    let mut ypc = [0.0f64; 16];
    for i in 0..16 {
        let exact = (vc[i] as i64) * 643_371_375_338_641i64;
        ypc[i] = vc[i] * 643_371_375_338_641.0;
        assert_eq!(ypc[i] as i64, exact, "coordinate {i} is exact");
    }
    let yp = CayleyDickson::<16>::new(ypc);
    assert_eq!(is_zero_divisor_pair(&x, &yp), Ok(true));

    // v/3 and v/3 + 2^-60 e4 have identical bit patterns, and e4 is 0xc010000000000000.
    assert_eq!(yc[4].to_bits(), 0xc010_0000_0000_0000);
    let mut nudged = yc;
    nudged[4] += 2.0f64.powi(-60);
    assert_eq!(nudged[4].to_bits(), yc[4].to_bits());
    for i in 0..16 {
        assert_eq!(nudged[i].to_bits(), yc[i].to_bits(), "coordinate {i}");
    }
}

/// T16 — the extremal finite suite, the same in debug and in release.
#[test]
fn t16_extremal_finite_suite() {
    let x_max = CayleyDickson::<64>::new([f64::MAX; 64]);
    let subnormal = f64::from_bits(1);
    let x_min = CayleyDickson::<64>::new([subnormal; 64]);

    assert_eq!(is_zero_divisor_pair(&x_max, &x_max.conj()), Ok(false));
    assert_eq!(
        classify_product(&x_max, &x_max.conj()),
        Ok(OmegaValue::Positive)
    );

    // A sedenion zero-divisor pair at full magnitude, at the least positive subnormal, and
    // mixed.
    let s = e::<16>(1) + e(10);
    let t = e::<16>(4) - e(15);
    assert_eq!(
        is_zero_divisor_pair(&(s * f64::MAX), &(t * f64::MAX)),
        Ok(true)
    );
    assert_eq!(
        is_zero_divisor_pair(&(s * subnormal), &(t * subnormal)),
        Ok(true)
    );
    assert_eq!(
        is_zero_divisor_pair(&(s * f64::MAX), &(t * subnormal)),
        Ok(true)
    );

    assert_eq!(is_zero_divisor_pair(&x_max, &e::<64>(2)), Ok(false));
    assert_eq!(is_zero_divisor_pair(&x_min, &x_min.conj()), Ok(false));
    // Zero is not a zero divisor.
    assert_eq!(
        is_zero_divisor_pair(&CayleyDickson::<64>::zero(), &x_max),
        Ok(false)
    );
}

/// T17 — non-finite coordinates and wrong lengths are errors, not panics.
#[test]
fn t17_non_finite_and_shapes() {
    let mut coords = [0.0f64; 16];
    coords[3] = f64::NAN;
    let x = CayleyDickson::<16>::new(coords);
    let y = e::<16>(1);
    assert!(matches!(
        is_zero_divisor_pair(&x, &y),
        Err(CayleyError::NonFiniteCoordinate { index: 3, .. })
    ));

    let mut coords = [0.0f64; 16];
    coords[0] = f64::INFINITY;
    let x = e::<16>(1);
    let y = CayleyDickson::<16>::new(coords);
    // x's coordinates come first: the first offender is y's coordinate 0, at flat index N.
    assert!(matches!(
        classify_product(&x, &y),
        Err(CayleyError::NonFiniteCoordinate { index: 16, .. })
    ));

    let short = [0.0f64; 15];
    assert_eq!(
        CayleyDickson::<16>::from_slice(&short),
        Err(CayleyError::DimensionMismatch {
            expected: 16,
            found: 15,
        })
    );
}

/// T18 — inverses and the identity.
#[test]
fn t18_inverse() {
    let x = e::<16>(0) + e(1);
    let expected = (e::<16>(0) - e(1)) * 0.5;
    assert_eq!(x.inverse(), Some(expected));

    assert_eq!(CayleyDickson::<16>::zero().inverse(), None);

    let x = CayleyDickson::<16>::new([
        1.0, -2.0, 3.0, -4.0, 5.0, -6.0, 7.0, -8.0, 9.0, -10.0, 11.0, -12.0, 13.0, -14.0, 15.0, 0.0,
    ]);
    assert_eq!(e::<16>(0).product(x), x);

    // A tiny nonzero norm whose reciprocal overflows `f64`: the inverse is still representable
    // when each coordinate is divided by the norm directly (PR #11 review round 1, P3).
    // 2^-520 by its bits (biased exponent 1023 − 520); its inverse is 2^520 (1023 + 520).
    let tiny = CayleyDickson::<2>::new([f64::from_bits((1023 - 520) << 52), 0.0]);
    let expected = CayleyDickson::<2>::new([f64::from_bits((1023 + 520) << 52), -0.0]);
    assert_eq!(tiny.inverse(), Some(expected));
    assert_eq!(tiny.inverse().map(|x| x.product(tiny)), Some(e::<2>(0)));
}

/// T22 — a carry past the operands' top limb that still fits the width is not an overflow
/// (PR #11 review round 1, P1 regression). Emitter: `[134217728, 134217728]·[1, 1]` is
/// `268435456e1` (the imaginary sum `2^2175 + 2^2175 = 2^2176` carries into limb 34, which is
/// the operands' top); `[i64::MIN, i64::MIN]·[1, 1]` is `-18446744073709551616e1`.
#[test]
fn t22_intra_width_carry_is_not_overflow() {
    let x = CayleyDickson::<2>::new([134_217_728.0; 2]);
    let y = CayleyDickson::<2>::new([1.0; 2]);
    assert_eq!(x.product(y), CayleyDickson::<2>::new([0.0, 268_435_456.0]));
    assert_eq!(classify_product(&x, &y), Ok(OmegaValue::Positive));
    assert_eq!(is_zero_divisor_pair(&x, &y), Ok(false));
    assert_eq!(zero_divisor_pair_exact(&[i64::MIN; 2], &[1; 2]), Ok(false));
}
