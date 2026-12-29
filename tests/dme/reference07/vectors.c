#include <windows.h>
#include <stdint.h>
#include <stdio.h>
#include <assert.h>
#include <string.h>
#include "drops.h"
int main(void) {
    FILE *f = fopen("affixes.bin", "rb");
    assert(f && rt_read(f));
    fclose(f);
    uint64_t seed = 20261227;
    for (unsigned i = 0; i < rt.h.ni; i++) {
        for (int j = 0; j < 40; j++) {
            RtPiece p;
            uint32_t v[7];
            assert(rt_roll(i, &seed, &p));
            unsigned n = rt_encode(&p, v);
            printf("%s", rt.items[i].id);
            for (unsigned k = 0; k < n; k++)
                printf(" %u", v[k]);
            puts("");
        }
    }
    return 0;
}
