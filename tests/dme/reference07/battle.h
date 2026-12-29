/* Battle adapter for Steam 27064903. Only RT4 event carriers are consumed.
   All buffs are owned and saved by the game. No addresses survive a frame
   except for identity comparisons. */
#pragma once
#include <math.h>
enum {
    party_list = 8,
    battle_data = 0x4898,
    turn_order = 0x20,
    turn_index = 0xa0,
    round_index = 0xa8,
    active_actor = 0xd0,
    targets = 0x218,
    phase = 0x288,
    hero_id = 0x137c,
    life = 0x10a8,
    stress = 0x12fc,
    actor_effects = 0x460,
    effect_size = 0x418,
    effect_type = 8,
    effect_amount = 0x50,
    remaining = 0x54,
    effect_name = 0x69,
    mark = 0xb8,
    guarded_by = 0x14c,
    BLIGHT = 4,
    BLEED = 5,
    GUARDED = 27
};
typedef struct {
    Byte *actor;
    int id;
    Span effects;
    float hp;
    int guard, dots[2], slot;
    Byte *cleanser;
    int tier[EV_COUNT], spent[EV_COUNT];
    Byte *pulse[EV_COUNT];
} Fighter;
typedef struct {
    Byte *raid;
    int round, turn, stage, aid_used, intercept, encounter_target;
    struct {
        int id, dots[2];
        float hp;
    } prior[4];
    Byte *original[16];
    int n_original;
    /* A native marker can expire before an extra action. Keep the allowance
       with the hero GUID until a new round, independent of rank/equipment. */
    struct {
        int id, used[EV_COUNT];
    } quota[4];
} Encounter;
static Encounter battle;
static int view_list(Byte *data, size_t stride, unsigned max, Span *s, int writable) {
    memcpy(s, data, sizeof *s);
    size_t length = s->end - s->start;
    return s->end <= s->limit && length <= stride * max && length % stride == 0 &&
           (!length || region((void *)s->start, length, writable));
}
static float *value_at(Byte *a, int offset) { return (float *)(a + offset); }
static int field_at(Byte *a, int offset) { return *(int *)(a + offset); }
static int event_type(Byte *b, int *tier) {
    const char *id = (const char *)b + effect_name;
    if (memcmp(id, "rt4_", 4)) return 0;
    for (int i = 1; i < EV_COUNT; i++) {
        size_t n = strlen(event_ids[i]);
        if (!memcmp(id + 4, event_ids[i], n) && id[4 + n] == '_' && id[5 + n] >= '3' &&
            id[5 + n] <= '5' && !id[6 + n]) {
            *tier = id[5 + n] - '0';
            return i;
        }
    }
    return 0;
}
static int magnitude(int kind, int tier) {
    for (unsigned i = 0; i < rt.h.na; i++)
        if (rt.event[i] == kind) return rt.aff[i].range[tier][0];
    return 0;
}
static void heal(Fighter *f, int amount) {
    if (f->hp <= 0 || amount <= 0) return;
#ifdef DME_TEST
    float limit = 30;
#else
    typedef float (*GetStat)(Byte *, int, unsigned char);
    float limit = ceilf(((GetStat)(client + 0x4c3f20))(f->actor + 0x768, field_at(f->actor, 0x790), 1));
#endif
    if (limit > f->hp && limit < 100000) *value_at(f->actor, life) = fminf(limit, f->hp + amount);
}
static void read_effects(Fighter *f, int round) {
    for (uintptr_t i = f->effects.start; i < f->effects.end; i += effect_size) {
        Byte *b = (Byte *)i;
        int type = field_at(b, effect_type);
        if (type == GUARDED) f->guard = field_at(b, guarded_by);
        if ((type == BLIGHT || type == BLEED) && *value_at(b, effect_amount) > 0)
            f->dots[type - BLIGHT]++;
        if (!memcmp(b + effect_name, "RT3_clear_", 10)) {
            int t = b[effect_name + 10] - '0';
            if (t >= 3 && t <= 5 &&
                (!f->cleanser || b[effect_name + 10] > f->cleanser[effect_name + 10]))
                f->cleanser = b;
        }
        int tier = 0, kind = event_type(b, &tier);
        if (!kind) continue;
        /* rule_data.float is unused by these always-on, mod-owned markers.
           A saved round prevents replay when reloading the encounter. */
        float *stamp = value_at(b, mark);
        if (*stamp == round) f->spent[kind] = 1;
        if (*stamp != 0) continue;
        *stamp = -(float)round;
        if (tier >= f->tier[kind]) {
            f->tier[kind] = tier;
            f->pulse[kind] = b;
        }
    }
}
static void spend(Fighter *f, int kind, int round) {
    *value_at(f->pulse[kind], mark) = (float)round;
    f->spent[kind] = 1;
    battle.quota[f->slot].used[kind] = round;
}
static void refresh_bonus(Fighter *f, int kind) {
    Byte *latest = f->pulse[kind];
    for (uintptr_t i = f->effects.start; i < f->effects.end; i += effect_size) {
        Byte *b = (Byte *)i;
        int tier;
        if (event_type(b, &tier) == kind)
            *value_at(b, effect_amount) = b == latest ? magnitude(kind, f->tier[kind]) * .01f : 0;
    }
}
static void purge(Fighter *f, int kind) {
    for (uintptr_t i = f->effects.start; i < f->effects.end; i += effect_size) {
        Byte *b = (Byte *)i;
        if (field_at(b, effect_type) == kind) {
            *value_at(b, effect_amount) = 0;
            *(int *)(b + remaining) = 0;
        }
    }
}
static void process_battle(Byte *raid, Byte *engine) {
    Span heroes, order, aim;
    if (!view_list(raid + party_list, 8, 4, &heroes, 0) ||
        !view_list(engine + turn_order, 24, 64, &order, 0) ||
        !view_list(engine + targets, 32, 16, &aim, 0))
        return;
    int n = (int)((heroes.end - heroes.start) / 8), round = field_at(engine, round_index),
        turn = field_at(engine, turn_index), stage = field_at(engine, phase);
    if (n < 1 || round < 1 || round > 10000) return;
    Byte *performer = *(Byte **)(engine + active_actor);
    if (battle.raid != raid || round < battle.round) battle = (Encounter){.raid = raid};
    if (round != battle.round) memset(battle.quota, 0, sizeof battle.quota);
    if (!battle.n_original && order.end - order.start >= 24 * (n + 1)) {
        for (uintptr_t j = order.start; j < order.end; j += 24) {
            Byte *who = *(Byte **)j;
            int friendly = 0;
            for (int k = 0; k < n; k++)
                if (who == ((Byte **)heroes.start)[k]) friendly = 1;
            if (friendly) continue;
            int k = 0;
            while (k < battle.n_original && battle.original[k] != who)
                k++;
            if (who && k == battle.n_original && k < 16) battle.original[battle.n_original++] = who;
        }
    }
    Fighter f[4] = {0};
    int actor = -1;
    for (int i = 0; i < n; i++) {
        Byte *a = ((Byte **)heroes.start)[i];
        if (!region(a, 0x1600, 1) || !view_list(a + actor_effects, effect_size, 512, &f[i].effects, 1))
            return;
        f[i].actor = a;
        f[i].id = field_at(a, hero_id);
        f[i].hp = *value_at(a, life);
        int q = 0;
        while (q < 4 && battle.quota[q].id != 0 && battle.quota[q].id != f[i].id)
            q++;
        if (q == 4 || f[i].id <= 0) return;
        battle.quota[q].id = f[i].id;
        f[i].slot = q;
        for (int k = 1; k < EV_COUNT; k++)
            f[i].spent[k] = battle.quota[q].used[k] == round;
        if (a == performer) actor = i;
    }
    int new_action = round != battle.round || turn != battle.turn || (stage == 33 && battle.stage != 33);
    if (new_action) battle.aid_used = 0;
    for (int i = 0; i < n; i++)
        read_effects(f + i, round);
    if (stage <= 30) {
        battle.intercept = 0;
        battle.encounter_target = 0;
    }
    if (stage == 31 || stage == 32) {
        Byte *selected = *(Byte **)(engine + 0x230);
        for (int i = 0; i < n; i++)
            if (f[i].actor == selected) battle.intercept = f[i].guard;
    }
    if (stage >= 33 && stage <= 35) {
        for (uintptr_t t = aim.start; t < aim.end; t += 32) {
            Byte *target = *(Byte **)t;
            for (int j = 0; j < battle.n_original; j++)
                if (target == battle.original[j]) battle.encounter_target = 1;
        }
    }
    for (int i = 0; i < n; i++) {
        Fighter *x = f + i;
        int j = 0;
        while (j < 4 && battle.prior[j].id != x->id)
            j++;
        if (j == 4) continue;
        float before = battle.prior[j].hp;
        int hit = performer && actor < 0 && before > x->hp;
        if (x->pulse[GRIT] && hit && !x->spent[GRIT]) {
            spend(x, GRIT, round);
            heal(x, magnitude(GRIT, x->tier[GRIT]));
        }
        if (x->pulse[AID] && !battle.aid_used && actor >= 0 && actor != i && before >= 0 &&
            x->hp > before) {
            heal(x, magnitude(AID, x->tier[AID]));
            battle.aid_used = 1;
        }
        if (x->pulse[STEP] && actor < 0 && performer) refresh_bonus(x, STEP);
        /* New damage-over-time effects can also come from non-attacks. */
        if (x->cleanser && !x->pulse[CLEAR_DOT] && *value_at(x->cleanser, mark) != round) {
            x->pulse[CLEAR_DOT] = x->cleanser;
            x->tier[CLEAR_DOT] = x->cleanser[effect_name + 10] - '0';
        }
        if (x->pulse[CLEAR_DOT] && !x->spent[CLEAR_DOT]) {
            int kind = x->dots[1] > battle.prior[j].dots[1]   ? BLEED
                       : x->dots[0] > battle.prior[j].dots[0] ? BLIGHT
                                                              : 0;
            if (kind) {
                spend(x, CLEAR_DOT, round);
                if ((int)dme_index(&rng, 100) < magnitude(CLEAR_DOT, x->tier[CLEAR_DOT])) purge(x, kind);
            }
        }
        if (x->pulse[GUARD] && hit && x->id == battle.intercept) refresh_bonus(x, GUARD);
        if (x->pulse[FINISH] && !x->spent[FINISH] && battle.encounter_target) {
            spend(x, FINISH, round);
            float *s = value_at(x->actor, stress);
            if (*s > 0 && *s <= 200) *s = fmaxf(0, *s + magnitude(FINISH, x->tier[FINISH]));
        }
    }
    if (stage <= 32 || new_action || battle.stage == 0 || stage > 35) {
        memset(battle.prior, 0, sizeof battle.prior);
        for (int i = 0; i < n; i++) {
            battle.prior[i].id = f[i].id;
            battle.prior[i].hp = f[i].hp;
            memcpy(battle.prior[i].dots, f[i].dots, sizeof f[i].dots);
        }
    }
    battle.turn = turn;
    battle.round = round;
    battle.stage = stage;
}
static void battle_frame(Byte *raid) {
    if (!rt_active || rt.h.magic[7] != '4' || !region(raid, battle_data + 0x760, 0) ||
        !field_at(raid + battle_data, phase)) {
        if (battle.raid) memset(&battle, 0, sizeof battle);
        return;
    }
    process_battle(raid, raid + battle_data);
}
