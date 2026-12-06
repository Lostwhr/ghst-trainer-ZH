# 更新记录（Changelog）

## GHST Trainer 中文版（本仓库）

基于上游 v0.4.6 的简体中文本地化。以下改动只涉及用户可见文字与字形渲染，不改动任何游戏逻辑、native 调用、
偏移、配置键名或内部接口。

- 渲染层：字形图集由「只预烘焙 ASCII 32–126」改为惰性缓存——ASCII 仍然预烘焙，其余字符（含中日韩）在首次用到时
  经 GDI 从系统字体栅格化后缓存；字体回退链 微软雅黑 UI → 微软雅黑 → 黑体 → 宋体 → 系统默认。不随包分发字体文件。
- 断行：改为按字符宽度折行，中文无空格时也能正确换行。
- 页签图标：改为按页签序号取，不再依赖英文标题文字。
- 文案：页签、行名、帮助说明、底栏提示与通知、搜索占位、置灰原因、错误提示、动作结果、设置项、热键说明、ini 解析提示、
  初始化四阶段提示全部汉化；载具、武器、人物专有名词保留英文。
- 日志里 `init:`、`spawn:`、`money gate:`、`update {frame}:` 等排查行沿用上游英文，方便对照上游文档；界面提示与动作结果
  同时写进日志，因此日志中英混排。
- 文件与产物：包名 `ghst-trainer-zh`、DLL `ghst-trainer-zh.dll`、配置 `ghst-trainer-zh.ini`、日志
  `ghst-trainer-zh.log`、额外载具表 `ghst-trainer-zh-vehicles.txt`，可与原版并存互不冲突。
- CI：DLL 由 GitHub Actions 在 windows-latest 云端编译，支持手动触发，产物含 ZIP；打 `v*` 标签自动发布 Release。

下方的版本条目是上游原始英文发布记录，原样保留以便对照。

### v0.4.6-zh.1（增补）：Larp 兼容

版本名不变，仍为 **v0.4.6-zh.1**；本条目并入该版本的详情。只加 Larp 兼容，不动 GHST 的任何功能，也不重新汉化。
移植自上游 PR #10（`fe38dc8`、`9aa4ddb`）中与 Larp 直接相关的两处改动。

- **认得 `larp-image-*.dll`。** [Larp](https://github.com/gamingwithhomie/larp) 的加载器把游戏本体映射成
  `larp-image-<16 位十六进制>.dll`（`crates/larp-loader/src/prepare.rs`，v1.1.7 核对），GHST 原来只认
  `darner-image-*` 和 `victory-image-*`，在 Larp 下会永远停在「第 1/4 步」。现在三种前缀都认，Darner / VIctory
  的识别规则、哈希校验、大小写处理、非法文件名过滤都没变。
- **宿主名认 `larp.exe`。** 日志第一行会写 `Larp: it maps the title as larp-image-*.dll`，不再显示「不是 Darner
  或 VIctory」。宿主名只用于诊断，不是 Hook 成功的依据。
- **第 4 步提示先说结论。** 底栏原先把「（还在加载？）」放在最后，被截断后看着像 DLL 加载失败；现在开头就是
  「游戏还在加载：进入游戏后才会生效（第 4/4 步，游戏更新：已挂钩并扫描完成，但游戏还没通过钩子跑过一次更新）」。
- **安装路径按 Larp v1.1.7 核对：** `Larp\mods`（推荐，启动脚本会自动建）、`Larp\bin\mods`、
  `%LOCALAPPDATA%\larp\mods`，见 README「配合 Larp 使用」。
- 未改动：菜单文案、中文提示、配置键、所有菜单功能、原有快捷键、载具与武器数据、`CALL_BEFORE`、游戏特征签名、
  Hook 偏移、native 查找、内存保护与输入处理、GPL 与第三方声明。
- **实机验证（Larp v1.1.7，commit `84241f6`，Windows NVIDIA Stable）：** Larp 控制台 `Mod ghst-trainer-zh loaded
  (D:\Games\larp\mods\ghst-trainer-zh.dll)`；日志首行 `into larp.exe (Larp: it maps the title as larp-image-*.dll)`；
  `larp-image-b99f876b74d4a77f.dll … mapped by Larp`，`hooked its call at +0x1bae8a4`；扫描 18/20 点位、47/48 引擎
  点位、6805 个 native；`Stage::Ready` 用时 1.5 秒；进入世界后钩子每帧跑通（`update 1951`），菜单动作的中文结果
  写进日志（无敌、无限弹药、无限体力、快速奔跑、伤害类型、无布娃娃、通缉清零、生成同伴）。F4 打开与关闭中文
  菜单已手动确认。

---

## v0.4.6

- **New row: World > Traffic and people** (green and orange). One choice for traffic and pedestrians: Game's own, Off
  (cleared), Low (25%), Medium (50%), High (150%).
  - Every update it calls the game's per-frame density natives (`SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME`,
    `SET_RANDOM_VEHICLE_...` and `SET_PARKED_VEHICLE_...`, all corroborated; `SET_SCENARIO_PED_DENSITY_...`,
    corroborated; `SET_PED_DENSITY_...`, inferred-medium, the same native the existing Pedestrian density row already
    uses; all take one float, same as ViceMenu `menu.cpp:316-322`). On Game's own the two density sliders apply as
    before. No NPCs still forces both to 0, even if this row is Low, Medium or High.
  - Off (cleared) also calls `CLEAR_AREA` once (position, 50 m). ViceMenu's flag 0 (`menu.cpp:558`) was seen in game
    to change nothing (fro-trainer coverage.md:208, runs 33 and 52). The flag shipped scripts use most often,
    `0x0B5C0583`, removed the vehicles within the radius (fro-trainer run 54). Whether it also removes people is not
    confirmed. Cars and people further away go only as the game removes them. The help text says so.
- **JUGGERNAUT** (orange; acedeeno: "does not work at all"; v0.4.2 log: `Juggernaut on` at 1665.157 s, nothing after).
  - The throw never woke the cars it pushed. VIper's docs: a body at rest ignores pushes until woken
    (`Entity::activate_physics`, `query.rs:126-129`). Parked and idle cars, nearly all of them, did not move.
  - Each car is now woken with `ACTIVATE_PHYSICS` (NativeDB: corroborated, one entity; VIper's hash
    `0x0F1DF8CF8EFCEE52` in `viper-layout/src/game.rs:2152`) before the push.
  - Failures inside JUGGERNAUT were thrown away with no log line. The log now has `juggernaut:` lines for the first 8
    pushes (vehicle, distance, push) and the first 8 failures.
  - Not proven: the log shows no failure either way, so this is the strongest explanation, not a confirmed one.
- Stars: Traffic and people (green and orange); Traffic density (green and orange; help now says when it applies);
  Pedestrian density and No NPCs (orange; help updated); JUGGERNAUT and its strength (orange, changed).

## v0.4.5

From acedeeno's v0.4.2 log (neon crash) and requests:

- **Neon.** The v0.4.2 row "Neon" called `SUPPRESS_NEONS_ON_VEHICLE` (NativeDB: inferred-medium), which hides neons
  and cannot turn one on. The row "Light colour" next to it called `_SET_LIGHTS_COLOR_FOR_ENTITY` (NativeDB:
  "guide"), which sets the **headlight** colour. That is why changing the "neon colour" changed the headlights. The
  log has "Neon on" at 1679.7 s, five light colours (Black, Red, Orange, Yellow, Green) at 1681.7-1692.9 s, and then
  nothing: the game was gone after the last one. The cause of the crash itself is not proven (the native's argument
  types are only a guess).
  - New rows **Neon front, Neon sides, Neon rear** and **Neon colour**: dimmed. The game's native table has no native to
    turn a zone on or set a neon colour, and VIper, KillianG, gta6master and fro-trainer have none either.
  - The old Neon and Light colour rows are gone; the Light colour row is back as a dimmed row and calls nothing.
  - The vehicle Dirt row was checked: `SET_VEHICLE_DIRT_LEVEL` is corroborated (gta6master calls the same hash with a
    vehicle and a float), our call passes the same, and the log shows no use of it. No change.
- **God mode.** The Player row "Invincible" is now "God mode" (same behaviour). The ini key stays `invincible`, so
  existing ini files keep working; only its comment changed.
- **Stars.** The menu's star system now has four colours, which can combine: green = new and checked, orange = new or
  changed (test it in the game), red = broken, grey = pending. v0.4.5 stars what it touched and what is untested from
  v0.4.3 and v0.4.4: God mode (orange); Set cash (green and orange); Add money, Amount and Stars (orange); the four neon
  rows (green and grey); Light colour (red and grey). Settings > Stars shows the legend.

## v0.4.4

acedeeno asked for cash past the game's $20,000 limit ("make the limit 2m").

- **New row: Player > Money > Set cash past $20,000 (RISKY).** Back up your save first.
  - Writes the cash item's amount itself and adds the chosen Amount, up to $2,000,000. This is KillianG's way
    (gta6-mod-sdk `src/game/wallet.cpp` and `docs/build-6AF783D4.md`, MIT; credited in NOTICE.md).
  - Off unless `money = yes`. Dimmed unless the Money gate passes and all eleven functions it uses start with
    KillianG's 12-byte signatures for 1.0.2.1 (`set cash gate:` lines). Jason or Lucia only.
  - Writes nothing unless the item's amount, the game's balance (+0xb1ef00) and the game's cash (+0xb7c9e0)
    agree. Logs all three before, right after, and 5 s later, and says whether the game kept the amount.
  - Posts the HUD's "wallet updated" message as the game does; the HUD may redraw only on the next purchase.
  - Not tried in game: whether the game keeps, spends, saves or resets cash over $20,000.
- Add money (the game's reward) is unchanged: it still stops at $20,000.

## v0.4.3

From acedeeno's v0.4.2 log: the first money batch arrived, later ones never did, and the balance read stayed at
$20,000. The game caps carried cash at $20,000.

- **Money stops at the game's $20,000 cash limit.**
  - A request now adds only what fits under the limit: with $15,000 carried, $10M adds $5,000.
  - At the limit, it is refused at once with "the player already carries $X, the game's $20000 cash limit"
    instead of a batch that never arrives and 10 s of "Money is still being added".
  - It stops as soon as the balance reaches the limit, and waits 5 s (was 10 s) for a batch that does not show.
  - The limit is not raised. acedeeno asked for $2,000,000. No source GHST may use (gta6master, KillianG's SDK and
    menu, fro-trainer, VIper, Z-ROX, the native DB) says where 1.0.2.1 keeps or checks the limit, and GHST does
    not patch the game's memory on a guess.
- **Start-up log:** when the host is `victory.exe`, the first line no longer says VIctory: Darner can run under
  that name. The `init:` line that finds the image names the loader from the image's name (`darner-image-*` or
  `victory-image-*`).

## v0.4.2

Based on acedeeno's v0.4.1 log under Darner: the game was found and hooked and the rows were on, but money was
refused and the log stopped at 19.5 s.

- **Money gate.**
  - v0.4.1 required each of the three money addresses to start an entry of the executable's unwind table
    (`.pdata`), and refused the inventory getter at +0x2ede700.
  - Leaf functions (no stack, no saved registers) never have an unwind entry. This executable has them: KillianG's
    SDK lists +0x4380 (`ret`) and +0x8d04c0. So that check could refuse a correct address.
  - The .pdata section itself is fine: the same table placed 6,805 native handlers in that log.
  - An address now also passes as a leaf function's start: in code, inside no entry, 16-byte aligned, after padding,
    a `ret` or an entry's end, and not padding itself. An address inside a function is still refused.
  - Money is still off unless `money = yes`, and the build stamp must still be 1.0.2.1's.
  - The log now has a `money gate:` line for the .pdata table (size and entries) and for each address: section,
    entry, nearest entries below and above, the byte before it and the 16 bytes from it.
  - This is not a byte comparison: a wrong address can still crash the game.
- **Start-up log.**
  - A line the first time the game's update goes through the hook (seconds since GHST loaded).
  - A line once a player exists.
  - Every 30 s (10 times at most), the update count while there are no updates or no player yet.
  - The scan's "not found: the update step that reads the cheat buttons" now says it is expected: GHST's hook
    rewrote that call before the scan.
  - The keys lines say "the host program" instead of "victory.exe".

## v0.4.1

Runs under Darner (VIctory's renamed successor). Not tried in the game under Darner yet.

- **Fix: game rows stayed on "Not yet" under Darner.**
  - Cause: GHST only recognised VIctory's copy of the game, `victory-image-<hash>[-p<hash>].dll`. Darner names it
    `darner-image-<hash>.dll` or `darner-image-<hash>-p<hash>.dll` (`darner-loader/src/prepare.rs`,
    `PreparedImage::file_name`).
  - Fix: both names are now accepted, and the hash part must be hex. Unit tests cover both loaders, the `-p`
    variants, and names that must be refused (`.exe`, `darner.exe`, empty or non-hex hashes, other DLLs).
- **Clearer start-up log.**
  - The log's first line names the host program and the loader.
  - Each `init:` line about an image says which loader mapped it (Darner or VIctory).
  - A line says when the game first has no player, and when one turns up.
- **"Not yet" says which step is missing:**
  1. the game's image;
  2. the hook;
  3. the scan;
  4. the game's update through the hook;
  5. in the world (no player yet).

  Step 1 also says how many modules were loaded when GHST last looked.
- README: a "Using GHST with Darner" section, and where to switch money on (`money = yes` under `[risky]` in
  `ghst-trainer.ini`; the example ini ships in the zip).

No other feature, offset or the menu's look changed.

## v0.4.0

See the [v0.4.0 release notes](https://github.com/yrndeen/ghst-trainer/releases/tag/v0.4.0).
