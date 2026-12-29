# Darkest Mod Studio

[MIT](LICENSE) · [Code signing policy](SIGNING.md) · [Privacy](SIGNING.md#privacy-policy) · [Windows builds](https://github.com/harlan-pz/darkest-mod-studio/actions/workflows/windows.yml)

v0.1.0 is unsigned. We are applying for SignPath Foundation code signing.

[简体中文](README.md) · English　|　[Download for Windows x64](https://github.com/harlan-pz/darkest-mod-studio/releases/latest) · [Releases](https://github.com/harlan-pz/darkest-mod-studio/releases)

An unofficial desktop launcher for the Steam edition of **Darkest Dungeon I**. Sort your mods once and save the load order as a preset. Start a new estate with the entire preset, or link different presets to different campaigns.

![Campaigns showing the selected estate, linked preset, difficulty and DLC](docs/screenshots/campaigns-en.png)

> Screenshots show the launcher with fictional campaigns, sample mods and illustrative icons. Install the game, DLC and mods separately.

## Changes in 0.1.1

Campaigns can contain automatic backups and Crimson Court progress folders. Inspect mod conflicts by feature, preview static skins, and compare proposed load orders. Browse monster, trinket and alchemy reference tabs independently of the game extension.

In-game alchemy requires [Random Trinkets 1.0.2](mods/RandomTrinkets/) and [DME 1.0.1](packages/dme/). DME backs up and replaces the original SDL2.dll on Steam Windows x64 build 27064903. Back up your campaign and keep the mod enabled after rolling items. Some new content is in Simplified Chinese.

## Start your first campaign

1. On Windows x64, sign in to Steam and install Darkest Dungeon I. Let Workshop downloads finish. Launch the game once through Steam, exit and let Steam Cloud sync.
2. Run the installer linked above. If automatic detection fails, select your `DarkestDungeon` folder. Click **English** in the upper-right corner to switch from Simplified Chinese.
3. Open **Presets → New preset**, then **Edit mods**. Filter the library, press **Ctrl+A** to select the results and right-click to enable them together. Drag a row to move it. The top mod has the highest priority.
4. Choose **Campaigns → New campaign**, select an empty Steam slot and review the starting preset. Pick your estate name, difficulty and DLC, then confirm the launch.

An existing campaign without a linked preset keeps its recorded mods and load order. To change it, select a linked preset on the **Launch** tab and review which mods will be added or removed.

## Organize and share load orders

![Mod library with priorities, favorites, filters and a preview panel](docs/screenshots/mods-en.png)

- **Browse and reorder.** Search by name, tag, class or Workshop ID. Inspect images, files and dependencies. Select multiple mods, group them, mark favorites or move them to a specific position. Undo and redo are available. Disabled mods keep their place in **All** until you choose **Disabled last**.
- **Review conflicts.** Check duplicate IDs, file overrides, manual dependencies and some missing references. Overrides can be intentional. These checks cannot guarantee script compatibility.
- **Share presets.** Click a card to select it or **Edit mods** to open the library. Import and export v3 presets or v1 launch configurations. The JSON contains references, so recipients still need the mods installed.

![Preset cards with duplicate, rename and export actions](docs/screenshots/presets-en.png)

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
