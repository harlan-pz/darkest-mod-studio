/* Inventory snapshots contain only unmodified single trinkets. A slot is not
   an identity: sorting, equipping and unequipping all move native items. */
enum { equipped = -1, granted_slot = -2, carried = -3, max_blank = storage_slots + 128 * 32 + max_pack };
typedef struct {
    char id[64];
    int slot; /* negative values are bookkeeping, never writable slots */
} Blank;
typedef struct {
    Blank rows[max_blank];
    int n, ready;
} Stock;
static Stock town_stock, raid_stock, sample;

static int compare_blank(const void *a, const void *b) {
    const Blank *x = a, *y = b;
    int order = strcmp(x->id, y->id);
    return order ? order : x->slot - y->slot;
}
static void collect_blank(Stock *s, Byte *cells, int n, int equipment) {
    for (int i = 0; i < n; i++) {
        Byte *item = cells + i * item_size;
        if (!blank_trinket(item, 1))
            continue;
        Blank *b = &s->rows[s->n++];
        memcpy(b->id, item + item_id, sizeof b->id);
        b->slot = equipment ? equipped : i;
    }
}
static void remember(Stock *previous, const Stock *now) {
    previous->n = now->n;
    memcpy(previous->rows, now->rows, now->n * sizeof(Blank));
    previous->ready = 1;
}
/* At raid load the game restores the estate before showing the expedition.
   At settlement rewards are appended first, then the remaining bag. Reserve
   unrolled items already in the loaded bag, even if a reward has the same ID.
   Equipped copies were counted with the roster, so never count those twice. */
static void reserve_bag(Stock *town, const Blank *bag, int count) {
    if (!town->ready)
        return;
    for (int i = 0; i < count; i++) {
        if (town->n == max_blank) {
            town->ready = 0;
            return;
        }
        town->rows[town->n] = bag[i];
        town->rows[town->n++].slot = carried;
    }
    qsort(town->rows, town->n, sizeof(Blank), compare_blank);
}
typedef int (*Grant)(Byte *, int);
static int reconcile(Stock *previous, Stock *now, Byte *cells, Grant grant) {
    qsort(now->rows, now->n, sizeof(Blank), compare_blank);
    int changes = 0, kept = 0, old = 0;
    for (int i = 0; i < now->n;) {
        const char *id = now->rows[i].id;
        int end = i + 1;
        while (end < now->n && !strcmp(now->rows[end].id, id))
            end++;
        while (old < previous->n && strcmp(previous->rows[old].id, id) < 0)
            old++;
        int start = old;
        while (old < previous->n && !strcmp(previous->rows[old].id, id))
            old++;
        int extra = previous->ready ? end - i - (old - start) : 0;
        /* Keep matching positions first. Newly appended copies win ties. */
        int k = old, reserved = 0;
        while (start + reserved < old && previous->rows[start + reserved].slot == carried)
            reserved++;
        for (int j = end; extra > 0 && j > i;) {
            Blank *b = &now->rows[--j];
            if (b->slot < 0)
                break;
            while (k > start && previous->rows[k - 1].slot > b->slot)
                k--;
            if (k > start && previous->rows[k - 1].slot == b->slot)
                continue;
            if (reserved) {
                reserved--;
                continue;
            }
            Byte *item = cells + b->slot * item_size;
            extra--;
            if (blank_trinket(item, 1) && !strcmp((char *)item + item_id, id) && grant(item, 1)) {
                b->slot = granted_slot;
                changes++;
            }
        }
        for (; i < end; i++)
            if (now->rows[i].slot != granted_slot)
                now->rows[kept++] = now->rows[i];
    }
    now->n = kept;
    remember(previous, now);
    return changes;
}

#ifndef DME_TEST
static int collect_equipment(Stock *s, Byte *model, size_t offset) {
    if (!region(model, offset + sizeof(Span), 0))
        return 0;
    Span roster;
    memcpy(&roster, model + offset, sizeof roster);
    size_t bytes = roster.end - roster.start;
    if (bytes > 128 * sizeof(Byte *) || bytes % sizeof(Byte *) || roster.end > roster.limit ||
        (bytes && !region((void *)roster.start, bytes, 0)))
        return 0;
    for (size_t i = 0; i < bytes / sizeof(Byte *); i++) {
        Byte *hero = ((Byte **)roster.start)[i];
        if (!hero)
            continue;
        if (!region(hero, 0x12e8, 0))
            return 0;
        Span vec;
        memcpy(&vec, hero + 0x1280 + system_items, sizeof vec);
        size_t size = vec.end - vec.start;
        if (!size)
            continue;
        if (size > 32 * item_size || size % item_size || vec.end > vec.limit ||
            !region((void *)vec.start, size, 0))
            return 0;
        collect_blank(s, (Byte *)vec.start, (int)(size / item_size), 1);
    }
    return 1;
}
static void observe_acquisitions(Byte *raid) {
    /* The game populates a slot array in several passes before accepting input.
       A partially loaded inventory must never be used as a purchase baseline. */
    static ULONGLONG next, restore_until, raid_restore_until;
    static Blank loaded_bag[max_pack];
    static int loaded_count;
    static Byte *last_store, *last_raid;
    static int returning;
    if (!subscribed(ACQUIRED)) {
        town_stock.ready = raid_stock.ready = returning = 0;
        last_raid = last_store = NULL;
        return;
    }
    ULONGLONG tick = GetTickCount64();
    if (tick < next)
        return;
    next = tick + 80;
    if (SDL_GetMouseState(NULL, NULL) & SDL_BUTTON_LMASK)
        return; /* dragging temporarily removes the item from its source */
    sample.n = 0;
    if (raid) {
        if (!region(raid, raid_pack + 0x40, 0))
            return;
        int capacity;
        Byte *bag = inventory_slots(raid + raid_pack, &capacity);
        if (!bag || !collect_equipment(&sample, raid, 8))
            return;
        collect_blank(&sample, bag, capacity, 0);
        returning = 1;
        if (raid != last_raid)
            raid_restore_until = tick + 1200;
        if (tick < raid_restore_until) {
            raid_stock.ready = 0;
            loaded_count = 0;
            for (int i = 0; i < sample.n; i++)
                if (sample.rows[i].slot >= 0)
                    loaded_bag[loaded_count++] = sample.rows[i];
        }
        last_raid = raid;
        reconcile(&raid_stock, &sample, bag, apply_drop);
        return;
    }
    Byte *estate = NULL, *store = estate_store(&estate);
    if (!store) {
        last_store = NULL;
        return;
    }
    if (!collect_equipment(&sample, estate - estate_offset, 0x748))
        return;
    if (returning) {
        reserve_bag(&town_stock, loaded_bag, loaded_count);
        restore_until = 0;
    } else {
        if (store != last_store)
            restore_until = tick + 1200;
        if (tick < restore_until)
            town_stock.ready = 0;
    }
    last_store = store;
    last_raid = NULL;
    returning = 0;
    collect_blank(&sample, store, storage_slots, 0);
    if (reconcile(&town_stock, &sample, store, apply_drop) && estate_store(NULL) == store)
        ((void (*)(Byte *))(client + save_estate))(estate);
}
#endif
