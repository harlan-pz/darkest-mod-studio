/* Data-only DME schema 3. The on-disk tables are little-endian. No pointers,
   paths, code, or executable callbacks are accepted from a content mod. */
#pragma once
#include "random.h"
#include <stdio.h>
#include <string.h>
enum { A_MAX = 96, I_MAX = 512, RT_SLOTS = 3, RT_WORDS = 7, V_MAX = 4096 };
#pragma pack(push, 1)
typedef struct {
    char id[24], name[48];
    uint8_t family, weight, percent, pair;
    int8_t range[6][2];
    uint8_t grades[6];
} RtAffix;
typedef struct {
    char id[64], name[112];
    uint16_t cap[10];
    uint8_t grades[6];
} RtItem;
typedef struct {
    char magic[8];
    uint16_t na, ni;
    uint32_t caps[10];
} RtHeader;
#pragma pack(pop)
typedef struct {
    uint32_t lo, hi;
    int a, tier, value;
} RtRoll;
typedef struct {
    unsigned cap;
    RtRoll slot[RT_SLOTS];
} RtPiece;
typedef struct {
    RtHeader h;
    RtAffix aff[A_MAX];
    RtItem items[I_MAX];
    uint8_t pool[I_MAX][A_MAX], donors[I_MAX][I_MAX];
    RtRoll choices[V_MAX];
    unsigned first[A_MAX][6], count;
    uint8_t event[A_MAX];
} RtTable;
enum { EV_NONE, FINISH, AID, GRIT, STEP, GUARD, CLEAR_DOT, EV_COUNT };
static const char *event_ids[EV_COUNT] = {"", "finish", "aid", "grit", "sidestep", "guarded", "clear"};
static RtTable rt;
static unsigned rt_active; /* 1-based position in mounted rule list */
static int rt_read(FILE *f) {
    char id[80];
    memset(&rt, 0, sizeof rt);
    if (fread(&rt.h, sizeof rt.h, 1, f) != 1 ||
        (memcmp(rt.h.magic, "DMELOOT3", 8) && memcmp(rt.h.magic, "DMELOOT4", 8)) || !rt.h.na ||
        rt.h.na > A_MAX || !rt.h.ni || rt.h.ni > I_MAX)
        return 0;
    for (unsigned i = 0; i < rt.h.na; i++) {
        RtAffix *a = rt.aff + i;
        if (fread(a, sizeof *a, 1, f) != 1 || !memchr(a->id, 0, sizeof a->id) || !word(a->id) ||
            !memchr(a->name, 0, sizeof a->name) || a->family >= rt.h.na || !a->weight ||
            a->percent > 1 || a->pair > 1)
            return 0;
        if (rt.h.magic[7] == '4')
            for (int e = 1; e < EV_COUNT; e++)
                if (!strcmp(a->id, event_ids[e])) rt.event[i] = (uint8_t)e;
        for (int j = 0; j < 6; j++) {
            int low = a->range[j][0], high = a->range[j][1];
            if (!low && !high) {
                if (a->grades[j]) return 0;
                continue;
            }
            if (low > high || low * high <= 0 || !a->grades[j]) return 0;
            rt.first[i][j] = rt.count;
            for (int v = low; v <= high; v++) {
                if (rt.count == V_MAX) return 0;
                snprintf(id, sizeof id, "RT3_%s_%d_%d", a->id, j, abs(v));
                RtRoll *r = &rt.choices[rt.count++];
                r->a = i;
                r->tier = j;
                r->value = v;
                r->lo = dme_id(id);
                if (a->pair) {
                    strcat_s(id, sizeof id, "_H");
                    r->hi = dme_id(id);
                }
            }
        }
    }
    for (unsigned i = 0; i < rt.h.ni; i++) {
        RtItem *t = rt.items + i;
        if (fread(t, sizeof *t, 1, f) != 1 || !memchr(t->id, 0, sizeof t->id) ||
            !memchr(t->name, 0, sizeof t->name) || !word(t->id) ||
            fread(rt.pool[i], 1, rt.h.na, f) != rt.h.na || fread(rt.donors[i], 1, rt.h.ni, f) != rt.h.ni)
            return 0;
        unsigned total = 0;
        for (int k = 0; k < 10; k++)
            total += t->cap[k];
        if (total != 1000) return 0;
        for (unsigned k = 0; k < rt.h.ni; k++)
            if (rt.donors[i][k] > 1) return 0;
        for (unsigned k = 0; k < rt.h.na; k++)
            if (rt.pool[i][k] > 5 || (rt.pool[i][k] && ((rt.pool[i][k] >= 4) != !!rt.event[k])))
                return 0;
    }
    return fgetc(f) == EOF && !ferror(f);
}
static int rt_load(const wchar_t *ini) {
    wchar_t path[3 * MAX_PATH];
    if (wcslen(ini) + 8 >= _countof(path)) return 0;
    wcscpy_s(path, _countof(path), ini);
    wchar_t *p = wcsrchr(path, L'\\');
    if (!p) return 0;
    wcscpy_s(p + 1, _countof(path) - (p + 1 - path), L"affixes.bin");
    DWORD attr = GetFileAttributesW(path);
    if (attr == INVALID_FILE_ATTRIBUTES ||
        (attr & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY)))
        return 0;
    FILE *f = NULL;
    if (_wfopen_s(&f, path, L"rb")) return 0;
    int ok = rt_read(f);
    fclose(f);
    return ok;
}
static int rt_index(const char *id) {
    for (unsigned i = 0; i < rt.h.ni; i++)
        if (!strncmp(rt.items[i].id, id, 64)) return (int)i;
    return -1;
}
static int rt_pick(int item, const uint8_t *used, uint64_t *seed) {
    unsigned total[3] = {0}, n[2] = {0};
    uint8_t seen[2][A_MAX] = {0};
    for (unsigned i = 0; i < rt.h.na; i++) {
        unsigned p = rt.pool[item][i], g = rt.aff[i].family;
        if (!p || p > 3 || used[g]) continue;
        total[2] += rt.aff[i].weight;
        if (p < 3) {
            total[p - 1] += rt.aff[i].weight;
            if (!seen[p - 1][g]++) n[p - 1]++;
        }
    }
    if (!total[2]) return -1;
    unsigned roll = dme_index(seed, 300), x = 60 * (n[0] > 2 ? 2 : n[0]), y = 35 * (n[1] > 3 ? 3 : n[1]);
    unsigned pool = roll < x ? 1 : roll < x + y ? 2 : 3;
    roll = dme_index(seed, total[pool - 1]);
    for (unsigned i = 0; i < rt.h.na; i++) {
        unsigned p = rt.pool[item][i];
        if (!p || p > 3 || used[rt.aff[i].family] || (pool != 3 && p != pool)) continue;
        if (roll < rt.aff[i].weight) return i;
        roll -= rt.aff[i].weight;
    }
    return -1;
}
static int rt_event_pick(int item, uint64_t *seed) {
    if (rt.h.magic[7] != '4' || dme_index(seed, 100) >= 12) return -1;
    unsigned total = 0, weight[A_MAX] = {0};
    for (unsigned i = 0; i < rt.h.na; i++)
        if (rt.pool[item][i] >= 4) {
            weight[i] = rt.aff[i].weight * (rt.pool[item][i] == 5 ? 2 : 1);
            total += weight[i];
        }
    if (!total) return -1;
    unsigned pick = dme_index(seed, total);
    for (unsigned i = 0; i < rt.h.na; i++) {
        if (pick < weight[i]) return (int)i;
        pick -= weight[i];
    }
    return -1;
}
static unsigned rt_cost(const RtPiece *x) { return x->slot[0].tier + x->slot[1].tier + x->slot[2].tier; }
static int rt_roll(int item, uint64_t *seed, RtPiece *piece) {
    if (item < 0 || item >= rt.h.ni) return 0;
    RtItem *t = &rt.items[item];
    unsigned roll = dme_index(seed, 1000);
    int k = 0;
    while (roll >= t->cap[k]) {
        roll -= t->cap[k];
        k++;
    }
    piece->cap = 6 + k;
    int picks[3], event = rt_event_pick(item, seed);
    uint8_t used[A_MAX] = {0};
    const uint8_t *weights[3];
    for (int i = 0; i < 3; i++) {
        int index = i == 2 && event >= 0 ? event : rt_pick(item, used, seed);
        if (index < 0) return 0;
        picks[i] = index;
        RtAffix *a = rt.aff + index;
        used[a->family] = 1;
        /* Sparse tiers (speed) take precedence over rarity weights. */
        weights[i] = a->grades[1] ? t->grades : a->grades;
    }
    unsigned sum = 0, cdf[216];
    for (unsigned i = 0; i < 216; i++) {
        unsigned a = i % 6, b = i / 6 % 6, c = i / 36;
        if (a + b + c <= piece->cap && (!a + !b + !c) <= 1)
            sum += (unsigned)weights[0][a] * weights[1][b] * weights[2][c];
        cdf[i] = sum;
    }
    if (!sum) return 0;
    roll = dme_index(seed, sum);
    unsigned triple = 0;
    while (roll >= cdf[triple])
        triple++;
    for (int i = 0; i < 3; i++, triple /= 6) {
        unsigned tier = triple % 6, a = picks[i];
        const int8_t *r = rt.aff[a].range[tier];
        if (!r[0]) return 0;
        piece->slot[i] = rt.choices[rt.first[a][tier] + dme_index(seed, 1 + r[1] - r[0])];
    }
    return 1;
}
static unsigned rt_encode(const RtPiece *p, uint32_t *words) {
    unsigned n = 0;
    for (int i = 0; i < 3; i++) {
        words[n++] = p->slot[i].lo;
        if (p->slot[i].hi) words[n++] = p->slot[i].hi;
    }
    words[n++] = rt.h.caps[p->cap - 6];
    return n;
}
static int rt_decode(const uint32_t *words, unsigned n, RtPiece *p) {
    if (n < 4 || n > RT_WORDS) return 0;
    unsigned cap = 0;
    while (cap < 10 && words[n - 1] != rt.h.caps[cap])
        cap++;
    if (cap == 10) return 0;
    p->cap = 6 + cap;
    uint8_t seen[A_MAX] = {0};
    int red = 0, events = 0;
    unsigned j = 0;
    for (int i = 0; i < 3; i++) {
        if (j >= n - 1) return 0;
        unsigned z = 0;
        while (z < rt.count && rt.choices[z].lo != words[j])
            z++;
        if (z >= rt.count) return 0;
        j++;
        RtRoll r = rt.choices[z];
        if (r.hi && (j >= n - 1 || words[j++] != r.hi)) return 0;
        if (seen[rt.aff[r.a].family]++) return 0;
        if (rt.event[r.a] && ++events > 1) return 0;
        if (!r.tier && ++red > 1) return 0;
        p->slot[i] = r;
    }
    return j == n - 1 && rt_cost(p) <= p->cap;
}
enum { RT_OK, RT_MATERIAL, RT_FILTER, RT_SAME, RT_RED, RT_BUDGET, RT_TWO_EVENTS, RT_IDENTICAL };
static int rt_replace(int target, const RtPiece *base, int pos, int donor, const RtPiece *src,
                      int chosen, RtPiece *result) {
    if (target < 0 || target >= rt.h.ni || donor < 0 || donor >= rt.h.ni || (unsigned)pos >= 3 ||
        (unsigned)chosen >= 3 || !rt.donors[target][donor])
        return RT_MATERIAL;
    RtRoll r = src->slot[chosen];
    RtRoll old = base->slot[pos];
    if (old.a == r.a && old.value == r.value && old.tier == r.tier) return RT_IDENTICAL;
    if (!rt.pool[target][r.a] || !rt.pool[donor][r.a]) return RT_FILTER;
    for (int i = 0; i < 3; i++)
        if (i != pos) {
            if (rt.aff[r.a].family == rt.aff[base->slot[i].a].family) return RT_SAME;
            if (rt.event[r.a] && rt.event[base->slot[i].a]) return RT_TWO_EVENTS;
            if (!r.tier && !base->slot[i].tier) return RT_RED;
        }
    RtPiece trial = *base;
    trial.slot[pos] = r;
    if (rt_cost(&trial) > trial.cap) return RT_BUDGET;
    *result = trial;
    return RT_OK;
}
