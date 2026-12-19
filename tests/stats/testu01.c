// TestU01 1.2.3. Test zero runs the standard battery on one continuous stream.
// A positive test ID selects one complete component on its own index range.
#include <bbattery.h>
#include <swrite.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

extern uint32_t draw_at(uint64_t position, uint64_t seed);
static uint64_t cursor, seed;
static unsigned int draw(void) { return draw_at(cursor++, seed); }

int main(int argc, char **argv) {
    if (argc != 4) {
        fprintf(stderr, "usage: testu01 small|crush|big test_id seed\n");
        return 2;
    }
    int small = !strcmp(argv[1], "small");
    int crush = !strcmp(argv[1], "crush");
    int big = !strcmp(argv[1], "big");
    char *end;
    long test = strtol(argv[2], &end, 10);
    if (!*argv[2] || *end || !(small || crush || big) ||
        test < 0 || test > (small ? 0 : crush ? 96 : 106)) return 2;
    seed = strtoull(argv[3], &end, 0);
    if (!*argv[3] || *end) return 2;

    int rep[201] = {0};
    rep[test] = 1;
    cursor = test ? ((uint64_t)(test + (big ? 128 : 0)) << 48) : 0;
    uint64_t begin = cursor;
    swrite_Basic = FALSE;
    unif01_Gen *g = unif01_CreateExternGenBits("rattle-rng SplitMix32", draw);
    if (small) bbattery_SmallCrush(g);
    else if (crush && test) bbattery_RepeatCrush(g, rep);
    else if (big && test) bbattery_RepeatBigCrush(g, rep);
    else if (crush) bbattery_Crush(g);
    else bbattery_BigCrush(g);
    unif01_DeleteExternGenBits(g);
    printf("RESULT %s %ld %llu %d\n", argv[1], test,
           (unsigned long long)(cursor - begin), bbattery_NTests);
    for (int i = 0; i < bbattery_NTests; i++)
        printf("PVAL %.17g %s\n", bbattery_pVal[i], bbattery_TestNames[i]);
    return !bbattery_NTests || (test && cursor - begin >= (UINT64_C(1) << 48));
}
