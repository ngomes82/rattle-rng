# rattle-rng

Generate deterministic simulation data in [Rattle](https://github.com/anthropics/rattle). Give every worker the same world seed and a range of **global positions**. A lookup, a sequential cursor and a batch fill produce identical words at the same position. No shared RNG state or locks are required.

> **Not for secrets.** This is a simulation generator, not a cryptographic one. Do not use it for keys, tokens, passwords or other secrets: SplitMix64 is reversible, so two consecutive `next_u64()` outputs are enough to recover the rest of the stream.

For new simulations use `SplitMix::new(seed)`. It derives one starting value and one odd increment using OpenJDK's first `SplittableRandom.split()` operation. The initialization cost is paid once per stream. Both output widths use a 64-bit seed and a 64-bit position. The [portable kernel](#32-bit-arithmetic) uses only 32-bit integer operations.

| Operation | SplitMix32 | SplitMix64 |
| --- | --- | --- |
| Start at zero | `key.rng32(0)` | `key.rng64(0)` |
| Start or resume at position p | `key.rng32(p)` | `key.rng64(p)` |
| Sequential word | `cursor.next_u32()` | `cursor.next_u64()` |
| Sequential sample in [0, 1) | `cursor.next_f32()` | `cursor.next_f64()` |
| Indexed word | `key.noise32(p)` | `key.noise64(p)` |
| Indexed sample | `key.sample_f32(p)` | `key.sample_f64(p)` |
| Batch of consecutive words | `key.fill32(first, out)` | `key.fill64(first, out)` |

Both cursors expose `seed()`, `stream()`, `position()`, `at(p)`, `seek(p)`, `skip(n)` and `fill(out)`. A draw advances one position. The position points to the next word and wraps modulo 2⁶⁴. Indexed reads leave the cursor alone.

## Use the library

Add the [Rattle on Legs registry](https://rattle.onle.gs) to the consumer's `.bazelrc`, keeping the Bazel Central Registry for Bazel's own modules:

```sh
common --registry=https://rattle.onle.gs
common --registry=https://bcr.bazel.build
```

Then depend on the module and add its target to the consuming target's `deps`:

```starlark
# MODULE.bazel
bazel_dep(name = "rattle_rng", version = "0.1.0-preview.4")
```

```starlark
# BUILD.bazel
deps = ["@rattle_rng//:rattle_rng"]
```

`bazel_dep(name = "rattle")` in this module names the toolchain, but Rattle is not in a registry yet, so the consumer's `MODULE.bazel` has to pin it. The module's own dependency cannot supply a revision:

```starlark
bazel_dep(name = "rattle")

git_override(
    module_name = "rattle",
    remote = "https://github.com/anthropics/rattle.git",
    commit = "3237c1496bb7566637d2bacf51c67d8c984d4e56",
    strip_prefix = "rattle",
)
```

For local development inside a Rattle checkout, mount or copy this checkout to `rattle/rattle_rng` in the upstream workspace and add `"//rattle_rng:rattle_rng"` to the consuming target's `deps`. The Git repository uses a hyphen and the Rattle crate uses an underscore.

```rust
use rattle_rng::SplitMix;

let key = SplitMix::new(42);
let mut a = key.rng32(0);
let mut b = key.rng64(0);
let p = (1u64 << 32) + 17;

assert_eq!(a.at(p), key.noise32(p));
assert_eq!(a.position(), 0);
a.skip(p);
b.seek(p);
assert_eq!(a.next_u32(), key.noise32(p));
assert_eq!(b.next_u64(), key.noise64(p));

let mut restored = SplitMix::new(a.seed()).rng32(a.position());
assert_eq!(a.next_f32(), restored.next_f32());
```

## Distribute a deterministic replay

Assign each logical sample a stable index. For instance, in a particle simulation with a fixed number of draws per particle, use `particle_id * draws_per_particle + draw_index`. A worker receiving offsets `[lo, hi)` can fill that slice in one batch.

```rust
use rattle_rng::{SplitMix, partition};

fn chunk(seed: u64, base: u64, count: usize, worker: u32, workers: u32, out: &mut [u32]) {
    let (lo, hi) = partition(count as u64, worker, workers).unwrap();
    assert_eq!(out.len(), (hi - lo) as usize);
    SplitMix::new(seed).fill32(base.wrapping_add(lo), out);
}
```

Put the chunk at its original offset when collecting results. Changing worker count, execution order or retrying a chunk leaves the assembled words unchanged. Substitute `fill64` and a `u64` buffer for double-width output. The [threaded example](replay/src/main.rs) uses the equivalent cursor interface.

- Worker `k` gets offsets from ⌊nk / workers⌋ to ⌊n(k+1) / workers⌋, exclusive. An interval can be empty. Invalid worker counts and indices give `None`.
- The first counter costs constant time. Each successive word in a fill requires one wrapping counter addition and the mixer. Deriving separate keys from **worker IDs** would make results depend on scheduling.
- Record the algorithm revision, initialization mode, width, world seed and next position with a replay. Also preserve the mapping from logical samples to indices. The 32-bit and 64-bit mixers share a counter address. Use disjoint positions when assigning separate draws.

## 32-bit arithmetic

Pass each position and seed as a pair of `u32` words in `(low, high)` order. This order is independent of CPU byte order. The portable implementation handles key initialization, direct sampling, sequential cursors and batches with only 32-bit arithmetic. The cursor API uses pairs for positions and skip counts.

```rust
use rattle_rng::{SplitMix, portable32};

let key = portable32::SplitMix::new((42, 0));
assert_eq!(key.noise32((17, 1)), SplitMix::new(42).noise32((1u64 << 32) + 17));
let mut out = [0u32; 8];
key.fill32((u32::MAX, 0), &mut out);
assert_eq!(out[1], key.noise32((0, 1)));
let mut cursor = key.rng32((u32::MAX, 0));
assert_eq!(cursor.next_u32(), out[0]);
assert_eq!(cursor.position(), (0, 1));
assert_eq!(cursor.next_f32(), key.sample_f32((0, 1)));
```

The standard cursors also work in the emulated i686 Rust compatibility build. The pinned Rattle compiler targets x86-64 Linux.

## Exact sequences

The common mixer input at zero-based position `p` is `origin + (p + 1) * step` modulo 2⁶⁴. Let `G = 0x9e3779b97f4a7c15`.

- **Split** — `SplitMix::new(seed)` sets `origin = mix64(seed + G)` and `step = mixGamma(seed + 2*G)`. The latter uses OpenJDK's odd-increment rule and bit-transition check. Seed zero starts with `ffab5127 f426956c 3477c71d` for SplitMix32. [math/Split.antt](math/Split.antt) proves the derived increment is odd, which is the condition for the counter to visit every 64-bit state, and proves the `seed + 2*G` address directly.
- **Root** — `SplitMix::root(seed)` sets `origin = seed` and `step = G`. Seed zero starts with `30f139dd 62f7fae9 9ab5225b`. This path preserves fixed-increment reference sequences. The 32-bit root stream showed an excess of repeated 38-bit windows near seed zero in [Rabbit](tests/stats/README.md).

Products wrap at 64 bits. Each pair `(k, m)` means `x = (x ^ (x >> k)) * m` with logical shifts.

| Output | First pair | Second pair | Final expression |
| --- | --- | --- | --- |
| SplitMix32, OpenJDK `nextInt()` | `(33, 0x62a9d9ed799705f5)` | `(28, 0xcb24d0a5c88c35b3)` | `x >> 32` |
| SplitMix64, OpenJDK `nextLong()` | `(30, 0xbf58476d1ce4e5b9)` | `(27, 0x94d049bb133111eb)` | `x ^ (x >> 31)` |

Every 32-bit word occurs 2³² times per full counter cycle. Unique indices can produce repeated 32-bit values. SplitMix64 permutes the 64-bit word space. `unit_f32` divides the top 24 bits of the word by 2²⁴ and `unit_f64` divides the top 53 bits by 2⁵³. Both conversions can yield zero and exclude one. Use a fresh Java generator per output type when comparing independent cursors.

### Replaying old recordings

All preview 2 entry points still select the root mode, including `Rng32::new`, `Rng64::new`, both `from_position` constructors and the free functions `noise32`, `noise64`, `fill32`, `fill64`, `sample_f32` and `sample_f64`. For SquirrelNoise5 recordings check out `v0.1.0-preview.1`. Its 64-bit stream matches the current root. Widen any typed 32-bit seed and position arguments when migrating.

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
| Standalone AnTT | The [specification](specs/Lib.antt) covers counter arithmetic and both mixers. The [proofs](math/) cover counter replay and chunk offsets for any increment, skip composition, partition coverage and endpoint bounds, fixed-increment two-word arithmetic and full-cycle counts, split-increment oddness, grid bounds and 312 integer vector equalities. The split-vector checks take the derived step as an input. Key initialization is checked against Java. |
| Native compatibility | The x86-64 and emulated i686 runs match all 78 [vectors](tests/vectors.csv), including float bit patterns. The replay uses 1, 2, 3, 7 and 16 workers. |
| Independent comparisons | OpenJDK 21 matches 1,048,576 records of `u32`, `u64`, `f32` and `f64` values per mode. C++20 independently matches the root records. |
| Distribution checks | See the [statistical results and reproduction commands](tests/stats/README.md). |
| Rattle | Bazel target analysis, compiler verification of the implementation contracts and two Rattle replay runs passed. |

The Rust compatibility check removes only Rattle's contract and totality lines in a temporary copy. The standalone proofs check the mathematics. Runtime tests exercise the actual arithmetic bodies, conversions and scheduler. Statistical tests measure finite samples. Use these generators for simulation, not for secrets.

See [NOTICE.md](NOTICE.md) for sources and attribution.

## Releases

[RELEASE.md](RELEASE.md) is the version history, and its newest entry names the release that CI publishes. A push to `main` runs the Python reference vectors, the native Rust checks and the Rattle proof build in the pinned toolchain image. If `v<version>` does not exist yet, it then creates the tag and publishes the source archive, its checksum and the registry `source.json`. Releasing a new version means adding an entry to `RELEASE.md` and setting the same version in `MODULE.bazel`; pushing a version that is already tagged is a no-op.

## Licence

Released under the [MIT License](LICENSE).
