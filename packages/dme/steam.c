/* Steam x64 build 27064903. Only mount scripts from active game mods. */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <wincrypt.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "drops.h"
#pragma comment(lib, "advapi32.lib")

enum {
    mounted = 0x2a6cf70 + 0x950,
    raid_slot = 0x118e2c8,
    loot_result = 0x5240,
    raid_pack = 0x218,
    storage_vtable = 0xe83ef0,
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
enum { max_pack = 128 };
static Byte *inventory_slots(const Byte *system, int *count) {
    Span s;
    memcpy(&s, system + system_items, sizeof s);
    size_t bytes = s.end - s.start;
    if (!s.start || s.start >= s.end || s.end > s.limit || bytes % item_size ||
        s.limit - s.start > item_size * max_pack || !region((void *)s.start, bytes, 1))
        return NULL;
    *count = (int)(bytes / item_size);
    return (Byte *)s.start;
}
static Byte *inventory(const Byte *system, int count) {
    int n;
    Byte *p = inventory_slots(system, &n);
    return p && n == count ? p : NULL;
}
enum { FROM_LOOT, FROM_INVENTORY, FROM_QUEST };
static int blank_trinket(Byte *item);
#include "rewards.h"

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
#ifndef DME_TEST
// Only a Studio launch supplies a report path. Never expose the path to mod scripts.
static void report_mounts(const Mod *mods, size_t count) {
    wchar_t file[2048], stage[2064];
    DWORD len = GetEnvironmentVariableW(L"DMS_MOUNT_REPORT", file, _countof(file));
    if (!len || len >= _countof(file))
        return;
    swprintf_s(stage, _countof(stage), L"%ls.tmp", file);
    FILE *out = _wfopen(stage, L"wbx");
    if (!out)
        return;
    int ok = fprintf(out, "%lu\t%zu\n", GetCurrentProcessId(), count) > 0;
    for (size_t i = 0; ok && i < count; i++) {
        const Mod *m = mods + i;
        ok = memchr(m->source, 0, sizeof m->source) && memchr(m->name, 0, sizeof m->name) &&
             !strpbrk(m->source, "\t\r\n") && !strpbrk(m->name, "\t\r\n") &&
             fprintf(out, "%s\t%s\n", m->source, m->name) > 0;
    }
    if (fclose(out) || !ok || !MoveFileExW(stage, file, MOVEFILE_REPLACE_EXISTING))
        DeleteFileW(stage);
}
#endif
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
    if (length)
        memcpy(current, (void *)mods.start, length);
#ifndef DME_TEST
    report_mounts(current, length / sizeof(Mod));
#endif
    if (!length)
        return;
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
static int blank_trinket(Byte *item) {
    int quantity;
    Span empty;
    memcpy(&quantity, item, sizeof quantity);
    if (quantity != 1 || memcmp(item + 4, "trinket", 8) || !item[item_id] ||
        !memchr(item + item_id, 0, 64))
        return 0;
    memcpy(&empty, item + item_buffs, sizeof empty);
    if (!empty.start)
        return !empty.end && !empty.limit;
    /* A sold item or a previous drop may leave capacity in an empty vector. */
    return empty.start == empty.end && empty.limit > empty.start &&
           empty.limit - empty.start <= 256 && !(empty.start % 4) &&
           !((empty.limit - empty.start) % 4) && region((void *)empty.start, empty.limit - empty.start, 1);
}
static int roll_item(Byte *item, int source, uint64_t seed) {
    if (!blank_trinket(item))
        return 0;
    uint32_t effects[32];
    size_t n = 0;
#ifndef DME_TEST
    for (int i = 0; i < n_scripts; i++) {
        Drop d = {(const char *)item + item_id};
        Script *script = scripts + i;
        int event = source == FROM_QUEST ? QUEST_REWARD : source == FROM_INVENTORY ? ACQUIRED : LOOT;
        uint64_t prior = script->seed;
        if (seed)
            script->seed = seed ^ dme_id(script->id);
        int emitted = emit(script, event, generate, &d);
        if (seed)
            script->seed = prior;
        if (emitted && d.n) {
            n = d.n;
            memcpy(effects, d.words, n * sizeof *effects);
            break;
        }
    }
#endif
    if (!n && source == FROM_LOOT) {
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
    Span result;
    memcpy(&result, item + item_buffs, sizeof result);
    size_t bytes = n * sizeof *effects;
    if (!result.start || bytes > result.limit - result.start) {
        /* Same UCRT small allocation heap as the release game. */
        if (result.start && !HeapValidate(GetProcessHeap(), 0, (const void *)result.start))
            return 0;
        void *ids = malloc(bytes);
        if (!ids)
            return 0;
        if (result.start)
            free((void *)result.start);
        result.start = (uintptr_t)ids;
        result.limit = result.start + bytes;
    }
    memcpy((void *)result.start, effects, bytes);
    result.end = result.start + bytes;
    memcpy(item + item_buffs, &result, sizeof result);
    return 1;
}
static int apply_drop(Byte *item, int acquired) {
    return roll_item(item, acquired ? FROM_INVENTORY : FROM_LOOT, 0);
}
static void visit_loot(Byte *raid) {
    int slots;
    if (!region(raid, loot_result + 0x40, 0) || !inventory_slots(raid + raid_pack, &slots))
        return;
    Byte *items = inventory(raid + loot_result, 99);
    if (!items)
        return;
    for (unsigned i = 0; i < 99; i++)
        apply_drop(items + i * item_size, 0);
}
#ifndef DME_TEST
#include "acquire.h"
#endif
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
    if (subscribed(QUEST_REWARD)) {
        Rewards rewards = quest_rewards(raid, *(Byte **)(client + town_owner));
        roll_rewards(rewards, roll_item);
    }
    observe_acquisitions(raid);
    ui_frame(raid);
    battle_frame(raid);
    panel_frame(raid);
#else
    if (rule_count)
        visit_loot(raid);
#endif
}
