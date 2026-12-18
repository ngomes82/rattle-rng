# Algorithm sources

## SquirrelNoise5

SquirrelNoise5 from *Squirrel's Raw Noise utilities*, version 5, by Squirrel Eiserloh. [Original header](http://eiserloh.net/noise/SquirrelNoise5.hpp) · [Header mirror](https://gist.github.com/kevinmoran/0198d8e9de0da7057abe8b8b34d50f86) · [Creative Commons Attribution 3.0 United States](https://creativecommons.org/licenses/by/3.0/us/).

The 32-bit implementation takes the position's unsigned bit pattern directly and separates the initial multiply and add from the output mix. The AnTT model and Python oracle express the same operations. The C++ test uses the supplied function with abbreviated comments. The floating-point conversion uses the high 24 bits for a half-open interval.

## SplitMix64

The 64-bit path uses [Sebastiano Vigna's fixed-increment SplitMix64](https://prng.di.unimi.it/splitmix64.c), published in 2015 with a public-domain dedication and a permissive fallback. The implementation computes the position of each draw directly. The C++ test uses sequential advancement. The source's warranty disclaimer applies.

## Floating-point grids

The [StandardUniform documentation](https://docs.rs/rand/latest/rand/distr/struct.StandardUniform.html) describes the high-bit conversion used here. No external random-number library is linked.
