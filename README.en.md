# Darkest Mod Studio

[MIT](LICENSE) · [Code signing policy](SIGNING.md) · [Privacy](SIGNING.md#privacy-policy) · [Windows builds](https://github.com/harlan-pz/darkest-mod-studio/actions/workflows/windows.yml)

[简体中文](README.md) · English　|　[Download v0.1.17 · Windows x64](https://github.com/harlan-pz/darkest-mod-studio/releases/tag/v0.1.17) · [Releases](https://github.com/harlan-pz/darkest-mod-studio/releases)

An unofficial desktop launcher for the Steam edition of **Darkest Dungeon I**. Sort your mods once and save the load order as a preset. Start a new estate with the entire preset, or link different presets to different campaigns.

**[Illustrated user guide](docs/guide.en.md)** · [中文图文手册](docs/guide.zh-CN.md)　|　v0.1.17 · 20 chapters · 35 screenshots per language

[New campaigns & Strong Start](docs/guide.en.md#start) · [Switch presets](docs/guide.en.md#campaigns) · [Smart sort](docs/guide.en.md#sort) · [Export packs](docs/guide.en.md#export) · [Install & import](docs/guide.en.md#import) · [Edit saves](docs/guide.en.md#editor) · [Backups](docs/guide.en.md#backups) · [Diagnostics](docs/guide.en.md#diagnostics)

![Campaigns showing the selected estate, linked preset, difficulty and DLC](docs/screenshots/campaigns-en.png)

> Screenshots show v0.1.6 and v0.1.7 with fictional campaigns, sample mods and illustrative icons. Install the game, DLC and mods separately.

## Download and upgrade

Download [Darkest-Mod-Studio-0.1.17-x64-setup.exe](https://github.com/harlan-pz/darkest-mod-studio/releases/download/v0.1.17/Darkest-Mod-Studio-0.1.17-x64-setup.exe) under **Assets** on the [v0.1.17 release page](https://github.com/harlan-pz/darkest-mod-studio/releases/tag/v0.1.17). This build is **unsigned**. Windows may report an unknown publisher. To check the download, open PowerShell in the download folder and compare the result below with [SHA256SUMS.txt](https://github.com/harlan-pz/darkest-mod-studio/releases/download/v0.1.17/SHA256SUMS.txt). A matching checksum cannot verify the publisher’s identity.

```powershell
Get-FileHash .\Darkest-Mod-Studio-0.1.17-x64-setup.exe -Algorithm SHA256
```

**Missing a campaign?** Version 0.1.1 fixes a read failure affecting saves with subfolders. Leave `backup`, `plot_crimson_court_1` and `plot_crimson_court_2` in place, let Steam Cloud sync and click **Rescan**. The launcher reads the current campaign from the slot root and preserves nested folders during full backups and restores. A slot containing only a backup stays unavailable for new campaigns.

## Using version 0.1.17

[Release notes](release/notes/v0.1.17.md#english-release-notes) · [Earlier releases](https://github.com/harlan-pz/darkest-mod-studio/releases)

Fixed an empty Stage Coach on the first visit to the Hamlet when **Skip the Old Road** is enabled. In a new campaign, open the Stage Coach in the lower left and drag the Plague Doctor and Vestal into the roster on the right to complete your party of four. The fix applies to new campaigns only. Existing saves receive no extra recruits.

If **Install DME** is disabled, open [Engine](docs/guide.en.md#engine) to compare the installed and supported builds and see which files failed verification. Select **Copy report** to share the results. Studio now accepts a UTF-8 BOM and surrounding whitespace in `steam_appid.txt`. Executable and DLL checks are unchanged.

For large loadouts, intermediate mount counts remain pending until the game becomes interactive. Steam Workshop initialization waits up to 30 seconds and may retry early, confirmed Workshop skips once. Pending downloads are reported and you can still launch.

Choose **Launch anyway** for any preflight issue, including red errors. If a custom opening cannot be generated, the game can create the campaign. Starting templates now support legacy Chinese encodings such as GBK.

An empty slot with **0 mods** keeps your selected DLC and ignores leftover names in the preset for this launch. Enabled mods that are missing, including pending Workshop downloads, are reported as warnings, and you can still launch.

If an enabled local mod still appears as missing, choose **Rescan and match**. Studio clears an outdated entry when the title uniquely matches that enabled local mod. If the preset still has missing entries and the entire saved list matches, select **Use saved mods this time**. Review the count and order before launching. The current link stays in place by default.

**Local mod skipped?** Rescan after upgrading. Studio preserves leading and trailing spaces in XML titles. If a launch check flags a folder name, close the game and choose **Fix folder name**. Review the proposed change. Studio updates your presets and sorting rules along with the folder.

**Dependency warning or unexpected exit?** Check whether the dependency was set manually. A static hint alone is no reason to enable a Workshop copy alongside a customized local mod. [Launch diagnostics](docs/guide.en.md#diagnostics) now shows runtime and exit codes and can distinguish problems during startup, play and shutdown.

Export same-title mods together and keep nested archives and backups. Missing mods remain in the list. Fixed pack size and count limits have been removed.

Packs skip BAT, EXE and DLL files by default. Review optional files, check space, choose a destination and track or cancel transfers.

- This release includes DME 1.0.4. Exit the game and back up your campaign. In **Engine**, restore the original files before installing the new engine. Pair it with Random Trinkets 1.0.4 to preview chest and quest affixes before claiming them.
- In **Settings**, click **GitHub** to view the source code or **User guide** to open the [illustrated guide](docs/guide.en.md#settings) in the current interface language.
- The [standalone executable](https://github.com/harlan-pz/darkest-mod-studio/releases/download/v0.1.17/Darkest-Mod-Studio-0.1.17.exe) shares settings with the installed app. Close older versions before upgrading. The first scan backs up existing settings under `%LOCALAPPDATA%\DarkestModStudio\upgrades\before-0.1.17`.
- Confirm every launch in Campaigns. New campaigns select eligible installed DLC by default. Custom starts register the new files in an empty Steam slot. Sign in and let Steam finish syncing first.
- Preview smart sorting, pin positions and set patch priorities. Suggestions cannot guarantee compatibility. Export enabled mods by default or include the full library order. Choose order JSON, a light pack or an offline pack. Share only files you may redistribute. Install scripts only from trusted sources.
- Open missing Workshop items from Campaigns or Presets and rescan after downloading. Launch checks cover Workshop readiness and changes since the last campaign session. Diagnostics compares the loadout, save and game log and exports a text report. Verifying actual mounts requires DME 1.0.4. Review reports before sharing.

## Start your first campaign

1. On Windows x64, sign in to Steam and install Darkest Dungeon I. Let Workshop downloads finish. Launch the game once through Steam, exit and let Steam Cloud sync.
2. Run the installer linked above. If automatic detection fails, select your `DarkestDungeon` folder. Click **English** in the upper-right corner to switch from Simplified Chinese.
3. Open **Presets → New preset**, then **Edit mods**. Filter the library, press **Ctrl+A** to select the results and right-click to enable them together. Drag a row to move it. The top mod has the highest priority.
4. Choose **Campaigns → New campaign**, select an empty Steam slot and review the starting preset. Pick your estate name, difficulty and DLC, then confirm the launch.

An existing campaign without a linked preset keeps its recorded mods and load order. To change it, choose a preset under **Mods & DLC → Launch preset** and review which mods will be added or removed.

## Organize and share load orders

![Mod library with priorities, favorites, filters and a preview panel](docs/screenshots/mods-en.png)

- **Browse and reorder.** Search by name, tag, class or Workshop ID. Inspect images, files and dependencies. Select multiple mods, group them, mark favorites or move them to a specific position. Undo and redo are available. Disabled mods keep their place in **All** until you choose **Disabled last**.
- **Share presets.** Click a card to select it or **Edit mods** to open the library. [Share order JSON or packs](docs/guide.en.md#export), or exchange v3 presets and v1 launch files. JSON recipients need to install the referenced mods separately.

![Preset cards with duplicate, rename and export actions](docs/screenshots/presets-en.png)

## Which mod takes priority?

Open **Conflicts → Gameplay** and search by feature, mod or file. Here, mod #6 allows three trinket slots and #9 allows six. Click **Preview first** on #9 to see how the same change would also shrink the expedition bag and the store. Choose **Apply to profile** to keep the new order or **Cancel preview** to leave it unchanged.

![Two mods set different limits for equipped trinkets, the expedition bag and the trinket store](docs/screenshots/conflicts-en.png)

**Appearance** can preview static skins when the required assets are available. Expand **Files & priority** to inspect sources. Identical files are collapsed by default. Check missing dependencies and duplicate definitions separately. Verify scripts, runtime merges and animations in the game.

## Alchemy Affixes and codices

Search the 72 entries in **Alchemy Affixes** by name, condition or ID. Filter by **Special**, **Passive** or **Conditional**, or select a base trinket to see eligible affixes. In this example, *guarded* triggers when a hero guarding an ally loses health to a single-target attack. Direct hits and intercepted hits both count. A new trigger refreshes the two-round duration.

![The guarded affix with effects by quality, potential costs and eligible base trinkets](docs/screenshots/alchemy-en.png)

You can browse the affixes, trinkets, monsters and bosses without installing DME. Some affix descriptions and game content are in Simplified Chinese.

For in-game rolls, exit the game, back up your campaign and check that you have Steam Windows x64 build `27064903`. Choose **Engine → Install DME** to install the included [DME 1.0.4](packages/dme/). This backs up and replaces the game’s `SDL2.dll`. Install [Random Trinkets 1.0.4](mods/RandomTrinkets/) separately, rescan and enable it in your campaign preset. Keep the mod enabled for campaigns with rolled trinkets. If a tooltip lists several possible effects for items with the same name, check the item by position in the alchemy workshop.

## Campaigns and saves

| Task | What to expect |
| --- | --- |
| New campaign | Skip the Old Road and unlock all buildings independently. Skipping the road alone preserves normal building progression. |
| Rules | Radiant and Darkest allow custom rules. Stygian and Bloodmoon lock advanced rules. Bloodmoon requires the Crimson Court. |
| Existing campaigns | Difficulty stays fixed. You can add DLC, but cannot directly disable content already enabled. |
| Save editor | Exit the game in the Hamlet to edit resources, hero names, XP, stress, health, equipment levels, virtues and quirks. The editor reads quirks from active mods. Missing translations fall back to the other language or the original ID. |
| Backups | Restore a full slot from **Backups**. Deleting a campaign creates a backup first. Restoring replaces later progress. |

**Exit the game, wait for Steam Cloud to sync and keep a separate copy of important saves before editing.** Removing content mods can make a campaign unplayable. Test major load order changes in an empty slot first. Open the launcher data folder from **Settings**. Backups and exports live in `backups` and `exports` under `%LOCALAPPDATA%\DarkestModStudio`.

## Build from source

To include the engine, first follow the [DME build steps](packages/dme/README.md#构建) in an x64 MSVC developer shell and set DMS_REQUIRE_DME=1 before building the launcher.

Use Windows x64 with Node.js 22, pnpm 11.19.0, stable Rust for MSVC, Visual Studio C++ Build Tools, the Windows SDK and WebView2. Run these commands from the repository root.

```powershell
pnpm.cmd install --frozen-lockfile
pnpm.cmd check
pnpm.cmd desktop:dev
```

Close the development window and run `pnpm.cmd desktop:installer` to build the NSIS installer in `apps/mod-studio/src-tauri/target/release/bundle/nsis/`. The UI uses React and TypeScript. The desktop application uses Tauri 2 and Rust. This project is independent of Red Hook Studios and Valve.
