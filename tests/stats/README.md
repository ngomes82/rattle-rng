# SplitMix32 statistical checks

These are measurements of this library's 32-bit output on x86-64 Linux. The **split** stream is the first child of a seeded OpenJDK SplittableRandom. The **root** has the original fixed increment. They use the same output mixer and have different sequences. The tests cannot certify arbitrary seeds, sample sizes or access patterns.

## Initialization and seed sensitivity

Each of the four seeds 0, 1, 42 and 2⁶³ was tested from position zero in both modes. We used TestU01 1.2.3. A review flag below means a p-value outside [0.001, 0.999]. [All 712 statistics](results/seed-checks.csv) include the original flags. Each row's word count is for its entire battery, repeated for every statistic in that battery.

| Battery | Input per test | Split, within thresholds | Root, within thresholds |
| --- | --- | --- | --- |
| SmallCrush | Standard continuous stream per seed | 60/60 | 60/60 |
| Alphabit | 24 × 2²⁴ bits, top 24 used by f32 | 68/68 | 68/68 |
| Alphabit | 32 × 2²⁴ bits, full words | 68/68 | 67/68 |
| Rabbit | 2²⁶ bits | 159/160 | 158/160 |

The root Alphabit flag was RandomWalk1 R at length 64, seed 0 (p = 0.00021045). No other seed triggered that check.

### Rabbit collision test

Rabbit's MultinomialBitsOver counts repeated 38-bit sliding windows within seven circular blocks of 9,586,976 bits. TestU01 estimates 1,170.26 collisions in total for this configuration. See the [observed counts and p-values](results/rabbit.csv).

- **Root, seed 0** produced 1,926 collisions (p ≈ 6.96 × 10⁻⁹¹). Two TestU01 builds and an independent sort of the windows gave the same count. The first block accounted for 974. Root seed 1 also raised a flag with 1,289 (p ≈ 0.000331). This is why the simulation examples use the split initialization.
- **Split, seeds 0, 1 and 42** produced 1,122, 1,214 and 1,187 collisions respectively. All were inside the threshold.
- **Split, seed 2⁶³** produced 1,296 collisions (p ≈ 0.000157). Repeating the same test at positions 2⁶⁰, 2⁶¹ and 3 × 2⁶⁰ gave 1,144, 1,190 and 1,157 (p ≈ 0.774, 0.286 and 0.644). This isolated flag warrants keeping the seed in the regression set. These additional samples do not cancel the original observation.

## Seed-zero batteries

### Split

SmallCrush passed all 15 statistics on 226,980,460 consecutive words. [PractRand 0.94](results/split-practrand.csv) reported no anomalies at all nine checkpoints through 32 GiB, with 251 test results at the largest checkpoint. The four-seed table includes the additional Rabbit and Alphabit results. The split-stream Crush, BigCrush and Dieharder runs were incomplete at the preview 3 cutoff. The full results below apply only to the root.

### Root

| Battery | Input | Result |
| --- | --- | --- |
| TestU01 1.2.3 SmallCrush | 226,943,066 words, continuous | All 15 statistics within thresholds |
| TestU01 1.2.3 Crush | 33,844,168,195 words, 96 disjoint ranges | All 144 within thresholds |
| TestU01 1.2.3 BigCrush | 357,104,798,899 words, 106 disjoint ranges | All 160 within thresholds |
| PractRand 0.94 | 32 GiB via `stdin32` | No anomalies at nine checkpoints |
| Dieharder 3.31.1 | Continuous default `-a` run | 112 passed, 2 weak, 0 failed |

[Root TestU01 p-values](results/root-testu01.csv) · [PractRand checkpoints](results/root-practrand.csv) · [Dieharder assessments](results/root-dieharder.csv)

### Root Dieharder follow-up

The two initial weak results below were rechecked with 1,000 p-value samples apiece, starting at three different offsets. All six follow-ups passed. The original flags remain in the record. See [the Dieharder manual](https://manpages.debian.org/testing/dieharder/dieharder.1.en.html) on interpreting isolated weak results.

| Test | Original p | Start 0 | Start 2⁶⁰ | Start 2⁶¹ |
| --- | --- | --- | --- | --- |
| STS monobit | 0.99933070 | 0.73334993 | 0.65585688 | 0.46477048 |
| RGB bit distribution, tuple size 3 | 0.99963713 | 0.70843177 | 0.80314352 | 0.59896432 |

## Reproduce on Linux

Use Rust 2024, a C compiler and [TestU01 1.2.3](https://github.com/umontreal-simul/TestU01-2009) with `include/bbattery.h` and the static archives under `lib`. Omit `--testu01` for a standalone stream producer. The producer calls the actual cursor fill. TestU01 calls the library's indexed lookup. The adapters use the Rust compatibility build and contain no copy of the mixer.

```sh
out=$(mktemp -d)
python3 -B scripts/stats.py "$out" --testu01 /path/to/testu01
for seed in 0 1 42 9223372036854775808
do
    for battery in small alpha24 alpha32 rabbit
    do
        "$out/testu01" "$battery" 0 "$seed" split
        "$out/testu01" "$battery" 0 "$seed"
    done
done
for block in 0 1 2 3
do
    "$out/testu01" rabbit1 "$block" 9223372036854775808 split
done
"$out/testu01" rabbit1 0 0
"$out/feed32" 0 0 split | RNG_test stdin32 -tlmax 32GB -seed 0x1
"$out/feed32" | RNG_test stdin32 -tlmax 32GB -seed 0x1
"$out/feed32" | dieharder -g 200 -a
python3 -B tests/stats/dieharder.py "$out" --jobs 2
```

`feed32 [position [seed [split]]]` emits little-endian words until the reader closes the pipe. Position and seed default to zero. Omitting `split` selects the fixed-increment root in both adapters. PractRand's `-seed` controls the test program. The generator seed is set on the producer.

The `rabbit1` command runs just Rabbit's first component with detailed collision counts. Block `k` starts at `k * 2^60`. The Dieharder script assigns each split-stream case listed in `cases()` a start of `(256 + case_index) * 2^48` and writes one report per case. Case numbers begin at zero.

### Partitioning the longer batteries

The second argument for Crush and BigCrush is the test ID. Zero runs the conventional continuous battery. A positive ID selects one complete component with TestU01's `bbattery_RepeatCrush` or `bbattery_RepeatBigCrush` API at its original sample size. The next argument is the generator seed.

Crush test `i` starts at `i * 2^48`. BigCrush test `i` starts at `(128 + i) * 2^48`. Each must use less than 2⁴⁸ words. Changing process count preserves the results, but each component uses a different starting point from a continuous battery. Remove the final `split` argument on each invocation for the root run.

```sh
export out
seq 1 96 | xargs -P 4 -n 1 sh -c '"$out/testu01" crush "$1" 0 split > "$out/crush-$1.log"' sh
seq 1 106 | xargs -P 4 -n 1 sh -c '"$out/testu01" big "$1" 0 split > "$out/big-$1.log"' sh
grep -h '^RESULT' "$out"/*.log
grep -h '^PVAL' "$out"/*.log | awk '$2 < 0.001 || $2 > 0.999'
```

Check the exit codes, report counts and summary tables. An adapter exit status of zero means the requested statistics were produced. Each record in the TestU01 files repeats the total word count of its component. Count each component only once when summing draws.

### Repeat the flagged root Dieharder tests

```sh
for start in 0 1152921504606846976 2305843009213693952
do
    "$out/feed32" "$start" | dieharder -g 200 -d 100 -p 1000
    "$out/feed32" "$start" | dieharder -g 200 -d 200 -n 3 -p 1000
done
```
