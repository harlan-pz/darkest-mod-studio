/* Standalone read-only catalogue host. All game data under a disposable game root. */
#include <windows.h>
#include <assert.h>
#include "../../packages/dme/drops.h"
typedef struct {
    char name[128], source[64];
} Mod;
static wchar_t root[MAX_PATH];
static uint64_t rng = 912345;
#define DME_CATALOG
#include "../../packages/dme/runtime.h"
static void bind_inventory(lua_State *L) {}
static void bind_battle(lua_State *L) {}
static void bind_graphics(lua_State *L) {}
static int named, found;
static void check_roll(Script *m, void *ctx) {
    lua_State *L = m->L;
    lua_pushstring(L, (const char *)ctx);
    lua_call(L, 1, 2);
    int ok = lua_toboolean(L, -2);
    if (!ok)
        printf("not included: %s\n", (char *)ctx);
    else
        found++;
    if (lua_toboolean(L, -1))
        named++;
    else
        printf("no localized name: %s\n", (char *)ctx);
}
int main(void) {
    static Mod list[1024];
    assert(GetCurrentDirectoryW(MAX_PATH, root));
    FILE *input = fopen("mounts.txt", "rb");
    assert(input);
    int n = 0;
    char buf[256];
    while (fgets(buf, sizeof buf, input)) {
        buf[strcspn(buf, "\r\n")] = 0;
        assert(n < 1024 && strlen(buf + 1) < 128);
        strcpy_s(list[n].source, 64, buf[0] == 's' ? "Steam" : "mod_local_source");
        strcpy_s(list[n++].name, 128, buf + 1);
    }
    fclose(input);
    cat_discover(list, n);
    assert(mount_script(L"module", "Random Trinkets"));
    input = fopen("expected.txt", "rb");
    assert(input);
    int total = 0;
    while (fgets(buf, sizeof buf, input)) {
        buf[strcspn(buf, "\r\n")] = 0;
        assert(emit(scripts, LOOT, check_roll, buf));
        total++;
    }
    fclose(input);
    printf("PASS catalogue: %d roots; %d/%d rolls; %d localized; %zu Lua bytes\n", mount_count, found,
           total, named, scripts[0].bytes);
    assert(total && found == total);
    unmount();
}
