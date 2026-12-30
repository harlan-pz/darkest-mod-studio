# DME Lua API 1

把 [InventoryExample](InventoryExample/) 复制到游戏 mods 目录，在启动器重新扫描并启用。庄园饰品栏展开时，左侧会显示附有 Buff 的库存饰品数。示例只申请 ui 权限，未订阅任何写入事件。测试新脚本请先备份并使用独立战役。

## 文件约定

沿用游戏的 project.xml。扩展入口是 [dme/manifest.json](InventoryExample/dme/manifest.json)，所有字段必填，使用 UTF-8 无 BOM，值为非空可打印 ASCII 字符串，不接受转义、嵌套、重复或未知字段。总长度小于 2048 字节。id 仅用英数、下划线和连字符，最长 63 字节。本地 title 与 project.xml 的 Title 完全相同。api 填字符串 1，version 为模组版本，entry 为相对 dme 的 .lua 文件名。permissions 用空格分隔。

游戏切换已挂载列表时释放旧实例，按挂载顺序重建。同 id 只加载第一个成功实例，上限 16 个。各自拥有 Lua 状态、模块缓存、回调和随机数流。出错的实例停止处理后续事件，失败信息写在游戏目录 dme.log。回调各自只能注册一次，均在游戏线程同步执行。脚本不能阻塞。出错前已经提交的原生操作不会自动回滚。

## 通用接口

- `DME.id` 和 `DME.api` 是当前模组 ID 和数字 1。
- `DME.on(event, fn)` 在初始化时注册回调。启动模块及依赖通过 `DME.require("scripts/file.lua")` 读取文本源码并缓存返回值。无返回值时缓存 true。避免循环引用。
- `DME.read("path")` 读取本模组 dme 目录下的文件，返回二进制字符串。入口和读取共用 64 次初始化额度，每个文件最多 1 MiB。路径使用英数、下划线、点、连字符和正斜线。禁止上级目录、绝对路径和重解析点。
- `DME.random(n)` 返回 [0,n) 内的整数。参数为 1 至 2147483647。`DME.hash(id)` 返回游戏使用的无符号 32 位标识。
- 支持受限的基础库、string、table、math、utf8。没有 io、os、debug、package、动态库、字节码和任意文件加载。单实例 Lua 内存上限 20 MiB。初始化、面板、普通回调分别约 500 万、1000 万、150 万条 Lua 指令。配额不等价于进程隔离，脚本仍可显著影响性能和游戏数据。只运行可信来源的模组。

## 事件与权限

| 事件 | 权限 | 输入与返回 |
| --- | --- | --- |
| loot.generated | loot | 收到单件饰品 ID，返回 nil 放行，或返回 1 至 32 个已定义的非零 Buff 哈希。第一个返回有效数组的模组生效。处理战利品区没有附加效果的物品，包括读档时未领取的掉落。1.0.4 支持开箱时复用的空效果数组 |
| quest.reward | loot 和 inventory.write | DME 1.0.4 增加，先检查 `DME.quest_rewards`。输入与返回同 loot.generated。处理城镇任务列表和当前远征的任务奖励，已有附加效果的饰品跳过。回调中的 DME.random 使用按整批奖励和位置派生的独立随机流 |
| trinket.acquired | loot 和 inventory.write | DME 1.0.2 增加，先检查 `DME.acquisitions`。输入与返回同 loot.generated，限新增到标准饰品箱或探险背包的单件白板，已有附加效果不触发。庄园写入后调用原生保存 |
| tooltip | tooltip | 收到原生行字符串数组和 Alt 布尔值。返回 nil 放行或 1 至 32 行新字符串，每行最多 383 字节。第一个替换结果生效。原始行长达到 240 字节则跳过 |
| trinket_inventory | ui | 收到输入表并重绘。只在庄园原版饰品栏完全展开且游戏有焦点时工作 |
| panel.close | ui | 清理选择、页码和对话框状态 |
| combat.frame | combat | 收到经过校验的当前战斗快照 |
| combat.end | combat | 清理战斗内缓存和计数 |

### 已挂载饰品目录

DME 1.0.1 增加可选的 `catalog` 权限，保持 API 1。声明后可在初始化时调用一次 `local entries, stats = DME.trinkets()`。先判断函数是否存在以兼容旧引擎。entries 以 ID 为键，值包含原始 id、rarity、limit、price、set_id、hero_class_requirements、buffs 等已定义字段，以及可选的 schinese 和 english 标题。stats 以被引用的 Buff ID 为键，提供 stat_type 和 stat_sub_type。UI 的 icon 查询优先使用挂载目录，随后查原版和 DLC。

从 1.0.4 起，可以调用 `local entries, stats, labels = DME.trinkets(ids)`，传入最多 512 个原版饰品 ID 的数组。第三个返回值按 ID 提供原版的 schinese 和 english 标题，缺失字段留空。查询仍占用同一次初始化额度。

按挂载顺序读取顶层本地项目和同库 Steam 项目的标准 trinkets/*.entries.trinkets.json、shared/buffs/*.buffs.json、localization 下的中英文 loc2 / loc。还读取游戏 shared/buffs 中的引用项。脚本不能传入路径。相同 ID 首个定义优先。只读投影不包含运行时脚本和最终计算效果，无法区分多个提供相同定义的插件。单文件最多 4 MiB、合计最多 64 MiB、2048 个文件和 2048 个物品 ID，仍受 Lua VM 配额限制。未解析到的数据留空。

### 库存与交易

`DME.items([id])` 只能在面板或提示框回调中调用。返回有 1 至 32 个附加 Buff 的单件饰品数组。元素为 `{pos=1,id="...",buffs={...}}`。面板只读庄园库存。提示框还可读取英雄装备、远征背包、掉落和任务奖励，pos 只在对应容器内有效。1.0.4 对掉落、任务奖励及庄园饰品栏关闭时的库存快照标记 `preview=true`，用于在胜利结算等界面展开详情。该标记不能用于判断是否已发放。快照是副本。为节约时间建议仅在需要时查询。

请求 ui 和 inventory.write 后，在真实控件点击时调用 `DME.prepare(base, material, resultBuffs)`。传入不同位置的两个原始快照和新 Buff 数组。引擎核对来源与数量，新数组只允许使用两者现有 Buff。展示明确的消耗预览，让玩家二次点击，再调用 `DME.commit()`。原生层复核物品和缓冲区容量，写回基底，消耗一件材料并调用原版保存。两次调用都返回布尔值。仅允许一个待确认交易，关闭时失效，主动取消用 `DME.cancel()`。commit 返回 true 表示已提交保存请求。模组负责游戏规则。不要把提交成功当作磁盘写入完成的保证。

### 面板

坐标按 1280 × 720 计算，框的 x、y 为左上角，文字和图像为中心。颜色为 0xRRGGBB，透明度取 0 至 255。回调输入含 index、count、ms、hover、held、click、wheel 和 escape。控件编号 1 至 255，未命中为 0。不同模组的编号互相隔离，画布共享。多模组需自行避免占用相同位置。

- `DME.ui.hit(id,x,y,w,h)` 注册本次绘制的矩形，仅同一控件按下并松开才触发 click。后绘制的热区优先。
- `capture(open[,modal])` 控制面板输入独占。modal 为真时同时阻止原生关闭按钮。关闭前自行处理 escape。使用 `redraw(ms)` 预约下一次重绘，范围 1 至 5000 毫秒。静止时使用缓存。
- `text(cx,cy,size,maxWidth,color,text)`、`icon(itemId,cx,cy,w,h)` 和 `image(path,cx,cy,w,h)`。图像为模组内 PNG，单边最多 2304 像素。图像和图标返回是否绘制成功。
- `slice(path,cx,cy,w,h,srcTop,srcHeight,fullWidth,edge,strength,gray)` 横向三段拉伸。strength 为亮度，256 表示原亮度。
- `box(x,y,w,h,c)`、`frame(x,y,w,h,c)`、`diamond(x,y,r,c)`、`fillet(x,y,w,c)`、`pixel(x,y,c,a)`、`line(x,y,x2,y2,c,a)`。tint、wash 和 grain 与 box 相同，末尾增加透明度参数。所有绘图接口只可在面板回调内使用。

### 战斗

初始化时用 `DME.watch(prefix)` 注册要观察的效果名称前缀，每个模组最多 8 个，长度 4 至 47。只应注册自己创建的专用标记，避免更改原版或其他模组的效果。前缀检查无法证明效果归属。

战斗快照中 round、turn、stage 为原生轮次、行动序号和阶段。actor 为从 1 开始的英雄下标，0 表示敌方，-1 表示无行动者。selected 为选中的英雄下标或 0。order 和 targets 中的数字对应本场战斗的临时单位编号，可与 heroes[i].actor 比较。heroes[i] 还包括 id、hp、guard、blight、bleed 和 effects。guard 是守护者的英雄 ID，后两种状态给出层数。效果包含 name、index、stamp。不要跨帧复用下标。

以下操作只在 combat.frame 内有效。i 是英雄下标。
- `DME.heal(i,amount)` 对存活英雄恢复 1 至 100 点，不超过生命上限。`DME.stress(i,delta)` 调整压力，变化量 -100 至 100。
- `DME.purge(i,"bleed")` 或 `DME.purge(i,"blight")` 清零指定持续伤害和时长。
- `DME.effect(i,index,stamp[,amount])` 更新已注册前缀的专用效果。stamp 为 -10000 至 10000 的整数，写入规则数值字段，amount 可选，范围 -10 至 10。只适合该字段未被其他规则使用的标记。
