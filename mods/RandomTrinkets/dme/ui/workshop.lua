local rules=DME.require("scripts/rules.lua")
local view=DME.require("ui/view.lua")
local u=DME.ui
local state
local function close()
    DME.cancel()
    state={open=false,page=0,choose=1,items={}}
end
close()
DME.on("panel.close",close)
local function refresh(s)
    s.choices={}
    local base=s[1]
    for _,v in ipairs(s.items) do
        if s.choose==1 or (v~=base and rules.accepts(base.item,v.item)) then
            s.choices[#s.choices+1]=v
        end
    end
    s.last=math.max(0,(#s.choices-1)//10)
    s.page=math.max(0,math.min(s.page,s.last))
end
local function load(s,keep)
    s.items={}
    for _,v in ipairs(DME.items()) do
        v.piece=rules.decode(v.buffs)
        v.item=v.piece and rules.find(v.id,true)
        if v.piece and v.item then
            s.items[#s.items+1]=v
            if keep==v.pos then s[1],s.choose=v,2 end
        end
    end
    refresh(s)
end
local function preview(s)
    if s[1] and s[2] and s[1].slot and s[2].slot then
        return rules.replace(s[1],s[1].slot,s[2],s[2].slot)
    end
end
local function restart(ok,ms)
    local keep=ok and state[1].pos
    close()
    state.open=true
    state.success=ok
    state.fire=ok and ms
    load(state,keep)
end
local function input(e,s)
    local id=e.click
    if s.confirm then
        if e.escape or id==8 then
            s.confirm=false
            DME.cancel()
        elseif id==9 then
            restart(preview(s)~=nil and DME.commit(),e.ms)
        end
        return
    end
    if id==1 or e.escape then close();return end
    if not s.open then
        if id==2 then s.open=true;load(s) end
        return
    end
    if id==5 or id==6 or e.wheel~=0 then
        s.page=s.page+((id==5 or e.wheel>0) and -1 or 1)
        refresh(s)
    elseif id==7 then
        local p=preview(s)
        if p then
            if DME.prepare(s[1],s[2],rules.encode(p)) then s.confirm=true
            else restart(false,e.ms) end
        end
    elseif id>=3 then
        s.success,s.fire=nil,nil
        if id==3 or (id==4 and s[1]) then
            s.choose,s.page=id-2,0
            refresh(s)
        elseif id>=10 and id<=15 then
            local side=s[(id-10)//3+1]
            if side then side.slot=(id-10)%3+1 end
        elseif id>=20 and id<30 then
            local pick=s.choices[s.page*10+id-19]
            if not pick then return end
            pick.slot=nil
            if s.choose==1 then
                s[1],s[2],s.choose,s.page=pick,nil,2,0
                refresh(s)
            else s[2]=pick end
        end
    end
end
DME.on("trinket_inventory",function(e)
    input(e,state)
    u.capture(state.open,state.confirm)
    view(e,state,preview(state))
end)
