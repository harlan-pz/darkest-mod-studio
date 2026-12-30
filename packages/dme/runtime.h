/* DME script host. No native module loader, global package table, filesystem,
   network or process functions. A VM and RNG stream per mounted namespace. */
#pragma once
#include "lua.h"
#include "lauxlib.h"
#include "lualib.h"
#include <math.h>
#include <ctype.h>
enum {
    MAX_VM = 16,
    MAX_FILE = 1024 * 1024,
    VM_LIMIT = 20 * 1024 * 1024,
    INIT = 0,
    LOOT,
    TIP,
    COMBAT,
    END_BATTLE,
    PANEL,
    CLOSE_PANEL,
    ACQUIRED,
    QUEST_REWARD,
    EVENTS
};
static const char *events[EVENTS] = {"init",       "loot.generated",    "tooltip",    "combat.frame",
                                     "combat.end", "trinket_inventory", "panel.close", "trinket.acquired",
                                     "quest.reward"};
typedef struct Script Script;
typedef void (*Handler)(Script *, void *);
struct Script {
    lua_State *L;
    char id[64], title[128], entry[96], version[32], permissions[160];
    wchar_t dir[3 * MAX_PATH];
    char filters[8][48];
    int filter_count, catalog_used;
    size_t bytes;
    uint64_t seed;
    int subs[EVENTS], dead, busy, event, budget, io_left, draw_left;
    Handler handler;
    void *ctx;
};
static Script scripts[MAX_VM];
static int n_scripts;

static void bind_inventory(lua_State *);
static void bind_graphics(lua_State *);
static void bind_battle(lua_State *);
static Script *self(lua_State *L) { return *(Script **)lua_getextraspace(L); }
static int granted(Script *m, const char *key) {
    const char *p = m->permissions;
    while (*p) {
        size_t n = strcspn(p, " ");
        if (n == strlen(key) && !memcmp(p, key, n))
            return 1;
        p += n;
        if (*p)
            p++;
    }
    return 0;
}
static void report(Script *m, const char *msg) {
    wchar_t file[2 * MAX_PATH];
    swprintf_s(file, _countof(file), L"%ls\\dme.log", root);
    DWORD a = GetFileAttributesW(file);
    if (a != INVALID_FILE_ATTRIBUTES && (a & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY)))
        return;
    FILE *f = NULL;
    if (!_wfopen_s(&f, file, L"ab")) {
        if (!_fseeki64(f, 0, SEEK_END) && _ftelli64(f) < 1024 * 1024)
            fprintf(f, "[%s] %.480s\n", m->id, msg ? msg : "script error");
        fclose(f);
    }
}
static void *quota(void *ud, void *p, size_t before, size_t after) {
    Script *m = ud;
    if (!p)
        before = 0;
    if (!after) {
        free(p);
        m->bytes -= before;
        return NULL;
    }
    if (after > VM_LIMIT || m->bytes - before > VM_LIMIT - after)
        return NULL;
    void *b = realloc(p, after);
    if (b)
        m->bytes = m->bytes - before + after;
    return b;
}
static void meter(lua_State *L, lua_Debug *ar) {
    (void)ar;
    if (--self(L)->budget <= 0)
        luaL_error(L, "instruction limit");
}
static int number(lua_State *L, int i, int minv, int maxv) {
    lua_Integer n = luaL_checkinteger(L, i);
    if (n < minv || n > maxv)
        luaL_error(L, "argument %d out of bounds", i);
    return (int)n;
}
static const char *string_arg(lua_State *L, int idx, size_t maxlen) {
    size_t n;
    const char *s = luaL_checklstring(L, idx, &n);
    if (n > maxlen || memchr(s, 0, n))
        luaL_error(L, "invalid string");
    return s;
}
static void set_num(lua_State *L, const char *k, lua_Integer n) {
    lua_pushinteger(L, n);
    lua_setfield(L, -2, k);
}
static void set_str(lua_State *L, const char *k, const char *v) {
    lua_pushstring(L, v);
    lua_setfield(L, -2, k);
}
static void api(lua_State *L, const char *name, lua_CFunction f) {
    lua_pushcfunction(L, f);
    lua_setfield(L, -2, name);
}
static int valid_dir(const wchar_t *dir) {
    DWORD a = GetFileAttributesW(dir);
    return a != INVALID_FILE_ATTRIBUTES && (a & FILE_ATTRIBUTE_DIRECTORY) &&
           !(a & FILE_ATTRIBUTE_REPARSE_POINT);
}
static int resolve(Script *m, const char *name, wchar_t *out) {
    if (!*name || strlen(name) > 128 || strstr(name, "..") || *name == '/' || *name == '.')
        return 0;
    size_t n = wcslen(m->dir);
    if (n + strlen(name) + 2 >= 3 * MAX_PATH)
        return 0;
    wcscpy_s(out, 3 * MAX_PATH, m->dir);
    out[n++] = L'\\';
    for (const unsigned char *p = (const unsigned char *)name; *p; p++) {
        if (*p == '/') {
            if (p[1] == '.' || p[1] == '/' || !p[1])
                return 0;
            out[n] = 0;
            if (!valid_dir(out))
                return 0;
            out[n++] = L'\\';
        } else if (*p < 128 && (isalnum(*p) || *p == '_' || *p == '-' || *p == '.'))
            out[n++] = *p;
        else
            return 0;
    }
    out[n] = 0;
    DWORD a = GetFileAttributesW(out);
    return a != INVALID_FILE_ATTRIBUTES &&
           !(a & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_DEVICE));
}
static int read_blob(Script *m, const char *name, char *buf, int capacity) {
    wchar_t path[3 * MAX_PATH];
    FILE *f = NULL;
    if (!resolve(m, name, path) || _wfopen_s(&f, path, L"rb"))
        return -1;
    int n = (int)fread(buf, 1, capacity, f);
    int ok = feof(f) && !ferror(f) && n < capacity;
    fclose(f);
    if (!ok)
        return -1;
    buf[n] = 0;
    return n;
}
static char chunk[MAX_FILE + 1]; /* synchronous, owner thread only */
static int load_blob(lua_State *L, const char *path) {
    Script *m = self(L);
    if (m->event != INIT || --m->io_left < 0)
        return luaL_error(L, "module reads only during setup");
    int n = read_blob(m, path, chunk, sizeof chunk);
    if (n < 0)
        return luaL_error(L, "bad module file: %s", path);
    return n;
}
static int l_read(lua_State *L) {
    int n = load_blob(L, string_arg(L, 1, 128));
    lua_pushlstring(L, chunk, n);
    return 1;
}
static int l_require(lua_State *L) {
    const char *path = string_arg(L, 1, 128);
    size_t n = strlen(path);
    if (n <= 4 || strcmp(path + n - 4, ".lua"))
        return luaL_error(L, "expected .lua file");
    lua_getfield(L, LUA_REGISTRYINDEX, "DME.modules");
    if (lua_getfield(L, -1, path) != LUA_TNIL)
        return 1;
    lua_pop(L, 1);
    int len = load_blob(L, path);
    if (luaL_loadbufferx(L, chunk, len, path, "t"))
        return lua_error(L);
    lua_call(L, 0, 1);
    if (lua_isnil(L, -1)) {
        lua_pop(L, 1);
        lua_pushboolean(L, 1);
    }
    lua_pushvalue(L, -1);
    lua_setfield(L, -3, path);
    return 1;
}
static int l_rng(lua_State *L) {
    unsigned n = number(L, 1, 1, INT_MAX);
    lua_pushinteger(L, dme_index(&self(L)->seed, n));
    return 1;
}
static int l_id(lua_State *L) {
    lua_pushinteger(L, dme_id(string_arg(L, 1, 128)));
    return 1;
}
static int l_on(lua_State *L) {
    Script *m = self(L);
    const char *name = string_arg(L, 1, 64);
    if (m->event != INIT)
        return luaL_error(L, "register at setup");
    for (int i = 1; i < EVENTS; i++)
        if (!strcmp(events[i], name)) {
            int writes = i == ACQUIRED || i == QUEST_REWARD;
            const char *perm = (i == LOOT || writes)            ? "loot"
                               : i == TIP                       ? "tooltip"
                               : i == COMBAT || i == END_BATTLE ? "combat"
                                                                : "ui";
            if (!granted(m, perm) || (writes && !granted(m, "inventory.write")) || m->subs[i])
                return luaL_error(L, "denied or duplicate event %s", name);
            luaL_checktype(L, 2, LUA_TFUNCTION);
            lua_pushvalue(L, 2);
            m->subs[i] = luaL_ref(L, LUA_REGISTRYINDEX);
            return 0;
        }
    return luaL_error(L, "unknown event: %s", name);
}
#ifdef DME_CATALOG
#include "catalog.h"
#endif
static void boot(Script *m, void *unused) {
    lua_State *L = m->L;
    const luaL_Reg libs[] = {{"_G", luaopen_base},
                             {"string", luaopen_string},
                             {"math", luaopen_math},
                             {"table", luaopen_table},
                             {"utf8", luaopen_utf8}};
    for (int i = 0; i < _countof(libs); i++) {
        luaL_requiref(L, libs[i].name, libs[i].func, 1);
        lua_pop(L, 1);
    }
    const char *remove[] = {"dofile", "loadfile", "load",   "collectgarbage", "print",
                            "warn",   "pcall",    "xpcall", "getmetatable",   "setmetatable"};
    for (int i = 0; i < _countof(remove); i++) {
        lua_pushnil(L);
        lua_setglobal(L, remove[i]);
    }
    lua_getglobal(L, "string");
    lua_pushnil(L);
    lua_setfield(L, -2, "dump");
    lua_pop(L, 1);
    lua_newtable(L);
    lua_setfield(L, LUA_REGISTRYINDEX, "DME.modules");
    lua_newtable(L);
    set_num(L, "api", 1);
    set_num(L, "acquisitions", 1);
    set_num(L, "quest_rewards", 1);
    set_str(L, "id", m->id);
    api(L, "on", l_on);
    api(L, "read", l_read);
    api(L, "require", l_require);
    api(L, "random", l_rng);
    api(L, "hash", l_id);
#ifdef DME_CATALOG
    if (granted(m, "catalog"))
        api(L, "trinkets", l_catalog);
#endif
    bind_inventory(L);
    bind_battle(L);
    bind_graphics(L);
    lua_setglobal(L, "DME");
    lua_pushcfunction(L, l_require);
    lua_pushstring(L, m->entry);
    lua_call(L, 1, 0);
}
static int dispatch(lua_State *L) {
    Script *m = self(L);
    if (m->event)
        lua_rawgeti(L, LUA_REGISTRYINDEX, m->subs[m->event]);
    if (m->handler)
        m->handler(m, m->ctx);
    else
        lua_call(L, 0, 0);
    return 0;
}
static int listening(Script *m, int event) {
    return !m->dead && m->L && !m->busy && (!event || m->subs[event]);
}
static int subscribed(int event) {
    for (int i = 0; i < n_scripts; i++)
        if (listening(scripts + i, event))
            return 1;
    return 0;
}
static int emit(Script *m, int event, Handler handler, void *ctx) {
    if (!listening(m, event))
        return 0;
    lua_State *L = m->L;
    m->handler = handler;
    m->ctx = ctx;
    m->event = event;
    m->busy = 1;
    m->budget = event == INIT ? 5000 : event == PANEL ? 10000 : 1500;
    m->draw_left = 6000000;
    lua_sethook(L, meter, LUA_MASKCOUNT, 1000);
    lua_pushcfunction(L, dispatch);
    if (lua_pcall(L, 0, 0, 0) != LUA_OK) {
        report(m, lua_type(L, -1) == LUA_TSTRING ? lua_tostring(L, -1) : "callback failed");
        m->dead = 1;
    }
    lua_settop(L, 0);
    m->busy = 0;
    m->ctx = NULL;
    m->event = -1;
    return !m->dead;
}
/* Manifest v1 uses unique, flat, printable ASCII JSON strings. */
static int token(const char **p, char c) {
    *p += strspn(*p, " \t\r\n");
    if (**p != c)
        return 0;
    (*p)++;
    return 1;
}
static int quoted(const char **p, char *out, size_t cap) {
    if (!token(p, '"'))
        return 0;
    size_t n = 0;
    while (**p != '"') {
        unsigned char c = *(*p)++;
        if (c < 32 || c >= 127 || c == '\\' || n + 1 >= cap)
            return 0;
        out[n++] = c;
    }
    out[n] = 0;
    (*p)++;
    return n > 0;
}
static int manifest(Script *m, const wchar_t *dir) {
    char buf[2048], key[32], version[8] = {0};
    const char *p = buf;
    if (!valid_dir(dir) || wcslen(dir) >= _countof(m->dir))
        return 0;
    wcscpy_s(m->dir, _countof(m->dir), dir);
    int n = read_blob(m, "manifest.json", buf, sizeof buf);
    if (n <= 0 || memchr(buf, 0, n) || !token(&p, '{'))
        return 0;
    struct {
        const char *k;
        char *v;
        int size;
    } fields[] = {{"id", m->id, sizeof m->id},
                  {"title", m->title, sizeof m->title},
                  {"version", m->version, sizeof m->version},
                  {"entry", m->entry, sizeof m->entry},
                  {"permissions", m->permissions, sizeof m->permissions},
                  {"api", version, sizeof version}};
    do {
        if (!quoted(&p, key, sizeof key) || !token(&p, ':'))
            return 0;
        int i = 0;
        while (i < _countof(fields) && strcmp(fields[i].k, key))
            i++;
        if (i == _countof(fields) || *fields[i].v || !quoted(&p, fields[i].v, fields[i].size))
            return 0;
    } while (token(&p, ','));
    return token(&p, '}') && !p[strspn(p, " \n\t\r")] && !strcmp(version, "1") && word(m->id) &&
           *m->title && *m->entry && *m->permissions && *m->version;
}
static int mount_script(const wchar_t *dir, const char *title) {
    if (n_scripts >= MAX_VM)
        return 0;
    Script *m = scripts + n_scripts;
    memset(m, 0, sizeof *m);
    if (!manifest(m, dir) || (title && strcmp(title, m->title)))
        return 0;
    for (int i = 0; i < n_scripts; i++)
        if (!strcmp(scripts[i].id, m->id))
            return 1;
    m->seed = rng ^ dme_id(m->id);
    m->io_left = 64;
    m->L = lua_newstate(quota, m);
    if (!m->L)
        return 0;
    *(Script **)lua_getextraspace(m->L) = m;
    if (!emit(m, INIT, boot, NULL)) {
        lua_close(m->L);
        m->L = NULL;
        return 0;
    }
    n_scripts++;
    report(m, "mounted API 1");
    return 1;
}
static void unmount(void) {
    for (int i = 0; i < n_scripts; i++)
        lua_close(scripts[i].L);
    memset(scripts, 0, sizeof scripts);
    n_scripts = 0;
}
