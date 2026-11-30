// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0

//! Lazy enumeration of the normalized two-term unit zero-divisor pairs of a rung.

use crate::rung::Rung;
use crate::MAX_DIMENSION;

/// `(e_a + e_b)(e_c + sign·e_d) = 0` with `a < b`, `c < d`, `sign ∈ {+1, −1}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Witness {
    /// The two indices of the left factor.
    pub left: (usize, usize),
    /// The two indices of the right factor.
    pub right: (usize, usize),
    /// The relative sign of the right factor's second term, `+1` or `−1`.
    pub sign: i8,
}

/// Lazy, allocation-free, *normalized* enumeration of the two-term unit zero-divisor pairs of a
/// rung — left relative sign fixed positive: left factors are `eᵢ + e_{h+j}` (`1 ≤ i, j ≤ h−1`,
/// `i ≠ j`, `h = dimension / 2`); for each, every `(k, l)` with `k < l` and `sign ∈ {+1, −1}` is
/// decided and yielded when the product is zero. Order: lexicographic in `(i, j, k, l, sign)`,
/// `sign = +1` before `sign = −1`. Empty below the sedenions. [`Iterator::Item`] is
/// [`Witness`], so the enumeration is infallible.
///
/// Each candidate is decided by a sparse exact identity — the four signed basis products
/// `e_a e_c`, `σ e_a e_d`, `e_b e_c`, `σ e_b e_d`, each `±e_{i⊕j}`, with coefficients in
/// `[−4, 4]` — and never by the fallible classifier, which would be both slower and
/// error-carrying: no overflow is possible here and no error exists to drop. A proved prefilter
/// precedes the sum: if the four output indices are pairwise distinct, a four-term sum of signed
/// distinct units cannot cancel.
///
/// This is the *normalized* census, not all two-term pairs: the other left relative sign is a
/// mirror image and is not enumerated. At dimension 64 the enumeration decides
/// `930 × C(64, 2) × 2 = 3,749,760` candidates.
///
/// # Examples
///
/// ```
/// use thatch_cayley::{Rung, TwoTermUnitWitnesses};
///
/// assert_eq!(TwoTermUnitWitnesses::new(Rung::Octonion).count(), 0);
/// let first = TwoTermUnitWitnesses::new(Rung::Sedenion).next().unwrap();
/// assert_eq!(first.left, (1, 10));
/// assert_eq!(first.right, (4, 15));
/// assert_eq!(first.sign, -1);
/// ```
pub struct TwoTermUnitWitnesses {
    n: usize,
    h: usize,
    i: usize,
    j: usize,
    k: usize,
    l: usize,
    sign: i8,
    done: bool,
    /// The left factor the sign rows below were computed for; `(0, 0)` means "not yet".
    cached: (usize, usize),
    /// `row_a[x]` is the sign of `e_i e_x`, `row_b[x]` the sign of `e_{h+j} e_x`.
    row_a: [i8; MAX_DIMENSION],
    row_b: [i8; MAX_DIMENSION],
}

impl TwoTermUnitWitnesses {
    /// The enumerator for `rung`. A rung with fewer than 16 dimensions yields nothing.
    pub const fn new(rung: Rung) -> Self {
        let n = rung.dimension();
        let h = n / 2;
        TwoTermUnitWitnesses {
            n,
            h,
            i: 1,
            j: 2,
            k: 0,
            l: 1,
            sign: 1,
            // Left factors need two distinct indices in `1..=h−1`.
            done: h < 3,
            cached: (0, 0),
            row_a: [0; MAX_DIMENSION],
            row_b: [0; MAX_DIMENSION],
        }
    }

    /// The candidate at the current cursor.
    fn current(&self) -> Witness {
        Witness {
            left: (self.i, self.h + self.j),
            right: (self.k, self.l),
            sign: self.sign,
        }
    }

    /// Recompute the two basis-product sign rows when the left factor changes.
    fn refresh_rows(&mut self) {
        if self.cached == (self.i, self.h + self.j) {
            return;
        }
        let a = self.i;
        let b = self.h + self.j;
        let mut x = 0;
        while x < self.n {
            self.row_a[x] = basis_sign(self.n, a, x);
            self.row_b[x] = basis_sign(self.n, b, x);
            x += 1;
        }
        self.cached = (a, b);
    }

    /// Whether the candidate at the cursor is exactly zero.
    fn candidate_vanishes(&self) -> bool {
        let a = self.i;
        let b = self.h + self.j;
        let (c, d) = (self.k, self.l);
        let sign = self.sign as i32;
        let index = [a ^ c, a ^ d, b ^ c, b ^ d];
        let coefficient = [
            self.row_a[c] as i32,
            self.row_a[d] as i32 * sign,
            self.row_b[c] as i32,
            self.row_b[d] as i32 * sign,
        ];
        // Proved prefilter: four signed distinct basis units never sum to zero.
        if index[0] != index[1]
            && index[0] != index[2]
            && index[0] != index[3]
            && index[1] != index[2]
            && index[1] != index[3]
            && index[2] != index[3]
        {
            return false;
        }
        // The sum is zero iff every index that occurs has coefficients summing to zero.
        let mut i = 0;
        while i < 4 {
            let mut total = 0;
            let mut j = 0;
            while j < 4 {
                if index[j] == index[i] {
                    total += coefficient[j];
                }
                j += 1;
            }
            if total != 0 {
                return false;
            }
            i += 1;
        }
        true
    }

    /// Move the cursor to the next candidate, in lexicographic order.
    fn advance(&mut self) {
        if self.sign == 1 {
            self.sign = -1;
            return;
        }
        self.sign = 1;
        if self.l + 1 < self.n {
            self.l += 1;
            return;
        }
        if self.k + 2 < self.n {
            self.k += 1;
            self.l = self.k + 1;
            return;
        }
        self.k = 0;
        self.l = 1;
        let mut j = self.j;
        loop {
            j += 1;
            if j > self.h - 1 {
                break;
            }
            if j != self.i {
                self.j = j;
                return;
            }
        }
        let i = self.i + 1;
        if i > self.h - 1 {
            self.done = true;
            return;
        }
        self.i = i;
        let mut j = 1;
        while j < self.h {
            if j != self.i {
                self.j = j;
                return;
            }
            j += 1;
        }
        self.done = true;
    }
}

impl Iterator for TwoTermUnitWitnesses {
    type Item = Witness;

    fn next(&mut self) -> Option<Witness> {
        while !self.done {
            self.refresh_rows();
            let candidate = self.current();
            let vanishes = self.candidate_vanishes();
            self.advance();
            if vanishes {
                return Some(candidate);
            }
        }
        None
    }
}

/// The sign of the basis product `eᵢ eⱼ = s · e_{i⊕j}` of the BDI product, read off the
/// recursive definition on halves: no literal table, and therefore no table to get wrong.
fn basis_sign(n: usize, i: usize, j: usize) -> i8 {
    if n == 1 {
        return 1;
    }
    let h = n / 2;
    if i < h && j < h {
        basis_sign(h, i, j)
    } else if i < h {
        basis_sign(h, j - h, i)
    } else if j < h {
        basis_sign(h, i - h, j) * conj_sign(j)
    } else {
        -basis_sign(h, j - h, i - h) * conj_sign(j - h)
    }
}

/// The sign of `conj(e₀)` versus `conj(eᵢ)` for `i ≥ 1`.
fn conj_sign(i: usize) -> i8 {
    if i == 0 {
        1
    } else {
        -1
    }
}
