/* MSVC x64. Test only synthetic objects owned by this process. */
#define DME_TEST
#include "../../packages/dme/steam.c"
enum { storage_slots = 9999 };
#include "../../packages/dme/acquire.h"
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
static uint32_t assigned[12][4];
static int grant(Byte *p, int acquired) {
    static int count;
    assert(acquired && blank_trinket(p) && count < 12);
    uint32_t *ids = assigned[count++];
    Span s = {(uintptr_t)ids, (uintptr_t)(ids + 4), (uintptr_t)(ids + 4)};
    memcpy(p + item_buffs, &s, sizeof s);
    return 1;
}
static void acquisitions(void) {
    Byte cells[12][item_size]={0}, hero[item_size]={0};
    init_item(cells[0],"trinket","ring",1);
    init_item(cells[1],"trinket","old",1);
    init_item(cells[2],"trinket","modded",1);
    uint32_t other=94;
    Span prior={(uintptr_t)&other,(uintptr_t)(&other+1),(uintptr_t)(&other+1)};
    memcpy(cells[2]+item_buffs,&prior,sizeof prior);
    for (int step=0;step<9;step++) {
        if(step==1) { memcpy(cells[5],cells[1],item_size); memset(cells[1],0,item_size); }
        if(step==2) { memcpy(hero,cells[5],item_size); memset(cells[5],0,item_size); }
        if(step==3) { memcpy(cells[5],hero,item_size); memset(hero,0,item_size); }
        if(step==4) {
            Blank bag[2]={{"ring",0},{"other",1}};
            reserve_bag(&town_stock,bag,2);
            init_item(cells[1],"trinket","ring",1);
            init_item(cells[3],"trinket","third_party",1);
            init_item(cells[4],"trinket","ring",1);
            init_item(cells[6],"trinket","other",1);
        }
        if(step==5) {
            assert(effects(cells[1]).start && effects(cells[3]).start);
            assert(!effects(cells[0]).start && !effects(cells[4]).start && !effects(cells[6]).start);
        }
        if(step==6) memset(cells[0],0,item_size);
        if(step==7) init_item(cells[0],"trinket","ring",1);
        if(step==8) town_stock.ready=0;
        sample.n=0;
        collect_blank(&sample,cells[0],12,0);
        collect_blank(&sample,hero,1,1);
        int n=reconcile(&town_stock,&sample,cells[0],grant);
        assert(n==(step==4?2:step==7?1:0));
        assert(effects(cells[2]).start==(uintptr_t)&other && other==94);
    }
    assert(!effects(cells[5]).start && effects(cells[0]).start);
    puts("PASS inventory baseline, sort, equip, raid carry, duplicates, mod rewards, sale, reload");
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
static int previews;
static uint64_t seeds[4];
static int preview(Byte *p, int source, uint64_t seed) {
    assert(source == FROM_QUEST && previews < 4 && seed);
    seeds[previews++] = seed;
    return grant(p, 1);
}
static void reward_test(void) {
    Byte town[town_quests+sizeof(Span)]={0}, raid[raid_quest+8]={0}, quest[quest_size]={0};
    Byte slots[3][item_size]={0}, pack[item_size]={0};
    client = (Byte *)GetModuleHandleW(NULL);
    Byte *sys = quest + completion_items;
    *(const Byte **)sys = client + storage_vtable;
    set_inventory(sys, slots[0], 3);
    init_item(slots[0],"gold","",5000);
    for(int i=1;i<3;i++) init_item(slots[i],"trinket","focus_ring",1);
    Span list = {(uintptr_t)quest,(uintptr_t)(quest+quest_size),(uintptr_t)(quest+quest_size)};
    memcpy(town+town_quests,&list,sizeof list);
    roll_rewards(quest_rewards(NULL,town),preview);
    assert(!previews); /* correct layout, wrong inventory type */
    *(uint32_t *)(sys+inventory_config) = dme_id("quest_rewards");
    roll_rewards(quest_rewards(NULL,town),preview);
    assert(previews==2 && seeds[0]!=seeds[1]);
    set_inventory(raid+raid_pack,pack,1);
    *(Byte**)(raid+raid_quest)=quest;
    roll_rewards(quest_rewards(raid,town),preview);
    assert(previews==2);
    for(int i=1;i<3;i++) memset(slots[i]+item_buffs,0,sizeof(Span));
    roll_rewards(quest_rewards(NULL,town),preview);
    assert(previews==4 && seeds[0]==seeds[2] && seeds[1]==seeds[3]);
    assert(quest_rewards(raid,NULL).rows[0].items==slots[0]);
    list.end--;
    memcpy(town+town_quests,&list,sizeof list);
    assert(!quest_rewards(NULL,town).n);
    puts("PASS quest previews, reload, duplicates, invalid board, paid rewards never reroll");
}
int wmain(int argc, wchar_t **argv) {
    wchar_t ini[MAX_PATH];
    DWORD n=GetFullPathNameW(argc>1?argv[1]:L"tests/dme/test_v1.ini",MAX_PATH,ini,NULL);
    assert(n && n<MAX_PATH);
    acquisitions();
    reward_test();
    rng=17;
    test_pool(ini);
    Byte raid[loot_result+0x40]={0};
    Byte pack[16][item_size]={0}, loot[99][item_size]={0};
    init_item(loot[0],"trinket","focus_ring",1);
    uint32_t *reused=malloc(12);
    Span cleared={(uintptr_t)reused,(uintptr_t)reused,(uintptr_t)(reused+3)};
    memcpy(loot[0]+item_buffs,&cleared,sizeof cleared);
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
    assert(effects(loot[0]).start==effects(loot[0]).end);
    set_inventory(raid+loot_result,loot[0],99);
    visit_loot(raid);
    assert(effects(loot[0]).start==effects(loot[0]).end);
    rule_count=1;
    visit_loot(raid);
    assert(effects(loot[0]).start!=effects(loot[1]).start);
    assert(effects(loot[0]).start==(uintptr_t)reused);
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
