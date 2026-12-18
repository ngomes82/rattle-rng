# Rattle RNG 0.1

A position and a seed select a reproducible word. Give each event a stable position and each worker a disjoint slice. Scheduling can change without changing the samples assigned to events.

| Function | Position and seed | Output | Algorithm |
| --- | --- | --- | --- |
| `noise32(p, s)` | `u32` | `u32` | SquirrelNoise5 |
| `sample_f32(p, s)` | `u32` | `f32` in [0, 1) | High 24 bits of `noise32` divided by 2²⁴ |
| `noise64(p, s)` | `u64` | `u64` | Indexed SplitMix64 |
| `sample_f64(p, s)` | `u64` | `f64` in [0, 1) | High 53 bits of `noise64` divided by 2⁵³ |

## Run the checks

After extracting the archive, open a terminal in the directory containing `rattle_rng`. The first command needs only Python 3.10 or later. The second also needs a Rust 2024 compiler. The third runs the native tests plus a C++20 comparison on Linux or WSL2.

```sh
python3 -B rattle_rng/scripts/check.py
python3 -B rattle_rng/scripts/check.py --native
python3 -B rattle_rng/scripts/check.py --cpp
```

Once the local Docker image `rattle-candidate:0.1` is loaded, run the following from the same directory with Docker Desktop, WSL2 or Linux. The command works in PowerShell and Bash.

```sh
docker run --rm --mount "type=bind,src=$PWD/rattle_rng,dst=/opt/rattle/rattle/rattle_rng,readonly" rattle-candidate:0.1 python3 -B rattle_rng/scripts/check.py --rattle
```

This uses the existing toolchain image. It checks the Python reference, runs standalone AnTT without its proof cache, builds the library and replay through Bazel, and compares two executions with the fixture. Bazel needs network access on a cold build. Target revision [3237c149](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56) is the one pinned by Rattle Toolchain 0.1.

With a local upstream checkout and a standalone AnTT binary, the mathematical proofs can run independently of the compiler.

```sh
python3 -B rattle_rng/scripts/check_math.py /path/to/rattle/antt --antt /path/to/antt
```

## Use from Evenstep

Mount or copy this directory to `rattle/rattle_rng` inside the upstream checkout. Add `"//rattle_rng:rattle_rng"` to the consuming target's `deps`. The default library includes its integer contracts. The [replay program](replay/src/main.rs) shows the Rust dialect calling it from multiple threads.

```rust
use rattle_rng::{noise32, noise64, sample_f32, sample_f64};

let a = noise32(1, 0);  // 0xc895cb1d
let b = noise64(0, 0);  // 0xe220a8397b1dcdaf
let x = sample_f32(17, 42);
let y = sample_f64(17, 42);
```

### Stream and worker semantics

- The noise and sample functions take position first and seed second. For a negative C++ position, use its two's-complement bit pattern. Zero is valid for either argument.
- `fill32(first, seed, out)` and `fill64(first, seed, out)` compute the first internal word once. They advance by one wrapping addition for each subsequent mix. Output slot `i` equals the indexed call at `first.wrapping_add(i)` in the target width.
- `partition(n, worker, workers)` returns `Some((lo, hi))` with exclusive end. Worker `k` starts at ⌊nk / workers⌋ and ends at ⌊n(k+1) / workers⌋. A valid interval may be empty. Zero workers and indices outside the worker count give `None`. The products are widened to `u128`.
- For a slice starting at offset `lo`, call the corresponding fill function at `base + lo` with wrapping arithmetic. Keep the same seed on every worker. Use `unit_f32(word)` or `unit_f64(word)` to convert already-generated words.
- Both conversions can yield zero and exclude one. Each integer numerator is exactly representable, and the denominator is a power of two. The largest results are 1 − 2⁻²⁴ and 1 − 2⁻⁵³.

### Replay limits

For a fixed seed the raw outputs form a permutation over the whole word space. The 32-bit position wraps after 2³² draws. The 64-bit version uses a different sequence with 2⁶⁴ positions. Keep the algorithm, width, seed, base and position assignment with a replay. Float results can repeat because their conversions discard bits.

Both algorithms mix an affine counter. SquirrelNoise5 starts at the seed. SplitMix64 advances before its first mix, so index zero matches the first standard draw. Changing the seed translates the position in either cycle. Assign distinct ranges for independent work on a single replay. Separate seeds alone give no guarantee of disjoint streams.

For simulation use. The permutation and replay proofs establish deterministic behavior. They make no claim about statistical independence, unpredictability, or other state updates in a parallel physics engine.

## Verification status

| Check | Result for the packaged sources |
| --- | --- |
| Standalone AnTT | Accepted the two permutation proofs, indexed and block replay through wraparound, partition coverage and disjointness, integer grid bounds, and 156 vector equalities. Checked without cached proofs. |
| Python and Rust compatibility | Two native executions matched all 78 frozen vectors, including the float bit patterns. Replays used 1, 2, 3, 7 and 16 workers. |
| Native grid checks | All 2²⁴ single-precision grid points and double-precision boundaries passed. |
| C++ comparison | 1,048,576 records matched for both word widths and both floating-point outputs. |
| Rattle | Bazel target analysis passed. The full build and executable contract checks await a bootstrapped Rattle compiler. |

[The integer specification](specs/Lib.antt) is shared between Rattle and [the mathematical proofs](math/Lib.antt). The checker generates two exact integer equalities per [fixture row](tests/vectors.csv). For the short path it interprets the low 32 bits of each input. The last four columns hold unsigned decimal words and IEEE 754 bit patterns.

The Rust compatibility test removes only the Rattle contract and totality lines in a temporary copy. It compiles the arithmetic bodies, the Rust-dialect adapters and the replay unchanged. It cannot verify Rattle contracts. The standalone mathematics models the sequence and partition formulas. The conversion code and thread scheduler are covered by runtime tests.

See [NOTICE.md](NOTICE.md) for algorithm sources and attribution.
