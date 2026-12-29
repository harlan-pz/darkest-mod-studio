-- Read-only example. No mod-specific libraries, write access or images needed.
local ui = DME.ui
DME.on("trinket_inventory", function(e)
    local n = #DME.items()
    ui.box(384, 122, 198, 36, 0x100906)
    ui.frame(384, 122, 198, 36, 0x80542a)
    ui.text(483, 140, 18, 186, 0xefd396, "附有效果的饰品  "..n)
end)
