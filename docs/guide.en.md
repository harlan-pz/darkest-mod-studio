# Darkest Mod Studio · Illustrated user guide

[Project home](../README.en.md) · [简体中文手册](guide.zh-CN.md) · [Download v0.1.17](https://github.com/harlan-pz/darkest-mod-studio/releases/tag/v0.1.17)

For the Steam edition of **Darkest Dungeon I** on Windows x64. Screenshots show the v0.1.6 and v0.1.7 interfaces with fictional campaigns, sample mods, illustrative values and icons. Click an image to enlarge it. Install the game, DLC and mods separately.

**First campaign**　[Detect the game](#setup) → [Make a preset](#presets) → [Enable mods](#library) → [Check conflicts](#conflicts) → [Choose a slot and launch](#start)

**Received a pack?**　[Import a new preset](#import) → [Review the order](#sort) → [Choose a campaign](#campaigns) → [Check what loaded](#diagnostics)

**Editing an existing save?** Save in the Hamlet, exit the game and wait for Steam Cloud to finish syncing. [Make a manual backup](#backups) before [editing heroes or resources](#editor). Keep a separate copy of important saves. Removing classes, items or other content can make a campaign unplayable.

<a id="contents"></a>

## Contents

| Task | Chapters |
| --- | --- |
| Play | [1. Installation, upgrades and detection](#setup) · [2. Continue a campaign or switch presets](#campaigns) · [3. New campaigns and starting templates](#start) · [4. Difficulty, rules and adding DLC](#rules) |
| Manage mods | [5. Presets and official JSON formats](#presets) · [6. Mod library, details and manual order](#library) · [7. Batch actions, groups and shortcuts](#groups) |
| Sort and share | [8. Smart sort and priority rules](#sort) · [9. Conflicts and priority previews](#conflicts) · [10. Export a load order or mod pack](#export) · [11. Install, import and resolve missing mods](#import) |
| Save management | [12. Resources, heroes and quirks](#editor) · [13. Back up, delete and recover campaigns](#backups) |
| Compendium | [14. Codex search, trinkets and loadouts](#codex) · [15. Alchemy affixes and eligible trinkets](#alchemy) · [16. Monsters and bosses](#enemies) |
| Tools and help | [17. Engine and Random Trinkets](#engine) · [18. Launch diagnostics and skipped mods](#diagnostics) · [19. Settings and data locations](#settings) · [20. Troubleshooting](#faq) |

<a id="setup"></a>

## 1. Installation, upgrades and detection

[Contents](#contents) · [简体中文](guide.zh-CN.md#setup)

1. Install Darkest Dungeon I. Sign in to the Steam account you play on and let game and Workshop downloads finish. Run the game once through Steam, exit normally and wait for Steam Cloud.
2. Expand **Assets** on the [release page](https://github.com/harlan-pz/darkest-mod-studio/releases/tag/v0.1.17). The file ending in `-x64-setup.exe` offers English and Simplified Chinese. The installer needs internet access if it has to install WebView2. For the standalone app, download `Darkest-Mod-Studio-0.1.17.exe`. Both use the same local settings.
3. This build is **unsigned**. In the download folder, open PowerShell and run `Get-FileHash .\Darkest-Mod-Studio-0.1.17.exe -Algorithm SHA256`. Substitute the installer filename if needed. Compare the value with the corresponding line in the release’s `SHA256SUMS.txt`. A match checks file integrity only.
4. Studio scans Steam libraries automatically. If detection fails, click **Choose game folder** and select the Steam library containing the game, its `steamapps` folder or `DarkestDungeon`. Cancelling or choosing an invalid folder preserves your previous setting. Click **English** at the top right to switch from Chinese. This preference is independent of the game and installer. Preset names, aliases and original mod text stay as written.
5. Check **Settings → Game setup** for Steam, account, game, Workshop and campaign status. Open or change the folder here, or pick **Use auto-detection** after a manual override. Click **Rescan** after switching accounts, installing content or updating mods. Check cloud sync in Steam itself.

![Game setup, library paths, launcher data and scan log in the lower half of Settings](screenshots/environment-en.png)

Close older versions before upgrading. The first scan backs up existing settings to `%LOCALAPPDATA%\DarkestModStudio\upgrades\before-0.1.17`. To roll back, close all versions, copy your current settings somewhere safe, then copy the backed-up `studio.json` into the [data folder](#settings). Restore campaign progress separately from a [full slot backup](#backups).

<a id="campaigns"></a>

## 2. Continue a campaign or switch presets

[Contents](#contents) · [简体中文](guide.zh-CN.md#campaigns)

1. Open **Campaigns**. Click a card or focus one and press ↑ / ↓. The launcher manages nine single-player slots for the current Steam account. Open **New campaign** to see empty slots. Cards are sorted by save time. With more than four cards you can search by estate, slot or preset. Check the Steam slot number when names match.
2. Use the pencil by the name to set a local alias. Clear it to show the original name. Check the difficulty, location, expedition status, week, playtime and save time. **Overview** summarizes changes, requirements, the latest backup and the last launch.
3. An unlinked campaign defaults to its saved mod list. If the list and order match, click **Continue**, review the details and click **Launch**. Studio backs up the entire slot and lets the game read the saved order.

![Ravencrest in Steam slot 01 matches its linked Lantern Company preset](screenshots/campaigns-en.png)

### Try another preset

Open **Mods & DLC → Launch preset**. Choose a preset or **Saved mods**. Use the arrow keys, Enter and Esc in the dropdown. Scroll down to compare enabled, saved, added, removed, reordered and missing items. When using the saved list, **Copy & edit** copies its order, links the copy to this slot and opens the library. For a separate copy use **Create preset from save** or **Presets → From current save**.

If an enabled local mod still appears as missing, choose **Rescan and match**. Studio clears an outdated entry when the title uniquely matches that enabled local mod. If the preset still has missing entries and the entire saved list matches, select **Use saved mods this time**. Review the count and order before launching. The current link stays in place by default.

![Current and linked presets, launch choice and locked DLC in an existing campaign](screenshots/loadout-en.png)

**Review in lobby** brings the current preset from the mod library to Campaigns. Check the slot, click **Apply & launch** and read the warning. Here, switching from nine mods to seven would disable two previously active mods.

![The Old Guard would disable two mods. Choose a one-time launch or link the preset](screenshots/link-en.png)

| Choice | What happens next time |
| --- | --- |
| This launch only | Keeps the previous link. The game can still write the new list into the save. Back up before experimenting. |
| Link preset on launch | After the game process starts successfully, this slot defaults to the chosen preset. Editing a shared preset affects all campaigns that use it. |
| Unlink on launch | Available when choosing saved mods. A successful launch returns the campaign to its saved list. |

Changing slots or leaving Campaigns clears the temporary selection. Check links and aliases again when reusing a slot. **Every launch ends with a final review in Campaigns and a click on Launch.**

<a id="start"></a>

## 3. New campaigns and starting templates

[Contents](#contents) · [简体中文](guide.zh-CN.md#start)

Choose **Campaigns → New campaign** and pick an empty Steam slot. A history icon means the slot still has backups. To recover an old campaign, go to [Backups](#backups) before starting a new one. Selecting a slot and changing settings only prepare a draft.

An empty slot with **0 mods** keeps your selected DLC and ignores leftover names in the preset for this launch. Enabled mods that are missing, including pending Workshop downloads, are reported, and you can still launch.

![Available empty Steam slots, with slot 05 used in this example](screenshots/slots-en.png)

On **New game**, enter an estate name and choose the difficulty first. The two starting switches work independently. Check the starting preset, DLC count and template providers below them.

![Abbey of Ash provides the starting roster and Old Road quest](screenshots/start-en.png)

| Skip the Old Road | Unlock all buildings at start | Result |
| --- | --- | --- |
| Off | Off | Play the Old Road and unlock buildings normally. |
| On | Off | Start in the Hamlet and keep normal building progression. |
| Off | On | Play the Old Road with the unlock option active. |
| On | On | Start in the Hamlet with buildings unlocked. |

Skipping the road counts one completed quest and uses the template’s fixed gold and XP. Only party members earn quest XP. Random loot is omitted. The buildings option passes `-skiptutorial` on the initial launch only. You cannot skip the road retroactively.

Starting with 0.1.17, if you select **Skip the Old Road** for a new campaign, open the Stage Coach in the lower left and drag the Plague Doctor and Vestal into the roster on the right to complete your party of four. Existing saves receive no extra recruits. The first recruits have preset names, skills and quirks. Stage Coach mods may change which classes appear.

**Strong Start or a custom opening**　Enable the mod in your starting preset. Under **New game → Starting templates**, check which mod provides the roster, Old Road quest, resources, map and other starting files. For each filename the highest-priority provider wins. If the roster and quest come from different mods, every party member must exist in that roster. On an incompatibility warning, check versions, adjust priority or disable the duplicate template, then rescan.

Open **Mods & DLC** to change the preset. New campaigns select all installed DLC allowed by the difficulty. Click a name or icon to toggle one item, or use the bulk controls for all adjustable items. The game checks ownership. Here nine DLC are selected, with the ordered list of mods below.

![Starting preset, nine selected DLC and enabled mods](screenshots/dlc-en.png)

Set the [rules](#rules), then click **Start campaign**. Confirm the slot, preset, difficulty, mod count, DLC count and Old Road choice. Review the checks and click **Launch** or **Launch anyway**, including when red errors appear. Custom starts write into an empty slot through Steam storage. If writing fails, rescan and check whether the slot needs recovery.

![Final review of Steam slot 05 and nine enabled mods](screenshots/confirm-en.png)

Drafts stay with each empty slot for the current app session. **Use defaults** resets the estate name, difficulty, starting options, rules and DLC while keeping the preset. **Select all DLC** restores the available selections.

<a id="rules"></a>

## 4. Difficulty, rules and adding DLC

[Contents](#contents) · [简体中文](guide.zh-CN.md#rules)

| Difficulty | Advanced rules | Crimson Court |
| --- | --- | --- |
| Radiant, Darkest | Turn off Darkest defaults to customize | Optional at creation |
| Stygian | Locked | Disabled |
| Bloodmoon | Locked | Required |

Changing difficulty resets advanced rules. Under **Rules**, set quest and embark warnings, the deck-based Stage Coach and curio hints. Advanced options cover corpses, stalling, Death’s Door debuffs, retreat failures, enemy crits, town events and Never Again. Turning defaults back on resets advanced choices.

![Custom combat and Hamlet options on Darkest difficulty](screenshots/rules-en.png)

**Existing campaigns** keep their original estate name and difficulty. Exit the game and wait for Steam Cloud first.

- For rules alone, click **Save changes → Back up & save**. No launch is needed.
- To add DLC, select it under **Mods & DLC**, then click **Save DLC → Back up & add**. If you also changed rules, choose **Save changes → Back up & add** to save both with one backup. A lock marks enabled or difficulty-restricted content.
- When leaving, save and continue, discard edits or cancel the switch. **Enabled DLC cannot be removed individually.** Restoring a backup from before the addition replaces all progress made since then.

<a id="presets"></a>

## 5. Presets and official JSON formats

[Contents](#contents) · [简体中文](guide.zh-CN.md#presets)

A **preset** stores enabled mods and their order. A **campaign** holds game progress. You can prepare several presets before creating a campaign.

1. Choose **Presets → New preset** and name it. Use **From current save** for an existing campaign. On first use, Studio can initialize a preset from the first readable modded campaign.
2. Click a card, name or thumbnail to select it. Click **Edit mods** to enter the library. Check **Linked campaigns**. To customize one campaign independently, **Duplicate** the preset and rename the copy. Deleting a preset removes its links and keeps game files.
3. Under **Official manager presets**, use **Import copy**, or choose **Import order / pack** to open a JSON file. [Resolve missing mods](#import) before launching. Removing a missing entry from a preset drops its reference.

![The selected card shows linked campaigns, editing, duplication and export controls](screenshots/presets-en.png)

Click **Notes & cover** to record required DLC, patch versions or test progress. Select a mod thumbnail or the automatic option, then **Save**. Review the notes for private information before sharing.

![Choose a cover from enabled mods and save notes](screenshots/cover-en.png)

| Card action | When to use it |
| --- | --- |
| Export order / pack | Share with another Studio user. See [three sharing formats](#export). |
| Export preset | Creates a v3 preset with Studio extensions such as groups. Official manager round trips for extensions and local mods without GUIDs have limited verification. |
| Export launch file | Creates the game’s v1 list containing enabled items in order. The recipient needs the corresponding files. |

Both compatibility formats leave official presets intact and omit mod files.

<a id="library"></a>

## 6. Mod library, details and manual order

[Contents](#contents) · [简体中文](guide.zh-CN.md#library)

Check the preset at the top. Search by title, Workshop ID, class or tag. Combine category and source filters with **All / Enabled / Disabled / Favorite**. The library remembers filters and scroll position. Clear filters and group selections if an item disappears.

![Priorities, selection boxes, stars, enable switches and the mod details pane](screenshots/mods-en.png)

- The left checkbox selects a row for batch actions. The right switch **enables** the mod. Toggle favorites from a row, card or the detail header. Switch to cards to recognize mods by their covers.
- Select an item. **Overview** shows version, source, description, associated heroes and counts. **Images** opens available previews. Search relative paths under **Files**. **Open folder** goes to the local or Workshop installation. Items with a Workshop ID can open their **Workshop page**.
- Under **Dependencies → Choose a dependency**, specify mods that must also be active. Use the trash icon to remove a requirement. Missing manual requirements and inferred buff references are advisory. Set override priority separately in [Smart sort](#sort).

![Card view keeps the selected mod’s details on the right](screenshots/cards-en.png)

### Set priorities by hand

1. **The highest enabled row has the highest priority.** If sorted by name, click **Priority** first. Drag a row, watch the position indicator and move near an edge to scroll. Drop inside the list to confirm. Press Esc or drop outside to cancel.
2. Click a number to enter an enabled priority. Disabled mods can be positioned in advance. Dragging leaves their status unchanged. In **All**, disabling an item keeps its row in place. Enabling it again uses that position.
3. **Disabled last** beside **All** rearranges the entire preset, including hidden rows. It preserves the relative order within each set. Press Ctrl+Z to undo.

<a id="groups"></a>

## 7. Batch actions, groups and shortcuts

[Contents](#contents) · [简体中文](guide.zh-CN.md#groups)

Right-click a row or card for a single item. For batch actions, select several and right-click inside the selection. Right-clicking an unselected item clears the selection. Use arrow keys, Enter and Esc in the menu.

![Context menu for a pinned mod with priority, group and folder actions](screenshots/menu-en.png)

- With a mixed selection, choose enable, disable, favorite or unfavorite. Counts show how many items will change. **Move to top / Move to bottom / Move to position** preserve the relative order of selected items. Positions here count the full list, including hidden and disabled rows.
- **Open mod folder** and **Open Workshop page** support batches. Confirm multiple destinations first. Items lacking a Workshop ID are skipped for web pages and duplicate links open once.
- Choose **Add to group** and select a group or create one. Each mod belongs to one group per preset. Moving the last member out removes the empty group. Grouping alone keeps order and enabled states unchanged.

![Preset groups with filter, enable, disable and reorder controls](screenshots/groups-en.png)

Open **Preset groups**. Click a group name to filter, then click it again to clear. Select mods and use the plus button to create a group. Row tools enable or disable members together, move groups or dissolve them. Moving groups reorders grouped enabled items. Dissolving a group leaves mod files intact.

| Library shortcut | Action |
| --- | --- |
| Ctrl + click / Shift + click | Select multiple / select a range |
| Ctrl+A | Select filtered results |
| Alt+↑ / Alt+↓ | Move the current enabled mod up or down |
| Ctrl+Z / Ctrl+Y | Undo / redo a preset edit |
| Esc | Close a menu, cancel a drag or clear the selection |

Text boxes retain normal editing shortcuts. Undoing a preset edit cannot undo installation or restore a save.

<a id="sort"></a>

## 8. Smart sort and priority rules

[Contents](#contents) · [简体中文](guide.zh-CN.md#sort)

Open **Smart sort** in **Mod library** or **Conflicts**. Read the rules above the **Preview**, then compare old and proposed numbers. This example puts Expedition Notes above Stained Glass Inventory. Four positions change and one stays pinned.

![Preview of a personal priority rule and four changed positions](screenshots/sort-en.png)

1. In **My rules**, select a mod and click **Pin** to preserve its current enabled position during this sort. Manual dragging remains available. To put a patch first, select the patch, the other mod and **Above**, then click **Add rule**. You can also right-click a single enabled mod and choose **Pin during smart sort** or **Priority rules**.
2. Personal rules take precedence over shared rules for the same pair. A priority rule never enables a dependency. For a cycle such as A above B and B above A, remove the contradictory rule. If positions are impossible, unpin the affected rows and review again.

![Pins, reference mod and saved priority pairs in My rules](screenshots/priorities-en.png)

3. Under **Review**, look for potential patches, translations, appearance choices and overlapping content. Click **Inspect** to compare the options, then choose **Prefer** for your preferred version. Where available, preview all suggestions together. Verify complex scripts in the game.
4. Return to the preview. **Save as new** preserves the original. **Apply order** updates the current preset. Only enabled items move. Disabled rows keep their positions. Undo in the library and return to Campaigns to launch.

![Two overlaps where you can choose a preferred source or inspect the conflict](screenshots/review-en.png)

In **Settings → Sorting & installation**, toggle compatibility rules and likely patch hints. Expand **Manage shared rules** to remove rules, import or export a library, merge current Workshop rules or restore defaults. Built-in examples give the six-trinket patch priority over the 26-slot bag and place The Night Parade and Spider Patch above Sunward Isles. Offline copies use preserved Workshop IDs. If several enabled copies share an ID, choose one yourself. The library stays local unless you share it.

<a id="conflicts"></a>

## 9. Conflicts and priority previews

[Contents](#contents) · [简体中文](guide.zh-CN.md#conflicts)

Select the preset and search by feature, mod name, path or record ID. Studio compares enabled files on disk, duplicate definitions and fields it can interpret. Some overrides are intentional.

| Filter | What to check |
| --- | --- |
| Required | Enable installed requirements and install any missing ones. |
| Review | Compare duplicate IDs across files, unresolved scripts and possible buff dependencies with the author’s instructions. |
| Appearance | Compare images. For standard hero skins, choose a slot and idle or combat pose to preview a static frame and portrait. Verify mixed texture, skeleton and atlas sources in game. |
| Gameplay | Compare equipment slots, inventory size, skills, health, stack limits or loot weights. |
| Identical | Inspect byte-for-byte duplicates hidden by default. |

![Gameplay shows two different inventory configurations from mods 6 and 9](screenshots/conflicts-en.png)

**Worked example**　Mod #6 allows three equipped trinkets. Mod #9 allows six. Click **Preview first** on #9. Look at all changes. The expedition bag would also shrink from 20 slots to 16 and the store from 12 to 8. Expand **Files & priority** to trace the sources.

![Simulating mod 9 first reveals the apply, remember and cancel options](screenshots/preview-en.png)

**Cancel preview** leaves the order untouched. **Apply to profile** moves the entire mod ahead of the group’s first provider. **Apply & remember** also saves the priority relationship. You cannot take just one changed value. Review the other affected files and verify scripts, runtime merges and animations in game.

<a id="export"></a>

## 10. Export a load order or mod pack

[Contents](#contents) · [简体中文](guide.zh-CN.md#export)

Choose **Mod library → Export** or **Presets → Export order / pack**. Check the preset name, notes and enabled count first.

![Enabled only and Full library order above the three formats and uncompressed sizes](screenshots/export-en.png)

| Goal | Choose | What the recipient needs |
| --- | --- | --- |
| Both players have the mods and want the same order | Export order only, Studio JSON | All files separately. The list carries order, enabled states, groups, pins, personal rules, notes and a cover reference within the selected scope. |
| Share local files and keep Workshop updates through Steam | Light pack, `.dmspack` | Enabled local files are included. Follow Workshop links to subscribe or enable. |
| Include copies of Workshop content | Offline pack, `.dmspack` | Enabled local and Workshop files are included. Studio prefers usable installed Workshop copies. Other items can be installed locally. The game and required DLC are still needed. |

**Enabled only** is the default. **Full library order** keeps disabled positions, groups and related rules. Both pack types include files only for enabled items. In this example nine of 18 mods are enabled. Even with the full order, the other nine sets of files stay out of the pack. Open the export folder from the result dialog. Only redistribute content you have permission to share.

**Pack review**　Check counts, unpacked size and free space. Use **Change folder** to select a different destination for this session, then click **Export pack**. **Open pack folder** opens that directory. The default is `%LOCALAPPDATA%\DarkestModStudio\exports`. Order JSON files always use the default folder.

**Include executables and scripts** appears when Studio finds BAT, CMD, EXE, DLL or similar files. These files are skipped by default. Expand the list to inspect up to 200 paths and their mods. Lua and DME content travels with the mod. Shortcuts are skipped and unsafe paths and symbolic links are rejected.

<a id="import"></a>

## 11. Install, import and resolve missing mods

[Contents](#contents) · [简体中文](guide.zh-CN.md#import)

1. Exit the game. Click **Mod library → Import** and choose a ZIP, 7z, mod folder, JSON or `.dmspack`. You can also drop a file or folder into the window. Archives can contain multiple projects. After a file-only installation, enable the mods in the intended preset.
2. For a file containing a preset, start with **New profile** to keep your current setup. **Replace current** keeps the existing name and replaces enabled items and rules. **Order only** reorders shared items without installing files or changing enabled states.
3. Expand **Resulting enabled order**. Review versions, sources and checked rows. Here Moonlit Garden will be installed, the Abbey of Ash update is unchecked and the installed Workshop copy of Lanterns of the Weald will stay. Click **Import** and review the resulting preset.

![Review import shows a new installation, an optional update and a reusable Workshop copy](screenshots/import-en.png)

**Missing items**　Open the missing entry in Campaigns or Presets. Subscribe or enable it on Steam, wait for downloads and sync, then click **Rescan and match**. Preserved Workshop IDs let Studio match items in their original positions. If old data only has a name and the source is ambiguous, import the original v3 or v1 file again. Install missing local mods separately. Avoid enabling both Workshop and offline copies of one mod.

**Local updates**　Same-name updates are unchecked by default. Confirming an update stores the old folder under `DarkestModStudio Backups` in the game directory. To roll back, find the old folder in **Settings → Open installation backups** and select that folder through Import. Installation leaves Workshop directories and campaign saves alone.

**Matching titles and missing entries**　Expand the lists in the export preview to check local folders, Workshop IDs and missing items. Missing mods stay in the list. Archives, notes and nested backup projects stay inside their parent mod. When installing local copies, review the proposed folders and titles. Only installation copies are renamed.

**Space and trust**　Use 0.1.10 or later on both ends for large packs. ZIP, 7z and folder imports support bundled programs too. Review the selected mods and confirm trust for programs, scripts or DME content. Changing the selection resets your confirmation. Import does not run bundled programs. Checksums verify file integrity.

There are no fixed pack limits on file size, total unpacked size, file count or mod count. Available resources and file system limits still apply. Allow space for extraction on the temporary drive and for the selected mods on the game drive. If both use the same drive, allow room for both copies. You can monitor or cancel a transfer. After cancelling installation, close the preview to release the extracted files.

<a id="editor"></a>

## 12. Resources, heroes and quirks

[Contents](#contents) · [简体中文](guide.zh-CN.md#editor)

Save in the Hamlet, exit the game and wait for sync. Choose an existing campaign, handle pending rule or DLC changes, then open **Save editor**. Studio refuses writes during expeditions, on incompatible formats or when the save has changed since reading.

### Estate resources

Edit existing wallet entries such as gold, heirlooms and shards. Available fields depend on your save. Check the slot number before editing. The codex cannot add trinkets to a save.

![Ravencrest has 38,650 gold before the edit](screenshots/wallet-en.png)

### Heroes

Use the roster dropdown to identify a hero by portrait, class and Resolve level. You can change name, Resolve XP, stress (0–99), current HP, weapon and armor levels (0–4) and current virtue. Enter XP to preview the level. Switching heroes keeps your draft. Class and portrait are read-only. Adding or deleting heroes is unsupported.

![Orion’s Resolve XP, stress, HP, equipment and virtue fields](screenshots/heroes-en.png)

Virtues may reset after a quest. An affliction or unknown state locks the virtue field. The game may recalculate attributes based on class and upgrades. Missing translations or portraits can fall back to an ID or a text marker.

### Quirks

Choose a hero and click **Add quirk**. Search by name, effect, source or ID and filter by active mods in that campaign. Use the lock to toggle locking or the trash icon to remove an entry. Check positive and negative slot and lock limits separately.

![Quirk slots, lock counts, sources and effects for the selected hero](screenshots/quirks-en.png)

The editor explains ownership, conflicts, uniqueness, slot limits and locking restrictions. Diseases and the Crimson Curse are read-only. A quirk with a missing definition can be removed but cannot be added back, so check installed mods first. New evolving quirks start at the mod’s minimum initial duration. Missing translations fall back to the other language or the ID. Check hidden effects and scripts in game.

All three tabs share a draft. Use **Reset** to discard it. Click **Save edits** to review every before-and-after value, then **Back up & save**. Here only gold should change from 38,650 to 42,650. Cancel if other changes appear. Handle pending edits when leaving the page or changing campaigns. Save before closing the window.

![Confirm a single gold change before backing up and writing](screenshots/edits-en.png)

<a id="backups"></a>

## 13. Back up, delete and recover campaigns

[Contents](#contents) · [简体中文](guide.zh-CN.md#backups)

In **Campaigns → Backups**, check the slot, timestamp, estate, backup type and mod count. Exit the game and wait for Steam Cloud before making changes.

![Manual and automatic backups above the campaign deletion controls](screenshots/backups-en.png)

- **Back up now** makes a local copy of the whole slot. Keep a manual copy before testing major changes. Launching an existing campaign also creates an automatic backup.
- **Restore** replaces current slot progress. Back up newer progress first if you want to keep it. Restoring the recorded list does not download mods. Rescan and verify the required versions.
- **Danger zone → Delete campaign → Back up & delete** backs up and verifies the slot before clearing it and removing the alias and preset link. Presets and mod files remain. Normal deletion is unavailable for unreadable campaigns.
- **Recover after deletion** from the same slot. If you switched away, click **New campaign**, select the original slot marked with a history icon and open **Backups**. Steam Cloud may propagate changes to other devices or bring back an older save.
- A slot marked **Recovery required** cannot be played or edited. Restore a good backup first. Use **Back up and clear** only when ready to start over. Leave `backup` and `plot_crimson_court_*` subfolders in place. Full backups preserve them. A slot containing only subfolders and no root `persist.game.json` stays reserved.

<a id="codex"></a>

## 14. Codex search, trinkets and loadouts

[Contents](#contents) · [简体中文](guide.zh-CN.md#codex)

Click **Search codex** at the top of Campaigns or a codex. Enter a keyword to search trinkets, affixes, monsters and bosses together. Click a result to jump to the entry. Use the bookmark by its name to save it. **Favorite** and **Recent** are stored locally. The codices work without DME.

![Searching for ward returns both a trinket and a boss](screenshots/search-en.png)

In **Trinket Codex**, choose a scope. The default includes the base game and installed single-player DLC, excluding backer items. Choose the base game, a Steam campaign, installed mods, backer items or all sources. Campaign scope uses the DLC and mods recorded in that save. It cannot establish ownership of a trinket or simulate every override.

![Amber Ward shows its source, effects and raw ID](screenshots/trinkets-en.png)

1. Filter by class, rarity and source. Search by name, effect, item ID or buff ID. Separate multiple terms with spaces.
2. Click a thumbnail. **Effects** covers stats, sets and evolution. **Sources** covers quests, loot tables, the wagon and special sources. A rarity weight describes a draw from that table. It cannot directly tell you the drop chance of one item.
3. Under **Variables**, copy IDs, localization keys or filenames and inspect raw configuration and duplicate definitions. For suggested combinations, switch to **Loadouts** and click a suggested trinket for details.

<a id="alchemy"></a>

## 15. Alchemy affixes and eligible trinkets

[Contents](#contents) · [简体中文](guide.zh-CN.md#alchemy)

**Alchemy Affixes** contains 72 entries for Random Trinkets 1.0.4. Search by name, theme, trigger or ID, or filter by **Special**, **Passive** and **Conditional**. Select an entry to check its trigger, values by quality, potential costs and exclusions. A dash means the affix cannot roll at that quality. Some descriptions remain in Chinese.

![The guarded affix with its trigger, quality values and eligible bases](screenshots/alchemy-en.png)

The illustrated **guarded** effect triggers when a hero guarding an ally loses health to a single-target attack. Direct and intercepted hits count. Triggering it again refreshes the two-round duration. To check a particular trinket, search the right pane by name, class or ID, then select a base to filter the affixes. Click × beside its name on the left to clear. This list covers built-in bases. Check third-party eligibility and altered probabilities in game. For in-game use, see [Engine](#engine).

<a id="enemies"></a>

## 16. Monsters and bosses

[Contents](#contents) · [简体中文](guide.zh-CN.md#enemies)

**Monster Codex** and **Boss Codex** default to the base game and single-player DLC. Switch to installed mods as needed. Filter by region, type and variant, or search names, IDs, skills and effects such as bleed or summoning. Both pages share filters, so clear the search if switching pages gives few results.

![A, B and C select different file variants with their own stats and resistances](screenshots/monsters-en.png)

- **Stats** shows HP, dodge, protection, speed, size, actions per round and resistances. Variant letters come from filenames and can refer to difficulty or combat form.
- **Skills** shows launch ranks, targets, damage, healing, accuracy and effects. Where available, check recipients, base chances, duration and on-miss behavior. Base chances precede resistances. Summon weights are relative to the other candidates. Expand effect variables to inspect IDs.
- **Encounters** covers reference areas, individual loot tables and draw counts. The Boss Codex separates bosses from supporting enemies and encounter components.

![The boss Skills tab shows launch ranks, targets and skill IDs](screenshots/boss-en.png)

The codices read local definitions. Missing images have placeholders. Some enemies appear only in scripted events. Custom boss categories, skills and encounters may be partially recognized. Click **Rescan** after updates.

<a id="engine"></a>

## 17. Engine and Random Trinkets

[Contents](#contents) · [简体中文](guide.zh-CN.md#engine)

Ordinary mod management and codex browsing work without the engine. Use the bundled **DME 1.0.4** for mods that require it or to verify which mods the game actually mounted. The supported target is Steam Windows x64 build `27064903` only. The x64 Visual C++ runtime is required.

![Engine shows the supported build, game folder and backup path](screenshots/engine-en.png)

Starting with 0.1.16, **Installed build** comes from the current Steam library’s manifest. It shows “Not detected” when the manifest is missing or does not match the game folder. **Supported build** is the build DME targets. Studio still checks the files even when the two numbers match.

If verification fails, check the relative paths and reasons in the list. The only value in `steam_appid.txt` should be `262060`. A UTF-8 BOM and surrounding spaces, tabs and line breaks are allowed. Keep the original backup and avoid replacing DLLs manually. Select **Check again** after resolving the issue. To share the results, use **Copy report** or press Ctrl+C if clipboard access fails. The report includes expected and actual hashes for mismatches and excludes absolute paths, account details and saves.

1. Exit the game and back up your campaign. Open **Engine** and check compatibility and paths. For an older installation, **Uninstall and restore** first. If versions differ or a file is unknown, keep the original backup and investigate before proceeding.
2. Click **Install DME** once per game directory. Studio backs up the original 64-bit `SDL2.dll` to `DME\SDL2.original.dll` before replacing it. All slots use the same installation. Lua is included. Enable only trusted extensions.
3. Install gameplay mods separately, rescan and enable them in the target preset. Launch from Campaigns and check [diagnostics](#diagnostics). Exit the game before using **Uninstall and restore** to verify and restore the DLL. Mod files, saves and effects already written remain.

**Optional Random Trinkets**　Copy the [Random Trinkets 1.0.4](../mods/RandomTrinkets/) folder into the game’s `mods` directory. Avoid enabling both a local and a Workshop copy. With DME 1.0.4, hover over a quest reward, chest item or battle drop to preview all three affixes, tiers and potential. The same rolls carry over when claimed. Existing stock stays unchanged. Keep the mod enabled on campaigns with rolled items.

In the Hamlet, unequip both trinkets and place them in storage. Open the trinket inventory and the alchemy workshop (炼金工坊). Choose the base to keep, then the material. Select the line to overwrite and the affix to transfer. Check potential, item positions and affix details. The first crafting prompt still lets you cancel. **The final confirmation (消耗并炼成) permanently consumes the material and saves the game.** When tooltips show several candidates with the same name, identify them by position. See the [DME documentation](../packages/dme/) and [Lua API](../packages/dme/sdk/) for development details.

<a id="diagnostics"></a>

## 18. Launch diagnostics and skipped mods

[Contents](#contents) · [简体中文](guide.zh-CN.md#diagnostics)

Open **Tools → Launch diagnostics** and select the relevant estate and timestamp. Studio keeps the last 30 records locally and displays those for the current account. Read the headline, then inspect the sections below. The campaign refreshes after game exit. Wait for cloud changes to finish and rescan as needed.

![Nine saved mods but only eight mounted. The game skipped Expedition Notes](screenshots/diagnostics-en.png)

| Evidence | What it tells you |
| --- | --- |
| Enabled | The intended mods and order. |
| Game loadout | What the game log says was accepted or skipped. Acceptance alone cannot verify a mount. |
| Steam Workshop initialization | Visible subscriptions, ready items, known unavailable and unverified items, plus wait duration. One early retry may be attempted before the campaign loads. |
| Mounted mods · DME | Intermediate counts remain pending while the game loads. Verify counts, missing and extra items and order after town or a dungeon becomes interactive. Without a snapshot or after an early exit, mounts remain unverified. |
| Saved loadout | The recorded list in the save, which may differ from this run. |
| app.log | Game errors and their frequency. Zero errors can coexist with skipped mods. |

**Follow the example**　The saved list is 9/9 and mounts are 8/9. **Missing** and **Skipped** both identify Expedition Notes. Follow recognized mod links back to the library to check the source and ID. Verify subscription, enabled state, downloads and DLC on the current Steam account. Let downloads finish, rescan, relaunch from Campaigns and check the newest record.

### When the game skips a mod

**Skipped** means the game did not apply that entry from this launch’s loadout. Check the source first.

- **Local mod**　Rescan after upgrading. Studio preserves spaces at both ends of the title in `project.xml`. Leave the title intact. If a folder warning appears, close the game and select **Fix folder name** during the launch check. Review the new name. Studio renames the folder and updates presets, groups, covers, sorting rules, favorites and dependencies. Mod contents and saves stay intact. Update manually configured paths in other tools. For new installations, check the proposed folder in the import preview.
- **Workshop mod**　A folder can remain after you unsubscribe. Check subscriptions, enabled state and download progress on the current Steam account. Rescan when downloads finish.
- **Verify the result**　Launch again and open the newest record. A DME snapshot from that launch lets you verify names, sources and order.

### Reading static checks

Expand **Static checks · launch allowed** to review unresolved references, differences in case or spacing and unverified entries. If a file could not be read, check that file first. Missing manually required dependencies are reported as warnings. Avoid enabling both a customized local mod and its Workshop copy based on a hint alone. Two local mods can share a Workshop ID even when their contents differ.

### After an unexpected exit

Diagnostics and exported reports include runtime and exit codes. A complete log with a startup marker, under 60 seconds of runtime and no sign of entering town or a dungeon can indicate a startup crash. If you reached town or a dungeon, record what you did just before the exit. If the game had begun shutdown, check your progress the next time you load the save. Studio shows a general message when the evidence is inconclusive. Keep `app.log` before relaunching. An exit code alone cannot identify the phase or cause.

Pre-launch checks also cover manifests, dependencies, starting templates and directories. When a comparable record exists for the account, slot and estate, Studio can flag changes to versions, paths, file sizes and modification times. Manual changes can trigger these warnings. Studio leaves updates to you. Manifest size warnings compare the byte count in `modfiles.txt` with the actual size on disk. Choose **Launch anyway** for any preflight result. Unmatched local mods are omitted and known Workshop IDs are submitted to the game. A custom opening that cannot be generated can fall back to the game creating the campaign. Starting templates support UTF-8, BOM-marked Unicode and GBK.

Use **Copy report** or **Export diagnostics** to save a text report. The exported file omits estate and preset names and masks common absolute Windows paths. Mod names, versions, logs and other private details may remain. **Review copied or exported material before sharing.**

<a id="settings"></a>

## 19. Settings and data locations

[Contents](#contents) · [简体中文](guide.zh-CN.md#settings)

Starting with v0.1.7, open **Settings** and click **GitHub** at the top right to visit the [project repository](https://github.com/harlan-pz/darkest-mod-studio) in your browser. **User guide** opens this guide in English. In the Chinese interface, **使用说明** opens the [Chinese guide](guide.zh-CN.md).

In **Settings → Appearance**, choose standard or compact lists and an amber or ice-blue accent. Below are [sorting rules](#sort), [installation backups](#import) and game setup. **Scan log** shows local and Workshop totals and warnings. These totals include disabled mods.

![Appearance, sorting rules, installation backups and automatic backup retention](screenshots/settings-en.png)

The default for **Automatic backups** is unlimited. Choose the most recent 5, 10, 20 or 50 per slot per Steam account. Rotation happens only after another automatic backup succeeds. Manual, protected and legacy copies remain.

Under **Launcher data**, click **Open** to visit `%LOCALAPPDATA%\DarkestModStudio`.

| File or folder | Purpose |
| --- | --- |
| `studio.json`, `studio.previous.json` | Current and previous settings for presets, links, favorites, dependencies and preferences |
| `backups` | Full campaign slot backups |
| `exports` | Exported lists, packs and reports |
| `launches` | Launch lists |
| `upgrades` | Pre-upgrade settings backups |

Local mod installation backups and the original SDL2.dll backup are in the game directory. See [Import](#import) and [Engine](#engine).

<a id="faq"></a>

## 20. Troubleshooting

[Contents](#contents) · [简体中文](guide.zh-CN.md#faq)

| Problem | What to check first |
| --- | --- |
| Missing campaign or account | Sign in to the right Steam account, run the game once, exit, wait for sync and check again. Separate non-Steam saves are outside this list. |
| Workshop folder exists but content is missing, blue text appears or a font disappears | Check subscription, enabled state, downloads, dependencies and font patch priority. Use [diagnostics](#diagnostics) to identify skips. Files on disk alone cannot prove a successful mount. |
| Sunward Isles fails to load | Check the main mod and patches. Enable **Color of Madness** under Mods & DLC. For existing saves, back up and save the DLC change first. Rescan and check mounts. |
| Strong Start reports a template error | Compare roster and quest providers in [Starting templates](#start), especially if different mods override the two files. Templates cannot reinitialize an existing save. |
| Nested local mod or duplicate title | When offered a move to the top level of `mods`, verify the actual folder first. This moves files and stops on a name collision. Resolve duplicate local titles before rescanning. |
| Unresolved skills, quirks, effects or manifest size differences | Check versions, manual edits, requirements and DLC. Test in a duplicate preset and an empty slot before disabling content in an existing campaign. |
| Save changed or editing unavailable | Exit, wait for sync and rescan. Confirm the party is in town, the format is readable and no pending rules or DLC edits remain. |
| Want to undo an import | Undo the order in the library, reinstall updated files from installation backups, or restore game progress from a campaign backup. These are separate operations. |

[Contents](#contents) · [中文版](guide.zh-CN.md) · [Project home](../README.en.md)
