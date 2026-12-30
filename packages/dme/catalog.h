/* Read-only, campaign-scoped catalogue. No script can specify a directory or
   filename. Discard the index when the game's mounted list changes. */
#pragma once
enum { CAT_PATH = 3 * MAX_PATH, CAT_FILES = 2048, CAT_ITEMS = 2048, CAT_BYTES = 4 * 1024 * 1024 };
static wchar_t mounts[1024][CAT_PATH];
static int mount_count;
static unsigned char cat_bytes[CAT_BYTES + 1];
static size_t cat_left;
static int cat_files;

static size_t cat_read(const wchar_t *path) {
    if (cat_files <= 0 || !cat_left)
        return 0;
    DWORD a = GetFileAttributesW(path);
    if (a == INVALID_FILE_ATTRIBUTES ||
        a & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DEVICE))
        return 0;
    cat_files--;
    FILE *f = NULL;
    if (_wfopen_s(&f, path, L"rb"))
        return 0;
    size_t cap = cat_left < CAT_BYTES ? cat_left : CAT_BYTES;
    size_t n = fread(cat_bytes, 1, cap + 1, f);
    int ok = n <= cap && !ferror(f) && feof(f);
    fclose(f);
    cat_left -= n > cap ? cap : n;
    if (!ok)
        return 0;
    cat_bytes[n] = 0;
    return n;
}
static int cat_title(const wchar_t *dir, char *dst) {
    wchar_t file[CAT_PATH];
    swprintf_s(file, CAT_PATH, L"%ls\\project.xml", dir);
    size_t n = cat_read(file);
    if (!n || n > 256 * 1024 || memchr(cat_bytes, 0, n))
        return 0;
    char *s = strstr((char *)cat_bytes, "<Title>");
    if (!s)
        return 0;
    s += 7;
    char *end = strstr(s, "</Title>");
    if (!end)
        return 0;
    while (s < end && (unsigned char)*s <= 32)
        s++;
    while (end > s && (unsigned char)end[-1] <= 32)
        end--;
    *end = 0;
    if (end - s > 768)
        return 0;
    for (int i = 0; i < 128; i++) {
        if (!*s) {
            dst[i] = 0;
            return i > 0;
        }
        if (!strncmp(s, "&amp;", 5)) {
            dst[i] = '&';
            s += 5;
        } else if (!strncmp(s, "&quot;", 6)) {
            dst[i] = '"';
            s += 6;
        } else if (!strncmp(s, "&apos;", 6)) {
            dst[i] = 39;
            s += 6;
        } else if (!strncmp(s, "&lt;", 4)) {
            dst[i] = '<';
            s += 4;
        } else if (!strncmp(s, "&gt;", 4)) {
            dst[i] = '>';
            s += 4;
        } else
            dst[i] = *s++;
    }
    return 0;
}
static int cat_subdir(wchar_t *, const wchar_t *, const wchar_t *);
static void cat_discover(const Mod *mods, size_t size) {
    static struct {
        char title[128];
        wchar_t dir[CAT_PATH];
    } local[1024];
    int count = 0;
    mount_count = 0;
    cat_files = 1024;
    cat_left = 16 * 1024 * 1024;
    wchar_t path[CAT_PATH];
    swprintf_s(path, CAT_PATH, L"%ls\\mods", root);
    if (valid_dir(path)) {
        wcscat_s(path, CAT_PATH, L"\\*");
        WIN32_FIND_DATAW it;
        HANDLE h = FindFirstFileW(path, &it);
        if (h != INVALID_HANDLE_VALUE) {
            do {
                if (!(it.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) ||
                    it.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT || it.cFileName[0] == L'.')
                    continue;
                swprintf_s(local[count].dir, CAT_PATH, L"%ls\\mods\\%ls", root, it.cFileName);
                if (cat_title(local[count].dir, local[count].title))
                    count++;
            } while (count < 1024 && FindNextFileW(h, &it));
            FindClose(h);
        }
    }
    for (size_t i = 0; i < size && mount_count < 1024; i++) {
        const Mod *m = mods + i;
        if (!memchr(m->name, 0, sizeof m->name) || !memchr(m->source, 0, sizeof m->source) ||
            !m->name[0])
            continue;
        if (!strcmp(m->source, "Steam") && strspn(m->name, "0123456789") == strlen(m->name)) {
            wchar_t library[CAT_PATH], workshop[CAT_PATH];
            swprintf_s(library, CAT_PATH, L"%ls\\..\\..", root);
            if (!cat_subdir(workshop, library, L"workshop\\content\\262060"))
                continue;
            swprintf_s(path, CAT_PATH, L"%ls\\%hs", workshop, m->name);
            if (valid_dir(path))
                wcscpy_s(mounts[mount_count++], CAT_PATH, path);
        } else if (!strcmp(m->source, "mod_local_source")) {
            int match = -1;
            for (int j = 0; j < count; j++)
                if (!strcmp(local[j].title, m->name)) {
                    if (match >= 0) {
                        match = -1;
                        break;
                    }
                    match = j;
                }
            if (match >= 0)
                wcscpy_s(mounts[mount_count++], CAT_PATH, local[match].dir);
        }
    }
}
static int cat_subdir(wchar_t *out, const wchar_t *dir, const wchar_t *sub) {
    size_t n = wcslen(dir);
    if (n + wcslen(sub) + 2 >= CAT_PATH)
        return 0;
    wcscpy_s(out, CAT_PATH, dir);
    out[n++] = L'\\';
    for (; *sub; sub++) {
        if (*sub == L'\\') {
            out[n] = 0;
            if (!valid_dir(out))
                return 0;
        }
        out[n++] = *sub;
    }
    out[n] = 0;
    return valid_dir(out);
}
static int cat_icon(const char *id, wchar_t *out) {
    if (!word(id))
        return 0;
    for (int i = 0; i < mount_count; i++) {
        wchar_t dir[CAT_PATH];
        if (!cat_subdir(dir, mounts[i], L"panels\\icons_equip\\trinket") ||
            wcslen(dir) + 90 >= CAT_PATH)
            continue;
        swprintf_s(out, CAT_PATH, L"%ls\\inv_trinket+%hs.png", dir, id);
        DWORD a = GetFileAttributesW(out);
        if (a != INVALID_FILE_ATTRIBUTES &&
            !(a & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_DEVICE)))
            return 1;
    }
    return 0;
}

/* Bounded projection of DD's JSON definitions. Validate nested values even
   when discarded. Never evaluate input; keep only named scalar fields and
   simple lists. Parsed tables never outlive the destination Lua VM. */
typedef struct {
    const char *p;
    int nodes;
} CatReader;
static char cat_next(CatReader *r) {
    r->p += strspn(r->p, " \r\n\t");
    return *r->p;
}
static int cat_string(CatReader *r, char *dst, size_t cap) {
    if (cat_next(r) != '"')
        return 0;
    r->p++;
    size_t n = 0;
    while (*r->p != '"') {
        unsigned char ch = *r->p++;
        if (ch < 32)
            return 0;
        if (ch == '\\') {
            ch = *r->p++;
            if (!ch)
                return 0;
            if (ch == 'u') {
                for (int i = 0; i < 4; i++)
                    if (!isxdigit((unsigned char)*r->p++))
                        return 0;
                n = cap;
            } else if (!strchr("\"\\/", ch)) {
                if (!strchr("bfnrt", ch))
                    return 0;
                n = cap;
            }
        }
        if (n + 1 < cap)
            dst[n] = ch;
        n++;
    }
    r->p++;
    if (cap)
        dst[n < cap ? n : 0] = 0;
    return 1;
}
enum { CAT_IGNORE, CAT_ROOT, CAT_LIST, CAT_ROW, CAT_STRINGS, CAT_VALUE };
static int cat_value(lua_State *L, CatReader *r, int mode, int depth) {
    if (depth > 32 || --r->nodes < 0)
        return 0;
    char c = cat_next(r);
    if (c == '{' || c == '[') {
        int object = c == '{', count = 0;
        char close = object ? '}' : ']';
        r->p++;
        if (mode)
            lua_newtable(L);
        if (cat_next(r) != close)
            for (;;) {
                char key[64];
                int child = CAT_IGNORE;
                if (object) {
                    if (!cat_string(r, key, sizeof key) || cat_next(r) != ':')
                        return 0;
                    r->p++;
                    if (mode == CAT_ROOT && (!strcmp(key, "entries") || !strcmp(key, "buffs")))
                        child = CAT_LIST;
                    if (mode == CAT_ROW) {
                        if (!strcmp(key, "id") || !strcmp(key, "rarity") || !strcmp(key, "limit") ||
                            !strcmp(key, "price") || !strcmp(key, "set_id") ||
                            !strcmp(key, "stat_type") || !strcmp(key, "stat_sub_type"))
                            child = CAT_VALUE;
                        else if (!strcmp(key, "hero_class_requirements") || !strcmp(key, "buffs"))
                            child = CAT_STRINGS;
                    }
                } else if (mode == CAT_LIST && count < 16384)
                    child = CAT_ROW;
                else if (mode == CAT_STRINGS && count < 128)
                    child = CAT_VALUE;
                if (!cat_value(L, r, child, depth + 1))
                    return 0;
                count++;
                if (child) {
                    if (object)
                        lua_setfield(L, -2, key);
                    else
                        lua_rawseti(L, -2, count);
                }
                char sep = cat_next(r);
                if (sep == close)
                    break;
                if (sep != ',')
                    return 0;
                r->p++;
            }
        r->p++;
        return 1;
    }
    if (c == '"') {
        char s[160];
        if (!cat_string(r, s, sizeof s))
            return 0;
        if (mode)
            lua_pushstring(L, s);
        return 1;
    }
    if (!strncmp(r->p, "null", 4) || !strncmp(r->p, "true", 4) || !strncmp(r->p, "false", 5)) {
        r->p += c == 'f' ? 5 : 4;
        if (mode)
            lua_pushnil(L);
        return 1;
    }
    if (!isdigit((unsigned char)c) && c != '-')
        return 0;
    char *end;
    double n = strtod(r->p, &end);
    if (end == r->p || !isfinite(n))
        return 0;
    r->p = end;
    if (mode)
        lua_pushnumber(L, n);
    return 1;
}

enum { CAT_ROWS = 1, CAT_LABELS, CAT_STATS, CAT_REFS };
static uint32_t cat_u32(size_t pos) {
    uint32_t x;
    memcpy(&x, cat_bytes + pos, 4);
    return x;
}
static void cat_labels(lua_State *L, size_t len, int modern, const char *lang) {
    if (len < 4108)
        return;
    size_t end = cat_u32(0), table = modern ? cat_u32(4) : end, blob = cat_u32(modern ? 8 : 4);
    size_t first = modern ? 4108 : 4104;
    if (first > end || end > table || table > blob || blob > len || (end - first) % 12)
        return;
    for (size_t i = first; i < end; i += 12) {
        lua_rawgeti(L, CAT_LABELS, cat_u32(i));
        if (lua_istable(L, -1)) {
            size_t idx = cat_u32(i + 8);
            if (modern) {
                size_t off = end + 8ull * cat_u32(i + 4);
                if (off + 8 > table) {
                    lua_pop(L, 1);
                    continue;
                }
                idx = cat_u32(off);
            }
            size_t at = table + 12 * idx;
            if (at + 12 <= blob) {
                size_t pos = blob + cat_u32(at), n = cat_u32(at + 4);
                if (n && n <= 768 && pos + n <= len) {
                    while (n && !cat_bytes[pos + n - 1])
                        n--;
                    if (n && !memchr(cat_bytes + pos, 0, n)) {
                        int missing = lua_getfield(L, -1, lang) == LUA_TNIL;
                        lua_pop(L, 1);
                        if (missing) {
                            lua_pushlstring(L, (const char *)cat_bytes + pos, n);
                            lua_setfield(L, -2, lang);
                        }
                    }
                }
            }
        }
        lua_pop(L, 1);
    }
}
static void cat_defs(lua_State *L, int buffs, int *count) {
    CatReader r = {(const char *)cat_bytes, 350000};
    if (!strncmp(r.p, "\xef\xbb\xbf", 3))
        r.p += 3;
    int top = lua_gettop(L);
    if (!cat_value(L, &r, CAT_ROOT, 0) || cat_next(&r) || !lua_istable(L, -1) ||
        lua_getfield(L, -1, buffs ? "buffs" : "entries") != LUA_TTABLE) {
        lua_settop(L, top);
        return;
    }
    int list = lua_gettop(L);
    int n = (int)lua_rawlen(L, list);
    for (int i = 1; i <= n; i++) {
        lua_settop(L, list);
        if (lua_rawgeti(L, list, i) != LUA_TTABLE || lua_getfield(L, -1, "id") != LUA_TSTRING)
            continue;
        const char *id = lua_tostring(L, -1);
        lua_pop(L, 1);
        if (!*id)
            continue;
        if (buffs) {
            if (lua_getfield(L, CAT_REFS, id) == LUA_TNIL)
                continue;
            lua_pop(L, 1);
            if (lua_getfield(L, CAT_STATS, id) != LUA_TNIL)
                continue;
            lua_pop(L, 1);
            lua_setfield(L, CAT_STATS, id);
        } else {
            if (*count >= CAT_ITEMS || strlen(id) > 63 || lua_getfield(L, CAT_ROWS, id) != LUA_TNIL)
                continue;
            lua_pop(L, 1);
            if (lua_getfield(L, -1, "buffs") == LUA_TTABLE) {
                int size = (int)lua_rawlen(L, -1);
                for (int k = 1; k <= size; k++) {
                    if (lua_rawgeti(L, -1, k) == LUA_TSTRING) {
                        lua_pushboolean(L, 1);
                        lua_rawset(L, CAT_REFS);
                    } else
                        lua_pop(L, 1);
                }
            }
            lua_pop(L, 1);
            char key[112];
            sprintf_s(key, sizeof key, "str_inventory_title_trinket%s", id);
            lua_pushvalue(L, -1);
            lua_rawseti(L, CAT_LABELS, dme_id(key));
            lua_setfield(L, CAT_ROWS, id);
            (*count)++;
        }
    }
    lua_settop(L, top);
}
static void cat_scan(lua_State *L, const wchar_t *dir, const wchar_t *sub, const wchar_t *glob,
                     int *count, int type) {
    wchar_t folder[CAT_PATH], path[CAT_PATH];
    if (!cat_subdir(folder, dir, sub) || wcslen(folder) + 64 >= CAT_PATH)
        return;
    swprintf_s(path, CAT_PATH, L"%ls\\%ls", folder, glob);
    WIN32_FIND_DATAW it;
    HANDLE h = FindFirstFileW(path, &it);
    if (h == INVALID_HANDLE_VALUE)
        return;
    do {
        if (wcslen(folder) + wcslen(it.cFileName) + 2 >= CAT_PATH)
            continue;
        swprintf_s(path, CAT_PATH, L"%ls\\%ls", folder, it.cFileName);
        size_t n = cat_read(path);
        if (!n)
            continue;
        if (type <= 1) {
            if (!memchr(cat_bytes, 0, n))
                cat_defs(L, type, count);
        } else
            cat_labels(L, n, type % 2 == 0, type < 4 ? "schinese" : "english");
    } while (cat_files > 0 && cat_left && FindNextFileW(h, &it));
    FindClose(h);
}
static int l_catalog(lua_State *L) {
    if (self(L)->event != INIT || !granted(self(L), "catalog") || self(L)->catalog_used++)
        return luaL_error(L, "catalog only once during setup");
    /* Optional built-in ids for localized tooltip lookup. Keep them out
       of the mod catalogue and never accept a path from a script. */
    int titles = lua_istable(L, 1);
    lua_settop(L, titles);
    luaL_checkstack(L, 128, "catalog");
    for (int i = 0; i < 4; i++)
        lua_newtable(L);
    if (titles)
        lua_rotate(L, 1, -1);
    int count = 0;
    cat_left = 64 * 1024 * 1024;
    cat_files = CAT_FILES;
    for (int i = 0; i < mount_count; i++)
        cat_scan(L, mounts[i], L"trinkets", L"*.entries.trinkets.json", &count, 0);
    if (count) {
        for (int i = 0; i < mount_count; i++) {
            cat_scan(L, mounts[i], L"localization", L"*schinese.loc2", &count, 2);
            cat_scan(L, mounts[i], L"localization", L"*schinese.loc", &count, 3);
            cat_scan(L, mounts[i], L"localization", L"*english.loc2", &count, 4);
            cat_scan(L, mounts[i], L"localization", L"*english.loc", &count, 5);
        }
        for (int i = 0; i < mount_count; i++)
            cat_scan(L, mounts[i], L"shared\\buffs", L"*.buffs.json", &count, 1);
        cat_scan(L, root, L"shared\\buffs", L"*.buffs.json", &count, 1);
    }
    if (titles) {
        lua_newtable(L);
        size_t n = lua_rawlen(L, 5);
        if (n > 512)
            return luaL_error(L, "too many title ids");
        for (size_t i = 1; i <= n; i++) {
            lua_rawgeti(L, 5, i);
            const char *id = string_arg(L, -1, 63);
            char key[112];
            sprintf_s(key, sizeof key, "str_inventory_title_trinket%s", id);
            lua_newtable(L);
            lua_pushvalue(L, -1);
            lua_rawseti(L, CAT_LABELS, dme_id(key));
            lua_rawset(L, 6);
        }
        cat_scan(L, root, L"localization", L"english.loc2", &count, 4);
        cat_scan(L, root, L"localization", L"schinese.loc2", &count, 2);
    }
    lua_pushvalue(L, CAT_ROWS);
    lua_pushvalue(L, CAT_STATS);
    if (titles)
        lua_pushvalue(L, 6);
    char msg[100];
    sprintf_s(msg, sizeof msg, "catalog: %d mounted roots, %d trinkets", mount_count, count);
    report(self(L), msg);
    return titles ? 3 : 2;
}
