/* MSVC x64. Test only synthetic objects owned by this process. */
#define DME_TEST
#include "../../packages/dme/steam.c"
#include <assert.h>
#include <stdio.h>

static void init_item(Byte *p, const char *type, const char *name, int amount) {
    memcpy(p,&amount,sizeof amount);
    strcpy_s((char*)p+4,64,type);
    strcpy_s((char*)p+item_id,64,name);
}
static Span effects(Byte *p) {
    Span s;
    memcpy(&s,p+item_buffs,sizeof s);
    return s;
}
static void set_inventory(Byte *system,Byte *items,unsigned n) {
    Span s={(uintptr_t)items,(uintptr_t)(items+n*item_size),(uintptr_t)(items+n*item_size)};
    memcpy(system+system_items,&s,sizeof s);
}
static void test_pool(const wchar_t *path) {
    assert(!load_rule(path,"Unrelated",&rules[0]));
    assert(load_rule(path,"Random Trinkets",&rules[0]));
    assert(rules[0].count==3);
    int seen[3][5]={0};
    for (int i=0;i<10000;i++) {
        uint32_t buff[MAX_GROUPS],stats[3];
        assert(roll_drop(&rules[0],&rng,buff));
        for (int j=0;j<3;j++) {
            Group *group=&rules[0].groups[j];
            assert(group->count==5);
            int k=0;
            while(k<5 && group->options[k].effect!=buff[j]) k++;
            assert(k<5);
            stats[j]=group->options[k].stat;
            for (int m=0;m<j;m++) assert(stats[m]!=stats[j]);
            seen[j][k]++;
        }
    }
    for(int j=0;j<3;j++) for(int k=0;k<5;k++) assert(seen[j][k]);
    char invalid[]="bad:ID,";
    Group g={0};
    assert(!parse_group(invalid,&g));
    Rule impossible={0};
    impossible.count=2;
    char a[]="hp:HP1",b[]="hp:HP2";
    assert(parse_group(a,&impossible.groups[0]) && parse_group(b,&impossible.groups[1]));
    uint32_t out[MAX_GROUPS];
    assert(!roll_drop(&impossible,&rng,out));
}
int wmain(int argc, wchar_t **argv) {
    wchar_t ini[MAX_PATH];
    DWORD n=GetFullPathNameW(argc>1?argv[1]:L"tests/dme/test_v1.ini",MAX_PATH,ini,NULL);
    assert(n && n<MAX_PATH);
    rng=17;
    test_pool(ini);
    Byte raid[loot_result+0x40]={0};
    Byte pack[16][item_size]={0}, loot[99][item_size]={0};
    init_item(loot[0],"trinket","focus_ring",1);
    init_item(loot[1],"trinket","focus_ring",1);
    init_item(loot[2],"trinket","speed_stone",1);
    init_item(loot[3],"trinket","speed_stone",2);
    init_item(loot[4],"provision","food",1);
    init_item(loot[5],"trinket","already_rolled",1);
    init_item(pack[0],"trinket","untouched",1);
    uint32_t prior=123;
    Span existing={(uintptr_t)&prior,(uintptr_t)(&prior+1),(uintptr_t)(&prior+1)};
    memcpy(loot[5]+item_buffs,&existing,sizeof existing);
    set_inventory(raid+raid_pack,pack[0],16);
    set_inventory(raid+loot_result,loot[0],98);
    visit_loot(raid);
    assert(!effects(loot[0]).start);
    set_inventory(raid+loot_result,loot[0],99);
    visit_loot(raid);
    assert(!effects(loot[0]).start);
    rule_count=1;
    visit_loot(raid);
    assert(effects(loot[0]).start!=effects(loot[1]).start);
    uint64_t state=rng;
    visit_loot(raid);
    assert(state==rng);
    for(int i=0;i<3;i++) {
        Span s=effects(loot[i]);
        assert(s.start && s.end==s.limit && s.end-s.start==12);
        free((void*)s.start);
    }
    assert(!effects(loot[3]).start && !effects(loot[4]).start && !effects(pack[0]).start);
    assert(effects(loot[5]).start==(uintptr_t)&prior && prior==123);
    puts("PASS 10000 rolls, independent effects, native item guards, pack and reload");
    return 0;
}
