# Darkest Mod Engine 1.0.4

DME 是《暗黑地牢 1》Steam Windows x64 Build 27064903 的本地扩展框架。Lua 5.4.8 已嵌入 SDL2，玩家无需另装解释器、DDX 或 Mod Loader。当前 API 1 覆盖单件饰品掉落与入库、原生提示框、庄园饰品栏和战斗帧。其他场景或不同游戏构建需要增加原生适配。

## 安装与升级

1. 退出游戏，备份战役。在配套 Darkest Mod Studio 的「引擎扩展」中卸载旧 DME 并恢复原版，首次安装可跳过此步。
2. 点击「一键安装 DME」。[安装器](../../apps/mod-studio/src-tauri/src/engine.rs) 校验游戏版本，备份原始 `_windows/win64/SDL2.dll` 到游戏目录 `DME/SDL2.original.dll`，记录摘要和许可并校验替换结果。保留 Darkest.exe。需要常规 VC++ x64 运行库。
3. 各模组单独放入游戏的 mods 目录。重新扫描，将需要的模组加入方案。只启用可信模组。引擎按游戏挂载列表加载脚本，不读取存档决定安装位置。退出游戏后「卸载并恢复原版」校验并还原原 DLL，遇到未知文件停止。卸载不移除模组内容，不能撤销已经保存的战役变更。

[Random Trinkets](../../mods/RandomTrinkets/) 需同步升级到 Lua 版。保留 `added_buffs` 和原生 Buff ID。旧版协议 3/4 的专用二进制解释器已经退出引擎，旧的数据包单独放进新框架不会运行。旧版通用 `dme/loot.ini` v1 仍可使用。不要同时挂载新旧同名包。

启动器 0.1.3 可通过进程环境变量 `DMS_MOUNT_REPORT` 指定本地快照路径。游戏挂载列表发生变化时，扩展通过临时文件替换快照，首行写进程号和数量，后续各行按顺序写来源和名称，字段用制表符分隔。未取得有效快照时启动器显示未核实。此功能无需启用 Lua 玩法模组。

## 分层

| 位置 | 责任 |
| --- | --- |
| [steam.c](steam.c) | 识别可执行文件、跟踪游戏已挂载项目、发现本地和同库工坊目录、写入首次生成的掉落 |
| [runtime.h](runtime.h) | 清单、模块读取、独立 Lua 状态、回调分发、权限和配额 |
| [catalog.h](catalog.h) | 按挂载顺序解析内容目录、静态饰品定义、关联 Buff 类型、中英文编译名称与图标。只提供数据，玩法和材料策略由独立脚本处理 |
| [rewards.h](rewards.h) | 识别任务列表及当前任务的原生奖励，预览和结算共用物品的附加效果 |
| [acquire.h](acquire.h) | 对比标准饰品箱、背包和装备中的白板数量，保护换装及回城转存，向已授权脚本分发新增单件 |
| [inventory.h](inventory.h) | 读取附有 Buff 的饰品快照，两次点击之间保存并复核库存交易 |
| [tooltip.h](tooltip.h) | 获取本次提示框的行和 Alt 状态，校验替换行并保留行样式 |
| [combat.h](combat.h) | 战斗和效果快照，生命、压力、持续伤害和效果参数操作 |
| [panel.h](panel.h)、[graphics.h](graphics.h)、[paint.h](paint.h)、[gl.h](gl.h) | 定位原生饰品栏、输入分发、图形原语、字体、PNG 和 OpenGL 合成 |
| [SDK](sdk/README.md) | API 1 约定及独立的只读示例 |
| [回归用例](../../tests/dme/) | 新旧随机结果对照、宿主隔离、战斗与提示框模拟。旧 C 实验与 0.7 基准只参与测试 |

本地按挂载标题匹配，工坊按挂载数字 ID 定位到同 Steam 库的 workshop/content/262060。清单只接受扁平 ASCII 字符串字段。脚本或配置修改后重启游戏。诊断见游戏目录 dme.log。面板需要原版布局和 OpenGL 3.0，异形布局或焦点丢失时关闭。提示框仍使用原生文本排版，具体语言由内容作者适配。

## 构建

在仓库根目录、MSVC x64 开发命令环境中运行。需要 Python、CMake、Ninja、Rust 和 pnpm。使用官方 SDL2 2.30.9 的发布源码，输出目录须为新目录。脚本校验 SDL 和 [Lua 5.4.8 原始归档](https://www.lua.org/ftp/) 的 SHA-256。Lua 源码和许可位于 vendor。生成 DLL 和合并许可后再编译启动器。

```powershell
python -B packages/dme/build_steam.py SDL2-2.30.9.tar.gz output/dme-build
$env:DMS_REQUIRE_DME = '1'
pnpm.cmd desktop:build
cargo test --release --manifest-path apps/mod-studio/src-tauri/Cargo.toml engine::
```

可额外设置 DME_TEST_GAME 指向支持的 Steam 安装目录并向测试命令追加 `-- --include-ignored`。安装恢复测试只操作临时副本。不要在游戏更新后绕过版本检查。需重新验证所有原生结构、函数、渲染与输入行为。
