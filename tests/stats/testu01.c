// TestU01 1.2.3. Test zero runs the standard battery on one continuous stream.
// Crush and BigCrush use the component ID. rabbit1 takes a block ID.
#include <bbattery.h>
#include <swrite.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

extern void init_stream(uint64_t seed, int split);
extern uint32_t draw_at(uint64_t position);
static uint64_t cursor, seed;
static unsigned int draw(void) { return draw_at(cursor++); }

int main(int argc, char **argv) {
    if (argc != 4 && !(argc == 5 && !strcmp(argv[4], "split"))) {
        fprintf(stderr, "usage: testu01 small|crush|big|rabbit|rabbit1|alpha32|alpha24 test_id seed [split]\n");
        return 2;
    }
    int small = !strcmp(argv[1], "small");
    int crush = !strcmp(argv[1], "crush");
    int big = !strcmp(argv[1], "big");
    int rabbit = !strcmp(argv[1], "rabbit");
    int collision = !strcmp(argv[1], "rabbit1");
    int alpha32 = !strcmp(argv[1], "alpha32");
    int alpha24 = !strcmp(argv[1], "alpha24");
    char *end;
    long test = strtol(argv[2], &end, 10);
    if (!*argv[2] || *end || !(small || crush || big || rabbit || collision || alpha32 || alpha24) ||
        test < 0 || test > (crush ? 96 : big ? 106 : collision ? 15 : 0)) return 2;
    seed = strtoull(argv[3], &end, 0);
    if (!*argv[3] || *end) return 2;

    init_stream(seed, argc == 5);
    int rep[201] = {0};
    rep[collision ? 1 : test] = 1;
    cursor = test ? ((uint64_t)(test + (big ? 128 : 0)) << 48) : 0;
    if (collision) cursor = (uint64_t)test << 60;
    uint64_t begin = cursor;
    swrite_Basic = collision ? TRUE : FALSE;
    unif01_Gen *g = unif01_CreateExternGenBits("rattle-rng SplitMix32", draw);
    if (small) bbattery_SmallCrush(g);
    else if (collision) bbattery_RepeatRabbit(g, 0x1p26, rep);
    else if (rabbit) bbattery_Rabbit(g, 0x1p26);
    else if (alpha32) bbattery_Alphabit(g, 32 * 0x1p24, 0, 32);
    else if (alpha24) bbattery_Alphabit(g, 24 * 0x1p24, 0, 24);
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
