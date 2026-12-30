<div align="center">

[Español](README.md) · **English** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [简体中文](README.zh-CN.md) · [한국어](README.ko.md)

<img src="assets/logo_256.png" width="112" alt="Bronze Planner logo">

# Bronze Planner

**Auto-imported OP.GG builds and in-game overlays for League of Legends, in a single 5 MB executable that uses 2 MB of RAM.**

[![Release](https://img.shields.io/github/v/release/AndoniRueda/BronzePlanner?color=d68c42&label=release)](https://github.com/AndoniRueda/BronzePlanner/releases/latest)
[![CI](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml/badge.svg)](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-d68c42.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0c0f14.svg)
![Rust](https://img.shields.io/badge/made%20with-Rust-b7410e.svg)

<img src="docs/img/ingame.jpg" width="860" alt="In-game screenshot with the Bronze Planner overlays: gold difference under each KDA, CS per minute at the top right and the arrow of the ability to level up highlighted">

</div>

---

## What it does

When you lock in your champion, Bronze Planner imports the most played OP.GG build into the client, without you having to touch anything. In game it adds three discreet overlays:

| | |
|---|---|
| **Runes** | Creates the page `BP <champion> <position>` and only replaces its own pages. If you have no free slot left, it replaces the page you have selected (like U.GG or Porofessor). |
| **Items** | Adds an item set in the shop with starting items, core items and options for the 4th, 5th and 6th item. |
| **Summoner spells** | Sets the OP.GG ones, with Flash on the key you choose (D or F). |
| **Abilities** | A pulsing bronze glow on the level-up arrow of the ability you should max next according to the build. It adjusts itself to the HUD size. |
| **Gold difference** | Under each player's KDA when you press TAB, against the opponent in the same scoreboard row (+ in blue, − in red). It follows the scoreboard if you drag it or the rows get reordered. **It is disabled by default in ranked** ([why](#riot-rules)). |
| **CS per minute** | Always visible: your CS/min against the average of a rank (by default, two above yours). |
| **Profiles** | The 10 players in the game, your profile and a search box with rank, most played champions and match history. |
| **Champion select** | Next to the build: its reliability (winrate, games, OP.GG tier), the matchups for and against (highlighting the champions the opponent has already picked) and your mastery and winrate with that champion. With one click, the build specific to each enemy champion, with its tip. You can choose which ranks the data comes from (Emerald+ by default). Before picking, the tier list for your position with ban suggestions. |
| **Match** | On the loading screen, "Main" and "Streak" tags and a colored dot for players who queue together (premades). When it ends, a summary of your game: KDA, CS/min against your rank, damage, vision and LP won or lost. |
| **LP history** | Records the LP of each ranked game and the day's balance, in the Profile tab. |
| **More overlays** | Icon of the next core item you are missing, target CS at the next milestone (10, 15, 20… min), total team gold difference with TAB (same rules as each player's) and **Ctrl+Shift+O** to hide them all. |
| **Tray** | Reimport the build or check for updates from the icon menu. If an import fails, it tells you why. Optionally, it accepts only the match found (disabled by default). |
| **Keyboard** | **Ctrl+1…5** switches tabs, **Ctrl+F** searches for a summoner and **Ctrl + / Ctrl − / Ctrl+0** adjust the window zoom. |
| **Languages** | The window, the tray icon and the item set are available in Spanish, English, Portuguese, French, German, Italian, Russian, Simplified Chinese and Korean. By default it uses the Windows language; change it in **Settings → Language**. |

It detects the queue (ranked, normal, ARAM, URF or Nexus Blitz) and your assigned position. In blind pick games it uses the champion's most played position.

## Screenshots

<table>
<tr>
<td align="center"><img src="docs/img/ui_build.png" width="270" alt="Build tab"><br><sub>Imported build</sub></td>
<td align="center"><img src="docs/img/ui_search.png" width="270" alt="Profile search"><br><sub>Profile search</sub></td>
<td align="center"><img src="docs/img/ui_settings.png" width="270" alt="Settings"><br><sub>Settings</sub></td>
</tr>
</table>

<p align="center">
<img src="docs/img/scoreboard.jpg" width="860" alt="Scoreboard with the gold difference under each KDA"><br>
<sub>Gold difference against the opponent in the same row. It is hidden if it is 0 and appears from the first time you see the enemy.</sub>
</p>

<p align="center">
<img src="docs/img/skills.png" height="150" alt="Highlighted level-up arrow">
&nbsp;&nbsp;
<img src="docs/img/cs.png" height="44" alt="CS per minute overlay">
</p>

## Performance

<p align="center"><img src="docs/img/benchmark.svg" width="860" alt="RAM, process, CPU and disk comparison between Bronze Planner and U.GG"></p>

| | Bronze Planner | U.GG | Difference |
|---|---:|---:|---:|
| Private RAM in the background | **1.9 MB** | 1,876 MB | ~990× less |
| Private RAM with the window open | **12.7 MB** | 1,876 MB | ~148× less |
| Processes | **1** (2 with the window) | 32–42 | |
| Average CPU at idle | **0 %** | 0.83 % (peaks 12.5 %) | |
| Disk | **5.1 MB** | 446 MB of program + 2.3 GB of data | ~555× less |
| Time until the window appears | **0.04 s** | ~1.0 s | |

<details>
<summary>How it was measured</summary>

- **Machine:** AMD Ryzen 7 9800X3D, AMD Radeon RX 9070 XT and Windows 11, in December 2026.
- **Conditions:** LoL client closed and both applications idle after launch.
- **Sampling:** every second for 60 s across all processes of each application, with `Get-Process`. RAM is **private** memory (`PrivateMemorySize64`), which does not double-count shared DLLs. CPU is the percentage of the total logical cores.
- **Startup:** time until the process has a window. For U.GG it is the first window, before the content loads.
- **Disk:** U.GG in `%LOCALAPPDATA%\Programs\U.GG` and `%APPDATA%\U.GG`. For Bronze Planner, the executable and its data folder.

These are measurements from a single machine and are only indicative. U.GG offers more features (in-game overlays, tier lists, etc.).
</details>

**Why it is so light:**
- Rust, with no runtime or embedded browser.
- The window is drawn on the CPU with [egui](https://github.com/emilk/egui) + `egui_software_backend`, without loading the graphics driver (about 250 MB with OpenGL on AMD). It is also a separate process that only exists while the window is open.
- The overlays are Win32 layered windows drawn with GDI.

## Installation

**Requirements:** 64-bit Windows 10 or 11 and League of Legends. You don't need to install anything else: it is a single `.exe` with no dependencies. It does not use .NET, Electron, a browser or the Visual C++ Redistributable, because the C runtime is bundled and everything else is Windows DLLs.

1. Download `bronzeplanner.exe` from the [latest release](https://github.com/AndoniRueda/BronzePlanner/releases/latest).
2. **Double-click it.** The first time it installs itself and opens the window:
   - it copies itself to `%LOCALAPPDATA%\bronzePlanner`;
   - it adds itself to the Start menu, so you can find it by searching "Bronze Planner" in Windows;
   - it is added to Windows startup, for your user only and without administrator permissions;
   - it keeps running with an icon in the tray.

   After that you can delete the downloaded file.

> The executable is not signed, so Windows SmartScreen may warn you the first time: "More info" → "Run anyway". You can check the SHA-256 listed in the release. If you want to know exactly what it does, the code is right here: the `.exe` of each release is built by GitHub Actions from this repository, and you can build it yourself (see [Building](#building)).

- **Updating:** it is automatic since v0.1.3 ([how it works](#automatic-updates)). If you are coming from an earlier version, double-click the new `.exe` one last time: it replaces the old one and keeps your settings.
- **Opening the window:** click the tray icon.
- **Uninstalling:** from **Windows Settings → Apps → Installed apps**, or with the **Uninstall** button in **Settings**. It also deletes the configuration and the history.

There are also commands from a terminal:

| Command | What it does |
|---|---|
| `bronzeplanner.exe` | Same as double-clicking. |
| `bronzeplanner.exe install` | Installs (or updates), enables startup with Windows and launches, without opening the window. |
| `bronzeplanner.exe uninstall` | Uninstalls it completely: stops it, removes it from Windows startup, the Start menu and "Installed apps", and deletes its folder. |
| `bronzeplanner.exe stop` | Stops the running instance. |
| `bronzeplanner.exe ui` | Opens the window. |
| `bronzeplanner.exe console` | Runs from the current folder showing the log (debugging, no install). |

The configuration is at `%LOCALAPPDATA%\bronzePlanner\config.json` and is edited from the **Settings** tab. The log is in the same folder.

### Building

You need stable Rust with the MSVC toolchain.

```powershell
cargo build --release      # target\release\bronzeplanner.exe
cargo test                 # tests unitarios
cargo test -- --ignored    # tests reales contra OP.GG y amitilted
```

Releases are signed with `cargo run --example release_sign -- sign <versión> bronzeplanner.exe`, which uses the author's private key (kept outside the repository) and creates the `.sig` that is uploaded next to the `.exe`. A release without a valid signature will not install itself.

## How it works

```
 cliente de LoL ──LCU (127.0.0.1, WebSocket)──► Bronze Planner ──HTTPS──► OP.GG MCP (builds, perfiles)
                                                     │
 partida ──Live Client Data API (127.0.0.1:2999)─────┤──► overlays Win32 (habilidad, oro, CS)
                                                     │
                                                     ├──HTTPS──► amitilted.com (tabla de CS, cada X días)
                                                     │
                                                     └──HTTPS──► GitHub (versiones nuevas, firmadas)
```

- **Client.** It reads the client's `lockfile` and listens to its events through the local API (LCU). With the client closed it only checks the `lockfile` every 5 s.
- **Builds.** It requests them from OP.GG's public MCP server as soon as you hover over a champion and applies them when you lock it in.
- **Overlays.** They use Riot's official [Live Client Data API](https://developer.riotgames.com/docs/lol#game-client-api_live-client-data-api): level, items, CS and item gold.
  - For the gold difference it looks for the scoreboard in a screenshot (the champion portraits). That way it knows where it is and in what order the rows are.
  - All overlays are click-through transparent windows that never take focus.
- **No cheating.** It does not read or write the game's memory, does not inject code and does not use DirectX or keyboard hooks. It only uses official local APIs and what is already visible on screen.

## Automatic updates

Bronze Planner updates itself, without you having to do anything:

1. On startup and then once a day it asks GitHub for the latest release of this repository.
2. If there is a newer version, it downloads the `.exe` and its signature (`bronzeplanner.exe.sig`).
3. **It only installs it if the signature is the author's.** Each version is signed with an Ed25519 key that is not on GitHub, and the program carries the public key inside to verify it. The signature covers the contents of the `.exe` and its version number. That way, even if someone broke into the GitHub account, they could not sneak in a modified executable or pass an old version off as a new one.
4. It installs it with LoL closed or in the main menu and with the Bronze Planner window closed, **never in champ select or in game**. It takes less than a second and keeps your settings.
5. When you open the window you will see "Updated to v…", with the release notes.

It can be disabled in **Settings → Updates**, where there is also a **Search now** button (also in the tray icon menu). What you search for manually is installed even if automatic updating is disabled.

## Riot rules

Riot does not allow tools that give information about the match that the player would not have on their own, especially in ranked. Bronze Planner only uses the official local API and what is already visible on screen:
- **Builds, abilities and CS/min** are public data or your own, like those of any build website.
- **The gold difference** is calculated only from the items the game shows while you see each opponent, and it remembers the last ones seen just like the scoreboard does.
- **It does not do** what Riot forbids: spell, ultimate or jungle timers, MMR estimates, or showing data of players that Riot hides. In ranked champ select names are hidden, so the tags and premades only appear on the loading screen, when the game already shows them.
- **Accepting the match** only answers the client's prompt and is disabled by default.

Even so, Riot has not expressly approved the gold difference (nor the team's), so **it is not shown in ranked**. It knows this from the queue reported by the client, and if it cannot tell, it does not show it either. If you want to see it there too, enable it in **Settings → In game → Also in ranked**, at your own risk. In normals, ARAM and other queues it always works.

## Privacy and security

It only connects to these services, always over HTTPS:

| Destination | What for | When |
|---|---|---|
| `127.0.0.1` (LCU and port 2999) | Client and game | With LoL open |
| `mcp-api.op.gg` | Builds, ranks and match history | In champ select and when searching profiles |
| `raw.communitydragon.org` | Icons and names of runes, items and champions | Only with the client closed; with it open they are read from the client itself |
| `amitilted.com` | CS table by rank | Every 7 days (adjustable; 0 = never) |
| `api.github.com` and `github.com` | Find and download new versions of Bronze Planner | On startup and once a day (can be disabled) |

- The LP history (`lp.json`) and the configuration are stored only on your computer.
- No telemetry, accounts or API keys. It does not store passwords: the LCU one is generated by the client each session, read from the `lockfile` and only used against `127.0.0.1`.
- The client's self-signed certificate is only accepted for `127.0.0.1`. External connections validate TLS normally, and local ones do not follow redirects.
- A security audit of the code was done before publishing it, and CI runs `cargo audit` and `clippy -D warnings` on every change.

## Data sources

- **Builds, profiles and match history:** [OP.GG](https://op.gg), through its public MCP server.
- **Icons:** LoL client and [CommunityDragon](https://communitydragon.org).
- **Reference CS per minute by rank and role:** [amitilted.com — CS per minute by rank](https://amitilted.com/stats/cs-per-minute). These are North American solo/duo games calculated from Riot's official API.
  - The program includes a copy of the table (patches 25.24–26.20) and updates it from the page every X days (configurable in Settings).
  - It is compared against the "typical player" (the median) of the chosen rank.

## Author

Created by **Andoni Rueda** ([@AndoniRueda](https://github.com/AndoniRueda)).

## License

[MIT](LICENSE) © 2026 Andoni Rueda.

<sub>Bronze Planner is not endorsed by Riot Games and does not reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games and all associated properties are trademarks or registered trademarks of Riot Games, Inc. OP.GG, U.GG and amitilted.com are the property of their respective owners; Bronze Planner is not affiliated with them.</sub>
