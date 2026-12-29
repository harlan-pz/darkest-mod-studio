local rules=DME.require("scripts/rules.lua")
local function check()
    local plain=assert(rules.find("probe_plain"))
    local unique=assert(rules.find("probe_unique"))
    assert(not rules.find("probe_inactive") and not rules.find("probe_ks"))
    assert(not rules.find("broken") and not rules.find("stale"))
    assert(plain.pool:byte(rules.data.byId.spd.index)==1)
    assert(plain.cap==rules.find("focus_ring").cap)
    assert(rules.accepts(plain,plain) and not rules.accepts(plain,unique))
    assert(rules.accepts(unique,rules.find("focus_ring")))
    assert(not rules.accepts(unique,rules.find("sacred_scroll")))
    assert(not rules.accepts(unique,unique))
    assert(not rules.accepts(rules.find("focus_ring"),unique))
    assert(not rules.accepts(rules.find("ancestors_map"),unique))
    assert(rules.find("focus_ring").custom==nil)
end
if rules.find("probe_plain") then check() end
DME.on("loot.generated",function(id)
    local t=rules.find(id)
    if not t or not t.custom then return false,false end
    for k=1,12 do
        local p=assert(rules.roll(id))
        local q=assert(rules.decode(rules.encode(p)))
        assert(q.cap==p.cap and rules.cost(q)<=q.cap)
    end
    return true,t.name~=id and rules.data.titles[t.name]~=nil
end)
