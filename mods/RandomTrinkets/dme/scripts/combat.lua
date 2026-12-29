local data=DME.require("scripts/data.lua")
DME.watch("rt4_")
DME.watch("RT3_clear_")
local battle={}
DME.on("combat.end",function() battle={} end)
local function carriers(hero,i,round,spent)
    local pulses,groups,cleanser={},{},nil
    for _,e in ipairs(hero.effects) do
        local key,t=e.name:match("^rt4_(%w+)_([345])$")
        local clear=tonumber(e.name:match("^RT3_clear_([345])_"))
        if clear and (not cleanser or clear>cleanser.tier) then
            e.tier=clear
            cleanser=e
        end
        if key and data.config.events[key] then
            e.tier=tonumber(t)
            local group=groups[key] or {}
            group[#group+1]=e
            groups[key]=group
            if e.stamp==round then spent[key]=true end
            if e.stamp==0 then
                e.stamp=-round
                DME.effect(i,e.index,e.stamp)
                if not pulses[key] or e.tier>=pulses[key].tier then pulses[key]=e end
            end
        end
    end
    if cleanser and cleanser.stamp~=round then pulses.clear=pulses.clear or cleanser end
    return pulses,groups
end
local function apply(c,i,h)
    local spent=battle.quota[h.id] or {}
    battle.quota[h.id]=spent
    local pulse,groups=carriers(h,i,c.round,spent)
    local old=battle.prior[h.id]
    if not old then return end
    local function value(key)
        return data.byId[key].choices[pulse[key].tier][1].value
    end
    local function spend(key)
        DME.effect(i,pulse[key].index,c.round)
        spent[key]=true
        return value(key)
    end
    local function refresh(key)
        for _,e in ipairs(groups[key]) do
            DME.effect(i,e.index,e.stamp,e==pulse[key] and value(key)*0.01 or 0)
        end
    end
    local hit=c.actor==0 and old.hp>h.hp
    if pulse.grit and hit and not spent.grit then DME.heal(i,spend("grit")) end
    if pulse.aid and not battle.aid and c.actor>0 and c.actor~=i and old.hp>=0 and h.hp>old.hp then
        DME.heal(i,value("aid"))
        battle.aid=true
    end
    if pulse.sidestep and c.actor==0 then refresh("sidestep") end
    if pulse.clear and not spent.clear then
        local kind=h.bleed>old.bleed and "bleed" or h.blight>old.blight and "blight"
        if kind and DME.random(100)<spend("clear") then DME.purge(i,kind) end
    end
    -- Target selection can be absent on the first enemy action. Use the
    -- resolved targets and live guard links, including direct hits on the tank.
    if pulse.guarded and hit and #c.targets==1 and c.targets[1]==h.actor then
        for j,ally in ipairs(c.heroes) do
            if j~=i and ally.guard==h.id then
                refresh("guarded")
                break
            end
        end
    end
    if pulse.finish and not spent.finish and battle.target then DME.stress(i,spend("finish")) end
end
DME.on("combat.frame",function(c)
    local b=battle
    if c.round~=b.round then b.quota={} end
    b.prior=b.prior or {}
    if not b.original and #c.order>#c.heroes then
        local friendly,original={},{}
        for _,h in ipairs(c.heroes) do friendly[h.actor]=true end
        for _,id in ipairs(c.order) do if id~=0 and not friendly[id] then original[id]=true end end
        if next(original) then b.original=original end
    end
    local new=c.round~=b.round or c.turn~=b.turn or (c.stage==33 and b.stage~=33)
    if new then b.aid=false end
    if c.stage<=32 then
        b.target=false
    elseif c.stage<=35 and b.original then
        for _,id in ipairs(c.targets) do if b.original[id] then b.target=true end end
    end
    for i,h in ipairs(c.heroes) do apply(c,i,h) end
    if c.stage<=32 or new or not b.stage or c.stage>35 then
        b.prior={}
        for _,h in ipairs(c.heroes) do b.prior[h.id]=h end
    end
    b.turn,b.stage,b.round=c.turn,c.stage,c.round
end)
