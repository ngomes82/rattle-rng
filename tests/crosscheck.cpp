// Independent sequential reference for both fixed-increment SplitMix outputs.
// The OpenJDK comparison separately checks the actual java.util implementation.
#include <cstdint>
#include <cstdio>

static_assert(sizeof(float) == 4 && sizeof(double) == 8);

int main() {
    constexpr uint64_t gamma = 0x9e3779b97f4a7c15ULL;
    for (uint64_t j = 0; j < 16; ++j) {
        const uint64_t seed = 0xc000003400000001ULL * j;
        const uint64_t base = j * 0x80000000ffff8000ULL;
        uint64_t state = seed + base * gamma;
        for (uint32_t i = 0; i < 65536; ++i) {
            state += gamma;
            uint64_t x = (state ^ (state >> 33)) * 0x62a9d9ed799705f5ULL;
            x = (x ^ (x >> 28)) * 0xcb24d0a5c88c35b3ULL;
            uint32_t a = uint32_t(x >> 32);
            uint64_t b = (state ^ (state >> 30)) * 0xbf58476d1ce4e5b9ULL;
            b = (b ^ (b >> 27)) * 0x94d049bb133111ebULL;
            b ^= b >> 31;
            float c = float(a >> 8) * 0x1p-24f;
            double d = double(b >> 11) * 0x1p-53;
            if (fwrite(&a, 4, 1, stdout) != 1 || fwrite(&b, 8, 1, stdout) != 1 ||
                fwrite(&c, 4, 1, stdout) != 1 || fwrite(&d, 8, 1, stdout) != 1)
                return 1;
        }
    }
    return fflush(stdout) != 0;
}
