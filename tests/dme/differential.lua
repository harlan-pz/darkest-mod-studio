-- Run in mods/RandomTrinkets/dme. First argument is the output of reference07/vectors.c.
local cache,seed={},20261227
DME={}
function DME.require(f)
    if not cache[f] then cache[f]=dofile(f) or true end
    return cache[f]
end
function DME.read(f) local fd=assert(io.open(f,"rb"));local s=fd:read("a");fd:close();return s end
function DME.hash(s)
    local h=0
    for i=1,#s do h=(h*53+s:byte(i))&0xffffffff end
    return h
end
function DME.random(n)
    local sample
    repeat
        seed=seed+0x9e3779b97f4a7c15
        local z=seed
        z=(z~(z>>30))*0xbf58476d1ce4e5b9
        z=(z~(z>>27))*0x94d049bb133111eb
        sample=(z~(z>>31))>>32
    until sample>=(0x100000000%n)
    return sample%n
end
local rules=DME.require("scripts/rules.lua")
local count,events=0,0
local ids={}
for line in io.lines(arg[1]) do
    local id,expected=line:match("^(%S+) (.*)$")
    local p=assert(rules.roll(id))
    local words=rules.encode(p)
    local q=assert(rules.decode(words))
    assert(table.concat(rules.encode(q)," ")==expected,id.." roll "..count)
    assert(q.cap==p.cap and rules.cost(q)<=p.cap)
    if p[3].a.event then events=events+1 end
    ids[id]=true
    count=count+1
end
local n=0
for id in pairs(rules.data.items) do assert(ids[id]);n=n+1 end
assert(not rules.roll("unknown") and not rules.decode({1,2,3,4}))
print("PASS",n,"items",count,"rolls",events,"functional")
-- Mock native events. Only use the production Lua entry and registered callbacks.
local callbacks,actions={},{}
function DME.on(name,fn) assert(not callbacks[name]);callbacks[name]=fn end
function DME.watch() end
function DME.cancel() end
DME.api,DME.ui,DME.acquisitions,DME.quest_rewards=1,{},1,1
for _,method in ipairs({"effect","heal","stress","purge"}) do
    DME[method]=function(...) actions[#actions+1]=table.concat({method,...},":") end
end
dofile("main.lua")
for _,event in ipairs({"loot.generated","trinket.acquired","quest.reward"}) do
    for _,id in ipairs({"focus_ring","unlisted_mod_reward"}) do
        for i=1,30 do
            local p=assert(rules.decode(callbacks[event](id)))
            assert(#p==3 and rules.cost(p)<=p.cap)
        end
    end
end
print("PASS three decoded affixes for loot and acquisitions, including unlisted mod rewards")
local function ring(id,pos,p)
    return {id=id,pos=pos,item=rules.data.items[id],buffs=rules.encode(p),piece=p}
end
local function roll(key,t,v)
    return assert(rules.data.rolls[DME.hash(("RT3_%s_%d_%d"):format(key,t,v))])
end
local a=ring("focus_ring",1,{cap=8,roll("dodge",2,2),roll("low_dmg",4,20),roll("acc",1,1)})
local b=ring("focus_ring",2,{cap=12,roll("acc",3,4),roll("bleed",0,14),roll("ambush",5,10)})
assert(not rules.replace(a,1,b,1)) -- duplicate family
assert(not rules.replace(a,1,b,3))
assert(not rules.replace(a,1,a,1))
local trial=assert(rules.replace(a,2,b,3))
assert(rules.cost(trial)==8 and trial.cap==8 and trial[2]==b.piece[3])
assert(a.piece[2].tier==4 and not rules.replace(a,3,b,1))
function DME.items() return {a} end
local tip=callbacks.tooltip
local lines={a.item.name,"+10精准","+2闪避","+20%伤害","+1精准"}
assert(tip(lines,false)[2]:find("+11精准",1,true))
assert(tip(lines,true)[2]=="+10精准")
a.preview=true
assert(table.concat(tip(lines,false))==table.concat(tip(lines,true)))
a.preview=nil
function DME.items() return {a,a} end
assert(tip(lines,false)[2]:find("+11精准",1,true))
assert(tip(lines,true)[6]=="潜力 7/8")
local function variant(event,cap)
    return ring("focus_ring",3,{cap=cap,roll("spd",5,3),roll("hp",5,20),event})
end
local one=variant(roll("finish",5,4),15)
local two=variant(roll("guarded",5,12),15)
local similar={a.item.name,"原生","+3速度","+20%生命"}
function DME.items() return {a,one,one,two} end
local mixed=table.concat(tip(similar,true)," ")
assert(mixed:find("2 种可能") and mixed:find("坚守") and mixed:find("收割") and mixed:find("T5"))
assert(tip(lines,true)[6]=="潜力 7/8")
local lower=roll("guarded",3,5)
function DME.items() return {variant(lower,13),variant(lower,14)} end
local caps=table.concat(tip(similar,false)," ")
assert(caps:find("13/13") and caps:find("13/14"))
similar[3]="+30速度"
assert(not tip(similar,false))

local frame=callbacks["combat.frame"]
local function tick(stage,actor,hp,names,bleed,blight,round,target,guard)
    local h={id=44,actor=1,hp=hp,guard=0,bleed=bleed or 0,blight=blight or 0,effects={}}
    for i,name in ipairs(names or {}) do h.effects[i]={name=name,index=i,stamp=0} end
    frame{stage=stage,round=round or 1,turn=1,actor=actor,selected=2,order={1,2,3},targets=type(target)=='table' and target or {target or 3},heroes={
        h,{id=55,actor=2,hp=20,guard=guard or 44,effects={},bleed=0,blight=0}
    }}
end
local function guardCase(targets,guard,hp,shouldTrigger)
    callbacks["combat.end"]()
    actions={}
    tick(32,0,20,nil,0,0,1,{},guard)
    tick(33,0,hp,{"rt4_guarded_5"},0,0,1,targets,guard)
    local fired=false
    for _,a in ipairs(actions) do if a=="effect:1:1:-1:0.12" then fired=true end end
    assert(fired==shouldTrigger)
end
guardCase({1},44,15,true)
guardCase({1},0,15,false)
guardCase({1,2},44,15,false)
guardCase({2},44,15,false)
guardCase({1},44,20,false)
guardCase({},44,15,false)
callbacks["combat.end"]()
actions={}
local function expect(key)
    for _,v in ipairs(actions) do if v==key then return end end
    error(key.." missing from "..table.concat(actions,","))
end
function DME.random(n) return 0 end
tick(31,0,20)
tick(33,0,17,{"rt4_grit_5","rt4_guarded_5","rt4_sidestep_5","RT3_clear_5_60"},1,1,1,1)
expect("heal:1:3")
expect("effect:1:2:-1:0.12")
expect("effect:1:3:-1:0.07")
expect("purge:1:bleed")
actions={}
tick(34,0,15,{"rt4_grit_5","RT3_clear_5_60"},2,2)
for _,v in ipairs(actions) do assert(not v:find("heal") and not v:find("purge")) end
callbacks["combat.end"]()
tick(32,2,12)
tick(33,2,14,{"rt4_aid_5","rt4_finish_5"})
expect("heal:1:3")
expect("stress:1:-4")
actions={}
tick(34,2,18,{"rt4_aid_5","rt4_finish_5"})
for _,v in ipairs(actions) do assert(not v:find("heal") and not v:find("stress")) end
print("PASS transfer filters and cost, tooltip merge and ambiguity, six combat effects and quotas")

-- Keep the live Lua callbacks under test, independent of the old C reference.
callbacks["combat.end"]()
actions={}
tick(31,0,31)
tick(33,0,26,{"rt4_grit_3","rt4_grit_5"})
expect("heal:1:3")
for _,v in ipairs(actions) do assert(v~="heal:1:1") end
actions={}
tick(31,0,29)
tick(33,0,24,{"rt4_grit_5"})
for _,v in ipairs(actions) do assert(not v:find("heal")) end
tick(31,0,24,nil,0,0,2)
tick(33,0,19,{"rt4_grit_3"},0,0,2)
expect("heal:1:1")

callbacks["combat.end"]()
actions={}
tick(31,1,8)
tick(33,1,10,{"rt4_aid_5","rt4_finish_5"},0,0,1,99)
for _,v in ipairs(actions) do assert(not v:find("heal") and not v:find("stress")) end
tick(31,2,8)
tick(33,2,10,{"rt4_aid_5"})
expect("heal:1:3")

callbacks["combat.end"]()
actions={}
function DME.random(n) assert(n==100);return 60 end
tick(31,0,20)
tick(33,0,20,{"RT3_clear_5_60"},1,0)
function DME.random() error("failed purge must also spend this round's quota") end
tick(34,0,20,{"RT3_clear_5_60"},1,1)
for _,v in ipairs(actions) do assert(not v:find("purge")) end
print("PASS duplicate tiers, quota reset, self heal, summoned target, failed purge")
