#pragma once
#include "gl.h"
#include "paint.h"

typedef struct {
    Sprite im;
    Script *owner;
    char path[129];
} Texture;
static Texture textures[32];
static int tex_count;
static size_t pixels;
static void free_textures(void) {
    for (int i = 0; i < tex_count; i++)
        free(textures[i].im.bits);
    memset(textures, 0, sizeof textures);
    tex_count = 0;
    pixels = 0;
    for (int i = 0; i < n_icons; i++)
        free(icons[i].bits);
    memset(icons, 0, sizeof icons);
    n_icons = 0;
}
static Sprite *texture(lua_State *L) {
    Script *m = self(L);
    const char *path = string_arg(L, 1, 128);
    for (int i = 0; i < tex_count; i++)
        if (textures[i].owner == m && !strcmp(textures[i].path, path))
            return &textures[i].im;
    wchar_t file[3 * MAX_PATH];
    if (tex_count == 32 || pixels >= 16 * 1024 * 1024 || strlen(path) < 5 ||
        strcmp(path + strlen(path) - 4, ".png") || !resolve(m, path, file))
        return NULL;
    Texture *t = textures + tex_count++;
    t->owner = m;
    strcpy_s(t->path, sizeof t->path, path);
    if (png(&t->im, file, 2304))
        pixels += t->im.w * t->im.h;
    return &t->im;
}
static void charge(lua_State *L, int cost) {
    Script *m = self(L);
    if (m->event != PANEL || (m->draw_left -= cost + 8) < 0)
        luaL_error(L, "drawing outside panel or over budget");
}
#define XY(i) number(L, i, -4096, 4096)
#define LEN(i) number(L, i, 1, 2048)
#define COLOR24(i) number(L, i, 0, 0xffffff)
#define OP(i) number(L, i, 0, 255)
static int l_text(lua_State *L) {
    int size = number(L, 3, 1, 80), width = LEN(4);
    charge(L, width * size);
    label(XY(1), XY(2), size, width, COLOR24(5), "%s", string_arg(L, 6, 510));
    return 0;
}
static int l_ink(lua_State *L) {
    charge(L, 1);
    ink(XY(1), XY(2), COLOR24(3), OP(4));
    return 0;
}
static int l_diamond(lua_State *L) {
    int r = number(L, 3, 0, 256);
    charge(L, 4 * r * r);
    lozenge(XY(1), XY(2), r, COLOR24(4));
    return 0;
}
static int l_stroke(lua_State *L) {
    int x = XY(1), y = XY(2), u = XY(3), v = XY(4);
    charge(L, abs(x - u) + abs(y - v));
    stroke(x, y, u, v, COLOR24(5), OP(6));
    return 0;
}
static int l_fillet(lua_State *L) {
    int w = LEN(3);
    charge(L, w);
    fillet(XY(1), XY(2), w, COLOR24(4));
    return 0;
}
static int l_rect(lua_State *L) {
    int x = XY(1), y = XY(2), w = LEN(3), h = LEN(4), c = COLOR24(5);
    int mode = (int)lua_tointeger(L, lua_upvalueindex(1));
    charge(L, mode == 1 ? 2 * (w + h) : w * h);
    if (mode == 0)
        box(x, y, w, h, c);
    else if (mode == 1)
        frame(x, y, w, h, c);
    else if (mode == 2)
        wash(x, y, w, h, c, OP(6));
    else {
        int a = OP(6);
        for (int j = 0; j < h; j++)
            for (int i = 0; i < w; i++)
                ink(x + i, y + j, c, mode == 3 ? a : (h - j) * a / h * (170 + grit_at(i, j) / 3) / 255);
    }
    return 0;
}
static int l_sprite(lua_State *L) {
    int x = XY(2), y = XY(3), w = LEN(4), h = LEN(5);
    charge(L, w * h);
    Sprite *s = lua_toboolean(L, lua_upvalueindex(1)) ? item_icon(string_arg(L, 1, 63)) : texture(L);
    if (s && s->bits)
        sprite(s, x, y, w, h);
    lua_pushboolean(L, s && s->bits);
    return 1;
}
/* Horizontal three-slice image. Crop, end caps and intensity come from the caller. */
static int l_slice(lua_State *L) {
    int cx = XY(2), cy = XY(3), w = LEN(4), h = LEN(5), top = XY(6), sh = LEN(7);
    int full = LEN(8), edge = number(L, 9, 0, (min(w, full) - 1) / 2), strength = number(L, 10, 0, 512);
    int gray = lua_toboolean(L, 11);
    charge(L, w * h * 5);
    Sprite *s = texture(L);
    if (!s || !s->bits || top < 0 || top + sh > s->h || w > full) {
        lua_pushboolean(L, 0);
        return 1;
    }
    for (int j = 0; j < h; j++)
        for (int i = 0; i < w; i++) {
            int sx = i < edge        ? i
                     : i >= w - edge ? full - w + i
                                     : edge + (i - edge) * (full - 2 * edge) / (w - 2 * edge);
            int r = 0, g = 0, b = 0, a = 0;
            for (int v = 0; v < 5; v++)
                for (int u = 0; u < 5; u++) {
                    int y = top + (j * 5 + v) * sh / (h * 5), x = (sx * 5 + u) * s->w / (full * 5);
                    uint32_t c = s->bits[y * s->w + x];
                    int weight = c >> 24;
                    a += weight;
                    r += weight * ((c >> 16) & 255);
                    g += weight * ((c >> 8) & 255);
                    b += weight * (c & 255);
                }
            if (!a)
                continue;
            r /= a;
            g /= a;
            b /= a;
            if (gray) {
                int value = (2 * r + g + b) / 4;
                r = value + 22;
                g = value + 8;
                b = value;
            }
            uint32_t c = (min(r * strength / 256, 255) << 16) | (min(g * strength / 256, 255) << 8) |
                         min(b * strength / 256, 255);
            ink(cx - w / 2 + i, cy - h / 2 + j, c, a / 25);
        }
    lua_pushboolean(L, 1);
    return 1;
}
static void bind_shapes(lua_State *L) {
    const char *rects[] = {"box", "frame", "wash", "tint", "grain"};
    for (int i = 0; i < 5; i++) {
        lua_pushinteger(L, i);
        lua_pushcclosure(L, l_rect, 1);
        lua_setfield(L, -2, rects[i]);
    }
    for (int i = 0; i < 2; i++) {
        lua_pushboolean(L, i);
        lua_pushcclosure(L, l_sprite, 1);
        lua_setfield(L, -2, i ? "icon" : "image");
    }
    api(L, "slice", l_slice);
    api(L, "line", l_stroke);
    api(L, "fillet", l_fillet);
    api(L, "text", l_text);
    api(L, "pixel", l_ink);
    api(L, "diamond", l_diamond);
}
#undef XY
#undef LEN
#undef COLOR24
#undef OP
