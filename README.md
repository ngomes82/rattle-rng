# rattle-rng

Seeded SplitMix generators for Rattle simulations. A word is a function of its seed, global position and output width. Every worker can compute its part independently and reproduce it later.

**0.1 preview 2** changes the 32-bit sequence. To replay an older SquirrelNoise5 recording, check out `v0.1.0-preview.1`. The 64-bit sequence is unchanged. The full Rattle build still needs a bootstrapped compiler.

| Operation | SplitMix32 | SplitMix64 |
| --- | --- | --- |
| New cursor | `Rng32::new(seed)` | `Rng64::new(seed)` |
| Start or resume at index p | `Rng32::from_position(seed, p)` | `Rng64::from_position(seed, p)` |
| Sequential word | `next_u32()` | `next_u64()` |
| Sequential sample in [0, 1) | `next_f32()` | `next_f64()` |
| Direct indexed word | `noise32(p, seed)` | `noise64(p, seed)` |
| Direct indexed sample | `sample_f32(p, seed)` | `sample_f64(p, seed)` |
| Consecutive words | `fill32(first, seed, out)` | `fill64(first, seed, out)` |

Both cursors expose `seed()`, `position()`, `at(p)`, `seek(p)`, `skip(n)` and `fill(out)`. Each draw advances exactly one position. `at` leaves the cursor alone. Both widths use `u64` seeds and positions, including zero. Widen any typed `u32` arguments from preview 1. The position identifies the next draw and wraps after 2⁶⁴ positions.

## Use the library

Mount or copy this checkout to `rattle/rattle_rng` in the upstream workspace. Add `"//rattle_rng:rattle_rng"` to the consuming target's `deps`. The Git repository uses a hyphen and the Rattle crate uses an underscore.

```rust
use rattle_rng::{Rng32, Rng64, noise32, noise64};

let seed = 42;
let mut a = Rng32::new(seed);
let mut b = Rng64::new(seed);
let p = (1u64 << 32) + 17;

assert_eq!(a.at(p), noise32(p, seed));
assert_eq!(a.position(), 0);
a.skip(p);
b.seek(p);
assert_eq!(a.next_u32(), noise32(p, seed));
assert_eq!(b.next_u64(), noise64(p, seed));

let mut restored = Rng32::from_position(a.seed(), a.position());
assert_eq!(a.next_f32(), restored.next_f32());
```

## Distribute a deterministic replay

Assign positions to logical samples. For example, a worker that receives offsets `[lo, hi)` can write them in one batch. Use the same seed, base and sample numbering on every machine.

```rust
use rattle_rng::{fill32, partition};

fn chunk(seed: u64, base: u64, count: usize, worker: u32, workers: u32, out: &mut [u32]) {
    let (lo, hi) = partition(count as u64, worker, workers).unwrap();
    assert_eq!(out.len(), (hi - lo) as usize);
    fill32(base.wrapping_add(lo), seed, out);
}
```

The caller puts each chunk at its original offset. Changing worker count, execution order or retrying a chunk has no effect on the assembled words. Substitute `fill64` and a `u64` buffer for double-width output. The [threaded example](replay/src/main.rs) uses the equivalent cursor interface.

- Worker `k` gets offsets from ⌊nk / workers⌋ to ⌊n(k+1) / workers⌋, exclusive. An interval can be empty. Invalid worker counts and indices give `None`.
- Each block calculates its first counter in constant time and then advances it by one wrapping addition per word. The library has no global state. Changing the seed translates the counter sequence, so use disjoint indices to avoid reusing draws.
- Store the algorithm revision, width, seed and next position with a replay. For distributed work, also keep the mapping from logical samples to indices.

## 32-bit arithmetic

`portable32` implements the same SplitMix32 sequence using only `u32` integer operations. Pass each position and seed as `(low, high)`. The word order is independent of machine byte order.

```rust
use rattle_rng::{noise32, portable32};

assert_eq!(portable32::noise32((17, 1), (42, 0)), noise32((1u64 << 32) + 17, 42));
let mut out = [0u32; 8];
portable32::fill32((u32::MAX, 0), (42, 0), &mut out);
assert_eq!(out[1], portable32::noise32((0, 1), (42, 0)));
```

The two-word implementation supports indexed integer and float sampling and consecutive fills. The standard cursors expose one `u64` index on both 32-bit and 64-bit machines. The 32-bit executable checks use the Rust compatibility build under emulation. The pinned Rattle compiler targets x86-64 Linux.

## Exact sequences

For both widths the input to the mixer is `seed + (p + 1) * 0x9e3779b97f4a7c15` modulo 2⁶⁴. Position zero matches the first draw from a freshly seeded cursor. All products in the table wrap at 64 bits. Each pair `(k, m)` means `x = (x ^ (x >> k)) * m` with logical shifts.

| Output | First pair | Second pair | Final expression |
| --- | --- | --- | --- |
| SplitMix32, OpenJDK `nextInt()` | `(33, 0x62a9d9ed799705f5)` | `(28, 0xcb24d0a5c88c35b3)` | `x >> 32` |
| SplitMix64, OpenJDK `nextLong()` | `(30, 0xbf58476d1ce4e5b9)` | `(27, 0x94d049bb133111eb)` | `x ^ (x >> 31)` |

The seed-zero SplitMix32 sequence starts with `30f139dd 62f7fae9 9ab5225b` in hexadecimal. Every 32-bit word occurs 2³² times in a complete cycle, so word values can repeat even when positions are unique. SplitMix64 permutes the 64-bit word space.

`unit_f32` divides the top 24 bits of a 32-bit word by 2²⁴. `unit_f64` divides the top 53 bits of a 64-bit word by 2⁵³. Both conversions can yield zero and exclude one. For consistent JDK comparisons, use one freshly seeded generator per output type or reproduce the identical draw order.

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
| `python3 -B scripts/check.py --jdk` | Compare both integer and floating-point outputs against a JDK 17+ installation |
| `python3 -B scripts/check.py --i686` | Run the compatibility suite in 32-bit Linux user mode with the Rust `i686-unknown-linux-musl` target and `qemu-i386` on PATH |
| `python3 -B scripts/check_math.py /path/to/rattle/antt --antt /path/to/antt` | Mathematical proofs with the upstream AnTT library and standalone checker |

## Verification

| Check | Preview results |
| --- | --- |
| Standalone AnTT | The [specification](specs/Lib.antt) covers counter arithmetic and both mixers. The [proofs](math/) cover indexed and sequential equivalence, block replay through wraparound, skip composition, partition coverage, two-word arithmetic, full-cycle output counts, grid bounds and 156 vector equalities. |
| Native compatibility | The x86-64 and emulated i686 runs match all 78 [vectors](tests/vectors.csv), including float bit patterns. The replay uses 1, 2, 3, 7 and 16 workers. |
| Independent comparisons | Both C++20 and OpenJDK 21 match 1,048,576 records of `u32`, `u64`, `f32` and `f64` values. |
| Distribution checks | See the [statistical results and reproduction commands](tests/stats/README.md). |
| Rattle | Bazel target analysis passed. Compiler verification of the implementation contracts and execution of the Rattle replay remain pending. |

The Rust compatibility check removes only Rattle's contract and totality lines in a temporary copy. The standalone proofs check the mathematics. Runtime tests exercise the actual arithmetic bodies, conversions and scheduler. Statistical tests measure finite samples. Use these generators for simulation. Keep security-sensitive randomness separate.

See [NOTICE.md](NOTICE.md) for sources and attribution.
