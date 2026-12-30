-- Policy for third-party items. The host supplies only active definitions.
local data=DME.require("scripts/data.lua")
local M={}
local metadata,stats={},{}
local classes,gates,abilities={},{},{}
local function clean(s)
    if type(s)~="string" then return end
    s=s:gsub("<c>......",""):gsub("</c>",""):gsub("{colou?r_[^}]*}","")
       :gsub("%%%%","%%"):gsub("^%s+",""):gsub("%s+$","")
    if #s>0 and #s<=220 then return s end
end
local function alias(id,s)
    if not s or s=="" then return end
    local a=data.titles[s] or {}
    for _,other in ipairs(a) do if other==id then return end end
    a[#a+1]=id
    data.titles[s]=a
end
if DME.trinkets then
    local ids,labels={}
    for id in pairs(data.items) do ids[#ids+1]=id end
    metadata,stats,labels=DME.trinkets(ids)
    for id,names in pairs(labels or {}) do
        alias(id,clean(names.english))
        alias(id,clean(names.schinese))
    end
    for id,h in DME.read("classes.tsv"):gmatch("([^\t\r\n]+)\t([^\r\n]+)") do classes[id]=h end
    for kind,key,value in DME.read("gates.tsv"):gmatch("(%w+)\t([^\t]+)\t([^\r\n]+)") do
        if kind=="gate" then gates[key]=value
        else
            abilities[key]={}
            for tag in value:gmatch("[%w_]+") do abilities[key][tag]=true end
        end
    end
    for id,d in pairs(metadata) do
        if d.rarity~="kickstarter" then
            alias(id,clean(d.schinese))
            alias(id,clean(d.english))
            alias(id,id)
            alias(id,"str_inventory_title_trinket"..id)
            alias(id,"[str_inventory_title_trinket"..id.."]")
            if data.items[id] then
                data.items[id].name=clean(d.schinese) or data.items[id].name
            end
        end
    end
end
-- Use the same potential and grade distributions as the compiled templates.
local profiles={
    very_common="accuracy_stone",common="agile_talon",uncommon="book_of_holiness",
    rare="sun_ring",very_rare="focus_ring",comet="sb_set_1",crimson_court="sb_set_1",
    ancestral="ancestors_coat",ancestral_shambler="ancestors_coat",trophy="ancestors_coat",
    collector="crow_wingfeather",madman="crow_wingfeather",crow="crow_wingfeather"
}
local native={
    attack_rating="acc",crit_chance="crit",damage_low="dmg",damage_high="dmg",speed_rating="spd",
    defense_rating="dodge",max_hp="hp",protection_rating="prot",crit_received_chance="anti_crit",
    hp_heal_percent="heal",hp_heal_received_percent="recv",stress_dmg_received_percent="stress",
    stress_heal_percent="soothe",stress_heal_received_percent="relief",resolve_check_percent="virtue",
    stun_chance="stun",poison_chance="blight",bleed_chance="bleed",debuff_chance="debuff",
    move_chance="move",scouting_chance="scout",food_consumption_percent="food",
    monsters_surprise_chance="ambush",party_surprise_chance="alert"
}
local resist={stun="r_stun",move="r_move",debuff="r_debuff",bleed="r_bleed",
              poison="r_blight",disease="r_disease",death_blow="death",trap="trap"}
local themes={
    {{"acc","crit","dmg","spd"},{"acc","crit","dmg","spd","open_dmg","open_acc","open_spd","finish"}},
    {{"hp","prot","dodge","recv"},{"hp","prot","dodge","recv","grit","sidestep"}},
    {{"heal","soothe","relief"},{"heal","soothe","stress","aid"}},
    {{"blight","bleed","stun","move","debuff"},{"acc","spd","clear","debuff"}},
    {{"scout","trap","ambush","alert"},{"scout","trap","ambush","alert"}}
}
local function infer(d,heroes)
    local basis,related={},{}
    if type(d.buffs)=="table" then
        for _,bid in ipairs(d.buffs) do
            local stat=stats[bid]
            if stat then
                local key
                if stat.stat_type=="resistance" then key=resist[stat.stat_sub_type]
                else key=native[stat.stat_type] or native[stat.stat_sub_type] end
                if key then basis[key]=true end
            end
        end
    end
    for _,pair in ipairs(themes) do
        for _,key in ipairs(pair[1]) do
            if basis[key] then
                for _,k in ipairs(pair[2]) do related[k]=true end
                break
            end
        end
    end
    local function eligible(k)
        local gate=gates[k]
        if not gate or not next(heroes) then return true end
        for h in pairs(heroes) do
            local tags=abilities[h]
            if tags and tags[gate] then return true end
            if not tags and (not (gate=="guard" or gate=="ally") or gate=="ally" and basis.heal) then return true end
        end
        return false
    end
    local source=data.items.accuracy_stone.pool
    local pool={}
    for i,a in ipairs(data.affixes) do
        local k=a.id
        local p=source:byte(i)
        if p>0 and p<4 then p=basis[k] and 1 or related[k] and 2 or 3 end
        if p>=4 then p=related[k] and 5 or 4 end
        if not eligible(k) then p=0 end
        pool[i]=string.char(p)
    end
    return table.concat(pool)
end
function M.find(id, observed)
    if data.items[id] then return data.items[id] end
    local d=metadata[id]
    -- A native single trinket can come from a script without a catalog entry.
    -- Use a neutral pool for such items. Never synthesize definitions from search text.
    if not d or d.rarity=="kickstarter" then
        if not observed or type(id)~="string" or #id<1 or #id>63 then return end
        d=d or {}
        alias(id,id)
        alias(id,"str_inventory_title_trinket"..id)
        alias(id,"[str_inventory_title_trinket"..id.."]")
    end
    local hero={}
    if type(d.hero_class_requirements)=="table" then
        for _,h in ipairs(d.hero_class_requirements) do if type(h)=="string" and h~="" then hero[h]=true end end
    end
    local set=type(d.set_id)=="string" and d.set_id~=""
    local ref=data.items[profiles[d.rarity] or (set and "sb_set_1" or "book_of_holiness")]
    local t={id=id,custom=true,name=clean(d.schinese) or clean(d.english) or id,
        cap=ref.cap,grades=ref.grades,pool=infer(d,hero),heroes=hero,
        protected=tonumber(d.limit)==1 or set}
    data.items[id]=t
    return t
end
function M.accepts(base,src)
    if not base or not src then return false end
    if not base.custom then return not src.custom and base.donors:byte(src.index)==1 end
    if not base.protected then return base.id==src.id end
    if src.custom or data.items.ancestors_map.donors:byte(src.index)~=1 then return false end
    local need=classes[src.id]
    return not need or not next(base.heroes) or base.heroes[need]==true
end
M.clean=clean
return M
