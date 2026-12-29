/* Steam x64 build 27064903. Only mount scripts from active game mods. */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <wincrypt.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include "drops.h"
#pragma comment(lib, "advapi32.lib")

enum {
    mounted = 0x2a6cf70 + 0x950,
    raid_slot = 0x118e2c8,
    loot_result = 0x5240,
    raid_pack = 0x218,
    system_items = 8,
    item_size = 0x5a8,
    item_id = 0x48,
    item_buffs = 0xe0
};
typedef unsigned char Byte;
typedef struct {
    uintptr_t start, end, limit;
} Span;
typedef struct {
    char name[128], source[64];
} Mod;
static DWORD owner;
static const Byte *client;
static uint64_t rng;
static wchar_t root[MAX_PATH];
static unsigned rule_count;
static Rule rules[MAX_RULES];

static int supported(const wchar_t *exe) {
    static const BYTE expected[] = {0xf9, 0xd9, 0x14, 0xca, 0x1d, 0x7d, 0x9a, 0xd3, 0xff, 0x4f, 0x15,
                                    0x1a, 0x46, 0xe4, 0x85, 0x3e, 0x53, 0x2c, 0xe1, 0xf5, 0xf1, 0x09,
                                    0xf7, 0x00, 0xb0, 0xc1, 0x38, 0x1a, 0x3f, 0x7e, 0x0d, 0x12};
    HCRYPTPROV provider = 0;
    HCRYPTHASH hash = 0;
    HANDLE file = CreateFileW(exe, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    if (file == INVALID_HANDLE_VALUE)
        return 0;
    BYTE block[16384], digest[32];
    DWORD n, size = sizeof digest;
    int ok = CryptAcquireContextW(&provider, NULL, NULL, PROV_RSA_AES, CRYPT_VERIFYCONTEXT) &&
             CryptCreateHash(provider, CALG_SHA_256, 0, 0, &hash);
    while (ok) {
        ok = ReadFile(file, block, sizeof block, &n, NULL);
        if (!ok || !n)
            break;
        ok = CryptHashData(hash, block, n, 0);
    }
    ok = ok && CryptGetHashParam(hash, HP_HASHVAL, digest, &size, 0) && size == sizeof expected &&
         !memcmp(expected, digest, size);
    if (hash)
        CryptDestroyHash(hash);
    if (provider)
        CryptReleaseContext(provider, 0);
    CloseHandle(file);
    return ok;
}
static int region(const void *p, size_t length, int write) {
    MEMORY_BASIC_INFORMATION m;
    if (!p || !VirtualQuery(p, &m, sizeof m) || m.State != MEM_COMMIT ||
        (m.Protect & (PAGE_GUARD | PAGE_NOACCESS)) ||
        (write && !(m.Protect & (PAGE_READWRITE | PAGE_WRITECOPY))))
        return 0;
    uintptr_t offset = (uintptr_t)p - (uintptr_t)m.BaseAddress;
    return offset <= m.RegionSize && length <= m.RegionSize - offset;
}
static int prepare(void) {
    DWORD len = GetModuleFileNameW(NULL, root, MAX_PATH);
    if (sizeof(void *) != 8 || !len || len >= MAX_PATH || !supported(root))
        return 0;
    for (int i = 0; i < 3; i++) {
        wchar_t *end = wcsrchr(root, L'\\');
        if (!end)
            return 0;
        *end = 0;
    }
    client = (const Byte *)GetModuleHandleW(NULL);
    const IMAGE_DOS_HEADER *dos = (const IMAGE_DOS_HEADER *)client;
    const IMAGE_NT_HEADERS64 *nt = (const IMAGE_NT_HEADERS64 *)(client + dos->e_lfanew);
    if (nt->FileHeader.TimeDateStamp != 0x6ae4c882 || nt->OptionalHeader.SizeOfImage != 0x2fc1000)
        return 0;
    owner = GetCurrentThreadId();
    LARGE_INTEGER ticks;
    QueryPerformanceCounter(&ticks);
    rng = (uint64_t)ticks.QuadPart ^ (GetTickCount64() << 17);
    return 1;
}
static Byte *inventory(const Byte *system, size_t count) {
    Span s;
    memcpy(&s, system + system_items, sizeof s);
    if (!s.start || s.start >= s.end || s.end > s.limit || s.end - s.start != item_size * count ||
        s.limit - s.start > item_size * 128 || !region((void *)s.start, item_size * count, 1))
        return NULL;
    return (Byte *)s.start;
}

#ifndef DME_TEST
#define DME_CATALOG
#include "runtime.h"
#include "inventory.h"
#include "combat.h"
#include "tooltip.h"
#include "panel.h"
#endif

static int mount_dir(const wchar_t *dir, const char *title) {
#ifndef DME_TEST
    if (mount_script(dir, title))
        return 1;
#endif
    wchar_t ini[3 * MAX_PATH];
    if (rule_count >= MAX_RULES || wcslen(dir) + 10 >= _countof(ini))
        return 0;
    swprintf_s(ini, _countof(ini), L"%ls\\loot.ini", dir);
    if (!load_rule(ini, title, &rules[rule_count]))
        return 0;
    rule_count++;
    return 1;
}
static void refresh(Span mods) {
    static Mod current[1024];
    static size_t bytes;
    size_t length = mods.end - mods.start;
    if (length > sizeof current || length % sizeof(Mod) || mods.end > mods.limit ||
        !region((void *)mods.start, length, 0))
        length = 0;
    if (bytes == length && (!length || !memcmp(current, (void *)mods.start, bytes)))
        return;
#ifndef DME_TEST
    panel_reset();
    unmount();
    mount_count = 0;
#endif
    bytes = length;
    rule_count = 0;
    if (!length)
        return;
    memcpy(current, (void *)mods.start, length);
#ifndef DME_TEST
    cat_discover(current, length / sizeof(Mod));
#endif
    wchar_t path[3 * MAX_PATH];
    for (size_t i = 0; i < length / sizeof(Mod); i++) {
        Mod *m = current + i;
        if (!memchr(m->source, 0, sizeof m->source) || !memchr(m->name, 0, sizeof m->name) || !*m->name)
            continue;
        if (!strcmp(m->source, "Steam") && strspn(m->name, "0123456789") == strlen(m->name)) {
            swprintf_s(path, _countof(path), L"%ls\\..\\..\\workshop\\content\\262060\\%hs\\dme", root,
                       m->name);
            mount_dir(path, NULL);
        } else if (!strcmp(m->source, "mod_local_source")) {
            WIN32_FIND_DATAW entry;
            swprintf_s(path, _countof(path), L"%ls\\mods\\*", root);
            HANDLE dir = FindFirstFileW(path, &entry);
            if (dir == INVALID_HANDLE_VALUE)
                continue;
            do {
                if (!(entry.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) ||
                    entry.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT || entry.cFileName[0] == L'.')
                    continue;
                swprintf_s(path, _countof(path), L"%ls\\mods\\%ls\\dme", root, entry.cFileName);
                if (mount_dir(path, m->name))
                    break;
            } while (FindNextFileW(dir, &entry));
            FindClose(dir);
        }
    }
}
static int apply_drop(Byte *item) {
    int quantity;
    Span empty;
    memcpy(&quantity, item, sizeof quantity);
    if (quantity != 1 || memcmp(item + 4, "trinket", 8) || !item[item_id] ||
        !memchr(item + item_id, 0, 64))
        return 0;
    memcpy(&empty, item + item_buffs, sizeof empty);
    if (empty.start || empty.end || empty.limit)
        return 0;
    /* Only initialize a completely empty native vector. The tested release
       runtime shares the UCRT small allocation heap. Item owns the result. */
    uint32_t effects[32];
    size_t n = 0;
#ifndef DME_TEST
    for (int i = 0; i < n_scripts; i++) {
        Drop d = {(const char *)item + item_id};
        if (emit(scripts + i, LOOT, generate, &d) && d.n) {
            n = d.n;
            memcpy(effects, d.words, n * sizeof *effects);
            break;
        }
    }
#endif
    if (!n) {
        for (unsigned i = 0; i < rule_count; i++) {
            Rule *r = rules + i;
            if (strcmp(r->id, "*") && strcmp(r->id, (const char *)item + item_id))
                continue;
            if (roll_drop(r, &rng, effects))
                n = r->count;
            break;
        }
    }
    if (!n)
        return 0;
    uint32_t *ids = malloc(n * sizeof *ids);
    if (!ids)
        return 0;
    memcpy(ids, effects, n * sizeof *ids);
    Span result = {(uintptr_t)ids, (uintptr_t)(ids + n), (uintptr_t)(ids + n)};
    memcpy(item + item_buffs, &result, sizeof result);
    return 1;
}
static void visit_loot(Byte *raid) {
    if (!region(raid, loot_result + 0x40, 0) || !inventory(raid + raid_pack, 16))
        return;
    Byte *items = inventory(raid + loot_result, 99);
    if (!items)
        return;
    for (unsigned i = 0; i < 99; i++)
        apply_drop(items + i * item_size);
}
void dme_lab_frame(void) {
    static int initialized;
    if (!initialized)
        initialized = prepare() ? 1 : -1;
    if (initialized != 1 || owner != GetCurrentThreadId())
        return;
    Byte *raid = NULL;
    memcpy(&raid, client + raid_slot, sizeof raid);
    Span mods;
    memcpy(&mods, client + mounted, sizeof mods);
    refresh(mods);
#ifndef DME_TEST
    current_raid = raid;
    if (rule_count || subscribed(LOOT))
        visit_loot(raid);
    ui_frame(raid);
    battle_frame(raid);
    panel_frame(raid);
#else
    if (rule_count)
        visit_loot(raid);
#endif
}
