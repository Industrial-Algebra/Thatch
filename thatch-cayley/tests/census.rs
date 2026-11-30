// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0

//! The normalized two-term unit census: counts, first witnesses, and the Ω tags.

use std::collections::{BTreeMap, BTreeSet};

use thatch_cayley::{
    classify_product, is_zero_divisor_pair, zero_divisor_pair_exact, CayleyDickson, Rung,
    TwoTermUnitWitnesses, Witness,
};
use thatch_core::OmegaValue;

fn e<const N: usize>(i: usize) -> CayleyDickson<N> {
    CayleyDickson::unit(i).expect("index in range")
}

/// SplitMix64: the generator behind every seeded fixture.
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn census(rung: Rung) -> Vec<Witness> {
    TwoTermUnitWitnesses::new(rung).collect()
}

/// The left supports the census is expected to draw from: `{(i, h+j)}` with `1 ≤ i, j ≤ h−1`,
/// `i ≠ j`.
fn expected_left_supports(rung: Rung) -> BTreeSet<(usize, usize)> {
    let h = rung.dimension() / 2;
    let mut set = BTreeSet::new();
    for i in 1..h {
        for j in 1..h {
            if i != j {
                set.insert((i, h + j));
            }
        }
    }
    set
}

/// One row of the census table.
struct CensusCase {
    rung: Rung,
    pairs: usize,
    left_supports: usize,
    spread: Option<(usize, usize)>,
}

/// T19 — the census counts, supports and per-left spread.
#[test]
fn t19_census_counts() {
    let cases = [
        CensusCase {
            rung: Rung::Octonion,
            pairs: 0,
            left_supports: 0,
            spread: None,
        },
        CensusCase {
            rung: Rung::Sedenion,
            pairs: 168,
            left_supports: 42,
            spread: Some((4, 4)),
        },
        CensusCase {
            rung: Rung::Trigintaduonion,
            pairs: 1_848,
            left_supports: 210,
            spread: Some((4, 12)),
        },
        CensusCase {
            rung: Rung::Sexagintaquattuorion,
            pairs: 15_960,
            left_supports: 930,
            spread: Some((4, 28)),
        },
    ];

    for CensusCase {
        rung,
        pairs,
        left_supports,
        spread,
    } in cases
    {
        let witnesses = census(rung);

        let lefts: BTreeSet<(usize, usize)> = witnesses.iter().map(|w| w.left).collect();
        let rights: BTreeSet<(usize, usize)> = witnesses.iter().map(|w| w.right).collect();
        assert_eq!(witnesses.len(), pairs, "pairs at {rung:?}");
        assert_eq!(lefts.len(), left_supports, "left supports at {rung:?}");
        assert_eq!(rights, lefts, "right supports equal left at {rung:?}");

        // At dimensions 16, 32 and 64 every left support is one of `{(i, h+j)}` with `i ≠ j`,
        // and that set is exhausted. Below 16 the census is empty and the shape does not apply.
        let h = rung.dimension() / 2;
        if rung.dimension() >= 16 {
            let predicted = (h - 1) * (h - 2);
            assert_eq!(predicted, left_supports, "(h−1)(h−2) at {rung:?}");
            assert_eq!(lefts, expected_left_supports(rung), "shape at {rung:?}");
        }

        // e₀ is never in a support.
        for witness in &witnesses {
            assert_ne!(witness.left.0, 0, "e₀ in a left support");
            assert_ne!(witness.left.1, 0, "e₀ in a left support");
            assert_ne!(witness.right.0, 0, "e₀ in a right support");
            assert_ne!(witness.right.1, 0, "e₀ in a right support");
        }

        // Per-left spread.
        let mut per_left: BTreeMap<(usize, usize), usize> = BTreeMap::new();
        for witness in &witnesses {
            *per_left.entry(witness.left).or_insert(0) += 1;
        }
        if let Some((min, max)) = spread {
            assert_eq!(per_left.len(), left_supports);
            let counts: Vec<usize> = per_left.values().copied().collect();
            assert_eq!(counts.iter().min().copied(), Some(min), "min at {rung:?}");
            assert_eq!(counts.iter().max().copied(), Some(max), "max at {rung:?}");
        } else {
            assert!(per_left.is_empty());
        }
    }

    // Below the sedenions the census is empty, even though the shape formula would predict six
    // left supports at dimension 8: the octonions are a division algebra.
    assert!(census(Rung::Octonion).is_empty());
    assert_eq!(expected_left_supports(Rung::Octonion).len(), 6);
    assert!(census(Rung::Quaternion).is_empty());
    assert!(census(Rung::Complex).is_empty());
    assert!(census(Rung::Real).is_empty());
}

/// T20 — the first witness of each rung, and its exact product.
#[test]
fn t20_first_witnesses() {
    let first = TwoTermUnitWitnesses::new(Rung::Sedenion).next();
    assert_eq!(
        first,
        Some(Witness {
            left: (1, 10),
            right: (4, 15),
            sign: -1,
        })
    );
    // (e₁+e₁₀)(e₄−e₁₅) = 0.
    let x = e::<16>(1) + e(10);
    let y = e::<16>(4) - e(15);
    assert_eq!(x.product(y), CayleyDickson::<16>::zero());

    let first = TwoTermUnitWitnesses::new(Rung::Trigintaduonion).next();
    assert_eq!(
        first,
        Some(Witness {
            left: (1, 18),
            right: (4, 23),
            sign: -1,
        })
    );
    // (e₁+e₁₈)(e₄−e₂₃) = 0.
    let x = e::<32>(1) + e(18);
    let y = e::<32>(4) - e(23);
    assert_eq!(x.product(y), CayleyDickson::<32>::zero());

    let first = TwoTermUnitWitnesses::new(Rung::Sexagintaquattuorion).next();
    assert_eq!(
        first,
        Some(Witness {
            left: (1, 34),
            right: (4, 39),
            sign: -1,
        })
    );
    // (e₁+e₃₄)(e₄−e₃₉) = 0.
    let x = e::<64>(1) + e(34);
    let y = e::<64>(4) - e(39);
    assert_eq!(x.product(y), CayleyDickson::<64>::zero());

    // The sedenion census contains (3, 10), (6, 15), −1.
    let witnesses = census(Rung::Sedenion);
    let named = Witness {
        left: (3, 10),
        right: (6, 15),
        sign: -1,
    };
    assert!(witnesses.contains(&named));

    // Every sedenion witness is a zero-divisor pair under the rounded product too: the
    // coordinates are 0, ±1, so every partial product is a small integer and exact in `f64`.
    for witness in census(Rung::Sedenion) {
        let mut xc = [0.0f64; 16];
        xc[witness.left.0] = 1.0;
        xc[witness.left.1] = 1.0;
        let mut yc = [0.0f64; 16];
        yc[witness.right.0] = 1.0;
        yc[witness.right.1] = witness.sign as f64;
        let product = CayleyDickson::<16>::new(xc).product(CayleyDickson::<16>::new(yc));
        assert_eq!(product, CayleyDickson::<16>::zero(), "{witness:?}");
    }
}

/// Both pair APIs, at the same witness.
fn both_pair_apis<const N: usize>(witnesses: &[Witness]) {
    for witness in witnesses {
        let mut xc = [0.0f64; N];
        xc[witness.left.0] = 1.0;
        xc[witness.left.1] = 1.0;
        let mut yc = [0.0f64; N];
        yc[witness.right.0] = 1.0;
        yc[witness.right.1] = witness.sign as f64;
        let x = CayleyDickson::<N>::new(xc);
        let y = CayleyDickson::<N>::new(yc);
        assert_eq!(is_zero_divisor_pair(&x, &y), Ok(true), "{witness:?}");

        let mut xi = [0i64; N];
        xi[witness.left.0] = 1;
        xi[witness.left.1] = 1;
        let mut yi = [0i64; N];
        yi[witness.right.0] = 1;
        yi[witness.right.1] = witness.sign as i64;
        assert_eq!(zero_divisor_pair_exact(&xi, &yi), Ok(true), "{witness:?}");
    }
}

/// T21 — the Ω tags, and the agreement of the iterator with both pair APIs.
#[test]
fn t21_omega_tags() {
    // Trivial annihilation: a zero factor absorbs, and it is not a zero divisor.
    assert_eq!(
        classify_product(&CayleyDickson::<16>::zero(), &e::<16>(1)),
        Ok(OmegaValue::StructuralZero)
    );
    assert_eq!(
        is_zero_divisor_pair(&CayleyDickson::<16>::zero(), &e::<16>(1)),
        Ok(false)
    );

    // The identity is not zero, so e₀ · e₁ is positive.
    assert_eq!(
        classify_product(&e::<16>(0), &e::<16>(1)),
        Ok(OmegaValue::Positive)
    );
    assert_eq!(
        classify_product(&(e::<16>(1) + e::<16>(10)), &e::<16>(4)),
        Ok(OmegaValue::Positive)
    );

    // A nontrivial zero-divisor pair.
    let x = e::<16>(3) + e(10);
    let y = e::<16>(6) - e(15);
    assert_eq!(classify_product(&x, &y), Ok(OmegaValue::StructuralZero));

    // At dimension 8 every seeded nonzero integer pair is positive and no zero divisor.
    let mut state = 2026u64;
    for _ in 0..100 {
        let mut xc = [0.0f64; 8];
        let mut yc = [0.0f64; 8];
        for slot in xc.iter_mut() {
            *slot = (((splitmix64(&mut state) >> 33) % 9) as i32 - 4) as f64;
        }
        for slot in yc.iter_mut() {
            *slot = (((splitmix64(&mut state) >> 33) % 9) as i32 - 4) as f64;
        }
        xc[0] = 1.0;
        yc[0] = 1.0;
        let x = CayleyDickson::<8>::new(xc);
        let y = CayleyDickson::<8>::new(yc);
        assert!(!x.is_zero() && !y.is_zero());
        assert_eq!(classify_product(&x, &y), Ok(OmegaValue::Positive));
        assert_eq!(is_zero_divisor_pair(&x, &y), Ok(false));
    }

    // Both pair APIs return Ok(true) for every census witness.
    both_pair_apis::<16>(&census(Rung::Sedenion));
    both_pair_apis::<32>(&census(Rung::Trigintaduonion));
    both_pair_apis::<64>(&census(Rung::Sexagintaquattuorion));
}
