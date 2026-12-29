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
} Fighter;
typedef struct {
    Fighter f[4];
    int n, round, turn, stage, actor, selected;
    Span order, aim;
} Combat;
static int view_list(Byte *data, size_t stride, unsigned max, Span *s, int writable) {
    memcpy(s, data, sizeof *s);
    size_t length = s->end - s->start;
    return s->end <= s->limit && length <= stride * max && length % stride == 0 &&
           (!length || region((void *)s->start, length, writable));
}
static float *value_at(Byte *a, int offset) { return (float *)(a + offset); }
static int field_at(Byte *a, int offset) { return *(int *)(a + offset); }
static void heal(Fighter *f, int amount) {
    if (f->hp <= 0 || amount <= 0)
        return;
#ifdef DME_TEST
    float limit = 30;
#else
    typedef float (*GetStat)(Byte *, int, unsigned char);
    float limit = ceilf(((GetStat)(client + 0x4c3f20))(f->actor + 0x768, field_at(f->actor, 0x790), 1));
#endif
    if (limit > f->hp && limit < 100000)
        *value_at(f->actor, life) = fminf(limit, f->hp + amount);
}

static int l_watch(lua_State *L) {
    Script *m = self(L);
    const char *prefix = string_arg(L, 1, 47);
    if (m->event != INIT || !granted(m, "combat") || m->filter_count >= 8 || strlen(prefix) < 4 ||
        !word(prefix))
        return luaL_error(L, "invalid effect prefix");
    strcpy_s(m->filters[m->filter_count++], 48, prefix);
    return 0;
}
static int watched(Script *m, const char *s) {
    if (!memchr(s, 0, 64))
        return 0;
    for (int i = 0; i < m->filter_count; i++)
        if (!strncmp(s, m->filters[i], strlen(m->filters[i])))
            return 1;
    return 0;
}
static Fighter *fighter(lua_State *L) {
    Script *m = self(L);
    if (m->event != COMBAT)
        return (luaL_error(L, "not in combat"), (Fighter *)NULL);
    Combat *c = m->ctx;
    return c->f + number(L, 1, 1, c->n) - 1;
}
static int l_effect(lua_State *L) {
    Fighter *f = fighter(L);
    int index = number(L, 2, 1, (int)((f->effects.end - f->effects.start) / effect_size));
    Byte *b = (Byte *)f->effects.start + (index - 1) * effect_size;
    if (!watched(self(L), (const char *)b + effect_name))
        return luaL_error(L, "unregistered effect");
    float stamp = (float)number(L, 3, -10000, 10000);
    if (!lua_isnoneornil(L, 4)) {
        double x = luaL_checknumber(L, 4);
        if (!(x >= -10 && x <= 10))
            return luaL_error(L, "bad amount");
        *value_at(b, effect_amount) = (float)x;
    }
    *value_at(b, mark) = stamp;
    return 0;
}
static int l_heal(lua_State *L) {
    Fighter *f = fighter(L);
    f->hp = *value_at(f->actor, life);
    heal(f, number(L, 2, 1, 100));
    return 0;
}
static int l_stress(lua_State *L) {
    float *p = value_at(fighter(L)->actor, stress);
    int delta = number(L, 2, -100, 100);
    if (*p >= 0 && *p <= 200)
        *p = fminf(200, fmaxf(0, *p + delta));
    return 0;
}
static int l_purge(lua_State *L) {
    Fighter *f = fighter(L);
    const char *key = string_arg(L, 2, 16);
    int kind = !strcmp(key, "bleed") ? BLEED : !strcmp(key, "blight") ? BLIGHT : 0;
    if (!kind)
        return luaL_error(L, "unknown status");
    for (uintptr_t i = f->effects.start; i < f->effects.end; i += effect_size) {
        Byte *b = (Byte *)i;
        if (field_at(b, effect_type) == kind) {
            *value_at(b, effect_amount) = 0;
            *(int *)(b + remaining) = 0;
        }
    }
    return 0;
}
static void bind_battle(lua_State *L) {
    api(L, "watch", l_watch);
    api(L, "effect", l_effect);
    api(L, "heal", l_heal);
    api(L, "stress", l_stress);
    api(L, "purge", l_purge);
}
/* Opaque encounter-local actor numbers. No game addresses cross into Lua. */
static Byte *actors[128], *battle_raid;
static int actor_count, last_round;
static int actor_number(Byte *p) {
    if (!p)
        return 0;
    for (int i = 0; i < actor_count; i++)
        if (actors[i] == p)
            return i + 1;
    if (actor_count == 128)
        return 0;
    actors[actor_count++] = p;
    return actor_count;
}
static void push_list(lua_State *L, Span list, int stride, const char *name) {
    lua_newtable(L);
    int i = 0;
    for (uintptr_t j = list.start; j < list.end; j += stride) {
        lua_pushinteger(L, actor_number(*(Byte **)j));
        lua_rawseti(L, -2, ++i);
    }
    lua_setfield(L, -2, name);
}
static void push_combat(Script *m, void *ctx) {
    Combat *c = ctx;
    lua_State *L = m->L;
    lua_newtable(L);
    set_num(L, "round", c->round);
    set_num(L, "turn", c->turn);
    set_num(L, "stage", c->stage);
    set_num(L, "actor", c->actor);
    set_num(L, "selected", c->selected);
    push_list(L, c->order, 24, "order");
    push_list(L, c->aim, 32, "targets");
    lua_createtable(L, c->n, 0);
    for (int i = 0; i < c->n; i++) {
        Fighter *f = c->f + i;
        int guard = 0, dots[2] = {0}, k = 0, index = 0;
        lua_createtable(L, 0, 7);
        set_num(L, "id", f->id);
        set_num(L, "actor", actor_number(f->actor));
        lua_pushnumber(L, f->hp);
        lua_setfield(L, -2, "hp");
        lua_newtable(L);
        for (uintptr_t p = f->effects.start; p < f->effects.end; p += effect_size) {
            Byte *b = (Byte *)p;
            index++;
            int type = field_at(b, effect_type);
            if (type == GUARDED)
                guard = field_at(b, guarded_by);
            if ((type == BLIGHT || type == BLEED) && *value_at(b, effect_amount) > 0)
                dots[type - BLIGHT]++;
            const char *name = (const char *)b + effect_name;
            if (!watched(m, name))
                continue;
            lua_createtable(L, 0, 3);
            set_str(L, "name", name);
            set_num(L, "index", index);
            lua_pushnumber(L, *value_at(b, mark));
            lua_setfield(L, -2, "stamp");
            lua_rawseti(L, -2, ++k);
        }
        lua_setfield(L, -2, "effects");
        set_num(L, "guard", guard);
        set_num(L, "blight", dots[0]);
        set_num(L, "bleed", dots[1]);
        lua_rawseti(L, -2, i + 1);
    }
    lua_setfield(L, -2, "heroes");
    lua_call(L, 1, 0);
}
static void battle_frame(Byte *raid) {
    Byte *engine =
        subscribed(COMBAT) && region(raid, battle_data + 0x760, 0) ? raid + battle_data : NULL;
    int round = engine ? field_at(engine, round_index) : 0;
    if (battle_raid &&
        (!engine || raid != battle_raid || !field_at(engine, phase) || round < last_round)) {
        for (int k = 0; k < n_scripts; k++)
            emit(scripts + k, END_BATTLE, NULL, NULL);
        battle_raid = NULL;
        actor_count = 0;
    }
    if (!engine || !field_at(engine, phase))
        return;
    Span heroes, order, aim;
    if (!view_list(raid + party_list, 8, 4, &heroes, 0) ||
        !view_list(engine + turn_order, 24, 64, &order, 0) ||
        !view_list(engine + targets, 32, 16, &aim, 0))
        return;
    int n = (int)((heroes.end - heroes.start) / 8), turn = field_at(engine, turn_index),
        stage = field_at(engine, phase);
    if (n < 1 || round < 1 || round > 10000)
        return;
    Byte *performer = *(Byte **)(engine + active_actor);

    Combat c = {0};
    c.n = n;
    c.round = round;
    c.turn = turn;
    c.stage = stage;
    c.actor = performer ? 0 : -1;
    c.order = order;
    c.aim = aim;
    for (int i = 0; i < n; i++) {
        Byte *a = ((Byte **)heroes.start)[i];
        Fighter *f = c.f + i;
        if (!region(a, 0x1600, 1) || !view_list(a + actor_effects, effect_size, 512, &f->effects, 1))
            return;
        f->actor = a;
        f->id = field_at(a, hero_id);
        f->hp = *value_at(a, life);
        if (f->id <= 0)
            return;
        if (a == performer)
            c.actor = i + 1;
        if (a == *(Byte **)(engine + 0x230))
            c.selected = i + 1;
    }
    battle_raid = raid;
    last_round = round;
    for (int k = 0; k < n_scripts; k++)
        emit(scripts + k, COMBAT, push_combat, &c);
}
