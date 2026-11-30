# Thatch

Combinatorial tools for Schubert varieties on Grassmannians: stratum
posets and intersection classification.

## What It Provides

- **Strata substrate** — `Partition` (validated codimension data),
  `Grassmannian` positions, and `strata()`: the boundary-stratum poset of
  Ω_λ with per-stratum dimensions and closure pairs.
- **Intersection classification** — `omega_pair` (does the set-meet
  Ω_λ ∩ Ω_μ = Ω_{λ∨μ} exist?) and `omega_composition` (does the product
  budget |λ| + |μ| ≤ k·m hold?), plus `pairing` for the closure-poset
  relation between two positions.
- **Cayley–Dickson rung** (feature `cayley`) — `thatch_cayley`: the
  algebras of dimension 1–64, the ladder of lost properties, and exact
  zero-divisor classification tagged with `OmegaValue`.

By default one dependency — `thatch-core`, which has none (an empty `[dependencies]`,
enforced by a test); enabling `cayley` adds `thatch-cayley`. TDD throughout — every fixture is
regression-tested.

## Layout

Thatch is a Cargo workspace. `thatch` is the umbrella you depend on;
`thatch-core` is the zero-dependency substrate it re-exports in full, and
`thatch-cayley` is the Cayley–Dickson rung behind the optional `cayley`
feature. Every item and module path of the 0.1 surface is available from
the umbrella — `use thatch::…` is the supported import, unchanged since
0.1.

## Quick Start

```rust
use thatch::{strata, Grassmannian, Partition};

let g = Grassmannian::new(2, 2)?;              // Gr(2,4)
let lambda = Partition::new(vec![2, 1])?;      // Ω_(2,1) is a curve
let poset = strata(&lambda, &g)?;
assert_eq!(poset.boundary.len(), 1);           // ...whose boundary is a point
```

Two intersection questions, two answers:

```rust
use thatch::{omega_composition, omega_pair, Grassmannian, OmegaValue, Partition};

let g = Grassmannian::new(2, 2)?;
let lambda = Partition::new(vec![2, 1])?;
assert_eq!(omega_pair(&g, &lambda, &lambda)?, OmegaValue::Positive);              // meet exists
assert_eq!(omega_composition(&g, &lambda, &lambda)?, OmegaValue::StructuralZero); // budget overdrawn
```

## Cayley–Dickson rung (feature `cayley`)

The optional `cayley` feature adds `thatch::cayley`: the Cayley–Dickson
algebras of dimension 1, 2, 4, 8, 16, 32 and 64, in the convention of
Biss–Dugger–Isaksen, Def. 2.1 — `(a,b)(c,d) = (ac − d̄b, da + bc̄)` on flat
0-based coordinates with `e₀ = 1`.

| dimension | algebra | no longer |
|---|---|---|
| 1 | real | — |
| 2 | complex | ordered |
| 4 | quaternion | ordered, commutative |
| 8 | octonion | ordered, commutative, associative |
| 16 | sedenion | ordered, commutative, associative, alternative, Moufang, normed, division, inverse property |
| 32 | trigintaduonion | as for the sedenions |
| 64 | sexagintaquattuorion | as for the sedenions |

Flexible and power-associative at every rung. Zero divisors first appear
at dimension 16.

```rust
use thatch::cayley::{classify_product, is_zero_divisor_pair, CayleyDickson, Rung};
use thatch::OmegaValue;

assert_eq!(Rung::Sedenion.dimension(), 16);
let x = CayleyDickson::<16>::unit(1).unwrap() + CayleyDickson::unit(10).unwrap();
let y = CayleyDickson::<16>::unit(4).unwrap() - CayleyDickson::unit(15).unwrap();
assert_eq!(is_zero_divisor_pair(&x, &y), Ok(true));                   // a zero-divisor pair
assert_eq!(classify_product(&x, &y), Ok(OmegaValue::StructuralZero)); // ...and its Ω tag
```

The classification is exact: it decides on the dyadic rationals the
stored `f64` coordinates are, never with a tolerance. See the book for
the details.

Features: `std` (default) and `cayley` (optional).

## Documentation

[![Docs](https://img.shields.io/badge/docs-thatch.industrial--algebra.com-blue)](https://thatch.industrial-algebra.com)

The book covers the mathematics, the API, and worked examples:
**https://thatch.industrial-algebra.com**

## License

Apache-2.0. Commercial licensing available — contact Industrial Algebra.
