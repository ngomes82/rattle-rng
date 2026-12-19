# SplitMix32 statistical checks

These checks use the fixed-increment OpenJDK `nextInt()` variant in this repository. All runs use seed zero and raw unsigned 32-bit output. A test battery checks particular data at a particular scale. Passing it cannot establish that every seed, stride or larger sample will pass.

## Results

| Battery | Input | Result |
| --- | --- | --- |
| TestU01 1.2.3 SmallCrush | 226,943,066 words, continuous | All 15 statistics passed |
| TestU01 1.2.3 Crush | 33,844,168,195 words, 96 disjoint ranges | All 144 statistics passed |
| PractRand 0.94 | 32 GiB via `stdin32` | No anomalies at any checkpoint |
| TestU01 1.2.3 BigCrush | Separate range per test | In progress |
| Dieharder 3.31.1 | Default `-a` run | In progress |

### Dieharder follow-up

The two initial weak results below were rechecked with 1,000 p-value samples apiece, starting at three different offsets. All six follow-ups passed. The original flags remain in the record. See [the Dieharder manual](https://manpages.debian.org/testing/dieharder/dieharder.1.en.html) on interpreting isolated weak results.

| Test | Original p | Start 0 | Start 2⁶⁰ | Start 2⁶¹ |
| --- | --- | --- | --- | --- |
| STS monobit | 0.99933070 | 0.73334993 | 0.65585688 | 0.46477048 |
| RGB bit distribution, tuple size 3 | 0.99963713 | 0.70843177 | 0.80314352 | 0.59896432 |

## Reproduce on Linux

The adapters use the compatibility build of the actual library. The raw byte producer calls `Rng32::fill`. The TestU01 callback calls `noise32` directly. Neither adapter reimplements the mixer.

Build from the repository root with Rust 2024 and a C compiler. Use a [TestU01 1.2.3 source installation](https://github.com/umontreal-simul/TestU01-2009) with `include/bbattery.h` and static archives under `lib`. Omit `--testu01` if you only need the stream producer.

```sh
out=$(mktemp -d)
python3 -B scripts/stats.py "$out" --testu01 /path/to/testu01
"$out/testu01" small 0 0
"$out/feed32" | RNG_test stdin32 -tlmax 32GB -seed 0x1
"$out/feed32" | dieharder -g 200 -a
```

`feed32 [position [seed]]` emits an unbounded stream of little-endian words until the reader closes the pipe. Both arguments default to zero. PractRand's `-seed` controls the test program. The generator seed is set on the producer. The recorded runs used x86-64 Linux.

### Partitioning the longer batteries

The second argument to `testu01` is the test ID. Zero runs a conventional continuous battery. A positive ID selects the specified component with TestU01's `bbattery_RepeatCrush` or `bbattery_RepeatBigCrush` API, with its original sample size, once. The final argument is the generator seed.

For reproducibility, test `i` in Crush starts at `i * 2^48`. BigCrush starts at `(128 + i) * 2^48`. The adapter checks that each component consumes less than 2⁴⁸ words. Changing process count preserves the results. The p-values can differ from a single continuous battery because each component starts at a different index.

```sh
export out
seq 1 96 | xargs -P 4 -n 1 sh -c '"$out/testu01" crush "$1" 0 > "$out/crush-$1.log"' sh
seq 1 106 | xargs -P 4 -n 1 sh -c '"$out/testu01" big "$1" 0 > "$out/big-$1.log"' sh
grep -h '^RESULT' "$out"/*.log
grep -h '^PVAL' "$out"/*.log | awk '$2 < 0.001 || $2 > 0.999'
```

Check process exit codes and the summary tables as well as the p-values. An adapter exit status of zero means that the requested statistics were produced. TestU01 flags values outside [0.001, 0.999] for review.

### Repeat the flagged Dieharder tests

```sh
for start in 0 1152921504606846976 2305843009213693952
do
    "$out/feed32" "$start" | dieharder -g 200 -d 100 -p 1000
    "$out/feed32" "$start" | dieharder -g 200 -d 200 -n 3 -p 1000
done
```
