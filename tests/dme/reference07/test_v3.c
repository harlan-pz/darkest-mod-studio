/* MSVC x64. Only synthetic inventories, no installed copies or save data. */
#define DME_TEST
#include "steam.c"
#include <assert.h>

static void tables(void) {
    int seen[A_MAX] = {0}, grade[6] = {0}, special = 0;
    assert(rt.h.na == 72 && rt.h.ni == 321 && rt_index("unknown_trinket") == -1);
    for (int i = 0; i < rt.h.ni; i++) {
        for (int k = 0; k < 250; k++) {
            RtPiece p, back;
            assert(rt_roll(i, &rng, &p));
            assert(rt.items[i].cap[p.cap - 6] && rt_cost(&p) <= p.cap);
            int triggers = 0;
            for (int j = 0; j < 3; j++) {
                RtRoll r = p.slot[j];
                assert(rt.pool[i][r.a] && r.value >= rt.aff[r.a].range[r.tier][0] &&
                       r.value <= rt.aff[r.a].range[r.tier][1]);
                if (rt.event[r.a]) {
                    triggers++;
                    special++;
                    assert(r.tier >= 3 && j == 2);
                }
                seen[r.a]++;
                grade[r.tier]++;
            }
            assert(triggers <= 1);
            uint32_t data[RT_WORDS];
            unsigned n = rt_encode(&p, data);
            assert(rt_decode(data, n, &back) && !memcmp(&p, &back, sizeof p));
            assert(!rt_decode(data, n - 1, &back));
            data[n - 1] = 0;
            assert(!rt_decode(data, n, &back));
        }
    }
    printf("Functional pieces: %d / 80250\n", special);
    assert(special > 9100 && special < 10100);
    for (int i = 0; i < rt.h.na; i++)
        assert(seen[i]);
    for (int i = 0; i < 6; i++)
        assert(grade[i]);
}
static void protected_items(void) {
    int pen = rt_index("ancestors_pen"), ring = rt_index("focus_ring");
    int stone = rt_index("speed_stone");
    assert(pen >= 0 && ring >= 0 && stone >= 0);
    assert(rt.donors[pen][ring] && !rt.donors[pen][stone]);
    for (int i = 0; i < rt.h.ni; ++i) {
        assert(!rt.donors[i][pen]);
        assert(rt.donors[ring][i] == (i == ring));
    }
    unsigned allowed = 0;
    for (int i = 0; i < 100; i++) {
        RtPiece base, source, out;
        assert(rt_roll(pen, &rng, &base) && base.cap == 15 && rt_roll(ring, &rng, &source));
        assert(rt_replace(ring, &source, 1, ring, &source, 1, &out) == RT_IDENTICAL);
        assert(rt_replace(pen, &base, 0, stone, &source, 0, &out) == RT_MATERIAL);
        if (rt_replace(pen, &base, 0, ring, &source, 0, &out) == RT_OK) {
            assert(out.cap == 15 && out.slot[0].lo == source.slot[0].lo);
            allowed++;
        }
    }
    assert(allowed);
}
static void transfers(void) {
    int codes[RT_IDENTICAL + 1] = {0}, growth = 0;
    for (int n = 0; n < 2000; n++) {
        Byte pack[2 * item_size] = {0};
        Selection s[2];
        for (int i = 0; i < 2; i++) {
            Byte *x = pack + i * item_size;
            x[0] = 1;
            memcpy(x + 4, "trinket", 8);
            memcpy(x + item_id, "focus_ring", 11);
            assert(apply_drop(x) && !apply_drop(x));
            assert(inspect_slot(pack, i, &s[i]));
        }
        s[0].slot = n % 3;
        s[1].slot = n / 3 % 3;
        RtPiece expected;
        int code =
            rt_replace(s[0].id, &s[0].piece, s[0].slot, s[1].id, &s[1].piece, s[1].slot, &expected);
        codes[code]++;
        assert(!transfer(pack, 2, s, s));
        assert(transfer(pack, 2, s, s + 1) == (code == RT_OK));
        if (!code) {
            Selection result;
            assert(!inspect_slot(pack, 1, &result) && inspect_slot(pack, 0, &result));
            assert(!memcmp(&expected, &result.piece, sizeof expected));
            assert(!transfer(pack, 2, s, s + 1));
            if (result.buffs.start != s->buffs.start) growth++;
        } else
            assert(unchanged(pack, 2, s) && unchanged(pack, 2, s + 1));
        free((void *)s[0].buffs.start);
        free((void *)s[1].buffs.start);
    }
    assert(codes[RT_OK] && codes[RT_SAME] && codes[RT_RED] && codes[RT_BUDGET] && growth);
    printf(
        "2000 transfers: ok %d, duplicate %d, corruption %d, budget %d, second event %d, identical %d, swapped %d\n",
        codes[0], codes[3], codes[4], codes[5], codes[6], codes[RT_IDENTICAL], growth);
}

#include "battle.h"
static void set_list(Byte *ptr, void *data, size_t bytes) {
    Span s = {(uintptr_t)data, (uintptr_t)data + bytes, (uintptr_t)data + bytes};
    memcpy(ptr, &s, sizeof s);
}
static void make_signal(Byte *p, int k, int t) {
    memset(p, 0, effect_size);
    snprintf((char *)p + effect_name, 40, "rt4_%s_%d", event_ids[k], t);
}
static void test_combat(void) {
    Byte *raid = calloc(1, 0x5400), *a = calloc(1, 0x1600), *b = calloc(1, 0x1600),
         *c = calloc(1, 0x1600), monster[64], summon[64];
    Byte(*fx)[8][effect_size] = calloc(3, 8 * effect_size);
    Byte *engine = raid + battle_data;
    Byte *all[] = {a, b, c};
    Byte *order[] = {monster, 0, 0, a, 0, 0, b, 0, 0, c, 0, 0};
    Byte *aim[] = {a, 0, 0, 0};
    set_list(raid + party_list, all, sizeof all);
    set_list(engine + turn_order, order, sizeof order);
    set_list(engine + targets, aim, sizeof aim);
    for (int i = 0; i < 3; i++) {
        *(int *)(all[i] + hero_id) = i + 1;
        *value_at(all[i], life) = 12;
        *value_at(all[i], stress) = 40;
        set_list(all[i] + actor_effects, fx[i], sizeof fx[i]);
    }
    int *stage = (int *)(engine + phase), *round = (int *)(engine + round_index);
    Byte **acting = (Byte **)(engine + active_actor);
    *acting = monster;
    *round = 1;
    *stage = 29;
    battle_frame(raid);
    *stage = 34;
    make_signal(fx[0][0], GRIT, 3);
    make_signal(fx[0][1], GRIT, 5);
    *value_at(a, life) = 8;
    battle_frame(raid);
    assert(*value_at(a, life) == 11);
    make_signal(fx[0][2], GRIT, 5);
    battle_frame(raid);
    assert(*value_at(a, life) == 11);
    *round = 2;
    *stage = 29;
    battle_frame(raid);
    *stage = 34;
    *value_at(a, life) = 0;
    make_signal(fx[0][3], GRIT, 5);
    battle_frame(raid);
    assert(*value_at(a, life) == 0 && battle.quota[0].used[GRIT] == 2);
    *value_at(a, life) = 9;
    *acting = c;
    *stage = 29;
    battle_frame(raid);
    *stage = 34;
    for (int i = 0; i < 3; i++) {
        *value_at(all[i], life) += 2;
        make_signal(fx[i][4], AID, 4);
    }
    battle_frame(raid);
    assert(*value_at(a, life) == 13 && *value_at(b, life) == 14 && *value_at(c, life) == 14);
    *acting = monster;
    *stage = 30;
    battle_frame(raid);
    *stage = 34;
    make_signal(fx[1][0], STEP, 3);
    battle_frame(raid);
    make_signal(fx[1][1], STEP, 5);
    battle_frame(raid);
    assert(*value_at(fx[1][0], effect_amount) == 0 && *value_at(fx[1][1], effect_amount) > .069f);
    *stage = 29;
    *(int *)(fx[2][0] + effect_type) = GUARDED;
    *(int *)(fx[2][0] + guarded_by) = 2;
    battle_frame(raid);
    *stage = 32;
    *(Byte **)(engine + 0x230) = c;
    battle_frame(raid);
    *stage = 34;
    *value_at(b, life) = 12;
    make_signal(fx[1][2], GUARD, 4);
    battle_frame(raid);
    assert(*value_at(fx[1][2], effect_amount) > .079f);
    *stage = 29;
    *acting = a;
    battle_frame(raid);
    *stage = 34;
    aim[0] = summon;
    make_signal(fx[0][5], FINISH, 5);
    battle_frame(raid);
    assert(*value_at(a, stress) == 40);
    aim[0] = monster;
    make_signal(fx[0][6], FINISH, 5);
    battle_frame(raid);
    assert(*value_at(a, stress) == 36);
    *stage = 29;
    *acting = monster;
    battle_frame(raid);
    *stage = 34;
    for (int i = 0; i < 2; i++) {
        *(int *)(fx[2][1 + i] + effect_type) = BLEED - i;
        *value_at(fx[2][1 + i], effect_amount) = 2;
    }
    rng = 0;
    for (;; rng++) {
        uint64_t trial = rng;
        if (dme_index(&trial, 100) < 60) break;
    }
    make_signal(fx[2][3], CLEAR_DOT, 5);
    battle_frame(raid);
    assert(*value_at(fx[2][1], effect_amount) == 0 && *value_at(fx[2][2], effect_amount) == 2);
    *stage = 0;
    battle_frame(raid);
    assert(!battle.raid);
    free(fx);
    free(a);
    free(b);
    free(c);
    free(raid);
    puts("PASS six events, double gear, death's door, charges, party heal, refresh, summon, guard, DOT "
         "priority");
}

int wmain(int argc, wchar_t **argv) {
    wchar_t ini[MAX_PATH];
    DWORD n =
        GetFullPathNameW(argc > 1 ? argv[1] : L"mods/RandomTrinkets/dme/loot.ini", MAX_PATH, ini, NULL);
    assert(n && n < MAX_PATH && load_rule(ini, "Random Trinkets", rules));
    rule_count = rt_active = 1;
    tables();
    transfers();
    protected_items();
    test_combat();
    puts("PASS 80250 rolls / native roundtrips");
    return 0;
}
