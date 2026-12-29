/* Selections are snapshots, never owning game memory. A move, reroll, reload
   or replacement invalidates the snapshot, including the native vector. */
#pragma once
typedef struct {
    Byte *item;
    Span buffs;
    RtPiece piece;
    int id, pos, slot;
} Selection;
static int inspect_slot(Byte *items, int index, Selection *s) {
    if (!items) return 0;
    Byte *item = items + index * item_size;
    if (*(int *)item != 1 || memcmp(item + 4, "trinket", 8)) return 0;
    int id = rt_index((char *)item + item_id);
    if (id < 0) return 0;
    Span b;
    memcpy(&b, item + item_buffs, sizeof b);
    if (!b.start || b.end < b.start || b.limit < b.end || b.limit - b.start > 256 ||
        (b.end - b.start) % 4 || !region((void *)b.start, b.limit - b.start, 1))
        return 0;
    RtPiece p;
    if (!rt_decode((uint32_t *)b.start, (unsigned)((b.end - b.start) / 4), &p)) return 0;
    if (!rt.items[id].cap[p.cap - 6]) return 0;
    for (int i = 0; i < 3; i++)
        if (!rt.pool[id][p.slot[i].a]) return 0;
    *s = (Selection){item, b, p, id, index, 0};
    return 1;
}
static int unchanged(Byte *pack, size_t count, const Selection *was) {
    Selection now;
    return was->item && (unsigned)was->pos < count && inspect_slot(pack, was->pos, &now) &&
           now.item == was->item && now.id == was->id &&
           !memcmp(&now.buffs, &was->buffs, sizeof(Span)) &&
           !memcmp(&now.piece, &was->piece, sizeof(RtPiece));
}
static int transfer(Byte *pack, size_t count, const Selection *base, const Selection *material) {
    RtPiece result;
    if (!unchanged(pack, count, base) || !unchanged(pack, count, material) ||
        base->item == material->item ||
        rt_replace(base->id, &base->piece, base->slot, material->id, &material->piece, material->slot,
                   &result) != RT_OK)
        return 0;
    uint32_t words[RT_WORDS];
    size_t size = 4 * rt_encode(&result, words);
    Span dst = base->buffs, src = material->buffs;
    if (dst.start < src.limit && src.start < dst.limit) return 0;
    /* The damage pair is the only variable-length family. Reuse the longer
       buffer, leaving each native vector responsible for one allocation. */
    if (size > dst.limit - dst.start) {
        Span temp = dst;
        dst = src;
        src = temp;
        if (size > dst.limit - dst.start) return 0;
    }
    memcpy((void *)dst.start, words, size);
    dst.end = dst.start + size;
    src.end = src.start;
    memcpy(base->item + item_buffs, &dst, sizeof dst);
    memcpy(material->item + item_buffs, &src, sizeof src);
    memset(material->item, 0, 4);
    material->item[4] = material->item[item_id] = 0;
    return 1;
}
