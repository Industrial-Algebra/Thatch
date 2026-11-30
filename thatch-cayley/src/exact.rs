// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0

//! Exact arithmetic for the zero-divisor classifier.
//!
//! # The dyadic lift
//!
//! A finite `f64` is a dyadic rational. Reading the raw bit pattern — one sign bit, the 11-bit
//! raw exponent field `E`, the 52-bit fraction `f` — the value is `±m · 2^(E − 1075)` with
//! `m = 2^52 + f` for `E ≥ 1` (normals) and `±f · 2^(−1074)` for `E = 0` (subnormals).
//! Scaled by `2^1074` — one common scale for every coordinate — the integer coordinate is
//! `±m · 2^(E − 1)` for normals and `±f` for subnormals, so magnitudes stay below `2^2098`
//! (`f64::MAX` has `E = 2046` and lifts to `(2^53 − 1) · 2^2045`). `-0.0` and `0.0` both lift
//! to the integer 0 (canonicalised). NaN and ±∞ are rejected before lifting.
//!
//! Because the scale is common, "the exact product is zero" is decided by integer arithmetic
//! alone: multiply the lifts, and every product coordinate is zero iff every true coordinate is.
//!
//! # Width proof
//!
//! Multiplication is applied **only to lifted leaves**; every other step is conjugation (sign
//! flips), add, sub, or negate. At recursion dimension `m`, each coordinate of a partial or
//! final result is a signed sum of at most `m` leaf products: an output coordinate combines two
//! sub-results of dimension `m / 2` (≤ `m / 2` leaf products each). With leaf magnitudes
//! `< 2^2098`, a leaf product is `< 2^4196` and the final sum (`m = 64`) is
//! `< 2^(4196 + 6) = 2^4202` — 4,202 magnitude bits, 22 bits spare in 66 limbs. A carry out of
//! the top limb is therefore unreachable; it is nevertheless **detected and returned as
//! [`CayleyError::ExactArithmeticOverflow`] in both profiles** (never a panic, never silent
//! truncation). Sums are never fed back into a multiplication.

use crate::error::CayleyError;
use crate::MAX_DIMENSION;

/// 66 `u64` limbs: 4,224 bits of magnitude.
const LIMBS: usize = 66;

/// Scratch space for one exact product, in [`Int`] units. The recursion consumes `3n` units at
/// the top level and `S(n) = 3n + S(n / 2) < 6n` in total, so `7n ≤ 7 · MAX_DIMENSION` suffices.
const SCRATCH: usize = 7 * MAX_DIMENSION;

/// A fixed-width signed integer: sign and 66 little-endian `u64` limbs of magnitude.
///
/// Zero is canonical: `neg` is `false` whenever the magnitude is zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Int {
    neg: bool,
    mag: [u64; LIMBS],
}

impl Int {
    /// The integer zero.
    pub(crate) const ZERO: Int = Int {
        neg: false,
        mag: [0; LIMBS],
    };

    /// The integer `value · 2^1074` for a finite `value`; `None` for NaN and ±∞.
    pub(crate) fn lift(value: f64) -> Option<Int> {
        let (neg, mantissa, shift) = decode(value)?;
        if mantissa == 0 {
            return Some(Int::ZERO);
        }
        let limb = (shift / 64) as usize;
        let offset = shift % 64;
        let mut mag = [0u64; LIMBS];
        // `mantissa < 2^53` and `offset < 64`, so the shifted value fits a `u128`.
        let wide = (mantissa as u128) << offset;
        mag[limb] = wide as u64;
        let high = (wide >> 64) as u64;
        if high != 0 {
            mag[limb + 1] = high;
        }
        Some(Int { neg, mag })
    }

    /// The integer `value` (`i64` magnitudes fit a single limb).
    pub(crate) fn from_i64(value: i64) -> Int {
        let magnitude = value.unsigned_abs();
        let mut mag = [0u64; LIMBS];
        mag[0] = magnitude;
        Int {
            neg: value < 0 && magnitude != 0,
            mag,
        }
    }

    /// The index one past the highest nonzero limb (0 for zero).
    fn top(&self) -> usize {
        let mut i = LIMBS;
        while i > 0 {
            if self.mag[i - 1] != 0 {
                return i;
            }
            i -= 1;
        }
        0
    }

    /// Whether the integer is zero.
    pub(crate) fn is_zero(&self) -> bool {
        self.mag.iter().all(|&limb| limb == 0)
    }

    /// The additive inverse, canonicalised.
    pub(crate) fn neg(&self) -> Int {
        if self.is_zero() {
            return Int::ZERO;
        }
        Int {
            neg: !self.neg,
            mag: self.mag,
        }
    }

    /// `self · rhs`, or [`CayleyError::ExactArithmeticOverflow`] if a carry escaped the width.
    pub(crate) fn mul(&self, rhs: &Int) -> Result<Int, CayleyError> {
        if self.is_zero() || rhs.is_zero() {
            return Ok(Int::ZERO);
        }
        let mut wide = [0u64; 2 * LIMBS];
        let top_left = self.top();
        let top_rhs = rhs.top();
        let mut i = 0;
        while i < top_left {
            let left = self.mag[i] as u128;
            if left != 0 {
                let mut carry = 0u128;
                let mut j = 0;
                while j < top_rhs {
                    // (B−1)² + 2(B−1) = B² − 1 for B = 2^64, so the accumulator cannot wrap.
                    // A zero limb contributes nothing but the carry, which skips the multiply.
                    let right = rhs.mag[j] as u128;
                    let acc = if right == 0 {
                        (wide[i + j] as u128) + carry
                    } else {
                        left * right + (wide[i + j] as u128) + carry
                    };
                    wide[i + j] = acc as u64;
                    carry = acc >> 64;
                    j += 1;
                }
                let mut idx = i + top_rhs;
                while carry != 0 {
                    if idx >= 2 * LIMBS {
                        return Err(CayleyError::ExactArithmeticOverflow);
                    }
                    let acc = (wide[idx] as u128) + carry;
                    wide[idx] = acc as u64;
                    carry = acc >> 64;
                    idx += 1;
                }
            }
            i += 1;
        }
        let mut mag = [0u64; LIMBS];
        let mut k = 0;
        while k < LIMBS {
            mag[k] = wide[k];
            k += 1;
        }
        while k < 2 * LIMBS {
            if wide[k] != 0 {
                return Err(CayleyError::ExactArithmeticOverflow);
            }
            k += 1;
        }
        Ok(Int {
            neg: self.neg != rhs.neg,
            mag,
        })
    }

    /// `self + rhs`, or [`CayleyError::ExactArithmeticOverflow`] if a carry escaped the width.
    pub(crate) fn add(&self, rhs: &Int) -> Result<Int, CayleyError> {
        if self.is_zero() {
            return Ok(*rhs);
        }
        if rhs.is_zero() {
            return Ok(*self);
        }
        let left_top = self.top();
        let right_top = rhs.top();
        let top = if left_top > right_top {
            left_top
        } else {
            right_top
        };
        if self.neg == rhs.neg {
            match mag_add(&self.mag, &rhs.mag, top) {
                Some(mag) => Ok(Int {
                    neg: self.neg && !mag.iter().all(|&limb| limb == 0),
                    mag,
                }),
                None => Err(CayleyError::ExactArithmeticOverflow),
            }
        } else if mag_cmp(&self.mag, &rhs.mag) == core::cmp::Ordering::Less {
            Ok(canonical(rhs.neg, mag_sub(&rhs.mag, &self.mag, top)))
        } else {
            Ok(canonical(self.neg, mag_sub(&self.mag, &rhs.mag, top)))
        }
    }

    /// `self − rhs`, or [`CayleyError::ExactArithmeticOverflow`] if a carry escaped the width.
    pub(crate) fn sub(&self, rhs: &Int) -> Result<Int, CayleyError> {
        self.add(&rhs.neg())
    }
}

/// A canonical integer: the sign is dropped when the magnitude is zero.
fn canonical(neg: bool, mag: [u64; LIMBS]) -> Int {
    Int {
        neg: neg && !mag.iter().all(|&limb| limb == 0),
        mag,
    }
}

/// The exact dyadic decomposition of a finite `f64`: (sign, mantissa, shift) with
/// `value = ±mantissa · 2^(shift − 1074)`.
fn decode(value: f64) -> Option<(bool, u64, u32)> {
    let bits = value.to_bits();
    let neg = bits >> 63 == 1;
    let raw_exponent = ((bits >> 52) & 0x7ff) as u32;
    let fraction = bits & ((1u64 << 52) - 1);
    if raw_exponent == 0x7ff {
        return None; // NaN or ±∞
    }
    if raw_exponent == 0 {
        Some((neg, fraction, 0))
    } else {
        Some((neg, (1u64 << 52) | fraction, raw_exponent - 1))
    }
}

/// `a + b` on magnitudes, or `None` if a carry escaped the 66-limb width. `top` is the
/// operands' occupied length; a carry out of limb `top − 1` lands in limb `top`, which is
/// inside the width whenever `top < LIMBS` (PR #11 review round 1, P1).
fn mag_add(a: &[u64; LIMBS], b: &[u64; LIMBS], top: usize) -> Option<[u64; LIMBS]> {
    let mut out = [0u64; LIMBS];
    let mut carry = 0u64;
    let mut i = 0;
    while i < top {
        let (partial, first) = a[i].overflowing_add(b[i]);
        let (sum, second) = partial.overflowing_add(carry);
        out[i] = sum;
        // At most one of the two additions wraps: if `first` wrapped, `partial ≤ B − 2`.
        carry = (first as u64) + (second as u64);
        i += 1;
    }
    if carry != 0 {
        if top == LIMBS {
            return None;
        }
        out[top] = carry;
    }
    Some(out)
}

/// The sign of `a` versus `b`, comparing magnitudes.
fn mag_cmp(a: &[u64; LIMBS], b: &[u64; LIMBS]) -> core::cmp::Ordering {
    let mut i = LIMBS;
    while i > 0 {
        i -= 1;
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    core::cmp::Ordering::Equal
}

/// `a − b` on magnitudes, for `a ≥ b`.
fn mag_sub(a: &[u64; LIMBS], b: &[u64; LIMBS], top: usize) -> [u64; LIMBS] {
    let mut out = [0u64; LIMBS];
    let mut borrow = 0u64;
    let mut i = 0;
    while i < top {
        let (partial, first) = a[i].overflowing_sub(b[i]);
        let (diff, second) = partial.overflowing_sub(borrow);
        out[i] = diff;
        // At most one of the two subtractions borrows: if `first` borrowed, `partial ≥ 1`.
        borrow = (first as u64) | (second as u64);
        i += 1;
    }
    out
}

/// The exact Cayley-Dickson product of two lifted vectors, written into `out`.
///
/// The three arguments must share one length, a power of two no larger than [`MAX_DIMENSION`].
pub(crate) fn cd_product(lhs: &[Int], rhs: &[Int], out: &mut [Int]) -> Result<(), CayleyError> {
    let mut scratch = [Int::ZERO; SCRATCH];
    mul(lhs, rhs, out, &mut scratch)
}

/// `out = a b` for the CD product, by recursive halving.
fn mul(lhs: &[Int], rhs: &[Int], out: &mut [Int], scratch: &mut [Int]) -> Result<(), CayleyError> {
    let n = lhs.len();
    if n == 1 {
        out[0] = lhs[0].mul(&rhs[0])?;
        return Ok(());
    }
    if slice_is_zero(lhs) || slice_is_zero(rhs) {
        // A zero factor annihilates: fill and skip the recursion entirely.
        let mut i = 0;
        while i < n {
            out[i] = Int::ZERO;
            i += 1;
        }
        return Ok(());
    }
    let h = n / 2;
    // Six half-width buffers: the two conjugates, the four partial products.
    let (cconj, rest) = scratch.split_at_mut(h);
    let (dconj, rest) = rest.split_at_mut(h);
    let (ac, rest) = rest.split_at_mut(h);
    let (db, rest) = rest.split_at_mut(h);
    let (da, rest) = rest.split_at_mut(h);
    let (bc, rest) = rest.split_at_mut(h);
    conj_into(&rhs[..h], cconj);
    conj_into(&rhs[h..], dconj);

    // First half: a c − d̄ b.
    mul(&lhs[..h], &rhs[..h], ac, rest)?;
    mul(dconj, &lhs[h..], db, rest)?;
    let mut i = 0;
    while i < h {
        out[i] = ac[i].sub(&db[i])?;
        i += 1;
    }

    // Second half: d a + b c̄.
    mul(&rhs[h..], &lhs[..h], da, rest)?;
    mul(&lhs[h..], cconj, bc, rest)?;
    let mut i = 0;
    while i < h {
        out[h + i] = da[i].add(&bc[i])?;
        i += 1;
    }
    Ok(())
}

/// Whether every integer in the slice is zero.
fn slice_is_zero(values: &[Int]) -> bool {
    values.iter().all(Int::is_zero)
}

/// `dst = src*` for `(a,b)* = (a*, −b)` on halves of the flat array.
fn conj_into(src: &[Int], dst: &mut [Int]) {
    let n = src.len();
    if n == 1 {
        dst[0] = src[0];
        return;
    }
    let h = n / 2;
    let (head, tail) = src.split_at(h);
    let (dhead, dtail) = dst.split_at_mut(h);
    conj_into(head, dhead);
    let mut i = 0;
    while i < h {
        dtail[i] = tail[i].neg();
        i += 1;
    }
}

#[cfg(test)]
impl Int {
    /// The number of significant bits of the magnitude (0 for zero).
    fn bit_len(&self) -> usize {
        let mut i = LIMBS;
        while i > 0 {
            i -= 1;
            if self.mag[i] != 0 {
                let high = self.mag[i];
                return 64 * i + (64 - high.leading_zeros() as usize);
            }
        }
        0
    }

    /// The exponent `k` when the magnitude is exactly `2^k`.
    fn pow2_exponent(&self) -> Option<usize> {
        let bit_len = self.bit_len();
        if bit_len == 0 {
            return None;
        }
        let mut ones = 0usize;
        for &limb in &self.mag {
            ones += limb.count_ones() as usize;
        }
        if ones == 1 {
            Some(bit_len - 1)
        } else {
            None
        }
    }

    /// The value as a `u64`, when it fits one.
    fn as_u64(&self) -> Option<u64> {
        if self.mag[1..].iter().any(|&limb| limb != 0) {
            return None;
        }
        Some(self.mag[0])
    }

    /// The integer `value`.
    fn from_u64(value: u64) -> Int {
        let mut mag = [0u64; LIMBS];
        mag[0] = value;
        Int { neg: false, mag }
    }

    /// `self · 2^bits`, or [`CayleyError::ExactArithmeticOverflow`] if a carry escaped the width.
    fn shl(&self, bits: usize) -> Result<Int, CayleyError> {
        if self.is_zero() {
            return Ok(Int::ZERO);
        }
        if self.bit_len() + bits > 64 * LIMBS {
            return Err(CayleyError::ExactArithmeticOverflow);
        }
        let limbs = bits / 64;
        let offset = (bits % 64) as u32;
        let mut shifted = [0u64; LIMBS];
        let mut i = 0;
        while i < LIMBS - limbs {
            shifted[i + limbs] = self.mag[i];
            i += 1;
        }
        if offset == 0 {
            return Ok(Int {
                neg: self.neg,
                mag: shifted,
            });
        }
        let mut mag = [0u64; LIMBS];
        let mut carry = 0u64;
        let mut k = 0;
        while k < LIMBS {
            let wide = ((shifted[k] as u128) << offset) | (carry as u128);
            mag[k] = wide as u64;
            carry = (wide >> 64) as u64;
            k += 1;
        }
        // The width check above rules out a carry out of the top limb.
        Ok(Int { neg: self.neg, mag })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// U1 — the lift reads the raw bit pattern of the stored value.
    #[test]
    fn u1_lift_reads_raw_bits() {
        // 1.0: sign 0, raw exponent E = 1023, fraction 0, m = 2^52 = 4503599627370496.
        let one = 1.0f64;
        let bits = one.to_bits();
        assert_eq!(bits >> 63, 0, "sign of 1.0");
        assert_eq!((bits >> 52) & 0x7ff, 1023, "raw exponent of 1.0");
        assert_eq!(bits & ((1u64 << 52) - 1), 0, "fraction of 1.0");
        let m = (1u64 << 52) | (bits & ((1u64 << 52) - 1));
        assert_eq!(m, 4503599627370496);
        // lift = m · 2^(E − 1) = 2^1074.
        let lifted = Int::lift(one).expect("finite");
        assert!(!lifted.neg);
        assert_eq!(lifted.pow2_exponent(), Some(1074));
        assert_eq!(lifted.bit_len(), 1075);

        // f64::MAX: E = 2046, a 2,098-bit lift.
        let max = f64::MAX;
        assert_eq!(
            (max.to_bits() >> 52) & 0x7ff,
            2046,
            "raw exponent of f64::MAX"
        );
        assert_eq!(Int::lift(max).expect("finite").bit_len(), 2098);

        // The least positive subnormal: E = 0, lift 1.
        let tiny = Int::lift(f64::from_bits(1)).expect("finite");
        assert_eq!(tiny.as_u64(), Some(1));
        // 3 · 2^-1074 lifts to 3.
        assert_eq!(
            Int::lift(3.0 * f64::from_bits(1)).expect("finite").as_u64(),
            Some(3)
        );
        // ±0.0 canonicalise to the integer 0, sign dropped.
        for zero in [0.0f64, -0.0f64] {
            let lifted = Int::lift(zero).expect("finite");
            assert!(lifted.is_zero());
            assert!(!lifted.neg);
        }
        // NaN and ±∞ do not lift.
        assert!(Int::lift(f64::NAN).is_none());
        assert!(Int::lift(f64::INFINITY).is_none());
        assert!(Int::lift(f64::NEG_INFINITY).is_none());
    }

    /// U2 — the extremal scalar: 64 coordinates at `f64::MAX`.
    #[test]
    fn u2_extremal_scalar_is_4202_bits() {
        let x = [Int::lift(f64::MAX).expect("finite"); MAX_DIMENSION];
        let mut conjugate = [Int::ZERO; MAX_DIMENSION];
        conj_into(&x, &mut conjugate);
        let mut out = [Int::ZERO; MAX_DIMENSION];
        cd_product(&x, &conjugate, &mut out).expect("no overflow");

        let zeros = out.iter().filter(|coord| coord.is_zero()).count();
        assert_eq!(zeros, 63);
        let scalar = out[0];
        assert!(!scalar.neg);
        assert_eq!(scalar.bit_len(), 4202);

        // scalar = (2^53 − 1)² · 2^4096.
        let m = Int::from_u64((1u64 << 53) - 1);
        let expected = m
            .mul(&m)
            .expect("no overflow")
            .shl(4096)
            .expect("no overflow");
        assert_eq!(scalar, expected);
        assert_ne!(scalar, Int::from_u64(64));
    }

    /// U3 — the same shape at the least positive subnormal, whose lift is the integer 1.
    #[test]
    fn u3_subnormal_scalar_is_64() {
        let x = [Int::lift(f64::from_bits(1)).expect("finite"); MAX_DIMENSION];
        let mut conjugate = [Int::ZERO; MAX_DIMENSION];
        conj_into(&x, &mut conjugate);
        let mut out = [Int::ZERO; MAX_DIMENSION];
        cd_product(&x, &conjugate, &mut out).expect("no overflow");

        let zeros = out.iter().filter(|coord| coord.is_zero()).count();
        assert_eq!(zeros, 63);
        let scalar = out[0];
        assert_eq!(scalar.as_u64(), Some(64));
        assert_eq!(scalar.bit_len(), 7);

        let m = Int::from_u64((1u64 << 53) - 1);
        let expected = m
            .mul(&m)
            .expect("no overflow")
            .shl(4096)
            .expect("no overflow");
        assert_ne!(scalar, expected);
    }

    /// U4 — the exact product of the T15 stored values, coordinate by coordinate (the
    /// integration test can only see the verdict; the arithmetic is private, so the pinned
    /// coordinates are asserted here). Lifted values are scaled by `2^1074` each, so the
    /// product is scaled by `2^2148`; the exact product is `2^-54` times the pinned
    /// coefficients, i.e. the coefficients scaled by `2^2094`.
    #[test]
    fn u4_t15_exact_product_coordinates() {
        let xc = [
            0.0, 1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 0.0,
        ];
        let vc = [
            0.0, 0.0, 0.0, 0.0, -12.0, -6.0, 8.0, -1.0, 0.0, -14.0, 7.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ];
        let pinned = [7i64, -14, 3, 24, -8, 9, 18, -19];
        let mut x = [Int::ZERO; 16];
        let mut y = [Int::ZERO; 16];
        for i in 0..16 {
            x[i] = Int::lift(xc[i]).expect("finite");
            y[i] = Int::lift(vc[i] / 3.0).expect("finite");
        }
        let mut out = [Int::ZERO; 16];
        cd_product(&x, &y, &mut out).expect("no overflow");
        for (k, coefficient) in pinned.iter().enumerate() {
            let expected = Int::from_i64(*coefficient).shl(2094).expect("no overflow");
            assert_eq!(out[4 + k], expected, "coordinate e{}", 4 + k);
        }
        for i in (0..4).chain(12..16) {
            assert!(out[i].is_zero(), "coordinate e{i} is zero");
        }
    }

    /// U5 — a carry past the operands' top limb that still fits the width is kept, not
    /// reported as overflow (PR #11 review round 1, P1).
    #[test]
    fn u5_carry_past_top_limb_fits() {
        // 2^2175 is limb 33 bit 63 (top = 34); its double is limb 34 bit 0 — a carry into `top`.
        let a = Int::from_u64(1).shl(2175).expect("no overflow");
        assert_eq!(
            a.add(&a).expect("a carry that fits is not an overflow"),
            Int::from_u64(1).shl(2176).expect("no overflow")
        );
        // The same through the product: (2^27 + 2^27 i)(1 + i) = 2^28 i, lifted.
        let x = [Int::from_i64(1 << 27), Int::from_i64(1 << 27)];
        let y = [Int::from_i64(1), Int::from_i64(1)];
        let mut out = [Int::ZERO; 2];
        cd_product(&x, &y, &mut out).expect("no overflow");
        assert!(out[0].is_zero());
        assert_eq!(out[1], Int::from_i64(1 << 28));
        // A single limb carrying into the next: 2^63 + 2^63 = 2^64.
        let h = Int::from_u64(1 << 63);
        assert_eq!(
            h.add(&h).expect("fits"),
            Int::from_u64(1).shl(64).expect("no overflow")
        );
    }

    /// U6 — a carry that escapes the 66-limb width is reported, in both profiles.
    #[test]
    fn u6_true_carry_overflow_is_reported() {
        let top = Int::from_u64(1).shl(4223).expect("fits the width");
        assert_eq!(top.bit_len(), 4224);
        assert_eq!(top.add(&top), Err(CayleyError::ExactArithmeticOverflow));
        // `2^4223 + 1` still fits: limb 65 holds 2^63 and limb 0 holds 1. Only a carry out of
        // limb 65 overflows.
        let one = Int::from_u64(1);
        assert!(top.add(&one).is_ok());
        let below = Int::from_u64(1).shl(4222).expect("fits the width");
        assert!(below.add(&below).is_ok());
    }
}
