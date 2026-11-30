// Copyright (C) 2026 Industrial Algebra
// SPDX-License-Identifier: Apache-2.0

//! Error type for the Cayley-Dickson rung.

use core::fmt;

/// Errors returned by the Cayley-Dickson rung.
#[derive(Debug, Clone, PartialEq)]
pub enum CayleyError {
    /// A coordinate is NaN or infinite; exact classification is only defined for finite values.
    NonFiniteCoordinate {
        /// Flat index: over `x` then `y` for pairs (x's coordinates `0..N`, then y's
        /// `N..2N`); the local index for a single element.
        index: usize,
        /// The offending coordinate.
        value: f64,
    },
    /// A slice had the wrong length for the dimension it was meant to fill.
    DimensionMismatch {
        /// The length the dimension requires.
        expected: usize,
        /// The length that was supplied.
        found: usize,
    },
    /// A carry escaped the fixed-width exact arithmetic. Unreachable by the width proof in
    /// `exact.rs`; returned, never panicked, so that a defect cannot truncate silently.
    ExactArithmeticOverflow,
}

impl fmt::Display for CayleyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CayleyError::NonFiniteCoordinate { index, value } => {
                write!(f, "non-finite coordinate at index {index}: {value}")
            }
            CayleyError::DimensionMismatch { expected, found } => {
                write!(f, "expected {expected} coordinates, found {found}")
            }
            CayleyError::ExactArithmeticOverflow => {
                write!(f, "internal: exact arithmetic overflowed its proved width")
            }
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for CayleyError {}
