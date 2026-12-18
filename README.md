# rattle-rng

Deterministic random numbers for Rattle simulations. Read a word by position, advance a seeded cursor, or fill disjoint slices across workers. All three paths produce the same sequence for a given algorithm and seed.

**0.1 preview.** The standalone mathematical proofs and compatibility checks pass. A full Rattle build is pending.

| Function | Position and seed | Output | Algorithm |
| --- | --- | --- | --- |
| `noise32(p, s)` | `u32` | `u32` | SquirrelNoise5 |
| `sample_f32(p, s)` | `u32` | `f32` in [0, 1) | High 24 bits of `noise32` divided by 2²⁴ |
| `noise64(p, s)` | `u64` | `u64` | Indexed SplitMix64 |
| `sample_f64(p, s)` | `u64` | `f64` in [0, 1) | High 53 bits of `noise64` divided by 2⁵³ |

## Use the library

Mount or copy this checkout to `rattle/rattle_rng` in the upstream workspace. Add `"//rattle_rng:rattle_rng"` to the consuming target's `deps`. The Git repository uses a hyphen and the Rattle crate uses an underscore.

```rust
use rattle_rng::{Rng32, Rng64, noise32, noise64};

let mut short = Rng32::new(42);
let first = short.next_u32();      // noise32(0, 42)
let peek = short.at(500);          // cursor still points to 1
short.skip(499);
assert_eq!(short.next_u32(), peek);
assert_eq!(first, noise32(0, 42));

let mut long = Rng64::new(42);
long.seek(1u64 << 32);
let mut output = [0u64; 8];
long.fill(&mut output);
assert_eq!(output[0], noise64(1u64 << 32, 42));
```

Use `next_f32()` on `Rng32` and `next_f64()` on `Rng64`. Each consumes exactly one word. Save the generator width, `seed()` and `position()` for rollback. Restore with `new(seed)` followed by `seek(position)`. The position always identifies the next draw. A skip is a wrapping addition, so skipping a billion draws costs the same as skipping one.

## Run the checks

Run these commands from the repository root. The Rattle check uses Docker Compose and a local Linux amd64 image. The default is `rattle-candidate:0.1`, built by Rattle Toolchain 0.1 from [upstream revision 3237c149](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56). To use a different local tag, set `RATTLE_IMAGE` in your environment.

```sh
docker compose run --rm rattle
```

Compose mounts the source and tests read-only. The container checks the Python reference, runs standalone AnTT with proof caching disabled, builds the Rattle library and replay through Bazel, and compares two executions with the frozen vectors. Bazel reuses a project-local Docker volume and needs network access on a cold build.

### Checks that work during the compiler build

| Command | What it checks |
| --- | --- |
| `python3 -B scripts/check.py` | Python 3.10+ reference against all 78 vectors |
| `python3 -B scripts/check.py --native` | Also compile the executable code with a Rust 2024 compiler and exercise both cursor widths and threaded replay |
| `python3 -B scripts/check.py --cpp` | All native tests plus the C++20 comparison on Linux or WSL2 |
| `python3 -B scripts/check_math.py /path/to/rattle/antt --antt /path/to/antt` | Mathematical proofs with the upstream AnTT library and standalone checker |

## Parallel replay

The [threaded example](replay/src/main.rs) assigns each worker its own cursor and a disjoint part of the output. For a given output offset, its sample depends only on the base position, the offset and the seed. Keep the seed fixed when changing worker counts.

- `fill32(first, seed, out)` and `fill64(first, seed, out)` compute the first internal word once. They advance by one wrapping addition for each subsequent mix. Output slot `i` equals the indexed call at `first.wrapping_add(i)` in the target width.
- `partition(n, worker, workers)` returns `Some((lo, hi))` with exclusive end. Worker `k` starts at ⌊nk / workers⌋ and ends at ⌊n(k+1) / workers⌋. A valid interval may be empty. Zero workers and indices outside the worker count give `None`. The products are widened to `u128`.
- For a slice starting at offset `lo`, call the corresponding fill function at `base + lo` with wrapping arithmetic. Use `unit_f32(word)` or `unit_f64(word)` to convert already-generated words.
- Both conversions can yield zero and exclude one. Each integer numerator is exactly representable, and the denominator is a power of two. The largest results are 1 − 2⁻²⁴ and 1 − 2⁻⁵³.

### Replay limits

The noise and sample functions take position first and seed second. For a negative C++ position, pass its two's-complement bit pattern. Zero is valid for either argument.

For a fixed seed the raw outputs form a permutation over the whole word space. The 32-bit position wraps after 2³² draws. The 64-bit version uses a different sequence with 2⁶⁴ positions. Keep the algorithm, width, seed, base and position assignment with a replay. Float results can repeat because their conversions discard bits.

Both algorithms mix an affine counter. SquirrelNoise5 starts at the seed. SplitMix64 advances before its first mix, so index zero matches the first standard draw. Changing the seed translates the position in either cycle. Assign distinct ranges for independent work on a single replay. Separate seeds alone give no guarantee of disjoint streams.

For simulation use. The permutation and replay proofs establish deterministic behavior. They make no claim about statistical independence, unpredictability, or other state updates in a parallel physics engine.

## Verification status

| Check | Preview results |
| --- | --- |
| Standalone AnTT | Accepted both permutation proofs, skip composition, indexed and block replay through wraparound, partition coverage and disjointness, integer grid bounds, and 156 vector equalities. Checked without cached proofs. |
| Python and Rust compatibility | Two native executions matched all 78 frozen vectors, including the float bit patterns. Replays used 1, 2, 3, 7 and 16 workers. |
| Native grid checks | All 2²⁴ single-precision grid points and double-precision boundaries passed. |
| C++ comparison | 1,048,576 records matched for both word widths and both floating-point outputs. |
| Rattle | Bazel target analysis passed. The full build and executable contract checks await a bootstrapped Rattle compiler. |

[The integer specification](specs/Lib.antt) is shared between Rattle and [the mathematical proofs](math/Lib.antt). The checker generates two exact integer equalities per [fixture row](tests/vectors.csv). For the short path it interprets the low 32 bits of each input. The last four columns hold unsigned decimal words and IEEE 754 bit patterns.

The Rust compatibility test removes the Rattle contract and totality lines in a temporary copy. It compiles the arithmetic bodies, the Rust-dialect adapters and the replay unchanged. It cannot verify Rattle contracts. The standalone mathematics models the sequence and partition formulas. The conversion code and thread scheduler are covered by runtime tests.

See [NOTICE.md](NOTICE.md) for algorithm sources and attribution.
