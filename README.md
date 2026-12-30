<div align="center">

**Español** · [English](README.en.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [简体中文](README.zh-CN.md) · [한국어](README.ko.md)

<img src="assets/logo_256.png" width="112" alt="Logo de Bronze Planner">

# Bronze Planner

**Builds de OP.GG importadas solas y overlays en partida para League of Legends, en un único ejecutable de 5 MB que usa 2 MB de RAM.**

[![Release](https://img.shields.io/github/v/release/AndoniRueda/BronzePlanner?color=d68c42&label=release)](https://github.com/AndoniRueda/BronzePlanner/releases/latest)
[![CI](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml/badge.svg)](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml)
[![Licencia: MIT](https://img.shields.io/badge/licencia-MIT-d68c42.svg)](LICENSE)
![Plataforma](https://img.shields.io/badge/plataforma-Windows%2010%2F11-0c0f14.svg)
![Rust](https://img.shields.io/badge/hecho%20con-Rust-b7410e.svg)

<img src="docs/img/ingame.jpg" width="860" alt="Partida con los overlays de Bronze Planner: diferencia de oro bajo cada KDA, CS por minuto arriba a la derecha y la flecha de la habilidad que toca subir resaltada">

</div>

---

## Qué hace

Al bloquear campeón, Bronze Planner importa la build más jugada de OP.GG al cliente, sin que tengas que tocar nada. En partida añade tres overlays discretos:

| | |
|---|---|
| **Runas** | Crea la página `BP <campeón> <posición>` y reemplaza solo sus propias páginas. Si no te queda ningún hueco libre, sustituye la página que tengas seleccionada (como U.GG o Porofessor). |
| **Objetos** | Añade un set en la tienda con iniciales, núcleo y opciones para el 4.º, 5.º y 6.º objeto. |
| **Hechizos** | Pone los de OP.GG, con Destello en la tecla que elijas (D o F). |
| **Habilidades** | Un brillo bronce pulsante sobre la flecha de subir de nivel de la habilidad que toca según la build. Se ajusta solo al tamaño del HUD. |
| **Diferencia de oro** | Bajo el KDA de cada jugador al pulsar TAB, frente al rival de la misma fila del marcador (+ en azul, − en rojo). Sigue al marcador si lo arrastras o reordenas las filas. **En clasificatorias está desactivada por defecto** ([por qué](#normas-de-riot)). |
| **CS por minuto** | Siempre visible: tu CS/min frente a la media de un rango (por defecto, dos por encima del tuyo). |
| **Perfiles** | Los 10 jugadores de la partida, tu perfil y un buscador con rango, campeones más jugados e historial. |
| **Selección de campeón** | Junto a la build: su fiabilidad (winrate, partidas, tier de OP.GG), los enfrentamientos a favor y en contra (resaltando los campeones que ya eligió el rival) y tu maestría y winrate con ese campeón. Con un clic, la build específica contra cada campeón rival, con su consejo. Puedes elegir de qué rangos salen los datos (Esmeralda+ por defecto). Antes de elegir, la tier list de tu posición con sugerencias de baneo. |
| **Partida** | En la pantalla de carga, etiquetas «Main» y «Racha» y un punto de color para quienes juegan juntos (premades). Al terminar, un resumen de tu partida: KDA, CS/min frente a tu rango, daño, visión y LP ganados o perdidos. |
| **Historial de LP** | Apunta los LP de cada partida clasificatoria y el balance del día, en la pestaña Perfil. |
| **Más overlays** | Icono del siguiente objeto del núcleo que te falta, CS objetivo en el próximo hito (10, 15, 20… min), diferencia de oro total del equipo con TAB (mismas reglas que la de cada jugador) y **Ctrl+Shift+O** para ocultarlos todos. |
| **Bandeja** | Reimportar la build o buscar actualizaciones desde el menú del icono. Si una importación falla, te avisa con el motivo. Opcionalmente, acepta solo la partida encontrada (desactivado por defecto). |
| **Teclado** | **Ctrl+1…5** cambia de pestaña, **Ctrl+F** busca un invocador y **Ctrl + / Ctrl − / Ctrl+0** ajustan el zoom de la ventana. |
| **Idiomas** | La ventana, el icono de la bandeja y el set de objetos están en español, inglés, portugués, francés, alemán, italiano, ruso, chino simplificado y coreano. Por defecto usa el idioma de Windows; se cambia en **Ajustes → Idioma**. |

Detecta la cola (clasificatoria, normal, ARAM, URF o Nexus Blitz) y la posición asignada. En partidas a ciegas usa la posición más jugada del campeón.

## Capturas

<table>
<tr>
<td align="center"><img src="docs/img/ui_build.png" width="270" alt="Pestaña Build"><br><sub>Build importada</sub></td>
<td align="center"><img src="docs/img/ui_search.png" width="270" alt="Buscador de perfiles"><br><sub>Buscador de perfiles</sub></td>
<td align="center"><img src="docs/img/ui_settings.png" width="270" alt="Ajustes"><br><sub>Ajustes</sub></td>
</tr>
</table>

<p align="center">
<img src="docs/img/scoreboard.jpg" width="860" alt="Marcador con la diferencia de oro bajo cada KDA"><br>
<sub>Diferencia de oro frente al rival de la misma fila. Se oculta si es 0 y aparece a partir de la primera vez que ves al enemigo.</sub>
</p>

<p align="center">
<img src="docs/img/skills.png" height="150" alt="Flecha de subir de nivel resaltada">
&nbsp;&nbsp;
<img src="docs/img/cs.png" height="44" alt="Overlay de CS por minuto">
</p>

## Rendimiento

<p align="center"><img src="docs/img/benchmark.svg" width="860" alt="Comparativa de RAM, procesos, CPU y disco entre Bronze Planner y U.GG"></p>

| | Bronze Planner | U.GG | Diferencia |
|---|---:|---:|---:|
| RAM privada en segundo plano | **1,9 MB** | 1.876 MB | ~990× menos |
| RAM privada con la ventana abierta | **12,7 MB** | 1.876 MB | ~148× menos |
| Procesos | **1** (2 con la ventana) | 32–42 | |
| CPU media en reposo | **0 %** | 0,83 % (picos 12,5 %) | |
| Disco | **5,1 MB** | 446 MB de programa + 2,3 GB de datos | ~555× menos |
| Hasta que aparece la ventana | **0,04 s** | ~1,0 s | |

<details>
<summary>Cómo se midió</summary>

- **Equipo:** AMD Ryzen 7 9800X3D, AMD Radeon RX 9070 XT y Windows 11, en diciembre de 2026.
- **Condiciones:** cliente de LoL cerrado y ambas aplicaciones en reposo tras arrancar.
- **Muestreo:** cada segundo durante 60 s de todos los procesos de cada aplicación, con `Get-Process`. La RAM es memoria **privada** (`PrivateMemorySize64`), que no cuenta dos veces las DLL compartidas. La CPU es el porcentaje del total de núcleos lógicos.
- **Arranque:** tiempo hasta que el proceso tiene ventana. En U.GG es la primera ventana, antes de cargar el contenido.
- **Disco:** U.GG en `%LOCALAPPDATA%\Programs\U.GG` y `%APPDATA%\U.GG`. Bronze Planner son el ejecutable y su carpeta de datos.

Son medidas de un solo equipo y orientativas. U.GG ofrece más funciones (overlays dentro del juego, tier lists, etc.).
</details>

**Por qué es tan ligero:**
- Rust, sin runtime ni navegador embebido.
- La ventana se dibuja por CPU con [egui](https://github.com/emilk/egui) + `egui_software_backend`, sin cargar el driver gráfico (unos 250 MB con OpenGL en AMD). Además es un proceso aparte que solo existe mientras está abierta.
- Los overlays son ventanas en capas de Win32 dibujadas con GDI.

## Instalación

**Requisitos:** Windows 10 u 11 de 64 bits y League of Legends. No hace falta instalar nada más: es un único `.exe` sin dependencias. No usa .NET, Electron, navegador ni Visual C++ Redistributable, porque el runtime de C va incluido y el resto son DLL de Windows.

1. Descarga `bronzeplanner.exe` de la [última release](https://github.com/AndoniRueda/BronzePlanner/releases/latest).
2. **Haz doble clic.** La primera vez se instala solo y abre la ventana:
   - se copia a `%LOCALAPPDATA%\bronzePlanner`;
   - se añade al menú Inicio, así que lo encuentras buscando «Bronze Planner» en Windows;
   - se añade al inicio de Windows, solo para tu usuario y sin permisos de administrador;
   - queda en marcha con un icono en la bandeja.

   Después puedes borrar el archivo descargado.

> El ejecutable no está firmado, así que Windows SmartScreen puede avisar la primera vez: «Más información» → «Ejecutar de todas formas». Puedes comprobar el SHA-256 que figura en la release. Si quieres saber exactamente qué hace, el código está aquí: el `.exe` de cada release lo compila GitHub Actions a partir de este repositorio, y puedes compilarlo tú mismo (ver [Compilar](#compilar)).

- **Actualizar:** es automático desde la v0.1.3 ([cómo funciona](#actualizaciones-automáticas)). Si vienes de una versión anterior, haz doble clic en el `.exe` nuevo una última vez: sustituye a la anterior y conserva tus ajustes.
- **Abrir la ventana:** clic en el icono de la bandeja.
- **Desinstalar:** desde **Configuración de Windows → Aplicaciones instaladas**, o con el botón **Desinstalar** de **Ajustes**. Borra también la configuración y el historial.

Desde una terminal también hay comandos:

| Comando | Qué hace |
|---|---|
| `bronzeplanner.exe` | Lo mismo que el doble clic. |
| `bronzeplanner.exe install` | Instala (o actualiza), activa el arranque con Windows e inicia, sin abrir la ventana. |
| `bronzeplanner.exe uninstall` | Lo desinstala del todo: lo detiene y lo quita del inicio de Windows, del menú Inicio y de «Aplicaciones instaladas», y borra su carpeta. |
| `bronzeplanner.exe stop` | Detiene la instancia en ejecución. |
| `bronzeplanner.exe ui` | Abre la ventana. |
| `bronzeplanner.exe console` | Ejecuta desde la carpeta actual mostrando el log (depuración, sin instalar). |

La configuración está en `%LOCALAPPDATA%\bronzePlanner\config.json` y se edita desde la pestaña **Ajustes**. El log está en la misma carpeta.

### Compilar

Necesitas Rust estable con la toolchain MSVC.

```powershell
cargo build --release      # target\release\bronzeplanner.exe
cargo test                 # tests unitarios
cargo test -- --ignored    # tests reales contra OP.GG y amitilted
```

Las releases se firman con `cargo run --example release_sign -- sign <versión> bronzeplanner.exe`, que usa la clave privada del autor (fuera del repositorio) y crea el `.sig` que se sube junto al `.exe`. Una release sin firma válida no se instala sola.

## Cómo funciona

```
 cliente de LoL ──LCU (127.0.0.1, WebSocket)──► Bronze Planner ──HTTPS──► OP.GG MCP (builds, perfiles)
                                                     │
 partida ──Live Client Data API (127.0.0.1:2999)─────┤──► overlays Win32 (habilidad, oro, CS)
                                                     │
                                                     ├──HTTPS──► amitilted.com (tabla de CS, cada X días)
                                                     │
                                                     └──HTTPS──► GitHub (versiones nuevas, firmadas)
```

- **Cliente.** Lee el `lockfile` del cliente y escucha sus eventos por la API local (LCU). Con el cliente cerrado solo comprueba el `lockfile` cada 5 s.
- **Builds.** Las pide al servidor MCP público de OP.GG en cuanto pasas el ratón por un campeón y las aplica al bloquearlo.
- **Overlays.** Usan la [Live Client Data API](https://developer.riotgames.com/docs/lol#game-client-api_live-client-data-api) oficial de Riot: nivel, objetos, CS y oro de los objetos.
  - Para la diferencia de oro busca el marcador en una captura de pantalla (los retratos de los campeones). Así sabe dónde está y en qué orden están las filas.
  - Todos los overlays son ventanas transparentes a los clics que nunca toman el foco.
- **Sin trampas.** No lee ni escribe la memoria del juego, no inyecta código y no usa hooks de DirectX ni de teclado. Solo usa APIs locales oficiales y lo que ya se ve en pantalla.

## Actualizaciones automáticas

Bronze Planner se actualiza solo, sin que tengas que hacer nada:

1. Al arrancar y luego una vez al día pregunta a GitHub por la última release de este repositorio.
2. Si hay una versión más nueva, descarga el `.exe` y su firma (`bronzeplanner.exe.sig`).
3. **Solo la instala si la firma es del autor.** Cada versión se firma con una clave Ed25519 que no está en GitHub, y el programa lleva dentro la clave pública para comprobarla. La firma cubre el contenido del `.exe` y su número de versión. Así, aunque alguien entrara en la cuenta de GitHub, no podría colar un ejecutable modificado ni hacer pasar una versión antigua por nueva.
4. La instala con el LoL cerrado o en el menú principal y con la ventana de Bronze Planner cerrada, **nunca en la selección de campeón ni en partida**. Tarda menos de un segundo y conserva tus ajustes.
5. Al abrir la ventana verás «Actualizado a la v…», con las novedades de la versión.

Se puede desactivar en **Ajustes → Actualizaciones**, donde también hay un botón **Buscar ahora** (también en el menú del icono de la bandeja). Lo que busques a mano se instala aunque la actualización automática esté desactivada.

## Normas de Riot

Riot no permite herramientas que den información de la partida que el jugador no tendría por sí mismo, sobre todo en clasificatorias. Bronze Planner solo usa la API local oficial y lo que ya se ve en pantalla:
- **Builds, habilidades y CS/min** son datos públicos o tuyos, como los de cualquier web de builds.
- **La diferencia de oro** se calcula solo con los objetos que el juego muestra mientras ves a cada rival, y recuerda los últimos vistos igual que el marcador.
- **No hace** lo que Riot prohíbe: temporizadores de hechizos, definitivas o jungla, estimaciones de MMR, ni mostrar datos de jugadores que Riot oculta. En la selección de campeón de clasificatorias los nombres están ocultos, así que las etiquetas y los premades solo aparecen en la pantalla de carga, cuando el juego ya los muestra.
- **Aceptar la partida** solo responde al aviso del cliente y viene desactivado.

Aun así, Riot no ha aprobado expresamente la diferencia de oro (tampoco la del equipo), así que **en clasificatorias no se muestra**. Lo sabe por la cola que indica el cliente, y si no puede saberla tampoco la muestra. Si quieres verla también ahí, actívala en **Ajustes → En partida → También en clasificatorias**, bajo tu responsabilidad. En normales, ARAM y demás colas funciona siempre.

## Privacidad y seguridad

Solo se conecta a estos servicios, siempre por HTTPS:

| Destino | Para qué | Cuándo |
|---|---|---|
| `127.0.0.1` (LCU y puerto 2999) | Cliente y partida | Con el LoL abierto |
| `mcp-api.op.gg` | Builds, rangos e historial | En la selección de campeón y al buscar perfiles |
| `raw.communitydragon.org` | Iconos y nombres de runas, objetos y campeones | Solo con el cliente cerrado; con él abierto se leen del propio cliente |
| `amitilted.com` | Tabla de CS por rango | Cada 7 días (ajustable; 0 = nunca) |
| `api.github.com` y `github.com` | Buscar y descargar versiones nuevas de Bronze Planner | Al arrancar y una vez al día (desactivable) |

- El historial de LP (`lp.json`) y la configuración se guardan solo en tu equipo.
- Sin telemetría, cuentas ni claves de API. No guarda contraseñas: la de la LCU la genera el cliente en cada sesión, se lee del `lockfile` y solo se usa contra `127.0.0.1`.
- El certificado autofirmado del cliente solo se acepta para `127.0.0.1`. Las conexiones externas validan TLS con normalidad, y las locales no siguen redirecciones.
- Antes de publicarlo se hizo una auditoría de seguridad del código, y la CI ejecuta `cargo audit` y `clippy -D warnings` en cada cambio.

## Fuentes de datos

- **Builds, perfiles e historial:** [OP.GG](https://op.gg), mediante su servidor MCP público.
- **Iconos:** cliente de LoL y [CommunityDragon](https://communitydragon.org).
- **CS por minuto de referencia por rango y rol:** [amitilted.com — CS per minute by rank](https://amitilted.com/stats/cs-per-minute). Son partidas de solo/dúo de Norteamérica calculadas a partir de la API oficial de Riot.
  - El programa incluye una copia de la tabla (parches 25.24–26.20) y la actualiza de la página cada X días (configurable en Ajustes).
  - Se compara con el «jugador típico» (la mediana) del rango elegido.

## Autor

Creado por **Andoni Rueda** ([@AndoniRueda](https://github.com/AndoniRueda)).

## Licencia

[MIT](LICENSE) © 2026 Andoni Rueda.

<sub>Bronze Planner no está respaldado por Riot Games y no refleja las opiniones de Riot Games ni de nadie implicado oficialmente en la producción o gestión de las propiedades de Riot Games. Riot Games y todas las propiedades asociadas son marcas comerciales o registradas de Riot Games, Inc. OP.GG, U.GG y amitilted.com son propiedad de sus respectivos dueños; Bronze Planner no está afiliado a ellos.</sub>
