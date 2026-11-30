# Cayley–Dickson Algebras

*Available behind the optional `cayley` feature, as `thatch::cayley`.*

Doubling the reals gives the complex numbers, doubling those gives the
quaternions, and so on: the Cayley–Dickson construction produces an algebra
of dimension `2ⁿ` from one of dimension `2ⁿ⁻¹`, at the price of an algebraic
property. This crate computes with seven of them — dimensions 1, 2, 4, 8, 16,
32 and 64.

## What is computed

- **The product and its relatives** (`CayleyDickson<N>`):
  multiplication, conjugation, the quadratic form `N(x) = Σ xᵢ²`, and the
  inverse `x̄ / N(x)`. Multiplication is rounded `f64` arithmetic.
- **The ladder** (`Rung`, `Property`): which properties each rung keeps and
  which it has lost, as a ten-bit set.
- **Zero-divisor classification** (`is_zero_divisor_pair`,
  `classify_product`, `zero_divisor_pair_exact`): whether two elements
  multiply to zero, decided *exactly*, and the Ω tag of the product.
- **The normalized two-term censuses** (`TwoTermUnitWitnesses`): a lazy,
  allocation-free enumeration of the two-term unit zero-divisor pairs.

## The convention

Coordinates are flat and 0-based, with `e₀ = 1`. The product is the one in
Biss–Dugger–Isaksen, *Large annihilators in Cayley-Dickson algebras*,
Def. 2.1:

```text
(a, b)(c, d) = (a c − d̄ b, d a + b c̄)
```

read on halves of the flat coordinate array and applied recursively. With
this convention `eᵢ eⱼ = ± e_{i ⊕ j}`, the quaternions obey
`i j = k`, `j i = −k`, and the octonions are the table the tests pin. No
multiplication table exists in the source: the product is the recursion, and
the octonion table is a test.

## Why the classification is exact

A finite `f64` is a dyadic rational. Scaling every coordinate by the common
factor `2^1074` — the scale that makes the least positive subnormal an
integer — turns an element into a vector of exact integers with at most
2,098 magnitude bits each, and its product into integers with at most 4,202
magnitude bits each (`f64::MAX` and the all-`f64::MAX` product attain them).
The classifier computes with those integers, so "this product is zero" is a
question about integers, not about tolerances: `v/3` and
`v/3 + 2⁻⁶⁰e₄` are the same stored value, and both are nonzero. The
classification answers for the values that are stored, not for the values
that were meant.

## The censuses

A *two-term unit witness* is a pair `(e_a + e_b)(e_c + σ e_d) = 0` with
`a < b`, `c < d` and `σ = ±1`. The enumeration is **normalized**: the left
relative sign is fixed positive and the left support is restricted to
`(i, h + j)` with `1 ≤ i, j < h`, `i ≠ j` and `h = dimension / 2`, so neither
the mirror image nor an embedded lower rung's witness (such as
`(e₁ + e₁₀)(e₄ − e₁₅)` inside the 32- and 64-dimensional algebras) is listed.
Empty below the sedenions, the censuses are

| rung | dimension | witnesses | left supports |
|---|---|---|---|
| Octonion | 8 | 0 | 0 |
| Sedenion | 16 | 168 | 42 |
| Trigintaduonion | 32 | 1,848 | 210 |
| Sexagintaquattuorion | 64 | 15,960 | 930 |

At dimensions 16, 32 and 64 all `(h − 1)(h − 2)` such left supports occur,
and the right supports form the same set. Below dimension 16 the census is
even though `(h − 1)(h − 2)` would predict six supports at 8: the octonions
have no zero divisors, so the shape count does not apply there.

## The Ω tag

`classify_product` returns the core's `OmegaValue` for a product, as a
Cayley-specific encoding:

- `StructuralZero` — the exact product is zero: trivially (a factor is zero)
  or nontrivially (a zero-divisor pair, which cannot happen below dimension
  16).
- `Positive` — the exact product is exactly nonzero.
- `GeometricZero` — never: it means "a correctly dimensioned but empty
  intersection", which has no analogue for a closed product.
- `Underdetermined` — never: finite inputs decide exactly, and non-finite
  inputs are an error.

The *pair* predicate `is_zero_divisor_pair` requires both factors to be
nonzero; the *tag* does not.

## Example

```rust
use thatch::cayley::{classify_product, is_zero_divisor_pair, CayleyDickson};
use thatch::OmegaValue;

// Two sedenion units: e₁ + e₁₀ and e₄ − e₁₅ annihilate each other.
let x = CayleyDickson::<16>::unit(1).unwrap() + CayleyDickson::unit(10).unwrap();
let y = CayleyDickson::<16>::unit(4).unwrap() - CayleyDickson::unit(15).unwrap();

assert_eq!(is_zero_divisor_pair(&x, &y), Ok(true));
assert_eq!(classify_product(&x, &y), Ok(OmegaValue::StructuralZero));
```

The sedenions are the first rung where this happens: at dimension 8 the
algebra is a division algebra, and no pair of nonzero elements multiplies to
zero.
