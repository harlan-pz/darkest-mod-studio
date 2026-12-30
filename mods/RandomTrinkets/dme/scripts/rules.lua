local data = DME.require("scripts/data.lua")
local rng = DME.random
local compat=DME.require("scripts/compat.lua")
local M = {data=data,find=compat.find,accepts=compat.accepts,clean=compat.clean}
local function pick(t, used)
    local total, count, seen = {0,0,0},{0,0},{{},{}}
    for i,a in ipairs(data.affixes) do
        local p=t.pool:byte(i)
        if p>=1 and p<=3 and not used[a.family] then
            total[3]=total[3]+a.weight
            if p<3 then
                total[p]=total[p]+a.weight
                if not seen[p][a.family] then
                    count[p]=count[p]+1
                    seen[p][a.family]=true
                end
            end
        end
    end
    if total[3]==0 then return end
    local roll=rng(300)
    local x,y=60*math.min(count[1],2),35*math.min(count[2],3)
    local pool=roll<x and 1 or roll<x+y and 2 or 3
    roll=rng(total[pool])
    for i,a in ipairs(data.affixes) do
        local p=t.pool:byte(i)
        if p>=1 and p<=3 and not used[a.family] and (pool==3 or p==pool) then
            if roll<a.weight then return a end
            roll=roll-a.weight
        end
    end
end
local function event(t)
    if rng(100)>=data.config.eventChance then return end
    local total,w=0,{}
    for i,a in ipairs(data.affixes) do
        local p=t.pool:byte(i)
        w[i]=p>=4 and a.weight*(p==5 and 2 or 1) or 0
        total=total+w[i]
    end
    if total==0 then return end
    local roll=rng(total)
    for i,v in ipairs(w) do
        if roll<v then return data.affixes[i] end
        roll=roll-v
    end
end
function M.cost(p) return p[1].tier+p[2].tier+p[3].tier end
function M.roll(id, observed)
    local t=M.find(id, observed)
    if not t then return end
    local roll,cap=rng(1000),6
    while roll>=t.cap[cap] do roll=roll-t.cap[cap]; cap=cap+1 end
    local bonus,used,picks,w=event(t),{},{},{}
    for i=1,3 do
        local a=i==3 and bonus or pick(t,used)
        if not a then return end
        picks[i],used[a.family]=a,true
        w[i]=a.grades[1]>0 and t.grades or a.grades
    end
    -- Keep the 0.7 traversal order and sample jointly, without rerolls.
    local sum,cdf=0,{}
    for j=0,215 do
        local a,b,c=j%6,j//6%6,j//36
        if a+b+c<=cap and a+b>0 and b+c>0 and a+c>0 then
            sum=sum+w[1][a]*w[2][b]*w[3][c]
        end
        cdf[j]=sum
    end
    if sum==0 then return end
    local n,triple=rng(sum),0
    while n>=cdf[triple] do triple=triple+1 end
    local p={cap=cap}
    for i,a in ipairs(picks) do
        local choices=a.choices[triple%6]
        p[i]=choices[rng(#choices)+1]
        triple=triple//6
    end
    return p
end
function M.encode(p)
    local words={}
    for _,r in ipairs(p) do
        words[#words+1]=r.lo
        if r.hi then words[#words+1]=r.hi end
    end
    words[#words+1]=data.caps[p.cap]
    return words
end
function M.decode(words)
    local cap=data.byCap[words[#words]]
    if not cap or #words<4 or #words>7 then return end
    local p,seen,j,red,hasEvent={cap=cap},{},1,false,false
    for i=1,3 do
        local r=data.rolls[words[j]]
        if not r or seen[r.a.family] or (hasEvent and r.a.event) or (red and r.tier==0) then return end
        seen[r.a.family]=true
        red,hasEvent=red or r.tier==0,hasEvent or r.a.event
        j=j+1
        if r.hi then
            if r.hi~=words[j] then return end
            j=j+1
        end
        p[i]=r
    end
    if j==#words and M.cost(p)<=cap then return p end
end
function M.replace(base,i,src,j)
    if not base or not src or base.pos==src.pos or not i or not j or
        not M.accepts(base.item,src.item) then return nil,"材料不符合要求" end
    local r=src.piece[j]
    if base.piece[i]==r then return nil,"词条完全相同" end
    if base.item.pool:byte(r.a.index)==0 or src.item.pool:byte(r.a.index)==0 then
        return nil,"该词条不适用于基底"
    end
    local trial={cap=base.piece.cap}
    for k,old in ipairs(base.piece) do
        if k~=i then
            if old.a.family==r.a.family then return nil,"同类词条冲突" end
            if old.a.event and r.a.event then return nil,"最多一条功能词条" end
            if old.tier==0 and r.tier==0 then return nil,"最多一条负面词条" end
        end
        trial[k]=k==i and r or old
    end
    if M.cost(trial)>trial.cap then return nil,"潜力不足" end
    return trial
end
return M
