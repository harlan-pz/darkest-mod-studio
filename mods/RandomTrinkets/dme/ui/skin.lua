local u=DME.ui
local box,ink,line,gem,edge,wash=u.box,u.pixel,u.line,u.diamond,u.fillet,u.wash
local gold,light,brass,paper,muted=0xe4b769,0xffdf94,0x84592c,0xd6c6a9,0xa48b73
local S={gold=gold,light=light,brass=brass,paper=paper,muted=muted,red=0xf07554}
local function spark(x,y,r)
    gem(x,y,r,0x100804)
    gem(x,y,r-1,light)
    gem(x,y,r-3,0x3a1a0a)
    gem(x,y,r-5,light)
    ink(x-1,y-1,0xfff9d5,255)
end
function S.linework(x,y,w)
    edge(x,y,w,0x805027)
    for s=-1,1,2 do
        local l=s<0 and x+w or x
        line(l,y,l+19*s,y-2,brass,220)
        line(l+8*s,y+2,l+36*s,y,brass,180)
        gem(l+22*s,y,2,gold)
    end
end
function S.border(x,y,w,h,c)
    u.frame(x,y,w,h,c)
    for i=x,x+w,w do
        for j=y,y+h,h do
            for d=-1,1,2 do
                line(i+d*7,j+2,i+d*20,j,brass,220)
                line(i+2,j+d*7,i,j+d*20,brass,220)
            end
            gem(i,j,10,0)
            gem(i,j,8,brass)
            gem(i,j,6,0x0f0704)
            gem(i,j,4,0x8f210b)
            gem(i-1,j-1,2,0xe65e1e)
            ink(i-1,j-2,light,255)
        end
    end
end
local function badge(x,y,flask,c,active)
    if flask then
        for j=0,13 do
            local r=j>11 and 10-(j-11)*2 or math.min(10,3+j*3//4)
            box(x-r,y+j-4,2*r+1,1,c)
            box(x-r+2,y+j-4,2*r-3,1,j<7 and 0x090503 or active and 0xbd3e0b or 0x57321a)
        end
        for s=-1,1,2 do box(x+s*3-1,y-9,2,6,c) end
        box(x-6,y-11,12,3,c)
        box(x-6,y+9,13,2,c)
        box(x-5,y+3,10,1,active and 0xffac34 or muted)
        ink(x-3,y+6,light,255)
        ink(x-1,y,light,255)
    else
        for j=-9,9 do
            for i=-9,9 do
                local d=j*j+i*i
                if d>=40 and d<=83 then ink(x+i,y+2+j,(i+j<1 or d>62) and c or brass,255) end
            end
        end
        for k=-2,2,4 do line(x+k*4,y-3,x+k*2,y-6,c,255) end
        gem(x,y-7,6,0x080301)
        gem(x,y-7,5,c)
        gem(x,y-7,3,active and 0xad240a or 0x503221)
        ink(x-1,y-8,light,255)
    end
end
function S.tabs(e,open)
    box(607,175,381,36,0x040201)
    for id=1,2 do
        local x,y=610+(id-1)*190,193
        local cx=x+92
        local active,hot=(id==2)==open,e.hover==id
        local dy=hot and e.held==id and 2 or 0
        local c=hot and 0xffe59e or active and gold or 0xb09c80
        u.hit(id,x,175,185,36)
        if active or hot then wash(x,176,185,34,active and 0x7b1204 or 0x9e561b,hot and 206 or 162) end
        edge(x+1,y+15,183,active and 0xc5974d or hot and brass or 0x422a1a)
        if active then
            for d=-1,1,2 do
                line(cx+d*5,y+15,cx+d*20,y+12,gold,220)
                line(cx+d*14,y+15,cx+d*44,y+14,gold,200)
            end
            spark(cx,y+15,6)
        end
        badge(cx-53,y-1+dy,id==2,c,active or hot)
        u.text(cx+14,y-1+dy,21,116,c,id==2 and "炼金工坊" or "全部饰品")
    end
    gem(797,193,3,brass)
end
function S.arrow(x,y,d,enabled,hot)
    local c=enabled==false and 0x4b392a or hot and 0xffeda1 or gold
    for j=-10,10 do
        local i=(7-math.abs(j))*d
        for t=0,4 do
            ink(x+i-d*t,y+j,(t==0 or t==4) and brass or c,enabled==false and 128 or 255)
        end
        if math.abs(j)<7 then ink(x+i-d*9,y+j,c,220) end
    end
end
function S.pager(e,id,x,d,enabled)
    local hot=enabled and e.hover==id
    if enabled then u.hit(id,x-17,218,35,30) end
    if hot then wash(x-25,219,50,28,0x9d2a04,180) end
    S.arrow(x+(hot and d*2 or 0),233+(hot and e.held==id and 2 or 0),d,enabled,hot)
end
function S.recess(x,y,w,h,chosen,hot,filled)
    local c=chosen and 0xc89247 or hot and 0x9c7448 or filled and 0x564534 or 0x291f18
    box(x,y,w,h,0x060401)
    u.frame(x,y,w,h,c)
    if not filled then return end
    u.grain(x+1,y+1,w-2,h-2,chosen and 0x71240a or hot and 0x724314 or 0x31241d,(chosen or hot) and 200 or 112)
    for sx=-1,1,2 do
        for sy=-1,1,2 do
            local xx=x+(sx<0 and w-1 or 0)
            local yy=y+(sy<0 and h-1 or 0)
            for d=0,6 do
                ink(xx+d*sx,yy,(chosen or hot) and light or muted,220)
                ink(xx,yy+d*sy,(chosen or hot) and light or muted,220)
                ink(xx+(6-d)*sx,yy+d*sy,c,255)
            end
        end
    end
    if chosen then spark(x+w//2,y+h-3,5) end
end
function S.band(y,selected,hover,filled)
    if selected or hover then wash(279,y,289,42,selected and 0x7a2007 or 0x835126,selected and 196 or 118) end
    edge(285,y+41,281,selected and brass or filled and 0x50351e or 0x281b10)
    if selected then
        spark(303,y+21,9)
        for d=-1,1,2 do line(293,y+21+d*15,300,y+21+d*8,gold,225) end
    elseif filled then
        gem(303,y+21,6,hover and gold or brass)
        gem(303,y+21,4,0x0d0704)
    end
end
function S.button(e,id,x,y,w,h,name,enabled)
    if enabled then u.hit(id,x,y,w,h) end
    local hot=enabled and e.hover==id
    local down=hot and e.held==id
    local cx,cy=x+w//2,y+h//2+(down and 2 or 0)
    if id==8 then
        wash(x,cy-19,w,38,0x80502b,down and 100 or hot and 166 or 65)
        edge(x+6,cy+20,w-12,hot and gold or brass)
        u.text(cx,cy,22,w-20,hot and light or paper,name)
        return
    end
    if hot and not down then wash(x-14,cy-h//2-5,w+28,h+10,0xb93d09,82) end
    local strength=not enabled and 132 or down and 157 or hot and 334 or 257
    if not u.slice("assets/raven.png",cx,cy,w,h,188,344,300,61,strength,not enabled) then
        wash(x,cy-h//2,w,h,enabled and 0x86180b or 0x42332a,hot and 246 or 182)
    end
    u.text(cx,cy+1,id==7 and 26 or 21,w-95,not enabled and 0xab9c84 or hot and 0xfff4c9 or 0xffdd93,name)
end
return S
