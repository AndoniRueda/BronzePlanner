<div align="center">

[Español](README.md) · [English](README.en.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · **简体中文** · [한국어](README.ko.md)

<img src="assets/logo_256.png" width="112" alt="Bronze Planner 徽标">

# Bronze Planner

**自动导入 OP.GG 出装与符文，并提供对局内悬浮窗，专为《英雄联盟》打造，仅一个 5 MB 的可执行文件，内存占用 2 MB。**

[![Release](https://img.shields.io/github/v/release/AndoniRueda/BronzePlanner?color=d68c42&label=release)](https://github.com/AndoniRueda/BronzePlanner/releases/latest)
[![CI](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml/badge.svg)](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml)
[![许可证: MIT](https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF%E8%AF%81-MIT-d68c42.svg)](LICENSE)
![平台](https://img.shields.io/badge/%E5%B9%B3%E5%8F%B0-Windows%2010%2F11-0c0f14.svg)
![Rust](https://img.shields.io/badge/%E4%BD%BF%E7%94%A8%20Rust%20%E6%9E%84%E5%BB%BA-Rust-b7410e.svg)

<img src="docs/img/ingame.jpg" width="860" alt="带有 Bronze Planner 悬浮窗的对局：每个 KDA 下方显示金币差，右上角显示每分钟补刀，并高亮当前应加点的技能箭头">

</div>

---

## 功能

锁定英雄后，Bronze Planner 会把 OP.GG 上使用率最高的出装自动导入客户端，无需你动手。对局中还会添加三个低调的悬浮窗：

| | |
|---|---|
| **符文** | 创建符文页 `BP <英雄> <位置>`，只会替换它自己创建的符文页。如果没有空闲的符文页位置，会替换你当前选中的符文页（和 U.GG、Porofessor 一样）。 |
| **装备** | 在商店中添加一套装备方案，包含起始装备、核心装备，以及第 4、5、6 件装备的备选。 |
| **召唤师技能** | 采用 OP.GG 推荐的召唤师技能，闪现放在你指定的按键（D 或 F）。 |
| **技能** | 在按出装推荐当前该升级的技能的升级箭头上显示铜色脉动光晕。会自动适配 HUD 大小。 |
| **金币差** | 按下 TAB 时显示在每位玩家的 KDA 下方，与记分板同一行的对手比较（领先为蓝色 +，落后为红色 −）。拖动记分板或调整行顺序时会跟随。**排位赛中默认关闭**（[原因](#riot-规则)）。 |
| **每分钟补刀** | 始终可见：你的每分钟补刀与某个段位的平均值对比（默认是比你高两个段位）。 |
| **战绩资料** | 对局中的 10 名玩家、你自己的资料，以及可查看段位、常用英雄和历史战绩的搜索框。 |
| **英雄选择** | 在出装旁显示：可靠度（胜率、场次、OP.GG 评级）、克制与被克制的对位（高亮对手已选的英雄），以及你使用该英雄的熟练度和胜率。一键查看针对每个敌方英雄的专属出装及提示。你可以选择数据来自哪些段位（默认翡翠+）。选人之前，显示你所在位置的强度榜并给出禁用建议。 |
| **对局** | 在加载界面显示“本命”和“连胜”标签，并为一起组排的玩家标上彩色圆点（预组队）。对局结束后给出本局总结：KDA、相对你段位的每分钟补刀、伤害、视野以及获得或损失的胜点。 |
| **胜点记录** | 记录每场排位赛的胜点以及当天的得失，位于资料页。 |
| **更多悬浮窗** | 下一件缺少的核心装备的图标、下一个节点（10、15、20…分钟）的目标补刀数、按 TAB 显示的全队金币总差（规则与每名玩家的金币差相同），以及用 **Ctrl+Shift+O** 全部隐藏。 |
| **托盘** | 在图标菜单中重新导入出装或检查更新。导入失败时会告知原因。还可选择仅接受已找到的对局（默认关闭）。 |
| **键盘** | **Ctrl+1…5** 切换页面，**Ctrl+F** 搜索召唤师，**Ctrl + / Ctrl − / Ctrl+0** 调整窗口缩放。 |
| **语言** | 窗口、托盘图标和装备方案支持西班牙语、英语、葡萄牙语、法语、德语、意大利语、俄语、简体中文和韩语。默认使用 Windows 的语言；可在 **设置 → 语言** 中更改。 |

会识别队列（排位、匹配、极地大乱斗、无限火力或奇术乱斗）以及分配到的位置。在盲选对局中，使用该英雄最常玩的位置。

## 截图

<table>
<tr>
<td align="center"><img src="docs/img/ui_build.png" width="270" alt="出装标签页"><br><sub>已导入的出装</sub></td>
<td align="center"><img src="docs/img/ui_search.png" width="270" alt="战绩搜索"><br><sub>战绩搜索</sub></td>
<td align="center"><img src="docs/img/ui_settings.png" width="270" alt="设置"><br><sub>设置</sub></td>
</tr>
</table>

<p align="center">
<img src="docs/img/scoreboard.jpg" width="860" alt="每个 KDA 下方显示金币差的记分板"><br>
<sub>与同一行对手的金币差。为 0 时隐藏，从你第一次看到敌人开始显示。</sub>
</p>

<p align="center">
<img src="docs/img/skills.png" height="150" alt="高亮的升级箭头">
&nbsp;&nbsp;
<img src="docs/img/cs.png" height="44" alt="每分钟补刀悬浮窗">
</p>

## 性能

<p align="center"><img src="docs/img/benchmark.svg" width="860" alt="Bronze Planner 与 U.GG 在内存、进程数、CPU 和磁盘方面的对比"></p>

| | Bronze Planner | U.GG | 差距 |
|---|---:|---:|---:|
| 后台私有内存 | **1.9 MB** | 1,876 MB | 约少 990 倍 |
| 窗口打开时的私有内存 | **12.7 MB** | 1,876 MB | 约少 148 倍 |
| 进程数 | **1**（打开窗口时为 2） | 32–42 | |
| 空闲时平均 CPU | **0 %** | 0.83 %（峰值 12.5 %） | |
| 磁盘 | **5.1 MB** | 程序 446 MB + 数据 2.3 GB | 约少 555 倍 |
| 窗口出现耗时 | **0.04 s** | 约 1.0 s | |

<details>
<summary>测量方法</summary>

- **设备：** AMD Ryzen 7 9800X3D、AMD Radeon RX 9070 XT 和 Windows 11，2026 年 12 月。
- **条件：** 英雄联盟客户端已关闭，两个应用启动后均处于空闲状态。
- **采样：** 使用 `Get-Process`，每秒一次，持续 60 秒，覆盖每个应用的所有进程。内存为**私有**内存（`PrivateMemorySize64`），不会重复计算共享的 DLL。CPU 为占全部逻辑核心的百分比。
- **启动：** 从进程启动到出现窗口的时间。U.GG 取的是第一个窗口，此时内容尚未加载。
- **磁盘：** U.GG 位于 `%LOCALAPPDATA%\Programs\U.GG` 和 `%APPDATA%\U.GG`。Bronze Planner 为可执行文件及其数据文件夹。

以上仅为单台设备上的测量结果，仅供参考。U.GG 提供更多功能（游戏内悬浮窗、强度榜等）。
</details>

**为什么这么轻量：**
- 使用 Rust，没有运行时，也没有内嵌浏览器。
- 窗口通过 [egui](https://github.com/emilk/egui) + `egui_software_backend` 由 CPU 绘制，不加载图形驱动（在 AMD 上使用 OpenGL 约需 250 MB）。此外它是独立进程，仅在窗口打开期间存在。
- 悬浮窗是用 GDI 绘制的 Win32 分层窗口。

## 安装

**要求：** 64 位 Windows 10 或 11，以及《英雄联盟》。无需安装其他任何东西：它是一个没有依赖的单个 `.exe`。不使用 .NET、Electron、浏览器或 Visual C++ Redistributable，因为 C 运行时已内置，其余都是 Windows 自带的 DLL。

1. 从[最新 release](https://github.com/AndoniRueda/BronzePlanner/releases/latest) 下载 `bronzeplanner.exe`。
2. **双击运行。** 第一次运行时会自动安装并打开窗口：
   - 复制到 `%LOCALAPPDATA%\bronzePlanner`；
   - 添加到"开始"菜单，在 Windows 中搜索"Bronze Planner"即可找到；
   - 添加到 Windows 开机启动，仅对当前用户生效，不需要管理员权限；
   - 在系统托盘显示图标并保持运行。

   之后可以删除下载的文件。

> 该可执行文件未经签名，因此 Windows SmartScreen 第一次可能会弹出提示：“更多信息” → “仍要运行”。你可以核对 release 中给出的 SHA-256。如果想确切了解它做了什么，代码就在这里：每个 release 的 `.exe` 都由 GitHub Actions 根据本仓库编译，你也可以自己编译（见[编译](#编译)）。

- **更新：** 自 v0.1.3 起自动更新（[工作原理](#自动更新)）。如果你使用的是更早的版本，请最后一次双击新的 `.exe`：它会替换旧版本并保留你的设置。
- **打开窗口：** 点击托盘图标。
- **卸载：** 通过 **Windows 设置 → 应用 → 已安装的应用**，或使用 **设置** 中的 **卸载** 按钮。同时会删除配置和历史记录。

在终端中也有一些命令：

| 命令 | 作用 |
|---|---|
| `bronzeplanner.exe` | 与双击相同。 |
| `bronzeplanner.exe install` | 安装（或更新）、启用开机自启并启动，但不打开窗口。 |
| `bronzeplanner.exe uninstall` | 彻底卸载：停止运行，从 Windows 开机启动、开始菜单和“已安装的应用”中移除，并删除其文件夹。 |
| `bronzeplanner.exe stop` | 停止正在运行的实例。 |
| `bronzeplanner.exe ui` | 打开窗口。 |
| `bronzeplanner.exe console` | 在当前文件夹中运行并显示日志（调试用，不安装）。 |

配置文件位于 `%LOCALAPPDATA%\bronzePlanner\config.json`，可在 **设置**标签页中编辑。日志在同一文件夹中。

### 编译

需要稳定版 Rust 及 MSVC 工具链。

```powershell
cargo build --release      # target\release\bronzeplanner.exe
cargo test                 # tests unitarios
cargo test -- --ignored    # tests reales contra OP.GG y amitilted
```

release 使用 `cargo run --example release_sign -- sign <versión> bronzeplanner.exe` 签名，该命令使用作者的私钥（不在仓库中），并生成与 `.exe` 一同上传的 `.sig`。没有有效签名的 release 不会自动安装。

## 工作原理

```
 cliente de LoL ──LCU (127.0.0.1, WebSocket)──► Bronze Planner ──HTTPS──► OP.GG MCP (builds, perfiles)
                                                     │
 partida ──Live Client Data API (127.0.0.1:2999)─────┤──► overlays Win32 (habilidad, oro, CS)
                                                     │
                                                     ├──HTTPS──► amitilted.com (tabla de CS, cada X días)
                                                     │
                                                     └──HTTPS──► GitHub (versiones nuevas, firmadas)
```

- **客户端。** 读取客户端的 `lockfile`，并通过本地 API（LCU）监听其事件。客户端关闭时，仅每 5 秒检查一次 `lockfile`。
- **出装。** 当你把鼠标悬停在某个英雄上时，向 OP.GG 的公开 MCP 服务器请求出装，并在你锁定英雄时应用。
- **悬浮窗。** 使用 Riot 官方的 [Live Client Data API](https://developer.riotgames.com/docs/lol#game-client-api_live-client-data-api)：等级、装备、补刀和装备金币。
  - 为计算金币差，它会在屏幕截图中查找记分板（英雄头像），从而知道记分板的位置以及各行的顺序。
  - 所有悬浮窗都是鼠标点击可穿透的透明窗口，绝不会获取焦点。
- **不作弊。** 不读取也不写入游戏内存，不注入代码，也不使用 DirectX 或键盘钩子。只使用官方的本地 API 以及屏幕上本来就能看到的内容。

## 自动更新

Bronze Planner 会自动更新，你无需做任何事：

1. 启动时以及之后每天一次，向 GitHub 查询本仓库的最新 release。
2. 如果有更新的版本，下载 `.exe` 及其签名（`bronzeplanner.exe.sig`）。
3. **只有签名来自作者时才会安装。** 每个版本都用一个不在 GitHub 上的 Ed25519 密钥签名，程序内置公钥用于验证。签名涵盖 `.exe` 的内容及其版本号。因此，即使有人入侵了 GitHub 账号，也无法塞入被篡改的可执行文件，也无法把旧版本冒充成新版本。
4. 仅在英雄联盟已关闭或处于主菜单、且 Bronze Planner 窗口已关闭时安装，**绝不会在英雄选择阶段或对局中安装**。耗时不到一秒，并保留你的设置。
5. 打开窗口时你会看到“已更新到 v…”，并附有该版本的更新内容。

可以在 **设置 → 更新**中关闭，那里还有一个 **立即检查** 按钮（托盘图标菜单中也有）。即使关闭了自动更新，你手动检查到的更新也会安装。

## Riot 规则

Riot 不允许工具提供玩家自己本来无法获得的对局信息，尤其是在排位赛中。Bronze Planner 只使用官方本地 API 以及屏幕上本来就能看到的内容：
- **出装、技能和每分钟补刀**是公开数据或你自己的数据，与任何出装网站相同。
- **金币差**仅根据游戏在你看到每个对手时所显示的装备计算，并且像记分板一样记住最后一次看到的装备。
- **不会做** Riot 禁止的事情：技能、大招或野区计时器，MMR 估算，也不显示 Riot 隐藏的玩家数据。排位赛的英雄选择阶段名称是隐藏的，因此标签和预组队只会在加载界面显示，也就是游戏本身已经显示它们的时候。
- **接受对局** 只是响应客户端的提示，且默认关闭。

即便如此，Riot 并未明确批准金币差（包括团队金币差），因此**在排位赛中不显示**。它通过客户端提供的队列来判断，如果无法判断队列，同样不显示。如果你想在排位赛中也看到，请在 **设置 → 对局中 → 排位赛中也启用**中开启，风险自负。在匹配、极地大乱斗及其他队列中始终可用。

## 隐私与安全

只会连接以下服务，且始终使用 HTTPS：

| 目标 | 用途 | 时机 |
|---|---|---|
| `127.0.0.1`（LCU 和 2999 端口） | 客户端与对局 | 英雄联盟运行时 |
| `mcp-api.op.gg` | 出装、段位和历史战绩 | 在英雄选择阶段以及搜索战绩时 |
| `raw.communitydragon.org` | 符文、装备和英雄的图标与名称 | 仅在客户端关闭时；客户端打开时直接从客户端读取 |
| `amitilted.com` | 各段位补刀表 | 每 7 天一次（可调整；0 = 从不） |
| `api.github.com` 和 `github.com` | 查找并下载 Bronze Planner 的新版本 | 启动时以及每天一次（可关闭） |

- 胜点记录（`lp.json`）和配置仅保存在你的电脑上。
- 无遥测、无账号、无 API 密钥。不保存密码：LCU 的密码由客户端在每次会话中生成，从 `lockfile` 读取，且仅用于连接 `127.0.0.1`。
- 客户端的自签名证书仅对 `127.0.0.1` 接受。对外连接会正常校验 TLS，本地连接不会跟随重定向。
- 发布之前已对代码做过安全审计，CI 在每次变更时都会运行 `cargo audit` 和 `clippy -D warnings`。

## 数据来源

- **出装、战绩与历史：** [OP.GG](https://op.gg)，通过其公开的 MCP 服务器。
- **图标：** 英雄联盟客户端和 [CommunityDragon](https://communitydragon.org)。
- **按段位和位置划分的参考每分钟补刀：** [amitilted.com — CS per minute by rank](https://amitilted.com/stats/cs-per-minute)。数据来自北美的单双排对局，根据 Riot 官方 API 计算得出。
  - 程序内置了该表的一份副本（版本 25.24–26.20），并每隔 X 天从该页面更新（可在设置中配置）。
  - 与所选段位的“典型玩家”（中位数）进行比较。

## 作者

由 **Andoni Rueda** 创建（[@AndoniRueda](https://github.com/AndoniRueda)）。

## 许可证

[MIT](LICENSE) © 2026 Andoni Rueda.

<sub>Bronze Planner 未获得 Riot Games 的认可，也不代表 Riot Games 或任何正式参与制作或管理 Riot Games 相关资产的人员的观点。Riot Games 及所有相关资产均为 Riot Games, Inc. 的商标或注册商标。OP.GG、U.GG 和 amitilted.com 归其各自所有者所有；Bronze Planner 与它们没有任何关联。</sub>
