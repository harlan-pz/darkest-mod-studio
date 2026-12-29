#pragma once
#include <stdint.h>
static uint32_t dme_id(const char *s) {
    uint32_t v=0;
    while (*s) v=v*53u+(unsigned char)*s++;
    return v;
}
/* SplitMix64, for gameplay only. Drop the incomplete bucket before modulo. */
static unsigned dme_index(uint64_t *state, unsigned count) {
    uint32_t sample;
    do {
        uint64_t z=(*state+=UINT64_C(0x9e3779b97f4a7c15));
        z=(z^(z>>30))*UINT64_C(0xbf58476d1ce4e5b9);
        z=(z^(z>>27))*UINT64_C(0x94d049bb133111eb);
        sample=(uint32_t)((z^(z>>31))>>32);
    } while (sample < (0u-count)%count);
    return sample%count;
}
