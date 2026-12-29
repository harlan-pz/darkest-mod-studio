assert(DME.api == 1)
local rules = DME.require("scripts/rules.lua")
DME.on("loot.generated", function(id)
    local piece = rules.roll(id)
    if piece then return rules.encode(piece) end
end)
DME.on("tooltip", DME.require("scripts/tooltip.lua"))
DME.require("scripts/combat.lua")
DME.require("ui/workshop.lua")
