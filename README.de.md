<div align="center">

[Español](README.md) · [English](README.en.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [Italiano](README.it.md) · [Русский](README.ru.md) · [简体中文](README.zh-CN.md) · [한국어](README.ko.md)

<img src="assets/logo_256.png" width="112" alt="Logo von Bronze Planner">

# Bronze Planner

**Automatisch importierte OP.GG-Builds und Ingame-Overlays für League of Legends, in einer einzigen 5-MB-Programmdatei, die 2 MB RAM belegt.**

[![Release](https://img.shields.io/github/v/release/AndoniRueda/BronzePlanner?color=d68c42&label=release)](https://github.com/AndoniRueda/BronzePlanner/releases/latest)
[![CI](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml/badge.svg)](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml)
[![Lizenz: MIT](https://img.shields.io/badge/lizenz-MIT-d68c42.svg)](LICENSE)
![Plattform](https://img.shields.io/badge/plattform-Windows%2010%2F11-0c0f14.svg)
![Rust](https://img.shields.io/badge/gemacht%20mit-Rust-b7410e.svg)

<img src="docs/img/ingame.jpg" width="860" alt="Spiel mit den Overlays von Bronze Planner: Golddifferenz unter jedem KDA, CS pro Minute oben rechts und der hervorgehobene Pfeil der Fähigkeit, die als Nächstes geskillt wird">

</div>

---

## Was es macht

Sobald du deinen Champion lockst, importiert Bronze Planner den meistgespielten Build von OP.GG in den Client, ohne dass du etwas anfassen musst. Im Spiel kommen drei dezente Overlays dazu:

| | |
|---|---|
| **Runen** | Erstellt die Seite `BP <Champion> <Position>` und ersetzt nur die eigenen Seiten. Wenn kein freier Platz mehr übrig ist, ersetzt es die Seite, die du gerade ausgewählt hast (wie U.GG oder Porofessor). |
| **Gegenstände** | Fügt im Shop ein Set mit Startgegenständen, Kern-Build und Optionen für den 4., 5. und 6. Gegenstand hinzu. |
| **Beschwörerzauber** | Setzt die von OP.GG, mit Flash auf der Taste deiner Wahl (D oder F). |
| **Fähigkeiten** | Ein pulsierendes Bronze-Leuchten auf dem Aufstufungs-Pfeil der Fähigkeit, die laut Build als Nächstes dran ist. Passt sich automatisch der HUD-Größe an. |
| **Golddifferenz** | Unter dem KDA jedes Spielers, wenn du TAB drückst, im Vergleich zum Gegner in derselben Zeile des Scoreboards (+ in Blau, − in Rot). Folgt dem Scoreboard, wenn du es verschiebst oder die Zeilen umsortierst. **In Ranglisten-Spielen ist sie standardmäßig deaktiviert** ([warum](#riot-regeln)). |
| **CS pro Minute** | Immer sichtbar: dein CS/Min im Vergleich zum Durchschnitt eines Rangs (standardmäßig zwei Ränge über deinem). |
| **Profile** | Die 10 Spieler der Partie, dein Profil und eine Suche mit Rang, meistgespielten Champions und Verlauf. |
| **Championauswahl** | Neben dem Build: seine Verlässlichkeit (Winrate, Spiele, OP.GG-Tier), die vorteilhaften und nachteiligen Duelle (mit Hervorhebung der Champions, die der Gegner schon gewählt hat) sowie deine Meisterschaft und Winrate mit diesem Champion. Mit einem Klick der spezielle Build gegen jeden gegnerischen Champion samt Tipp. Du kannst wählen, aus welchen Rängen die Daten stammen (standardmäßig Smaragd+). Vor der Wahl die Tier-Liste deiner Position mit Ban-Vorschlägen. |
| **Spiel** | Auf dem Ladebildschirm die Labels „Main“ und „Serie“ und ein farbiger Punkt für Spieler, die zusammen spielen (Premades). Am Ende eine Zusammenfassung deiner Partie: KDA, CS/min im Vergleich zu deinem Rang, Schaden, Sicht und gewonnene oder verlorene LP. |
| **LP-Verlauf** | Hält die LP jeder Ranglisten-Partie und die Tagesbilanz fest, im Tab Profil. |
| **Weitere Overlays** | Symbol des nächsten Kern-Items, das dir fehlt, Ziel-CS beim nächsten Meilenstein (10, 15, 20… Min.), gesamte Golddifferenz des Teams mit TAB (gleiche Regeln wie bei der jedes Spielers) und **Strg+Umschalt+O**, um sie alle auszublenden. |
| **Infobereich** | Build neu importieren oder nach Updates suchen über das Menü des Symbols. Schlägt ein Import fehl, nennt es dir den Grund. Optional nimmt es nur die gefundene Partie an (standardmäßig deaktiviert). |
| **Tastatur** | **Strg+1…5** wechselt den Tab, **Strg+F** sucht einen Beschwörer und **Strg + / Strg − / Strg+0** passen den Zoom des Fensters an. |
| **Sprachen** | Fenster, Taskleistensymbol und Gegenstands-Set sind auf Spanisch, Englisch, Portugiesisch, Französisch, Deutsch, Italienisch, Russisch, vereinfachtem Chinesisch und Koreanisch verfügbar. Standardmäßig wird die Windows-Sprache verwendet; geändert wird sie unter **Einstellungen → Sprache**. |

Erkennt die Warteschlange (Ranked, Normal, ARAM, URF oder Nexus Blitz) und die zugewiesene Position. In Blind-Pick-Partien verwendet es die meistgespielte Position des Champions.

## Screenshots

<table>
<tr>
<td align="center"><img src="docs/img/ui_build.png" width="270" alt="Tab Build"><br><sub>Importierter Build</sub></td>
<td align="center"><img src="docs/img/ui_search.png" width="270" alt="Profilsuche"><br><sub>Profilsuche</sub></td>
<td align="center"><img src="docs/img/ui_settings.png" width="270" alt="Einstellungen"><br><sub>Einstellungen</sub></td>
</tr>
</table>

<p align="center">
<img src="docs/img/scoreboard.jpg" width="860" alt="Scoreboard mit der Golddifferenz unter jedem KDA"><br>
<sub>Golddifferenz im Vergleich zum Gegner in derselben Zeile. Wird bei 0 ausgeblendet und erscheint ab dem ersten Mal, dass du den Gegner siehst.</sub>
</p>

<p align="center">
<img src="docs/img/skills.png" height="150" alt="Hervorgehobener Aufstufungs-Pfeil">
&nbsp;&nbsp;
<img src="docs/img/cs.png" height="44" alt="Overlay für CS pro Minute">
</p>

## Leistung

<p align="center"><img src="docs/img/benchmark.svg" width="860" alt="Vergleich von RAM, Prozessen, CPU und Festplatte zwischen Bronze Planner und U.GG"></p>

| | Bronze Planner | U.GG | Unterschied |
|---|---:|---:|---:|
| Privater RAM im Hintergrund | **1,9 MB** | 1.876 MB | ~990× weniger |
| Privater RAM bei geöffnetem Fenster | **12,7 MB** | 1.876 MB | ~148× weniger |
| Prozesse | **1** (2 mit Fenster) | 32–42 | |
| Durchschnittliche CPU im Leerlauf | **0 %** | 0,83 % (Spitzen 12,5 %) | |
| Festplatte | **5,1 MB** | 446 MB Programm + 2,3 GB Daten | ~555× weniger |
| Bis das Fenster erscheint | **0,04 s** | ~1,0 s | |

<details>
<summary>Wie gemessen wurde</summary>

- **Rechner:** AMD Ryzen 7 9800X3D, AMD Radeon RX 9070 XT und Windows 11, im Dezember 2026.
- **Bedingungen:** LoL-Client geschlossen und beide Anwendungen nach dem Start im Leerlauf.
- **Messung:** jede Sekunde über 60 s, alle Prozesse jeder Anwendung, mit `Get-Process`. Der RAM ist **privater** Speicher (`PrivateMemorySize64`), der gemeinsam genutzte DLLs nicht doppelt zählt. Die CPU ist der Prozentsatz der gesamten logischen Kerne.
- **Start:** Zeit, bis der Prozess ein Fenster hat. Bei U.GG ist es das erste Fenster, bevor der Inhalt geladen wird.
- **Festplatte:** U.GG in `%LOCALAPPDATA%\Programs\U.GG` und `%APPDATA%\U.GG`. Bei Bronze Planner sind es die Programmdatei und ihr Datenordner.

Das sind Messwerte von nur einem Rechner und dienen als Anhaltspunkt. U.GG bietet mehr Funktionen (Overlays im Spiel, Tier-Listen usw.).
</details>

**Warum es so leichtgewichtig ist:**
- Rust, ohne Runtime und ohne eingebetteten Browser.
- Das Fenster wird per CPU mit [egui](https://github.com/emilk/egui) + `egui_software_backend` gezeichnet, ohne den Grafiktreiber zu laden (etwa 250 MB mit OpenGL auf AMD). Außerdem ist es ein eigener Prozess, der nur existiert, solange das Fenster geöffnet ist.
- Die Overlays sind geschichtete Win32-Fenster, die mit GDI gezeichnet werden.

## Installation

**Voraussetzungen:** 64-Bit-Windows 10 oder 11 und League of Legends. Sonst muss nichts installiert werden: Es ist eine einzige `.exe` ohne Abhängigkeiten. Es verwendet weder .NET noch Electron, noch einen Browser, noch das Visual C++ Redistributable, denn die C-Runtime ist enthalten und der Rest sind Windows-DLLs.

1. Lade `bronzeplanner.exe` vom [neuesten Release](https://github.com/AndoniRueda/BronzePlanner/releases/latest) herunter.
2. **Doppelklicke darauf.** Beim ersten Mal installiert es sich selbst und öffnet das Fenster:
   - es kopiert sich nach `%LOCALAPPDATA%\bronzePlanner`;
   - es trägt sich ins Startmenü ein, sodass du es über die Windows-Suche nach „Bronze Planner“ findest;
   - es wird zum Windows-Autostart hinzugefügt, nur für deinen Benutzer und ohne Administratorrechte;
   - es läuft weiter mit einem Symbol im Infobereich.

   Danach kannst du die heruntergeladene Datei löschen.

> Die Programmdatei ist nicht signiert, daher kann Windows SmartScreen beim ersten Mal warnen: „Weitere Informationen“ → „Trotzdem ausführen“. Du kannst den SHA-256-Hash prüfen, der im Release steht. Wenn du genau wissen willst, was es tut: Der Code ist hier. Die `.exe` jedes Releases wird von GitHub Actions aus diesem Repository gebaut, und du kannst sie selbst kompilieren (siehe [Kompilieren](#kompilieren)).

- **Aktualisieren:** geschieht seit v0.1.3 automatisch ([so funktioniert es](#automatische-updates)). Wenn du von einer älteren Version kommst, doppelklicke ein letztes Mal auf die neue `.exe`: Sie ersetzt die alte und behält deine Einstellungen.
- **Fenster öffnen:** Klick auf das Symbol im Infobereich.
- **Deinstallieren:** über **Windows-Einstellungen → Apps → Installierte Apps** oder mit dem Button **Deinstallieren** unter **Einstellungen**. Dabei werden auch die Konfiguration und der Verlauf gelöscht.

Über ein Terminal gibt es außerdem Befehle:

| Befehl | Was er macht |
|---|---|
| `bronzeplanner.exe` | Dasselbe wie der Doppelklick. |
| `bronzeplanner.exe install` | Installiert (oder aktualisiert), aktiviert den Start mit Windows und startet, ohne das Fenster zu öffnen. |
| `bronzeplanner.exe uninstall` | Deinstalliert es vollständig: beendet es, entfernt es aus dem Windows-Autostart, dem Startmenü und aus „Installierte Apps“ und löscht seinen Ordner. |
| `bronzeplanner.exe stop` | Beendet die laufende Instanz. |
| `bronzeplanner.exe ui` | Öffnet das Fenster. |
| `bronzeplanner.exe console` | Läuft aus dem aktuellen Ordner und zeigt das Log an (Debugging, ohne Installation). |

Die Konfiguration liegt in `%LOCALAPPDATA%\bronzePlanner\config.json` und wird im Tab **Einstellungen** bearbeitet. Das Log liegt im selben Ordner.

### Kompilieren

Du brauchst stabiles Rust mit der MSVC-Toolchain.

```powershell
cargo build --release      # target\release\bronzeplanner.exe
cargo test                 # tests unitarios
cargo test -- --ignored    # tests reales contra OP.GG y amitilted
```

Die Releases werden mit `cargo run --example release_sign -- sign <versión> bronzeplanner.exe` signiert, was den privaten Schlüssel des Autors (außerhalb des Repositorys) verwendet und die `.sig` erzeugt, die zusammen mit der `.exe` hochgeladen wird. Ein Release ohne gültige Signatur installiert sich nicht von selbst.

## So funktioniert es

```
 cliente de LoL ──LCU (127.0.0.1, WebSocket)──► Bronze Planner ──HTTPS──► OP.GG MCP (builds, perfiles)
                                                     │
 partida ──Live Client Data API (127.0.0.1:2999)─────┤──► overlays Win32 (habilidad, oro, CS)
                                                     │
                                                     ├──HTTPS──► amitilted.com (tabla de CS, cada X días)
                                                     │
                                                     └──HTTPS──► GitHub (versiones nuevas, firmadas)
```

- **Client.** Liest die `lockfile` des Clients und lauscht über die lokale API (LCU) auf dessen Ereignisse. Bei geschlossenem Client prüft es nur alle 5 s die `lockfile`.
- **Builds.** Fragt sie beim öffentlichen MCP-Server von OP.GG ab, sobald du mit der Maus über einen Champion fährst, und wendet sie an, wenn du ihn lockst.
- **Overlays.** Nutzen die offizielle [Live Client Data API](https://developer.riotgames.com/docs/lol#game-client-api_live-client-data-api) von Riot: Level, Gegenstände, CS und Gold der Gegenstände.
  - Für die Golddifferenz sucht es das Scoreboard in einem Screenshot (anhand der Champion-Porträts). So weiß es, wo es liegt und in welcher Reihenfolge die Zeilen stehen.
  - Alle Overlays sind für Klicks durchlässige transparente Fenster, die nie den Fokus übernehmen.
- **Ohne Tricks.** Es liest und schreibt weder den Spielspeicher, injiziert keinen Code und verwendet keine DirectX- oder Tastatur-Hooks. Es nutzt nur offizielle lokale APIs und das, was ohnehin auf dem Bildschirm zu sehen ist.

## Automatische Updates

Bronze Planner aktualisiert sich selbst, ohne dass du etwas tun musst:

1. Beim Start und danach einmal täglich fragt es GitHub nach dem neuesten Release dieses Repositorys.
2. Gibt es eine neuere Version, lädt es die `.exe` und ihre Signatur (`bronzeplanner.exe.sig`) herunter.
3. **Es installiert sie nur, wenn die Signatur vom Autor stammt.** Jede Version wird mit einem Ed25519-Schlüssel signiert, der nicht auf GitHub liegt, und das Programm trägt den öffentlichen Schlüssel zur Prüfung in sich. Die Signatur deckt den Inhalt der `.exe` und ihre Versionsnummer ab. So könnte selbst jemand, der in das GitHub-Konto eindringt, weder eine manipulierte Programmdatei einschleusen noch eine alte Version als neue ausgeben.
4. Es installiert sie, wenn LoL geschlossen oder im Hauptmenü ist und das Fenster von Bronze Planner geschlossen ist, **nie in der Championauswahl und nie im Spiel**. Es dauert weniger als eine Sekunde und behält deine Einstellungen.
5. Beim Öffnen des Fensters siehst du „Auf v… aktualisiert“, mit den Neuerungen der Version.

Es lässt sich unter **Einstellungen → Updates** deaktivieren, wo es auch einen Button **Jetzt suchen** gibt (ebenso im Menü des Symbols im Infobereich). Was du manuell suchst, wird auch installiert, wenn das automatische Update deaktiviert ist.

## Riot-Regeln

Riot erlaubt keine Tools, die Spielinformationen liefern, die der Spieler von sich aus nicht hätte, vor allem in Ranglisten-Spielen. Bronze Planner nutzt nur die offizielle lokale API und das, was ohnehin auf dem Bildschirm zu sehen ist:
- **Builds, Fähigkeiten und CS/Min** sind öffentliche oder deine eigenen Daten, wie bei jeder Build-Website.
- **Die Golddifferenz** wird nur aus den Gegenständen berechnet, die das Spiel anzeigt, während du den jeweiligen Gegner siehst, und merkt sich die zuletzt gesehenen, genau wie das Scoreboard.
- **Es macht nicht**, was Riot verbietet: Timer für Zauber, Ultimates oder Dschungel, MMR-Schätzungen oder das Anzeigen von Daten von Spielern, die Riot verbirgt. In der Championauswahl von Ranglisten-Spielen sind die Namen verborgen, deshalb erscheinen die Labels und Premades nur auf dem Ladebildschirm, wenn das Spiel sie bereits anzeigt.
- **Das Annehmen der Partie** beantwortet nur die Meldung des Clients und ist standardmäßig deaktiviert.

Trotzdem hat Riot die Golddifferenz (auch die des Teams) nicht ausdrücklich genehmigt, daher **wird sie in Ranglisten-Spielen nicht angezeigt**. Das erkennt es an der vom Client gemeldeten Warteschlange, und wenn es diese nicht ermitteln kann, zeigt es sie ebenfalls nicht an. Wenn du sie auch dort sehen willst, aktiviere sie unter **Einstellungen → Im Spiel → Auch in Ranglistenspielen**, auf eigene Verantwortung. In Normal, ARAM und den übrigen Warteschlangen funktioniert sie immer.

## Datenschutz und Sicherheit

Es verbindet sich nur mit diesen Diensten, immer über HTTPS:

| Ziel | Wofür | Wann |
|---|---|---|
| `127.0.0.1` (LCU und Port 2999) | Client und Spiel | Bei geöffnetem LoL |
| `mcp-api.op.gg` | Builds, Ränge und Verlauf | In der Championauswahl und bei der Profilsuche |
| `raw.communitydragon.org` | Symbole und Namen von Runen, Gegenständen und Champions | Nur bei geschlossenem Client; bei geöffnetem werden sie aus dem Client selbst gelesen |
| `amitilted.com` | CS-Tabelle nach Rang | Alle 7 Tage (einstellbar; 0 = nie) |
| `api.github.com` und `github.com` | Neue Versionen von Bronze Planner suchen und herunterladen | Beim Start und einmal täglich (deaktivierbar) |

- Der LP-Verlauf (`lp.json`) und die Konfiguration werden nur auf deinem Rechner gespeichert.
- Keine Telemetrie, keine Konten, keine API-Schlüssel. Es speichert keine Passwörter: Das der LCU erzeugt der Client in jeder Sitzung neu, es wird aus der `lockfile` gelesen und nur gegenüber `127.0.0.1` verwendet.
- Das selbstsignierte Zertifikat des Clients wird nur für `127.0.0.1` akzeptiert. Externe Verbindungen validieren TLS ganz normal, und lokale folgen keinen Weiterleitungen.
- Vor der Veröffentlichung wurde ein Sicherheitsaudit des Codes durchgeführt, und die CI führt bei jeder Änderung `cargo audit` und `clippy -D warnings` aus.

## Datenquellen

- **Builds, Profile und Verlauf:** [OP.GG](https://op.gg), über seinen öffentlichen MCP-Server.
- **Symbole:** LoL-Client und [CommunityDragon](https://communitydragon.org).
- **Referenz-CS pro Minute nach Rang und Rolle:** [amitilted.com — CS per minute by rank](https://amitilted.com/stats/cs-per-minute). Es sind Solo/Duo-Partien aus Nordamerika, berechnet aus der offiziellen Riot-API.
  - Das Programm enthält eine Kopie der Tabelle (Patches 25.24–26.20) und aktualisiert sie alle X Tage von der Seite (in den Einstellungen einstellbar).
  - Verglichen wird mit dem „typischen Spieler“ (dem Median) des gewählten Rangs.

## Autor

Erstellt von **Andoni Rueda** ([@AndoniRueda](https://github.com/AndoniRueda)).

## Lizenz

[MIT](LICENSE) © 2026 Andoni Rueda.

<sub>Bronze Planner wird von Riot Games nicht unterstützt und gibt nicht die Ansichten von Riot Games oder von irgendjemandem wieder, der offiziell an der Produktion oder Verwaltung von Riot-Games-Eigentum beteiligt ist. Riot Games und alle zugehörigen Eigentümer sind Marken oder eingetragene Marken von Riot Games, Inc. OP.GG, U.GG und amitilted.com sind Eigentum ihrer jeweiligen Inhaber; Bronze Planner ist nicht mit ihnen verbunden.</sub>
