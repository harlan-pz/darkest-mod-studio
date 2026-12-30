assert(DME.api == 1)
local rules = DME.require("scripts/rules.lua")
local function generate(id)
    local piece = rules.roll(id, true)
    if piece then return rules.encode(piece) end
end
DME.on("loot.generated", generate)
if DME.acquisitions then DME.on("trinket.acquired", generate) end
if DME.quest_rewards then DME.on("quest.reward", generate) end
DME.on("tooltip", DME.require("scripts/tooltip.lua"))
DME.require("scripts/combat.lua")
DME.require("ui/workshop.lua")
