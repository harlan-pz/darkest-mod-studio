#include "SDL_keyboard.h"
#include "SDL_video.h"
enum { ui_queue = 0x2622e10, tip_stride = 0x598, lines_offset = 0x60, count_offset = 0x560 };
typedef struct {
    uint64_t font, style;
    uint8_t attrs[8];
    const char *text;
    uint32_t other, tag;
} Row;
typedef char check_row_size[sizeof(Row) == 40 ? 1 : -1];
static int alt_held(void) {
    return SDL_GetKeyboardFocus() != NULL && (SDL_GetModState() & KMOD_ALT) != 0;
}
static int ready(Span *queue) {
    if (!owner || owner != GetCurrentThreadId() || !subscribed(TIP))
        return 0;
    memcpy(queue, client + ui_queue, sizeof *queue);
    if (!queue->start || queue->end <= queue->start || queue->end > queue->limit ||
        queue->end - queue->start > tip_stride * 16 || (queue->end - queue->start) % tip_stride ||
        !region((void *)queue->start, queue->end - queue->start, 1))
        return 0;
    return 1;
}

typedef int(WINAPI *UniformLocation)(unsigned, const char *);
static UniformLocation uniform;
static void ui_pass(void);
static int WINAPI on_uniform(unsigned program, const char *name) {
    int location = uniform(program, name);
    if (owner == GetCurrentThreadId() && subscribed(TIP) && name && !strcmp(name, "fade"))
        ui_pass();
    return location;
}

static Byte *last_raid;
static void ui_frame(Byte *raid) {
    if (!subscribed(TIP) || raid != last_raid || !SDL_GetKeyboardFocus()) {
        last_raid = raid;
        return;
    }
    if (!uniform) {
        UniformLocation *dispatch = (UniformLocation *)(client + 0x117d038);
        UniformLocation proc = (UniformLocation)SDL_GL_GetProcAddress("glGetUniformLocation");
        if (!proc || !region(dispatch, sizeof *dispatch, 1) || *dispatch != proc)
            return;
        uniform = proc;
        *dispatch = on_uniform;
    }
}
typedef struct {
    char line[32][384];
} Page;
static Page buffer[16];
static int valid_text(const Row *r, char *out) {
    if (!r->tag) {
        out[0] = 0;
        return 1;
    }
    if (r->tag >= 240 || !region(r->text, r->tag, 0))
        return 0;
    memcpy(out, r->text, r->tag);
    out[r->tag] = 0;
    return !memchr(out, 0, r->tag);
}
static void put(Row *r, const char *text) {
    r->text = text;
    r->tag = (uint32_t)strlen(text);
}

typedef struct {
    Page *page;
    unsigned n;
    Page result;
    unsigned count;
} Tip;
static void format_tip(Script *m, void *ctx) {
    Tip *tip = ctx;
    lua_State *L = m->L;
    lua_createtable(L, tip->n, 0);
    for (unsigned i = 0; i < tip->n; i++) {
        lua_pushstring(L, tip->page->line[i]);
        lua_rawseti(L, -2, i + 1);
    }
    lua_pushboolean(L, alt_held());
    lua_call(L, 2, 1);
    if (lua_isnil(L, -1))
        return;
    luaL_checktype(L, -1, LUA_TTABLE);
    size_t n = lua_rawlen(L, -1);
    if (!n || n > 32)
        return;
    for (int i = 0; i < (int)n; i++) {
        lua_rawgeti(L, -1, i + 1);
        strcpy_s(tip->result.line[i], 384, string_arg(L, -1, 383));
        lua_pop(L, 1);
    }
    tip->count = (unsigned)n;
}
static void draw_tip(uintptr_t q, Page *page, Byte *raid, Byte *store) {
    Row *rows = (Row *)(q + lines_offset);
    unsigned *count = (unsigned *)(q + count_offset);
    unsigned n = *count;
    if (!n || n > 32)
        return;
    for (unsigned i = 0; i < n; i++) {
        if ((uintptr_t)rows[i].text >= (uintptr_t)buffer &&
            (uintptr_t)rows[i].text < (uintptr_t)(buffer + 16))
            return;
        if (!valid_text(rows + i, page->line[i]))
            return;
    }
    Tip tip = {page, n};
    for (int k = 0; k < n_scripts; k++) {
        if (!emit(scripts + k, TIP, format_tip, &tip) || !tip.count)
            continue;
        Row last = rows[n - 1];
        for (unsigned j = 0; j < tip.count; j++) {
            if (j >= n)
                rows[j] = last;
            strcpy_s(page->line[j], 384, tip.result.line[j]);
            put(rows + j, page->line[j]);
        }
        *count = tip.count;
        return;
    }
}
static void ui_pass(void) {
    Span queue;
    if (!ready(&queue))
        return;
    Byte *raid = NULL;
    memcpy(&raid, client + raid_slot, sizeof raid);
    if (raid != last_raid)
        return;
    Byte *store = raid ? NULL : estate_store(NULL);
    if (!store && !region(raid, loot_result + 0x40, 0))
        return;
    for (uintptr_t q = queue.start; q < queue.end; q += tip_stride)
        draw_tip(q, buffer + (q - queue.start) / tip_stride, raid, store);
}
