// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0

//! Exact zero-divisor classification on the stored dyadic values.

use thatch_core::OmegaValue;

use crate::algebra::CayleyDickson;
use crate::error::CayleyError;
use crate::exact::{self, Int};
use crate::MAX_DIMENSION;

/// Exact: are the *stored* `f64` values a zero-divisor pair? Both nonzero and the exact
/// product zero — the standard definition (a zero divisor is a nonzero element that
/// annihilates some nonzero element). `Err` on NaN or infinite coordinates, or on the
/// unreachable arithmetic overflow.
pub fn is_zero_divisor_pair<const N: usize>(
    x: &CayleyDickson<N>,
    y: &CayleyDickson<N>,
) -> Result<bool, CayleyError> {
    let () = CayleyDickson::<N>::CHECK;
    let (lx, ly) = lift_pair(x, y)?;
    if all_zero(&lx) || all_zero(&ly) {
        return Ok(false);
    }
    product_is_zero(&lx, &ly)
}

/// The same decision for exact integer coordinates (the fixtures' entry point); forces
/// `let () = CayleyDickson::<N>::CHECK;` (the guard is `pub(super)`, visible here).
pub fn zero_divisor_pair_exact<const N: usize>(
    x: &[i64; N],
    y: &[i64; N],
) -> Result<bool, CayleyError> {
    let () = CayleyDickson::<N>::CHECK;
    let mut lx = [Int::ZERO; N];
    let mut ly = [Int::ZERO; N];
    let mut i = 0;
    while i < N {
        lx[i] = Int::from_i64(x[i]);
        ly[i] = Int::from_i64(y[i]);
        i += 1;
    }
    if all_zero(&lx) || all_zero(&ly) {
        return Ok(false);
    }
    product_is_zero(&lx, &ly)
}

/// The Ω tag of a product, as a Cayley-specific encoding of the core's `OmegaValue`:
///
/// * `StructuralZero` — the exact product is zero: *trivially* (a factor is zero — the
///   algebra's own zero absorbs) or *nontrivially* (a zero-divisor pair — zero is reached from
///   two nonzero factors, which cannot happen below 16);
/// * `Positive` — the exact product is exactly nonzero;
/// * `GeometricZero` — never: it means "a correctly dimensioned but empty intersection" in the
///   core, which has no analogue for a closed product;
/// * `Underdetermined` — never: finite inputs decide exactly; non-finite inputs are an error.
///
/// Both factors must be nonzero for the *pair* predicate ([`is_zero_divisor_pair`]); the *tag*
/// does not require it.
pub fn classify_product<const N: usize>(
    x: &CayleyDickson<N>,
    y: &CayleyDickson<N>,
) -> Result<OmegaValue, CayleyError> {
    let () = CayleyDickson::<N>::CHECK;
    let (lx, ly) = lift_pair(x, y)?;
    if product_is_zero(&lx, &ly)? {
        Ok(OmegaValue::StructuralZero)
    } else {
        Ok(OmegaValue::Positive)
    }
}

/// The dyadic lift of two elements: `x`'s coordinates first, then `y`'s, so the reported index
/// is the flat index over `x` then `y`.
fn lift_pair<const N: usize>(
    x: &CayleyDickson<N>,
    y: &CayleyDickson<N>,
) -> Result<([Int; N], [Int; N]), CayleyError> {
    let xs = x.coords();
    let ys = y.coords();
    let mut lx = [Int::ZERO; N];
    let mut ly = [Int::ZERO; N];
    let mut i = 0;
    while i < N {
        match Int::lift(xs[i]) {
            Some(lifted) => lx[i] = lifted,
            None => {
                return Err(CayleyError::NonFiniteCoordinate {
                    index: i,
                    value: xs[i],
                })
            }
        }
        i += 1;
    }
    let mut i = 0;
    while i < N {
        match Int::lift(ys[i]) {
            Some(lifted) => ly[i] = lifted,
            None => {
                return Err(CayleyError::NonFiniteCoordinate {
                    index: N + i,
                    value: ys[i],
                })
            }
        }
        i += 1;
    }
    Ok((lx, ly))
}

/// Whether the exact product of two lifted vectors is zero.
fn product_is_zero<const N: usize>(lx: &[Int; N], ly: &[Int; N]) -> Result<bool, CayleyError> {
    let mut out = [Int::ZERO; MAX_DIMENSION];
    exact::cd_product(&lx[..], &ly[..], &mut out[..N])?;
    Ok(out[..N].iter().all(Int::is_zero))
}

/// Whether every lifted coordinate is zero.
fn all_zero<const N: usize>(lifted: &[Int; N]) -> bool {
    lifted.iter().all(Int::is_zero)
}
