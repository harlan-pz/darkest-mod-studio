/* Art is supplied by the mounted mod. Read glyphs and item icons in place
   from the player's game. No system font installation or external UI. */
#pragma once
#include <stdarg.h>
#pragma comment(lib, "gdiplus.lib")
typedef struct {
    UINT version;
    void *debug;
    BOOL thread, codecs;
} DrawStartup;
typedef struct {
    UINT width, height;
    INT stride, format;
    void *scan;
    UINT_PTR reserved;
} DrawBits;
extern int WINAPI GdiplusStartup(ULONG_PTR *, const DrawStartup *, void *);
extern int WINAPI GdipCreateBitmapFromFile(const WCHAR *, void **);
extern int WINAPI GdipGetImageWidth(void *, UINT *);
extern int WINAPI GdipGetImageHeight(void *, UINT *);
extern int WINAPI GdipBitmapLockBits(void *, const RECT *, UINT, INT, DrawBits *);
extern int WINAPI GdipBitmapUnlockBits(void *, DrawBits *);
extern int WINAPI GdipDisposeImage(void *);
typedef struct {
    int w, h;
    uint32_t *bits;
} Sprite;
static Sprite icons[512];
static char icon_ids[512][64];
static int n_icons, next_icon;
static int png(Sprite *im, const wchar_t *name, UINT limit) {
    static ULONG_PTR token;
    DrawStartup init = {1, NULL, FALSE, TRUE};
    if (!token && GdiplusStartup(&token, &init, NULL))
        return 0;
    void *bitmap = NULL;
    if (GetFileAttributesW(name) == INVALID_FILE_ATTRIBUTES || GdipCreateBitmapFromFile(name, &bitmap))
        return 0;
    UINT w = 0, h = 0;
    DrawBits b = {0};
    if (!GdipGetImageWidth(bitmap, &w) && !GdipGetImageHeight(bitmap, &h) && w && h && w <= limit &&
        h <= limit && !GdipBitmapLockBits(bitmap, NULL, 1, 0x26200a, &b)) {
        im->bits = malloc(w * h * 4);
        if (im->bits) {
            im->w = w;
            im->h = h;
            for (UINT y = 0; y < h; y++)
                memcpy(im->bits + y * w, (Byte *)b.scan + (ptrdiff_t)y * b.stride, w * 4);
        }
        GdipBitmapUnlockBits(bitmap, &b);
    }
    GdipDisposeImage(bitmap);
    return im->bits != NULL;
}
static Sprite *item_icon(const char *name) {
    int id = 0;
    while (id < n_icons && strcmp(name, icon_ids[id]))
        id++;
    if (!word(name))
        return NULL;
    if (id == n_icons) {
        if (n_icons == _countof(icons)) {
            id = next_icon;
            next_icon = (next_icon + 1) % _countof(icons);
            free(icons[id].bits);
            memset(icons + id, 0, sizeof icons[id]);
        } else {
            n_icons++;
        }
        strcpy_s(icon_ids[id], 64, name);
    }
    static const wchar_t *dirs[] = {L"",
                                    L"dlc\\580100_crimson_court\\features\\crimson_court\\",
                                    L"dlc\\580100_crimson_court\\features\\flagellant\\",
                                    L"dlc\\735730_color_of_madness\\",
                                    L"dlc\\702540_shieldbreaker\\",
                                    L"dlc\\4964110_fires_edge\\",
                                    L"dlc\\4964110_fires_edge\\features\\runaway\\",
                                    L"dlc\\4964110_fires_edge\\features\\duelist\\"};
    Sprite *im = icons + id;
    if (!im->w) {
        wchar_t path[3 * MAX_PATH];
        im->w = -1;
        if (cat_icon(name, path) && png(im, path, 512))
            return im;
        for (unsigned j = 0; j < _countof(dirs); j++) {
            swprintf_s(path, _countof(path),
                       L"%ls\\%lspanels\\icons_equip\\trinket\\inv_trinket+%hs.png", root, dirs[j],
                       name);
            if (png(im, path, 512))
                break;
        }
    }
    return im;
}
typedef struct {
    short x, y, w, h, dx, dy, adv, page;
} Glyph;
static Glyph *glyph;
static Byte *atlases[12];
static int load_type(void) {
    if (glyph)
        return 1;
    glyph = calloc(65536, sizeof *glyph);
    if (!glyph)
        return 0;
    for (int latin = 0; latin < 2; latin++) {
        wchar_t file[2 * MAX_PATH];
        swprintf_s(file, _countof(file), L"%ls\\fonts\\%ls.fnt", root,
                   latin ? L"ubuntu" : L"chinese_ubuntu");
        FILE *f = NULL;
        if (_wfopen_s(&f, file, L"rb")) {
            free(glyph);
            glyph = NULL;
            return 0;
        }
        char line[512];
        while (glyph && fgets(line, sizeof line, f)) {
            int id, x, y, w, h, u, v, a, p;
            if (sscanf_s(
                    line,
                    "char id=%d x=%d y=%d width=%d height=%d xoffset=%d yoffset=%d xadvance=%d page=%d",
                    &id, &x, &y, &w, &h, &u, &v, &a, &p) == 9 &&
                (unsigned)id < 65536 && (unsigned)p < 11 && (unsigned)x < 1024 && (unsigned)y < 1024 &&
                (unsigned)w <= 64 && (unsigned)h <= 64 && x + w <= 1024 && y + h <= 1024 &&
                (unsigned)a <= 64)
                if (!latin || (id < 128 && x + w <= 512 && y + h <= 512))
                    glyph[id] = (Glyph){x, y, w, h, u, v, a, latin ? 11 : p};
        }
        fclose(f);
    }
    return 1;
}
static const Byte *page_data(int p) {
    if (atlases[p])
        return atlases[p];
    wchar_t file[2 * MAX_PATH];
    swprintf_s(file, _countof(file),
               p == 11 ? L"%ls\\fonts\\ubuntu_0.tga" : L"%ls\\fonts\\chinese_ubuntu_%02d.tga", root, p);
    FILE *f = NULL;
    if (_wfopen_s(&f, file, L"rb"))
        return NULL;
    Byte hdr[18];
    unsigned n = 1024 * 1024;
    if (fread(hdr, 1, 18, f) != 18 || hdr[0] || hdr[1] || hdr[17] != 32) {
        fclose(f);
        return NULL;
    }
    if (p == 11 && hdr[2] == 2 && hdr[16] == 32) {
        Byte *b = malloc(n);
        if (b && fread(b, 1, n, f) == n) {
            for (int j = 0; j < 512; j++)
                for (int i = 0; i < 512; i++)
                    b[j * 1024 + i] = b[(j * 512 + i) * 4 + 3];
            atlases[p] = b;
        } else
            free(b);
    } else if (p != 11 && hdr[2] == 3 && hdr[16] == 8) {
        Byte *b = malloc(n);
        if (b && fread(b, 1, n, f) == n)
            atlases[p] = b;
        else
            free(b);
    }
    fclose(f);
    return atlases[p];
}
static uint32_t mix(uint32_t d, uint32_t s, int a) {
    if (!a)
        return d;
    if (a == 255 || !(d >> 24))
        return (s & 0xffffff) | ((uint32_t)a << 24);
    uint32_t l = 0xff00ff, m = 0xff00;
    return 0xff000000 | ((((d & l) * (256 - a) + (s & l) * a) >> 8) & l) |
           ((((d & m) * (256 - a) + (s & m) * a) >> 8) & m);
}
static void ink(int x, int y, uint32_t c, int a) {
    if ((unsigned)x < FW && (unsigned)y < FH) {
        uint32_t *d = canvas + y * FW + x;
        *d = mix(*d, c, a);
    }
}
static void sprite(Sprite *im, int cx, int cy, int w, int h) {
    if (!im->bits)
        return;
    if (im->w * h > im->h * w)
        h = w * im->h / im->w;
    else
        w = h * im->w / im->h;
    int stride = im->w;
    for (int j = 0; j < h; j++)
        for (int i = 0; i < w; i++) {
            // Four box samples preserve the fine copper lines when reduced.
            int x = (4 * i + 1) * im->w / (4 * w), y = (4 * j + 1) * im->h / (4 * h);
            int u = (4 * i + 3) * im->w / (4 * w), v = (4 * j + 3) * im->h / (4 * h);
            uint32_t *b = im->bits;
            uint32_t c =
                ((b[y * stride + x] >> 2) & 0x3f3f3f3f) + ((b[y * stride + u] >> 2) & 0x3f3f3f3f) +
                ((b[v * stride + x] >> 2) & 0x3f3f3f3f) + ((b[v * stride + u] >> 2) & 0x3f3f3f3f);
            ink(cx - w / 2 + i, cy - h / 2 + j, c, (c >> 24) == 252 ? 255 : c >> 24);
        }
}
static void label(int cx, int cy, int size, int maxwidth, uint32_t color, const char *format, ...) {
    char msg[512];
    wchar_t text[512];
    va_list args;
    va_start(args, format);
    vsnprintf(msg, sizeof msg, format, args);
    va_end(args);
    int n = MultiByteToWideChar(CP_UTF8, 0, msg, -1, text, 512) - 1;
    int width = 0;
    for (int i = 0; i < n; i++)
        width += glyph[text[i]].adv;
    if (width <= 0)
        return;
    int scale = min(size * 256 / 23, maxwidth * 256 / width);
    int left = cx - width * scale / 512, top = cy - 15 * scale / 256;
    int pos = 0;
    for (int i = 0; i < n; i++) {
        Glyph g = glyph[text[i]];
        const Byte *p = page_data(g.page);
        int w = (g.w * scale + 128) / 256, h = (g.h * scale + 128) / 256;
        int x = left + (pos + g.dx) * scale / 256, y = top + g.dy * scale / 256;
        pos += g.adv;
        if (!p)
            continue;
        for (int j = 0; j < h; j++)
            for (int k = 0; k < w; k++) {
                /* Bilinear coverage clamped to this character's bounds. Sampling
                   neighboring glyphs produces stray flecks at small sizes. */
                int u = max(0, (2 * k + 1) * 128 * g.w / w - 128);
                int v = max(0, (2 * j + 1) * 128 * g.h / h - 128);
                int u0 = u >> 8, v0 = v >> 8, u1 = min(g.w - 1, u0 + 1), v1 = min(g.h - 1, v0 + 1);
                int ax = u & 255, ay = v & 255;
                const Byte *r0 = p + (g.y + v0) * 1024 + g.x, *r1 = p + (g.y + v1) * 1024 + g.x;
                int a = ((r0[u0] * (256 - ax) + r0[u1] * ax) * (256 - ay) +
                         (r1[u0] * (256 - ax) + r1[u1] * ax) * ay + 32768) >>
                        16;
                a = min(255, a * 9 / 8);
                if (!a)
                    continue;
                ink(x + k + 1, y + j + 1, 0, a);
                ink(x + k, y + j, color, a);
                if (size >= 22)
                    ink(x + k + 1, y + j, color, a / 2);
            }
    }
}
static void box(int x, int y, int w, int h, uint32_t c) {
    for (int j = max(0, y); j < min(FH, y + h); j++)
        for (int i = max(x, 0); i < min(FW, x + w); i++)
            canvas[j * FW + i] = 0xff000000 | c;
}
static void frame(int x, int y, int w, int h, uint32_t c) {
    box(x, y, w, 1, c);
    box(x, y + h - 1, w, 1, c);
    box(x, y, 1, h, c);
    box(x + w - 1, y, 1, h, c);
}
static void lozenge(int x, int y, int r, uint32_t c) {
    for (int j = -r; j <= r; j++)
        box(x - r + abs(j), y + j, 2 * (r - abs(j)) + 1, 1, c);
}
static unsigned grit_at(int x, int y) {
    unsigned z = (unsigned)x * 0x93849e1du + (unsigned)y * 0x52cd4a81u;
    return (z ^ (z >> 15)) & 255;
}
static void stroke(int x, int y, int u, int v, uint32_t c, int alpha) {
    int n = max(abs(u - x), abs(v - y));
    if (!n) {
        ink(x, y, c, alpha);
        return;
    }
    for (int i = 0; i <= n; i++)
        ink(x + (u - x) * i / n, y + (v - y) * i / n, c, alpha);
}
/* Taper each end, leaving streaks along the edge of the ink. */
static void wash(int l, int t, int w, int h, uint32_t color, int strength) {
    for (int j = 0; j < h; j++) {
        int cut = abs(2 * j - h) / 4, start = cut + grit_at(t + j, 11) % 16,
            stop = w - cut - grit_at(t + j, 22) % 17;
        int opacity = strength * (400 - abs(2 * j - h) * 120 / h) / 400;
        for (int i = start; i < stop; i++) {
            int grain = grit_at(i + j * 2, j / 3);
            int fade = min(48, min(i - start, stop - 1 - i));
            ink(l + i, t + j, color, opacity * (210 + grain * 45 / 255) * fade / (48 * 255));
        }
    }
}
static void fillet(int x, int y, int w, uint32_t c) {
    for (int j = 0; j < w; j++) {
        int a = min(255, min(j, w - j) * 7);
        ink(x + j, y, c, a);
        if (j > w / 3 && j < 2 * w / 3)
            ink(x + j, y + 1, c, a / 3);
    }
}
