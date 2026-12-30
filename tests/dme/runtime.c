/* MSVC x64. This host mounts real Lua scripts without opening the game. */
#include <windows.h>
#include <assert.h>
#include <stdio.h>
#include "../../packages/dme/drops.h"
static wchar_t root[MAX_PATH];
static uint64_t rng=912345;
#include "../../packages/dme/runtime.h"
static void bind_inventory(lua_State *L){}
static void bind_battle(lua_State *L){}
static void bind_graphics(lua_State *L){}
static void inspect(Script *m,void *ctx){
    lua_State *L=m->L;
    lua_pushstring(L,"test");
    lua_call(L,1,1);
    *(int*)ctx=(int)luaL_checkinteger(L,-1);
}
static void init_mod(const char *id,const char *permissions,const char *code){
    FILE *f=fopen("manifest.json","wb");assert(f);
    fprintf(f,"{\"api\":\"1\",\"id\":\"%s\",\"title\":\"Sample\",\"entry\":\"main.lua\",\"version\":\"1\",\"permissions\":\"%s\"}",id,permissions);
    fclose(f);
    f=fopen("main.lua","wb");assert(f);fputs(code,f);fclose(f);
}
int main(void){
    /* Create a fresh fixture directory before writing test files. */
    wchar_t tmp[MAX_PATH];
    assert(GetTempPathW(MAX_PATH,tmp));
    swprintf_s(root,MAX_PATH,L"%lsdme-host-%u-%llu",tmp,GetCurrentProcessId(),GetTickCount64());
    assert(CreateDirectoryW(root,NULL)&&SetCurrentDirectoryW(root));
    assert(!mount_script(root,"Sample"));
    init_mod("sample","loot","assert(not io and not os and not debug and not package and not load and not dofile)\n"
      "counter=10;DME.on('loot.generated',function(id) counter=counter+1;return counter end)");
    assert(!mount_script(root,"Disabled"));
    assert(mount_script(root,"Sample")&&mount_script(root,"Sample")&&n_scripts==1);
    init_mod("second","loot","assert(counter==nil);DME.on('loot.generated',function() return 100 end)");
    assert(mount_script(root,"Sample")&&n_scripts==2);
    int result=0;
    assert(emit(&scripts[0],LOOT,inspect,&result)&&result==11);
    assert(emit(&scripts[1],LOOT,inspect,&result)&&result==100);
    init_mod("invalid","ui","DME.on('loot.generated',function() end)");
    assert(!mount_script(root,"Sample"));
    init_mod("invalid","ui","DME.read('../not_allowed')");
    assert(!mount_script(root,"Sample"));
    init_mod("invalid","ui","local x=string.rep('A',24*1024*1024)");
    assert(!mount_script(root,"Sample"));
    init_mod("limit","loot","DME.on('loot.generated',function() while true do end end)");
    assert(mount_script(root,"Sample")&&!emit(&scripts[2],LOOT,inspect,&result)&&scripts[2].dead);
    assert(emit(&scripts[0],LOOT,inspect,&result)&&result==12);
    unmount();
    assert(n_scripts==0);
    const char *acquired="assert(DME.acquisitions==1);DME.on('trinket.acquired',function(id) return 73 end)";
    init_mod("denied","loot",acquired);
    assert(!mount_script(root,"Sample"));
    init_mod("denied","inventory.write",acquired);
    assert(!mount_script(root,"Sample"));
    init_mod("optin","inventory.write loot",acquired);
    assert(mount_script(root,"Sample"));
    assert(!subscribed(LOOT) && emit(&scripts[0],ACQUIRED,inspect,&result) && result==73);
    unmount();
    DeleteFileW(L"main.lua");DeleteFileW(L"manifest.json");DeleteFileW(L"dme.log");
    assert(SetCurrentDirectoryW(tmp)&&RemoveDirectoryW(root));
    puts("PASS manifest, registration, isolation, unavailable libraries, paths, memory, timeout, unload");
    return 0;
}
