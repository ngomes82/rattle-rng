# Algorithm sources

## SplitMix

The [SplitMix paper](https://gee.cs.oswego.edu/dl/papers/oopsla14.pdf) describes splittable pseudorandom generators. This library uses the first child of a seeded OpenJDK generator for simulation and retains the fixed-increment parent for reproducibility. Each supports two output functions. For replay, the following definitions specify the exact sequences.

- **Stream initialization** follows the no-argument [OpenJDK split() and mixGamma functions](https://github.com/openjdk/jdk/blob/master/src/java.base/share/classes/java/util/SplittableRandom.java). The increment uses the MurmurHash3 finalizer, forces the low bit to one and applies OpenJDK’s adjustment when fewer than 24 bit transitions are present. The Rattle code evaluates each position algebraically.
- **SplitMix32** uses the Stafford variant 4 mixer from [OpenJDK's seeded SplittableRandom.nextInt()](https://github.com/openjdk/jdk/blob/master/src/java.base/share/classes/java/util/SplittableRandom.java). [Melissa O'Neill's C++ implementation](https://gist.github.com/imneme/6179748664e88ef3c34860f44309fc71) calls this variant `splitmix32`. Other implementations use that name for different functions. The Rattle implementation computes the initial counter directly, and the portable kernel represents each logical 64-bit word as a pair.
- **SplitMix64** follows [Sebastiano Vigna's fixed-increment implementation](https://prng.di.unimi.it/splitmix64.c), published in 2015 with a public-domain dedication and a permissive fallback. The source's warranty disclaimer applies. The root stream gives the same sequence as repeated `nextLong()` calls on a seeded OpenJDK `SplittableRandom`.

The [StandardUniform documentation](https://docs.rs/rand/latest/rand/distr/struct.StandardUniform.html) describes the high-bit conversion to floats. The JDK and statistical test programs are optional development tools. The library has no external RNG dependency.

## Earlier preview

The 32-bit path in `v0.1.0-preview.1` used SquirrelNoise5 from *Squirrel's Raw Noise utilities*, version 5, by Squirrel Eiserloh. See the [original header](http://eiserloh.net/noise/SquirrelNoise5.hpp), [header mirror](https://gist.github.com/kevinmoran/0198d8e9de0da7057abe8b8b34d50f86) and [Creative Commons Attribution 3.0 United States](https://creativecommons.org/licenses/by/3.0/us/). That revision's notice describes its adaptations.
