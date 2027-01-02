# Darkest Mod Studio

[MIT](LICENSE) · [Code signing policy](SIGNING.md) · [Privacy](SIGNING.md#privacy-policy) · [Windows builds](https://github.com/harlan-pz/darkest-mod-studio/actions/workflows/windows.yml)

简体中文 · [English](README.en.md)　|　[下载 v0.1.17 · Windows x64](https://github.com/harlan-pz/darkest-mod-studio/releases/tag/v0.1.17) · [发布记录](https://github.com/harlan-pz/darkest-mod-studio/releases)

为《暗黑地牢 1》Steam 版制作的非官方桌面启动器。把常用的几十个模组排好顺序，保存成一套方案。下次开局只需选中方案和空槽，已有战役也可以各用一套模组。

**[完整中文图文手册](docs/guide.zh-CN.md)** · [English user guide](docs/guide.en.md)　|　v0.1.17 · 20 节 · 每种语言 35 张截图

[新建战役与 Strong Start](docs/guide.zh-CN.md#start) · [切换战役方案](docs/guide.zh-CN.md#campaigns) · [智能排序](docs/guide.zh-CN.md#sort) · [导出整合包](docs/guide.zh-CN.md#export) · [安装与导入](docs/guide.zh-CN.md#import) · [存档修改](docs/guide.zh-CN.md#editor) · [备份恢复](docs/guide.zh-CN.md#backups) · [启动诊断](docs/guide.zh-CN.md#diagnostics)

![战役大厅，左侧选存档，右侧查看方案、难度、DLC 和启动选项](docs/screenshots/campaigns-zh.png)

> 截图取自 v0.1.6 和 v0.1.7 界面，使用虚构战役、模组和示例图标。游戏、DLC 和模组需自行安装。

## 下载与更新

在 [v0.1.17 发布页](https://github.com/harlan-pz/darkest-mod-studio/releases/tag/v0.1.17) 的 **Assets** 下下载 [Darkest-Mod-Studio-0.1.17-x64-setup.exe](https://github.com/harlan-pz/darkest-mod-studio/releases/download/v0.1.17/Darkest-Mod-Studio-0.1.17-x64-setup.exe)。本版**未签名**，Windows 可能会提示发布者未知。要核对下载是否完整，在下载目录打开 PowerShell，运行以下命令，将结果与 [SHA256SUMS.txt](https://github.com/harlan-pz/darkest-mod-studio/releases/download/v0.1.17/SHA256SUMS.txt) 比较。校验值不能证明发布者身份。

```powershell
Get-FileHash .\Darkest-Mod-Studio-0.1.17-x64-setup.exe -Algorithm SHA256
```

**旧档读不出来？** 0.1.1 修复了部分战役含子目录时无法读取的问题。保留 `backup`、`plot_crimson_court_1`、`plot_crimson_court_2` 等目录，等 Steam 云同步完成后点击 **重新扫描**。启动器从槽位根目录识别当前战役，整槽备份和恢复会保留子目录。如果只剩自动备份，启动器不会把它当作当前战役或允许在该槽新建战役。

## 0.1.17 使用提示

[查看本版更新说明](release/notes/v0.1.17.md) · [历次更新](https://github.com/harlan-pz/darkest-mod-studio/releases)

修复了勾选 **跳过老路** 后首次进镇时驿站马车没有新英雄的问题。新建战役进镇后，打开左下角的驿站马车，将瘟疫医生和修女拖入右侧名册即可组成四人队。本次修复只对新建战役生效，已有存档不会补发英雄。

如果 DME 安装按钮不可用，打开[引擎扩展](docs/guide.zh-CN.md#engine)，核对本机 Build、支持的 Build 和失败文件。点击 **复制诊断报告** 即可分享检查结果。新版允许 `steam_appid.txt` 带 UTF-8 BOM 和首尾空白，保留原有程序与 DLL 校验。

大量模组加载时，实际挂载数量会显示为待核实，直到游戏进入可操作阶段。Steam 工坊初始化最多等待 30 秒，首次明确漏载且尚未读档时可自动重试一次。未下载完成的模组会提示，玩家仍可确认启动。

所有启动预检问题（包括红色错误）均可点 **仍然启动**。如自定义开局无法生成，可由游戏自行创建战役。开局模板现支持 GBK 等中文编码。

在空槽用 **0 个模组** 开局时，启动器会保留所选 DLC，本次忽略方案中残留的未匹配名称。仍在启用列表中的缺失模组，包括尚未下载的工坊项目，会提示风险，确认后仍可启动。

已启用的本地模组仍提示缺失时，点 **重新扫描并匹配**。如果旧名称能唯一匹配已启用的本地模组，启动器会清除重复提示。若方案仍有缺失，但存档原清单能完整匹配，可点 **本次沿用存档模组**，核对数量和顺序后继续。默认保留原关联。

**本地模组被跳过？** 升级后重新扫描。启动器会保留 XML 标题首尾的空格。若启动检查提示目录名可能导致漏载，退出游戏，点 **修复目录名** 并核对新旧名称。已有方案和排序会随目录名更新。

**看到缺少前置或异常退出提示？** 先区分手动指定的前置和折叠的静态检查线索。保留本地修改版时，无需仅因提示就启用工坊原版。[启动诊断](docs/guide.zh-CN.md#diagnostics) 会区分疑似启动闪退、进入游戏后异常和退出时异常，并显示运行时长与退出码。

同名模组可以一起导出。压缩包和备份目录可原样保留，缺失项只保留清单。整合包不再设置文件大小、总容量或数量的固定上限。

整合包默认跳过 BAT、EXE、DLL 等文件，可按需包含。导出前可查看文件数和可用空间、更改目录。传输时可查看进度和取消。

- 本版内置 DME 1.0.4。已有旧引擎时，请退出游戏并备份战役，在 **引擎扩展** 先卸载旧版、恢复原版，再安装新版。配合 Random Trinkets 1.0.4 可在领取前查看宝箱和任务饰品词条。
- 打开**设置**，点击右上角的 **GitHub** 查看项目源码，或点击**使用说明**打开与当前界面语言对应的[图文手册](docs/guide.zh-CN.md#settings)。
- 也可以下载 [免安装版](https://github.com/harlan-pz/darkest-mod-studio/releases/download/v0.1.17/Darkest-Mod-Studio-0.1.17.exe)。两种版本共用本机配置。升级前退出旧版，新版首次扫描会将旧配置备份到 `%LOCALAPPDATA%\DarkestModStudio\upgrades\before-0.1.17`。
- 所有启动都在战役大厅最后确认。新战役默认选中当前难度可用的已安装 DLC。自定义开局通过 Steam 的存储接口写入空槽。请先登录 Steam 并等待同步完成。
- **智能排序** 可以预览优先级、锁定位置、调整补丁规则。排序建议不能保证模组兼容。**导出** 默认仅分享启用项，可改为完整库排序。支持排序 JSON、轻量整合包、完整离线整合包。只分享获准分发的文件，谨慎安装包含脚本的模组。
- 缺失的工坊模组可从大厅或方案页打开订阅，下载完成后重新扫描。启动前检查工坊就绪状态并提示模组变动。**启动诊断** 可以核对清单、存档和日志，导出报告。实际挂载核对需要 DME 1.0.4。分享前请检查日志内容。

## 第一次开局

1. 在 Windows x64 上登录 Steam，安装《暗黑地牢 1》，等待创意工坊下载完成。建议先从 Steam 运行一次游戏，退出后等待云同步结束。
2. 运行上方安装包并打开启动器。程序会自动查找 Steam 库。检测失败时选择游戏目录 `DarkestDungeon`。右上角的 **English** 可直接切换语言。
3. 打开 **预设方案 → 新建方案**，点击 **编辑模组**。在模组库筛选后按 **Ctrl+A** 选中结果，右键批量启用。拖动整行调整优先级，排在上面的模组优先。
4. 回到 **战役大厅 → 新建战役**，选择一个 Steam 空槽，核对开局方案。可填写庄园名、选择难度和 DLC，再确认启动。

继续旧档时，未关联方案的战役默认沿用存档记录的模组与顺序。要改用另一套配置，在 **模组配置 → 启动方案** 中选择预设，先检查将要增加或停用的模组。

## 管理模组和预设

![模组库的加载顺序、筛选、收藏与详情预览](docs/screenshots/mods-zh.png)

- **浏览和排序**　搜索名称、标签、职业或工坊 ID。查看图片、文件和依赖。支持多选、分组、收藏、置顶、置底、指定位置、撤销与重做。停用模组会保留它在“全部”中的位置，点击“未启用置低”才统一移到末尾。
- **切换和分享**　点击方案卡片选中方案，点击“编辑模组”进入模组库。可[导入或导出排序和整合包](docs/guide.zh-CN.md#export)，也支持官方 v3 方案及游戏 v1 启动配置。仅分享 JSON 时，接收方需另装模组。

![预设方案卡片，可复制、重命名和导出](docs/screenshots/presets-zh.png)

## 哪个模组会生效？

在 **冲突检查 → 功能** 中搜索模组、功能或文件。下图中，优先级第 6 的模组把饰品栏设为 3 格，第 9 的模组设为 6 格。点第 9 项的 **模拟优先使用**，同时核对背包和商店会少几格。满意后再点 **应用到方案**，也可以取消模拟。

![冲突检查对比两个模组的饰品栏、探险背包和饰品商店上限](docs/screenshots/conflicts-zh.png)

**外观** 可在资源齐全时预览静态皮肤。**源文件与优先级** 可查看具体文件。相同文件默认折叠，缺少前置、重复定义等问题请单独核对。脚本、运行时合并和实际动画仍需进游戏确认。

## 炼金词条与图鉴

在 **炼金词条** 搜索名称、触发条件或 ID，按功能、常驻、条件筛选 72 个词条。点选基底饰品可以反查适用词条。下图的「坚守」在守护队友期间受到单体攻击并掉血后触发，直击和代挡都算。再次触发会刷新两回合的持续时间。

![坚守的触发条件、品质效果、潜力消耗和适用饰品](docs/screenshots/alchemy-zh.png)

查看图鉴无需安装 DME。左侧还可打开 **饰品图鉴**、**怪物图鉴** 和 **Boss 图鉴**。

要在游戏中使用随机词条，请先退出游戏、备份战役，确认是 Steam Windows x64 Build `27064903`。在 **引擎扩展 → 一键安装 DME** 安装随启动器提供的 [DME 1.0.4](packages/dme/)，这一步会备份并替换游戏目录的 `SDL2.dll`。再按 [Random Trinkets 1.0.4 安装说明](mods/RandomTrinkets/) 单独安装模组，重新扫描并加入战役方案。已有词条的战役请保持模组启用。同名饰品出现多组候选时，请到炼金工坊按位置核对。

## 战役与存档

| 操作 | 使用说明 |
| --- | --- |
| 新战役 | “跳过老路”和“开局解锁全部设施”是两个独立选项。只跳过老路会保留正常设施解锁进度。 |
| 游戏规则 | 明耀和极暗可以调整部分高级规则。狱火与血月锁定高级规则，血月要求启用猩红庭院。 |
| 旧战役 | 无法重设难度。可追加 DLC，已启用的 DLC 不能直接关闭。 |
| 存档修改 | 在城镇中退出游戏后，可编辑资源、英雄姓名、经验、压力、生命、装备等级、美德和怪癖。支持当前战役的模组怪癖，缺少译文时回退到另一种语言或 ID。 |
| 备份和恢复 | 从“备份记录”恢复整个槽位。删除战役前会先备份。恢复会覆盖此后进度。 |

**修改存档前请退出游戏，等待 Steam 云同步结束，并另存一份重要存档。** 移除内容模组可能导致旧战役无法加载。先在空槽测试大幅变动的方案。可在 **设置** 打开管理器数据目录 `%LOCALAPPDATA%\DarkestModStudio`，其中 `backups` 保存备份，`exports` 保存导出文件。

## 从源码构建

在 Windows x64 上准备 Node.js 22、pnpm 11.19.0、Rust stable MSVC、Visual Studio C++ 生成工具、Windows SDK 和 WebView2。进入仓库根目录运行以下命令。

```powershell
pnpm.cmd install --frozen-lockfile
pnpm.cmd check
pnpm.cmd desktop:dev
```

需要内置引擎时，请先按 [DME 构建步骤](packages/dme/README.md#构建) 编译经过校验的源码并设置环境变量 DMS_REQUIRE_DME=1。退出开发窗口后运行 `pnpm.cmd desktop:installer` 生成 NSIS 安装包，位于 `apps/mod-studio/src-tauri/target/release/bundle/nsis/`。前端使用 React 和 TypeScript，桌面端使用 Tauri 2 和 Rust。此项目与 Red Hook Studios 及 Valve 无隶属关系。
