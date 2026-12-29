#pragma once
#include "SDL_events.h"
#include "graphics.h"
typedef struct {
    int key, x, y, w, h;
} Area;
static struct {
    Area zones[512];
    int n, x, y, w, h, visible, dirty, hover, pressed, click, wheel, esc;
    Script *capture;
    int modal;
    ULONGLONG next;
} panel;
static void panel_close(void) {
    if (opened)
        for (int i = 0; i < n_scripts; i++)
            emit(scripts + i, CLOSE_PANEL, NULL, NULL);
    opened = NULL;
    pending.owner = NULL;
    panel_click = 0;
    memset(&panel, 0, sizeof panel);
    panel.dirty = 1;
}
static void panel_reset(void) {
    panel_close();
    free_textures();
}
static int key_for(Script *m, int id) { return (int)(m - scripts + 1) * 256 + id; }
static int local_key(Script *m, int key) { return key / 256 == m - scripts + 1 ? key % 256 : 0; }
static int l_hit(lua_State *L) {
    charge(L, 1);
    if (panel.n == 512)
        return luaL_error(L, "too many controls");
    Area a = {key_for(self(L), number(L, 1, 1, 255)), number(L, 2, -2048, 2048),
              number(L, 3, -2048, 2048), number(L, 4, 1, 2048), number(L, 5, 1, 2048)};
    panel.zones[panel.n++] = a;
    return 0;
}
static int l_capture(lua_State *L) {
    charge(L, 1);
    if (lua_toboolean(L, 1)) {
        panel.capture = self(L);
        panel.modal = lua_toboolean(L, 2);
    } else if (panel.capture == self(L)) {
        panel.capture = NULL;
        panel.modal = 0;
        panel.next = 1;
    }
    return 0;
}
static int l_redraw(lua_State *L) {
    charge(L, 1);
    ULONGLONG when = GetTickCount64() + number(L, 1, 1, 5000);
    if (!panel.next || panel.next > when)
        panel.next = when;
    return 0;
}
static void bind_graphics(lua_State *L) {
    lua_newtable(L);
    bind_shapes(L);
    api(L, "hit", l_hit);
    api(L, "capture", l_capture);
    api(L, "redraw", l_redraw);
    lua_setfield(L, -2, "ui");
}
static int inside(int x, int y, int l, int t, int w, int h) {
    return x >= l && x < l + w && y >= t && y < t + h;
}
/* Steam build 27064903, verified by prepare(). The TownUI controller embeds
   its RealmInventory panel. Both transitions must have reached Shown.
   Positions are expressed in the game's 1920 x 1080 layout space. */
static int inventory_visible(int *dx, int *dy) {
    enum {
        controller = 0x118e360,
        town_vt = 0xec37a8,
        realm = 0x4058,
        realm_vt = 0xebef28,
        shown = 4,
        phase = 0x58,
        target = 0x5c,
        origin = 0x540,
        grid = 0x550
    };
    Byte *ui = NULL;
    memcpy(&ui, client + controller, sizeof ui);
    if (!region(ui, realm + 0x560, 0) || *(const Byte **)ui != client + town_vt)
        return 0;
    Byte *panel = ui + realm;
    if (*(const Byte **)panel != client + realm_vt || *(int *)(panel + phase) != shown ||
        *(int *)(panel + target) != shown)
        return 0;
    const float *pos = (const float *)(panel + origin), *cells = (const float *)(panel + grid);
    /* Hide on unsupported compact/alternate layouts, rather than covering
       native sell, sort or drag controls with a misplaced tab. */
    if (!(pos[0] >= 810 && pos[0] <= 1230 && pos[1] >= 36 && pos[1] <= 265) || cells[0] != 30 ||
        cells[1] != 195 || cells[2] != 560 || cells[3] != 525)
        return 0;
    *dx = (int)((pos[0] - 881) * 2.0f / 3.0f);
    *dy = (int)((pos[1] - 128) * 2.0f / 3.0f);
    return 1;
}
enum { native_x = -1 };
static int hit(int x, int y) {
    if (!panel.w || !panel.h || !inside(x, y, panel.x, panel.y, panel.w, panel.h))
        return 0;
    x = (x - panel.x) * FW / panel.w;
    y = (y - panel.y) * FH / panel.h;
    if (panel.capture && !panel.modal && inside(x, y, 990, 99, 27, 27))
        return native_x;
    for (int i = panel.n; i > 0; i--) {
        Area *a = &panel.zones[i - 1];
        if (panel.capture && !local_key(panel.capture, a->key))
            continue;
        if (inside(x, y, a->x, a->y, a->w, a->h))
            return a->key;
    }
    return 0;
}
/* Only intercept events owned by our surface. Never call save from SDL's
   event delivery stack. A click requires a press and release on one control. */
int dme_ui_event(SDL_Event *e) {
    if (owner != GetCurrentThreadId() || !panel.visible)
        return 0;
    if (e->type == SDL_MOUSEBUTTONDOWN || e->type == SDL_MOUSEBUTTONUP) {
        int target = hit(e->button.x, e->button.y);
        int down = e->type == SDL_MOUSEBUTTONDOWN;
        if (target == native_x && !panel.pressed)
            return 0;
        if (e->button.button == SDL_BUTTON_LEFT) {
            int swallow = !!panel.capture || panel.pressed || (down && target);
            if (!down && panel.pressed && target == panel.pressed && !panel.click)
                panel.click = target;
            if (panel.pressed || (down && target))
                panel.dirty = 1;
            panel.pressed = down ? target : 0;
            return swallow;
        }
        return !!panel.capture;
    }
    if (!panel.capture)
        return 0;
    if (e->type == SDL_MOUSEMOTION)
        return hit(e->motion.x, e->motion.y) != native_x;
    if (e->type == SDL_MOUSEWHEEL) {
        panel.wheel = e->wheel.y;
        panel.dirty = 1;
        return 1;
    }
    if (e->type == SDL_KEYDOWN || e->type == SDL_KEYUP) {
        if (e->key.keysym.mod & KMOD_ALT)
            return 0;
        if (e->type == SDL_KEYDOWN && !e->key.repeat && e->key.keysym.sym == SDLK_ESCAPE)
            panel.esc = panel.dirty = 1;
        return e->type == SDL_KEYDOWN;
    }
    return 0;
}
static void render_panel(Script *m, void *ctx) {
    lua_State *L = m->L;
    int index = 0, count = 0;
    for (int i = 0; i < n_scripts; i++)
        if (listening(scripts + i, PANEL) || scripts + i == m) {
            count++;
            if (scripts + i == m)
                index = count;
        }
    lua_newtable(L);
    set_num(L, "index", index);
    set_num(L, "count", count);
    set_num(L, "hover", local_key(m, panel.hover));
    set_num(L, "held", local_key(m, panel.pressed));
    set_num(L, "click", local_key(m, panel.click));
    set_num(L, "ms", GetTickCount64());
    set_num(L, "wheel", panel.capture == m ? panel.wheel : 0);
    lua_pushboolean(L, panel.capture == m && panel.esc);
    lua_setfield(L, -2, "escape");
    lua_call(L, 1, 0);
}
static void panel_frame(Byte *raid) {
    SDL_Window *win = SDL_GL_GetCurrentWindow();
    Byte *store =
        subscribed(PANEL) && !raid && win && SDL_GetKeyboardFocus() == win ? estate_store(NULL) : NULL;
    int dx = 0, dy = 0;
    if (store && !inventory_visible(&dx, &dy))
        store = NULL;
    if (opened != store)
        panel_close();
    if (!store)
        return;
    int gl = panel_gl();
    if (!gl || !load_type()) {
        panel_close();
        return;
    }
    opened = store;
    if (gl == 2)
        panel.dirty = 1;
    panel.visible = 1;
    int w, h, dw, dh, mx, my;
    SDL_GetWindowSize(win, &w, &h);
    SDL_GL_GetDrawableSize(win, &dw, &dh);
    if (w <= 0 || h <= 0 || dw <= 0 || dh <= 0)
        return;
    panel.w = min(w, h * FW / FH);
    panel.h = min(h, w * FH / FW);
    panel.x = (w - panel.w) / 2 + dx * panel.w / FW;
    panel.y = (h - panel.h) / 2 + dy * panel.h / FH;

    SDL_GetMouseState(&mx, &my);
    int hover = hit(mx, my);
    if (hover != panel.hover) {
        panel.hover = hover;
        panel.dirty = 1;
    }
    if (panel.dirty || (panel.next && panel.next <= GetTickCount64())) {
        panel.dirty = 1;
        panel.n = 0;
        panel.next = 0;
        memset(canvas, 0, FW * FH * 4);
        if (panel.click)
            click_serial++;
        Script *active = panel.capture;
        for (int k = 0; k < n_scripts; k++) {
            Script *m = scripts + k;
            if ((active && active != m) || !listening(m, PANEL))
                continue;
            panel_click = local_key(m, panel.click);
            if (!emit(m, PANEL, render_panel, NULL)) {
                panel_close();
                return;
            }
            panel_click = 0;
            if (panel.capture)
                break;
        }
        panel.click = panel.wheel = panel.esc = 0;
    }
    panel_blit(panel.dirty, panel.x * dw / w, (h - panel.y - panel.h) * dh / h, panel.w * dw / w,
               panel.h * dh / h);
    panel.dirty = 0;
}
