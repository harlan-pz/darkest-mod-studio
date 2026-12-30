/* Steam build 27064903 only, after the executable identity check in prepare().
   The estate owns a fixed 9999-slot system. Alchemy transfers only modify the estate. */
enum {
    town_owner = 0x118e138,
    estate_offset = 0xe50,
    storage_offset = 0x38,
    storage_slots = 9999,
    save_estate = 0x567990
};
static Byte *estate_store(Byte **estate) {
    Byte *town = NULL, *raid = NULL;
    memcpy(&town, client + town_owner, sizeof town);
    memcpy(&raid, client + raid_slot, sizeof raid);
    if (raid || !region(town, estate_offset + storage_offset + 0x68, 0))
        return NULL;
    Byte *system = town + estate_offset + storage_offset;
    Span items;
    memcpy(&items, system + system_items, sizeof items);
    if (*(const Byte **)system != client + storage_vtable || !items.start || items.end != items.limit ||
        items.end - items.start != storage_slots * item_size ||
        !region((void *)items.start, storage_slots * item_size, 1))
        return NULL;
    if (estate)
        *estate = town + estate_offset;
    return (Byte *)items.start;
}

enum { MAX_WORDS = 32 };
typedef struct {
    Byte *cell;
    Span vec;
    char id[64];
    uint32_t words[MAX_WORDS];
    int n, pos;
} Item;
static int snapshot(Byte *pack, int i, Item *s) {
    Byte *p = pack + i * item_size;
    if (*(int *)p != 1 || memcmp(p + 4, "trinket", 8) || !memchr(p + item_id, 0, 64))
        return 0;
    Span b;
    memcpy(&b, p + item_buffs, sizeof b);
    if (!b.start || b.start >= b.end || b.end > b.limit || (b.end - b.start) % 4 ||
        b.limit - b.start > 256 || b.end - b.start > sizeof s->words ||
        !region((void *)b.start, b.limit - b.start, 1))
        return 0;
    s->cell = p;
    s->vec = b;
    s->n = (int)(b.end - b.start) / 4;
    s->pos = i;
    memcpy(s->words, (void *)b.start, b.end - b.start);
    memcpy(s->id, p + item_id, 64);
    return 1;
}
static int unchanged(Byte *pack, const Item *s) {
    Item x;
    return pack && s->cell && (unsigned)s->pos < storage_slots && snapshot(pack, s->pos, &x) &&
           x.cell == s->cell && !strcmp(x.id, s->id) && !memcmp(&x.vec, &s->vec, sizeof(Span)) &&
           !memcmp(x.words, s->words, 4 * x.n);
}
static int get_words(lua_State *L, int idx, uint32_t *out) {
    luaL_checktype(L, idx, LUA_TTABLE);
    idx = lua_absindex(L, idx);
    size_t n = lua_rawlen(L, idx);
    if (!n || n > MAX_WORDS)
        return luaL_error(L, "invalid buff count");
    for (int i = 0; i < (int)n; i++) {
        lua_rawgeti(L, idx, i + 1);
        lua_Integer x = luaL_checkinteger(L, -1);
        lua_pop(L, 1);
        if (x < 1 || x > UINT32_MAX)
            return luaL_error(L, "invalid buff id");
        out[i] = (uint32_t)x;
    }
    return (int)n;
}
static void push_item(lua_State *L, const Item *s) {
    lua_createtable(L, 0, 3);
    set_str(L, "id", s->id);
    set_num(L, "pos", s->pos + 1);
    lua_createtable(L, s->n, 0);
    for (int j = 0; j < s->n; j++) {
        lua_pushinteger(L, s->words[j]);
        lua_rawseti(L, -2, j + 1);
    }
    lua_setfield(L, -2, "buffs");
}
typedef struct {
    const char *id;
    int n;
    uint32_t words[MAX_WORDS];
} Drop;
static void generate(Script *m, void *ctx) {
    Drop *d = ctx;
    lua_State *L = m->L;
    lua_pushstring(L, d->id);
    lua_call(L, 1, 1);
    if (!lua_isnil(L, -1))
        d->n = get_words(L, -1, d->words);
}
static Byte *current_raid;
static Byte *opened;
static int panel_click;
static unsigned click_serial;
typedef struct {
    Item a, b;
    uint32_t result[MAX_WORDS];
    int n;
    unsigned serial;
    Script *owner;
} Pending;
static Pending pending;
static int l_items(lua_State *L) {
    Script *m = self(L);
    if (m->event != PANEL && m->event != TIP)
        return luaL_error(L, "items outside UI");
    const char *id = lua_isnoneornil(L, 1) ? NULL : string_arg(L, 1, 63);
    Byte *raid = current_raid, *store = raid ? NULL : estate_store(NULL);
    lua_newtable(L);
    int index = 0;
    if (!store && (!raid || !region(raid, loot_result + 0x40, 0)))
        return 1;
    int pack_slots = storage_slots;
    Byte *pack = store ? store : inventory_slots(raid + raid_pack, &pack_slots);
    Byte *loot = store ? NULL : inventory(raid + loot_result, 99);
    Byte *model = raid ? raid : *(Byte **)(client + town_owner);
    size_t off = raid ? 8 : 0x748;
    Span roster = {0};
    if (m->event == TIP && region(model, off + sizeof roster, 0))
        memcpy(&roster, model + off, sizeof roster);
    size_t bytes = roster.end - roster.start;
    int heroes = bytes && bytes <= 8 * 128 && !(bytes % 8) && roster.end <= roster.limit &&
                         region((void *)roster.start, bytes, 0)
                     ? (int)bytes / 8
                     : 0;
    Rewards rewards = {0};
    if (m->event == TIP)
        rewards = quest_rewards(raid, model);
    for (int inv = 0; inv < 2 + heroes + rewards.n; inv++) {
        Byte *items = inv ? loot : pack;
        int n = inv ? 99 : pack_slots;
        if (inv >= 2 + heroes) {
            Reward row = rewards.rows[inv - 2 - heroes];
            items = row.items;
            n = row.count;
        } else if (inv >= 2) {
            Byte *hero = ((Byte **)roster.start)[inv - 2];
            if (!region(hero, 0x12e8, 0))
                continue;
            items = inventory_slots(hero + 0x1280, &n);
        }
        if (!items)
            continue;
        for (int i = 0; i < n; i++) {
            Item x;
            if (!snapshot(items, i, &x) || (id && strcmp(id, x.id)))
                continue;
            push_item(L, &x);
            /* At victory the raid is already gone. The results UI presents
               the paid-out items before the town inventory panel opens. */
            if (m->event == TIP && (inv == 1 || inv >= 2 + heroes || (!inv && store && !opened))) {
                lua_pushboolean(L, 1);
                lua_setfield(L, -2, "preview");
            }
            lua_rawseti(L, -2, ++index);
        }
    }
    return 1;
}
static int matches(lua_State *L, int idx, Item *out) {
    luaL_checktype(L, idx, LUA_TTABLE);
    lua_getfield(L, idx, "pos");
    int i = number(L, -1, 1, storage_slots) - 1;
    lua_pop(L, 1);
    if (!snapshot(opened, i, out))
        return 0;
    lua_getfield(L, idx, "id");
    int same = !strcmp(out->id, string_arg(L, -1, 63));
    lua_pop(L, 1);
    lua_getfield(L, idx, "buffs");
    uint32_t words[MAX_WORDS];
    int n = get_words(L, -1, words);
    lua_pop(L, 1);
    return same && out->n == n && !memcmp(out->words, words, n * 4);
}
static int can_write(Script *m) {
    return m->event == PANEL && panel_click && granted(m, "inventory.write") && opened &&
           estate_store(NULL) == opened;
}
static int l_prepare(lua_State *L) {
    Script *m = self(L);
    Pending p = {0};
    if (!can_write(m))
        return luaL_error(L, "requires inventory click");
    pending.owner = NULL;
    if (!matches(L, 1, &p.a) || !matches(L, 2, &p.b) || p.a.cell == p.b.cell) {
        lua_pushboolean(L, 0);
        return 1;
    }
    p.n = get_words(L, 3, p.result);
    /* Exchanges can only move effects present in the two source vectors. */
    for (int i = 0; i < p.n; i++) {
        int count = 0;
        for (int j = 0; j < p.a.n; j++)
            count += p.a.words[j] == p.result[i];
        for (int j = 0; j < p.b.n; j++)
            count += p.b.words[j] == p.result[i];
        for (int j = 0; j < i; j++)
            count -= p.result[j] == p.result[i];
        if (count <= 0)
            return luaL_error(L, "unknown effect");
    }
    p.owner = m;
    p.serial = click_serial;
    pending = p;
    lua_pushboolean(L, 1);
    return 1;
}
static int commit(Script *m) {
    Pending p = pending;
    pending.owner = NULL;
    Byte *estate = NULL;
    if (!can_write(m) || p.owner != m || p.serial == click_serial || estate_store(&estate) != opened ||
        !unchanged(opened, &p.a) || !unchanged(opened, &p.b))
        return 0;
    Span dst = p.a.vec, src = p.b.vec;
    if (dst.start < src.limit && src.start < dst.limit)
        return 0;
    size_t size = 4 * p.n;
    if (size > dst.limit - dst.start) {
        Span swap = dst;
        dst = src;
        src = swap;
        if (size > dst.limit - dst.start)
            return 0;
    }
    memcpy((void *)dst.start, p.result, size);
    dst.end = dst.start + size;
    src.end = src.start;
    memcpy(p.a.cell + item_buffs, &dst, sizeof dst);
    memcpy(p.b.cell + item_buffs, &src, sizeof src);
    memset(p.b.cell, 0, 4);
    p.b.cell[4] = p.b.cell[item_id] = 0;
    ((void (*)(Byte *))(client + save_estate))(estate);
    return 1;
}
static int l_commit(lua_State *L) {
    lua_pushboolean(L, commit(self(L)));
    return 1;
}
static int l_cancel(lua_State *L) {
    if (pending.owner == self(L))
        pending.owner = NULL;
    return 0;
}
static void bind_inventory(lua_State *L) {
    api(L, "items", l_items);
    api(L, "prepare", l_prepare);
    api(L, "commit", l_commit);
    api(L, "cancel", l_cancel);
}
