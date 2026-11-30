// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0

//! Elements of a Cayley-Dickson algebra: the BDI product, conjugation and the norm.

use core::ops::{Add, Mul, Sub};

use crate::error::CayleyError;
use crate::rung::Rung;
use crate::MAX_DIMENSION;

/// An element of the Cayley-Dickson algebra of dimension `N`.
///
/// Coordinates are flat and 0-based, `e₀ = 1`. The product is Biss-Dugger-Isaksen Def. 2.1,
/// `(a,b)(c,d) = (a c − d̄ b, d a + b c̄)`, applied recursively to halves of the flat array.
///
/// `N` must be a power of two no larger than [`MAX_DIMENSION`]; every construction path forces
/// a `const` assertion, so an invalid `N` is a compile error (`E0080`) rather than a runtime
/// failure.
///
/// Multiplication is rounded `f64` arithmetic. Use
/// [`is_zero_divisor_pair`](crate::is_zero_divisor_pair) and
/// [`classify_product`](crate::classify_product) when the question is exact: they decide on
/// the dyadic values the stored coordinates *are*.
///
/// # Examples
///
/// ```
/// use thatch_cayley::CayleyDickson;
///
/// let i = CayleyDickson::<4>::unit(1).unwrap();
/// let j = CayleyDickson::<4>::unit(2).unwrap();
/// let k = CayleyDickson::<4>::unit(3).unwrap();
/// assert_eq!(i.product(j), k);
/// assert_eq!(j.product(i), CayleyDickson::zero() - k);
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CayleyDickson<const N: usize>([f64; N]);

impl<const N: usize> CayleyDickson<N> {
    /// Compile-time guard, internal to the crate, forced on every construction path below and
    /// in the raw integer entry point of `classify` (`let () = CayleyDickson::<N>::CHECK;`).
    ///
    /// An invalid instantiated `N` fails with `E0080` during codegen; a metadata-only
    /// `cargo check` may accept the call, which is why the `compile_fail` doctest on [`new`]
    /// runs under `cargo test`.
    ///
    /// [`new`]: CayleyDickson::new
    pub(super) const CHECK: () = assert!(N.is_power_of_two() && N <= MAX_DIMENSION);

    /// The rung of this dimension. An invalid `N` panics at compile time (`E0080`).
    pub const RUNG: Rung = match N {
        1 => Rung::Real,
        2 => Rung::Complex,
        4 => Rung::Quaternion,
        8 => Rung::Octonion,
        16 => Rung::Sedenion,
        32 => Rung::Trigintaduonion,
        64 => Rung::Sexagintaquattuorion,
        _ => panic!("N is not a Cayley-Dickson dimension"),
    };

    /// The element with the given coordinates.
    ///
    /// `N` must be a power of two no larger than 64.
    ///
    /// ```compile_fail,E0080
    /// use thatch_cayley::CayleyDickson;
    ///
    /// // 3 is not a power of two: the const guard rejects the instantiation.
    /// let bad = CayleyDickson::<3>::new([0.0; 3]);
    /// ```
    pub const fn new(coords: [f64; N]) -> Self {
        let () = Self::CHECK;
        CayleyDickson(coords)
    }

    /// The element filling `coords`, or [`CayleyError::DimensionMismatch`] when the slice
    /// does not have `N` coordinates. Construction checks shape only: non-finite coordinates
    /// are accepted here and rejected, with their index, by the exact classifiers.
    pub fn from_slice(coords: &[f64]) -> Result<Self, CayleyError> {
        let () = Self::CHECK;
        if coords.len() != N {
            return Err(CayleyError::DimensionMismatch {
                expected: N,
                found: coords.len(),
            });
        }
        let mut flat = [0.0f64; N];
        let mut i = 0;
        while i < N {
            flat[i] = coords[i];
            i += 1;
        }
        Ok(CayleyDickson(flat))
    }

    /// The coordinates, flat and 0-based.
    pub const fn coords(self) -> [f64; N] {
        self.0
    }

    /// The additive identity.
    pub const fn zero() -> Self {
        let () = Self::CHECK;
        CayleyDickson([0.0; N])
    }

    /// `eᵢ` for `i < N`, or `None`; the index is checked before indexing, so an out-of-range
    /// call at runtime does not panic.
    pub const fn unit(i: usize) -> Option<Self> {
        let () = Self::CHECK;
        if i >= N {
            return None;
        }
        let mut flat = [0.0f64; N];
        flat[i] = 1.0;
        Some(CayleyDickson(flat))
    }

    /// Whether every coordinate is zero (`-0.0` counts as zero).
    pub fn is_zero(self) -> bool {
        self.0.iter().all(|&c| c == 0.0)
    }

    /// The BDI product: `(a,b)(c,d) = (a c − d̄ b, d a + b c̄)` on halves of the flat array.
    pub fn product(self, rhs: Self) -> Self {
        let mut out = [0.0f64; N];
        mul(&self.0, &rhs.0, &mut out);
        CayleyDickson(out)
    }

    /// The conjugate `(a,b)* = (a*, −b)`.
    pub fn conj(self) -> Self {
        let mut out = [0.0f64; N];
        conj_into(&self.0, &mut out);
        CayleyDickson(out)
    }

    /// The quadratic form `N(x) = Σ xᵢ²`; its square root is the norm.
    pub fn norm(self) -> f64 {
        self.0.iter().map(|c| c * c).sum()
    }

    /// The inverse `x̄ / N(x)`, or `None` when `N(x)` is zero or non-finite.
    pub fn inverse(self) -> Option<Self> {
        let n = self.norm();
        if n == 0.0 || !n.is_finite() {
            return None;
        }
        // Divide each coordinate directly: `1 / n` can overflow to infinity for a tiny
        // nonzero norm whose inverse is still representable (`n = 2^-1040` → `2^1040`).
        let mut coords = self.conj().0;
        let mut i = 0;
        while i < N {
            coords[i] /= n;
            i += 1;
        }
        Some(CayleyDickson(coords))
    }
}

impl<const N: usize> Add for CayleyDickson<N> {
    type Output = CayleyDickson<N>;

    fn add(self, rhs: Self) -> Self {
        let mut out = self.0;
        let mut i = 0;
        while i < N {
            out[i] += rhs.0[i];
            i += 1;
        }
        CayleyDickson(out)
    }
}

impl<const N: usize> Sub for CayleyDickson<N> {
    type Output = CayleyDickson<N>;

    fn sub(self, rhs: Self) -> Self {
        let mut out = self.0;
        let mut i = 0;
        while i < N {
            out[i] -= rhs.0[i];
            i += 1;
        }
        CayleyDickson(out)
    }
}

impl<const N: usize> Mul<f64> for CayleyDickson<N> {
    type Output = CayleyDickson<N>;

    fn mul(self, rhs: f64) -> Self {
        let mut out = self.0;
        let mut i = 0;
        while i < N {
            out[i] *= rhs;
            i += 1;
        }
        CayleyDickson(out)
    }
}

/// `out = a b` for the CD product on `a.len()` coordinates, by recursive halving.
fn mul(lhs: &[f64], rhs: &[f64], out: &mut [f64]) {
    let n = lhs.len();
    if n == 1 {
        out[0] = lhs[0] * rhs[0];
        return;
    }
    let h = n / 2;
    // Conjugates of the right factor's halves: `(a c − d̄ b, d a + b c̄)`.
    let mut cconj = [0.0f64; MAX_DIMENSION];
    let mut dconj = [0.0f64; MAX_DIMENSION];
    conj_into(&rhs[..h], &mut cconj[..h]);
    conj_into(&rhs[h..], &mut dconj[..h]);

    let mut acc = [0.0f64; MAX_DIMENSION];
    let mut tmp = [0.0f64; MAX_DIMENSION];

    mul(&lhs[..h], &rhs[..h], &mut acc[..h]);
    mul(&dconj[..h], &lhs[h..], &mut tmp[..h]);
    let mut i = 0;
    while i < h {
        out[i] = acc[i] - tmp[i];
        i += 1;
    }

    mul(&rhs[h..], &lhs[..h], &mut acc[..h]);
    mul(&lhs[h..], &cconj[..h], &mut tmp[..h]);
    let mut i = 0;
    while i < h {
        out[h + i] = acc[i] + tmp[i];
        i += 1;
    }
}

/// `dst = src*` for `(a,b)* = (a*, −b)` on halves of the flat array.
fn conj_into(src: &[f64], dst: &mut [f64]) {
    let n = src.len();
    if n == 1 {
        dst[0] = src[0];
        return;
    }
    let h = n / 2;
    conj_into(&src[..h], &mut dst[..h]);
    let mut i = h;
    while i < n {
        dst[i] = -src[i];
        i += 1;
    }
}
