local rules=DME.require("scripts/rules.lua")
local data=rules.data
local function match(lines,p)
    local last=#lines
    for i=3,1,-1 do
        local r=p[i]
        if not r.a.event then
            if last<3 then return end
            local num=("%+d"):format(r.value)..(r.a.percent and "%" or "")
            local _,j=lines[last]:find(num,1,true)
            if not j or lines[last]:sub(j+1,j+1):find("[%d%%]") then return end
            last=last-1
        end
    end
    return last
end
local function merge(rows,n,text,r,tag)
    local amount,suffix=text:match("^([+-]%d+)(.+)$")
    if r.a.family~=r.a.index or tonumber(amount)~=r.value then return false end
    for i=2,n do
        local v,tail=rows[i]:match("^([+-]%d+)(.+)$")
        if tail==suffix and math.abs(tonumber(v))<=9999 then
            rows[i]=tag..("%+d"):format(tonumber(v)+r.value)..tail.."</c>"
            return true
        end
    end
end
-- The native tooltip has no slot identifier. Preserve its stat lines and
-- label alternatives explicitly instead of attributing a hidden roll to a slot.
local function alternatives(lines,choices,alt)
    local result={table.unpack(lines)}
    local count=#choices
    result[#result+1]=("同名饰品 · %d 种可能 · 在炼金工坊按位置核对"):format(count)
    local limit=math.min(count,4,(31-#result)//2)
    for i=1,limit do
        local p=choices[i]
        local stats,event={},nil
        for _,r in ipairs(p) do
            local a=r.a
            local label=a.name..(alt and (" T%d"):format(r.tier) or "")
            if a.event then
                event=label.."  "..a.event:format(r.value)
            else
                stats[#stats+1]=label..(a.percent and "%+d%%" or "%+d"):format(r.value)
            end
        end
        result[#result+1]=("[%d] 潜力 %d/%d  %s"):format(i,rules.cost(p),p.cap,table.concat(stats,"  "))
        if event then result[#result+1]=event end
    end
    if limit<count then result[#result+1]=("另有 %d 种，请在工坊核对"):format(count-limit) end
    return result
end
return function(lines,alt)
    local ids=data.titles[lines[1]] or data.titles[rules.clean(lines[1])]
    if not ids or #lines<3 or #lines>25 then return end
    local seen,choices,n={},{},nil
    for _,id in ipairs(ids) do
        for _,item in ipairs(DME.items(id)) do
            local piece=rules.decode(item.buffs)
            local last=piece and match(lines,piece)
            if last then
                local key=table.concat(item.buffs,",")
                if not seen[key] then
                    seen[key]=piece
                    choices[#choices+1]=piece
                    n=last
                end
                if item.preview then seen[key].preview=true end
            end
        end
    end
    if #choices>1 then return alternatives(lines,choices,alt) end
    local p=choices[1]
    if not p then return end
    alt=alt or p.preview
    local result={table.unpack(lines,1,n)}
    local cursor=n
    for i,r in ipairs(p) do
        local row
        if r.a.event then
            row=r.a.name.."  "..r.a.event:format(r.value)
        else
            cursor=cursor+1
            row=lines[cursor]
        end
        local tag="<c>"..data.config.tags[r.tier]
        if alt then
            result[#result+1]=("[%d] %s%s</c>  T%d"):format(i,tag,row,r.tier)
        elseif not merge(result,n,row,r,tag) then
            result[#result+1]=tag..row.."</c>"
        end
    end
    result[#result+1]=("潜力 %d/%d"):format(rules.cost(p),p.cap)..(alt and "" or "   Alt 明细")
    return result
end
