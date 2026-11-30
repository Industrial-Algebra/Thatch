// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0
//! Cayley-Dickson algebras of dimension 1, 2, 4, 8, 16, 32 and 64.
//!
//! Three things are computed:
//!
//! * the Cayley-Dickson product and conjugation in the convention of Biss-Dugger-Isaksen,
//!   *Large annihilators in Cayley-Dickson algebras*, Def. 2.1 — `(a,b)(c,d) =
//!   (ac - conj(d) b, da + b conj(c))` on flat 0-based coordinates with `e₀ = 1`
//!   ([`CayleyDickson`]) — rounded `f64` multiplication;
//! * which algebraic properties each rung of the ladder has lost ([`Rung`], [`Property`]) —
//!   data verified by an exact-rational oracle and pinned by tests that include basis-unit
//!   counterexamples and mixed-element witnesses where basis units do not suffice;
//! * whether two given elements form a **zero-divisor pair**, decided exactly on the dyadic
//!   rationals the stored finite inputs *are* — never with a tolerance ([`is_zero_divisor_pair`],
//!   [`classify_product`]).
//!
//! Zero-divisor pairs first exist at dimension 16. Normalized two-term unit witnesses (left
//! relative sign fixed positive) are enumerated lazily ([`TwoTermUnitWitnesses`]).
//!
//! The crate body is `no_std`-clean and allocation-free; the `std` feature only enables
//! `std::error::Error` for [`CayleyError`]. The dependency `thatch-core` currently requires
//! `std`, so a build of this crate with default features off is a *host* configuration until
//! core's own `no_std + alloc` conversion lands.

#![no_std]
#![forbid(unsafe_code)]

#[cfg(feature = "std")]
extern crate std;

mod algebra;
mod classify;
mod error;
mod exact;
mod rung;
mod witness;

pub use algebra::CayleyDickson;
pub use classify::{classify_product, is_zero_divisor_pair, zero_divisor_pair_exact};
pub use error::CayleyError;
pub use rung::{Property, Rung};
pub use witness::{TwoTermUnitWitnesses, Witness};

/// The dimension of the largest algebra this crate handles.
pub const MAX_DIMENSION: usize = 64;
