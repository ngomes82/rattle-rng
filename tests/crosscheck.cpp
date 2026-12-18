// Optional independent C++20 oracle for the Linux x86-64 target.
// SquirrelNoise5 by Squirrel Eiserloh, CC BY 3.0 US. Supplied C++ function,
// with comments shortened. SplitMix64 by Sebastiano Vigna. See NOTICE.md.
#include <bit>
#include <cstdint>
#include <cstdio>

static_assert(sizeof(unsigned int) == 4 && sizeof(float) == 4 && sizeof(double) == 8);

constexpr unsigned int SquirrelNoise5(int positionX, unsigned int seed) {
    constexpr unsigned int SQ5_BIT_NOISE1 = 0xd2a80a3f;
    constexpr unsigned int SQ5_BIT_NOISE2 = 0xa884f197;
    constexpr unsigned int SQ5_BIT_NOISE3 = 0x6C736F4B;
    constexpr unsigned int SQ5_BIT_NOISE4 = 0xB79F3ABB;
    constexpr unsigned int SQ5_BIT_NOISE5 = 0x1b56c4f5;
    unsigned int mangledBits = (unsigned int) positionX;
    mangledBits *= SQ5_BIT_NOISE1;
    mangledBits += seed;
    mangledBits ^= (mangledBits >> 9);
    mangledBits += SQ5_BIT_NOISE2;
    mangledBits ^= (mangledBits >> 11);
    mangledBits *= SQ5_BIT_NOISE3;
    mangledBits ^= (mangledBits >> 13);
    mangledBits += SQ5_BIT_NOISE4;
    mangledBits ^= (mangledBits >> 15);
    mangledBits *= SQ5_BIT_NOISE5;
    mangledBits ^= (mangledBits >> 17);
    return mangledBits;
}

// Increment the 64-bit state, with no access to the requested position.
uint64_t sequential(uint64_t& state) {
    state += 0x9e3779b97f4a7c15ULL;
    uint64_t x = state;
    x = (x ^ (x >> 30)) * 0xbf58476d1ce4e5b9ULL;
    x = (x ^ (x >> 27)) * 0x94d049bb133111ebULL;
    return x ^ (x >> 31);
}

int main() {
    for (uint64_t j = 0; j < 16; ++j) {
        uint64_t seed = 0xc000003400000001ULL * j;
        uint64_t state = seed;
        for (uint32_t i = 0; i < 65536; ++i) {
            auto p = uint32_t(i * j * 0x7fffffffU + i);
            auto a = SquirrelNoise5(std::bit_cast<int>(p), uint32_t(seed));
            auto b = sequential(state);
            auto c = float(a >> 8) * 0x1p-24f;
            auto d = double(b >> 11) * 0x1p-53;
            if (fwrite(&a, 4, 1, stdout) != 1 || fwrite(&b, 8, 1, stdout) != 1 ||
                fwrite(&c, 4, 1, stdout) != 1 || fwrite(&d, 8, 1, stdout) != 1)
                return 1;
        }
    }
    return fflush(stdout) != 0;
}
