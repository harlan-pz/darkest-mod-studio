local rules=DME.require("scripts/rules.lua")
local S=DME.require("ui/skin.lua")
local gold,light,paper,muted,red=S.gold,S.light,S.paper,S.muted,S.red
local colors=rules.data.config.colours
local u=DME.ui
local text,box,gem=u.text,u.box,u.diamond
local fmt={finish="压力%+d",aid="治疗+%d",grit="回复+%d",sidestep="闪避+%d",guarded="防御+%d%%",clear="清除%d%%"}
local function label(r,x,y,w,size)
    local f=fmt[r.a.id] or (r.a.percent and "%+d%%" or "%+d")
    text(x,y,size,w,colors[r.tier],r.a.name.."  "..f:format(r.value))
end
local function cap(p) return ("潜力 %d / %d"):format(rules.cost(p),p.cap) end
local function card(e,s,k)
    local v=s[k]
    local y=155+(k-1)*149
    local chosen=s.choose==k
    if k==1 or s[1] then u.hit(k+2,91,y,186,135) end
    S.recess(91,y,186,135,chosen,e.hover==k+2,true)
    text(184,y+21,18,164,k==1 and gold or red,k==1 and "保留基底" or "消耗材料")
    if not v then
        gem(184,y+65,29,S.brass)
        gem(184,y+65,27,0x100a05)
        text(184,y+65,33,40,chosen and light or S.brass,"+")
        text(184,y+111,18,160,muted,k==1 and "点击右侧饰品" or "炼成后整件消耗")
    else
        u.icon(v.id,126,y+71,55,75)
        text(208,y+51,20,120,light,v.item.name)
        text(208,y+76,17,119,muted,"#"..v.pos)
        text(208,y+98,17,118,paper,cap(v.piece))
        local used=rules.cost(v.piece)
        for i=1,v.piece.cap do
            local x=184+10*i-5*(v.piece.cap+1)
            gem(x,y+118,4,i<=used and gold or 0x553d24)
            if i>used then gem(x,y+118,2,0x0b0704) end
        end
    end
    for i=1,3 do
        local row,id=y+46*(i-1),9+(k-1)*3+i
        S.band(row,v and v.slot==i,v and e.hover==id,v)
        if v then
            u.hit(id,285,row,281,42)
            local r=v.piece[i]
            label(r,416,row+21,201,20)
            text(540,row+21,17,40,colors[r.tier],"T"..r.tier)
        else box(390,row+21,70,1,0x35261b) end
    end
end
local function shelf(e,s)
    local n=#s.choices
    local donor=s.choose==2
    local title=(donor and "可用材料  " or "选择基底  ")..n
    if s.last>0 then
        S.pager(e,5,632,-1,s.page>0)
        S.pager(e,6,975,1,s.page<s.last)
        text(757,233,18,194,paper,title)
        text(901,233,17,82,gold,("%d / %d"):format(s.page+1,s.last+1))
    else
        S.linework(631,233,83)
        S.linework(896,233,83)
        text(805,233,18,174,paper,title)
    end
    local over
    for j=0,9 do
        local x,y=615+j%5*78,254+j//5*96
        local v=s.choices[s.page*10+j+1]
        local chosen=v and (v==s[1] or v==s[2])
        S.recess(x,y,73,91,chosen,e.hover==20+j,v)
        if v then
            u.hit(20+j,x,y,73,91)
            if e.hover==20+j then over=v end
            u.icon(v.id,x+36,y+36,58,66)
            text(x+36,y+77,17,69,chosen and light or paper,"#"..v.pos)
        end
    end
    S.linework(629,455,349)
    local a,b=s[1],s[2]
    local side=e.hover>=10 and e.hover<=15 and s[(e.hover-10)//3+1]
    if side then
        local r=side.piece[(e.hover-10)%3+1]
        label(r,805,477,364,20)
        text(805,505,17,364,gold,("T%d   消耗 %d 点潜力"):format(r.tier,r.tier))
        local hint=r.a.hint
        for i=0,2 do
            if hint=="" then break end
            local last=utf8.offset(hint,22) or #hint+1
            text(805,530+i*20,17,370,paper,hint:sub(1,last-1))
            hint=hint:sub(last)
        end
    elseif over then
        text(805,477,19,376,light,over.item.name.."   "..cap(over.piece))
        for i,r in ipairs(over.piece) do label(r,805,477+i*29,352,18) end
    elseif b and a.slot and b.slot then
        text(805,480,19,378,gold,"覆盖第 "..a.slot.." 条词条")
        label(a.piece[a.slot],704,520,170,18)
        S.arrow(804,520,1)
        label(b.piece[b.slot],903,520,172,18)
        text(805,559,17,378,red,"炼成将消耗  #"..b.pos.."  "..b.item.name)
    else
        local head,detail
        if b then
            head,detail="选择词条","左上选要覆盖的词条，左下选移入的词条"
        elseif n==0 then
            head=donor and "暂无合适的材料" or "暂无可用饰品"
            detail=donor and "请更换基底或补充符合条件的材料" or "请将带三条词条的饰品卸下放入饰品箱"
        else
            head=donor and "选择材料" or "选择基底"
            detail=donor and "点选上方饰品，提取其中一条词条" or "点选上方饰品，作为保留的基底"
        end
        text(805,489,20,378,gold,head)
        text(805,523,17,385,paper,detail)
        text(805,556,17,385,muted,"点击左侧饰品可更换，悬停词条查看条件")
    end
end
local function confirm(e,a,b,trial)
    u.tint(0,0,1280,720,0,191)
    box(353,203,574,308,0x050302)
    u.frame(353,203,574,308,0x644420)
    u.wash(389,216,502,46,0x69230b,66)
    S.linework(400,242,144)
    S.linework(736,242,144)
    S.border(360,210,560,294,S.brass)
    text(640,242,27,520,light,"确认炼成")
    text(640,284,21,516,red,"将永久消耗  #"..b.pos.."  "..b.item.name)
    text(640,319,20,516,paper,("覆盖  #%d  %s  的第 %d 条词条"):format(a.pos,a.item.name,a.slot))
    label(a.piece[a.slot],501,356,224,20)
    S.arrow(640,356,1)
    label(b.piece[b.slot],779,356,224,20)
    text(501,394,18,220,paper,cap(a.piece))
    text(779,394,18,220,gold,cap(trial))
    S.button(e,8,430,423,158,52,"取消",true)
    S.button(e,9,615,422,248,56,"消耗并炼成",true)
end
local function fire(step)
    if step>=23 then return end
    u.redraw(45)
    for i=0,41 do
        local t=step-i%6
        if t>=0 and t<17 then
            local x,y=156+(i*11%9-4)*t,553-(9+i*11%6)*t+t*t//2
            gem(x,y,t<8 and 3 or 2,0x9b2605)
            gem(x,y,t<8 and 2 or 1,t<10 and light or 0xff7206)
        end
    end
end
return function(e,s,trial,reason)
    if not s.open then S.tabs(e,false);return end
    box(602,171,415,418,0x030201)
    box(681,151,333,21,0)
    box(878,100,111,27,0)
    text(810,160,16,253,paper,"仅列出可转移词条的饰品")
    S.tabs(e,true)
    box(66,90,525,511,0x060401)
    u.frame(66,90,525,511,0x634420)
    box(75,99,507,493,0x030201)
    S.border(72,96,513,499,gold)
    S.linework(104,126,131)
    S.linework(419,126,131)
    text(328,127,27,167,gold,"词条转移")
    card(e,s,1)
    card(e,s,2)
    shelf(e,s)
    S.linework(105,450,446)
    u.image("assets/alchemy.png",156,521,124,136)
    if s.fire then fire((e.ms-s.fire)//55) end
    local msg,c=nil,gold
    if trial then msg="炼成后"..cap(trial)
    elseif reason then msg,c=reason,red
    elseif s.success==true then msg,c="炼成成功，已提交保存",light
    elseif s.success==false then msg,c="库存已变化，请重新选择",red
    else msg=not s[1] and "请先选择基底" or not s[2] and "请选择材料" or
             not s[1].slot and "请选择覆盖位置" or "请选择移入的词条" end
    text(388,478,trial and 21 or 20,337,c,msg)
    S.button(e,7,244,502,288,60,"炼   成",trial)
    if s.confirm then confirm(e,s[1],s[2],trial) end
end
