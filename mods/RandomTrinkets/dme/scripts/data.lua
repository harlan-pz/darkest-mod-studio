-- Read the original little-endian table. Game saves only contain the RT3 hashes.
local cfg = DME.require("config/settings.lua")
local data = {affixes={}, items={}, titles={}, byId={}, rolls={}, caps={}, byCap={}, config=cfg}
local blob, cursor = DME.read("affixes.bin"), 1
local function read(fmt)
    local x
    x, cursor = string.unpack("<"..fmt, blob, cursor)
    return x
end
local function str(n) return read("c"..n):match("^[^%z]+") end
local function weights()
    local v = {}
    for t=0,5 do v[t] = read("B") end
    return v
end
local hints = {}
for id, hint in DME.read("conditions.tsv"):gmatch("([%w_]+)\t([^\r\n]+)") do hints[id]=hint end
assert(read("c8")=="DMELOOT4")
local na, ni = read("I2"), read("I2")
assert(na>0 and na<=96 and ni>0 and ni<=512)
for cap=6,15 do
    local h=read("I4")
    data.caps[cap], data.byCap[h] = h, cap
end
for i=1,na do
    local a = {index=i, id=str(24), name=str(48), family=read("B")+1, weight=read("B"),
               percent=read("B")==1, pair=read("B")==1, choices={}}
    a.hint, a.event = hints[a.id] or "", cfg.events[a.id]
    data.affixes[i],data.byId[a.id]=a,a
    for tier=0,5 do
        local lo,hi=read("b"),read("b")
        local choices={}
        a.choices[tier]=choices
        if lo~=0 or hi~=0 then
            assert(lo*hi>0 and lo<=hi)
            for v=lo,hi do
                local key=("RT3_%s_%d_%d"):format(a.id,tier,math.abs(v))
                local r={a=a,tier=tier,value=v,lo=DME.hash(key),hi=a.pair and DME.hash(key.."_H")}
                assert(not data.rolls[r.lo])
                choices[#choices+1], data.rolls[r.lo]=r,r
            end
        end
    end
    a.grades=weights()
end
for i=1,ni do
    local t={index=i,id=str(64),name=str(112),cap={}}
    local sum=0
    for k=6,15 do t.cap[k]=read("I2"); sum=sum+t.cap[k] end
    assert(sum==1000)
    t.grades=weights()
    t.pool, t.donors=read("c"..na),read("c"..ni)
    data.items[t.id]=t
    local group=data.titles[t.name] or {}
    group[#group+1]=t.id
    data.titles[t.name]=group
end
assert(cursor==#blob+1)
return data
