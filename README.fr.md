<div align="center">

[Español](README.md) · [English](README.en.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [简体中文](README.zh-CN.md) · [한국어](README.ko.md)

<img src="assets/logo_256.png" width="112" alt="Logo de Bronze Planner">

# Bronze Planner

**Des builds OP.GG importées automatiquement et des overlays en partie pour League of Legends, dans un seul exécutable de 5 Mo qui utilise 2 Mo de RAM.**

[![Release](https://img.shields.io/github/v/release/AndoniRueda/BronzePlanner?color=d68c42&label=release)](https://github.com/AndoniRueda/BronzePlanner/releases/latest)
[![CI](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml/badge.svg)](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml)
[![Licence : MIT](https://img.shields.io/badge/licence-MIT-d68c42.svg)](LICENSE)
![Plateforme](https://img.shields.io/badge/plateforme-Windows%2010%2F11-0c0f14.svg)
![Rust](https://img.shields.io/badge/fait%20avec-Rust-b7410e.svg)

<img src="docs/img/ingame.jpg" width="860" alt="Partie avec les overlays de Bronze Planner : écart d'or sous chaque KDA, CS par minute en haut à droite et flèche de la compétence à améliorer mise en évidence">

</div>

---

## Ce que ça fait

Quand tu verrouilles ton champion, Bronze Planner importe dans le client la build la plus jouée d'OP.GG, sans que tu aies à toucher à quoi que ce soit. En partie, il ajoute trois overlays discrets :

| | |
|---|---|
| **Runes** | Crée la page `BP <champion> <poste>` et ne remplace que ses propres pages. S'il ne te reste aucun emplacement libre, il remplace la page que tu as sélectionnée (comme U.GG ou Porofessor). |
| **Objets** | Ajoute un set dans la boutique avec les objets de départ, le cœur de build et des options pour les 4e, 5e et 6e objets. |
| **Sorts d'invocateur** | Met ceux d'OP.GG, avec Saut éclair (Flash) sur la touche de ton choix (D ou F). |
| **Compétences** | Une lueur bronze pulsante sur la flèche d'amélioration de la compétence à monter selon la build. Elle s'adapte automatiquement à la taille de l'interface. |
| **Écart d'or** | Sous le KDA de chaque joueur quand tu appuies sur TAB, face à l'adversaire de la même ligne du tableau des scores (+ en bleu, − en rouge). Il suit le tableau si tu le déplaces ou si tu réorganises les lignes. **En classée, il est désactivé par défaut** ([pourquoi](#règles-de-riot)). |
| **CS par minute** | Toujours visible : ton CS/min face à la moyenne d'un rang (par défaut, deux rangs au-dessus du tien). |
| **Profils** | Les 10 joueurs de la partie, ton profil et une recherche avec rang, champions les plus joués et historique. |
| **Sélection des champions** | À côté du build : sa fiabilité (winrate, parties, tier d'OP.GG), les confrontations favorables et défavorables (en mettant en évidence les champions déjà choisis par l'adversaire) et ta maîtrise et ton winrate avec ce champion. En un clic, le build spécifique contre chaque champion adverse, avec son conseil. Tu peux choisir de quels rangs viennent les données (Émeraude+ par défaut). Avant de choisir, la tier list de ton poste avec des suggestions de bans. |
| **Partie** | Sur l'écran de chargement, des étiquettes « Main » et « Série » et un point de couleur pour ceux qui jouent ensemble (premades). À la fin, un résumé de ta partie : KDA, CS/min par rapport à ton rang, dégâts, vision et LP gagnés ou perdus. |
| **Historique des LP** | Note les LP de chaque partie classée et le bilan de la journée, dans l'onglet Profil. |
| **Plus d'overlays** | Icône du prochain objet principal qui te manque, CS cible au prochain palier (10, 15, 20… min), écart d'or total de l'équipe avec TAB (mêmes règles que celui de chaque joueur) et **Ctrl+Maj+O** pour tous les masquer. |
| **Zone de notification** | Réimporter le build ou rechercher des mises à jour depuis le menu de l'icône. Si un import échoue, il t'en indique la raison. En option, il accepte uniquement la partie trouvée (désactivé par défaut). |
| **Clavier** | **Ctrl+1…5** change d'onglet, **Ctrl+F** recherche un invocateur et **Ctrl + / Ctrl − / Ctrl+0** règlent le zoom de la fenêtre. |
| **Langues** | La fenêtre, l'icône de la barre des tâches et le set d'objets sont en espagnol, anglais, portugais, français, allemand, italien, russe, chinois simplifié et coréen. Par défaut, il utilise la langue de Windows ; on la change dans **Paramètres → Langue**. |

Il détecte la file (classée, normale, ARAM, URF ou Nexus Blitz) et le poste attribué. En draft à l'aveugle, il utilise le poste le plus joué du champion.

## Captures d'écran

<table>
<tr>
<td align="center"><img src="docs/img/ui_build.png" width="270" alt="Onglet Build"><br><sub>Build importée</sub></td>
<td align="center"><img src="docs/img/ui_search.png" width="270" alt="Recherche de profils"><br><sub>Recherche de profils</sub></td>
<td align="center"><img src="docs/img/ui_settings.png" width="270" alt="Paramètres"><br><sub>Paramètres</sub></td>
</tr>
</table>

<p align="center">
<img src="docs/img/scoreboard.jpg" width="860" alt="Tableau des scores avec l'écart d'or sous chaque KDA"><br>
<sub>Écart d'or face à l'adversaire de la même ligne. Il est masqué s'il vaut 0 et apparaît dès la première fois que tu vois l'ennemi.</sub>
</p>

<p align="center">
<img src="docs/img/skills.png" height="150" alt="Flèche d'amélioration mise en évidence">
&nbsp;&nbsp;
<img src="docs/img/cs.png" height="44" alt="Overlay de CS par minute">
</p>

## Performances

<p align="center"><img src="docs/img/benchmark.svg" width="860" alt="Comparaison de la RAM, des processus, du CPU et du disque entre Bronze Planner et U.GG"></p>

| | Bronze Planner | U.GG | Différence |
|---|---:|---:|---:|
| RAM privée en arrière-plan | **1,9 Mo** | 1 876 Mo | ~990× moins |
| RAM privée avec la fenêtre ouverte | **12,7 Mo** | 1 876 Mo | ~148× moins |
| Processus | **1** (2 avec la fenêtre) | 32–42 | |
| CPU moyen au repos | **0 %** | 0,83 % (pics à 12,5 %) | |
| Disque | **5,1 Mo** | 446 Mo de programme + 2,3 Go de données | ~555× moins |
| Jusqu'à l'apparition de la fenêtre | **0,04 s** | ~1,0 s | |

<details>
<summary>Comment ça a été mesuré</summary>

- **Machine :** AMD Ryzen 7 9800X3D, AMD Radeon RX 9070 XT et Windows 11, en décembre 2026.
- **Conditions :** client LoL fermé et les deux applications au repos après le démarrage.
- **Échantillonnage :** toutes les secondes pendant 60 s, sur tous les processus de chaque application, avec `Get-Process`. La RAM est la mémoire **privée** (`PrivateMemorySize64`), qui ne compte pas deux fois les DLL partagées. Le CPU est le pourcentage du total des cœurs logiques.
- **Démarrage :** temps jusqu'à ce que le processus ait une fenêtre. Pour U.GG, c'est la première fenêtre, avant le chargement du contenu.
- **Disque :** U.GG dans `%LOCALAPPDATA%\Programs\U.GG` et `%APPDATA%\U.GG`. Pour Bronze Planner, l'exécutable et son dossier de données.

Ce sont des mesures faites sur une seule machine, à titre indicatif. U.GG offre plus de fonctionnalités (overlays en jeu, tier lists, etc.).
</details>

**Pourquoi il est aussi léger :**
- Rust, sans runtime ni navigateur intégré.
- La fenêtre est dessinée par le CPU avec [egui](https://github.com/emilk/egui) + `egui_software_backend`, sans charger le pilote graphique (environ 250 Mo avec OpenGL sur AMD). De plus, c'est un processus séparé qui n'existe que tant qu'elle est ouverte.
- Les overlays sont des fenêtres en couches Win32 dessinées avec GDI.

## Installation

**Prérequis :** Windows 10 ou 11 64 bits et League of Legends. Rien d'autre à installer : c'est un unique `.exe` sans dépendances. Il n'utilise ni .NET, ni Electron, ni navigateur, ni Visual C++ Redistributable, car le runtime C est inclus et le reste ce sont des DLL de Windows.

1. Télécharge `bronzeplanner.exe` depuis la [dernière release](https://github.com/AndoniRueda/BronzePlanner/releases/latest).
2. **Double-clique dessus.** La première fois, il s'installe tout seul et ouvre la fenêtre :
   - il se copie dans `%LOCALAPPDATA%\bronzePlanner` ;
   - il s'ajoute au menu Démarrer : tu le trouves en cherchant « Bronze Planner » dans Windows ;
   - il s'ajoute au démarrage de Windows, uniquement pour ton utilisateur et sans droits d'administrateur ;
   - il reste actif avec une icône dans la zone de notification.

   Ensuite, tu peux supprimer le fichier téléchargé.

> L'exécutable n'est pas signé, donc Windows SmartScreen peut afficher un avertissement la première fois : « Informations complémentaires » → « Exécuter quand même ». Tu peux vérifier le SHA-256 indiqué dans la release. Si tu veux savoir exactement ce qu'il fait, le code est ici : le `.exe` de chaque release est compilé par GitHub Actions à partir de ce dépôt, et tu peux le compiler toi-même (voir [Compiler](#compiler)).

- **Mettre à jour :** c'est automatique depuis la v0.1.3 ([comment ça marche](#mises-à-jour-automatiques)). Si tu viens d'une version antérieure, double-clique une dernière fois sur le nouvel `.exe` : il remplace l'ancien et conserve tes réglages.
- **Ouvrir la fenêtre :** clic sur l'icône de la zone de notification.
- **Désinstaller :** depuis **Paramètres de Windows → Applications → Applications installées**, ou avec le bouton **Désinstaller** dans **Paramètres**. Cela supprime aussi la configuration et l'historique.

Depuis un terminal, il existe aussi des commandes :

| Commande | Ce qu'elle fait |
|---|---|
| `bronzeplanner.exe` | Identique au double-clic. |
| `bronzeplanner.exe install` | Installe (ou met à jour), active le lancement avec Windows et démarre, sans ouvrir la fenêtre. |
| `bronzeplanner.exe uninstall` | Le désinstalle complètement : l'arrête, le retire du démarrage de Windows, du menu Démarrer et de « Applications installées », et supprime son dossier. |
| `bronzeplanner.exe stop` | Arrête l'instance en cours d'exécution. |
| `bronzeplanner.exe ui` | Ouvre la fenêtre. |
| `bronzeplanner.exe console` | S'exécute depuis le dossier actuel en affichant le log (débogage, sans installation). |

La configuration se trouve dans `%LOCALAPPDATA%\bronzePlanner\config.json` et s'édite depuis l'onglet **Paramètres**. Le log est dans le même dossier.

### Compiler

Il te faut Rust stable avec la toolchain MSVC.

```powershell
cargo build --release      # target\release\bronzeplanner.exe
cargo test                 # tests unitarios
cargo test -- --ignored    # tests reales contra OP.GG y amitilted
```

Les releases sont signées avec `cargo run --example release_sign -- sign <versión> bronzeplanner.exe`, qui utilise la clé privée de l'auteur (hors du dépôt) et crée le `.sig` publié avec le `.exe`. Une release sans signature valide ne s'installe pas toute seule.

## Comment ça marche

```
 cliente de LoL ──LCU (127.0.0.1, WebSocket)──► Bronze Planner ──HTTPS──► OP.GG MCP (builds, perfiles)
                                                     │
 partida ──Live Client Data API (127.0.0.1:2999)─────┤──► overlays Win32 (habilidad, oro, CS)
                                                     │
                                                     ├──HTTPS──► amitilted.com (tabla de CS, cada X días)
                                                     │
                                                     └──HTTPS──► GitHub (versiones nuevas, firmadas)
```

- **Client.** Il lit le `lockfile` du client et écoute ses événements via l'API locale (LCU). Quand le client est fermé, il se contente de vérifier le `lockfile` toutes les 5 s.
- **Builds.** Il les demande au serveur MCP public d'OP.GG dès que tu survoles un champion et les applique quand tu le verrouilles.
- **Overlays.** Ils utilisent la [Live Client Data API](https://developer.riotgames.com/docs/lol#game-client-api_live-client-data-api) officielle de Riot : niveau, objets, CS et or des objets.
  - Pour l'écart d'or, il cherche le tableau des scores dans une capture d'écran (les portraits des champions). Ainsi, il sait où il se trouve et dans quel ordre sont les lignes.
  - Tous les overlays sont des fenêtres transparentes aux clics qui ne prennent jamais le focus.
- **Sans triche.** Il ne lit ni n'écrit la mémoire du jeu, n'injecte aucun code et n'utilise aucun hook DirectX ou clavier. Il n'utilise que des API locales officielles et ce qui est déjà visible à l'écran.

## Mises à jour automatiques

Bronze Planner se met à jour tout seul, sans que tu aies rien à faire :

1. Au démarrage, puis une fois par jour, il demande à GitHub la dernière release de ce dépôt.
2. S'il existe une version plus récente, il télécharge le `.exe` et sa signature (`bronzeplanner.exe.sig`).
3. **Il ne l'installe que si la signature est celle de l'auteur.** Chaque version est signée avec une clé Ed25519 qui n'est pas sur GitHub, et le programme embarque la clé publique pour la vérifier. La signature couvre le contenu du `.exe` et son numéro de version. Ainsi, même si quelqu'un accédait au compte GitHub, il ne pourrait ni glisser un exécutable modifié, ni faire passer une ancienne version pour une nouvelle.
4. Il l'installe quand LoL est fermé ou dans le menu principal et que la fenêtre de Bronze Planner est fermée, **jamais pendant la sélection des champions ni en partie**. Cela prend moins d'une seconde et conserve tes réglages.
5. En ouvrant la fenêtre, tu verras « Mis à jour vers la v… », avec les nouveautés de la version.

On peut le désactiver dans **Paramètres → Mises à jour**, où se trouve aussi un bouton **Rechercher maintenant** (également dans le menu de l'icône de la zone de notification). Ce que tu recherches manuellement est installé même si la mise à jour automatique est désactivée.

## Règles de Riot

Riot n'autorise pas les outils qui donnent des informations sur la partie que le joueur n'aurait pas par lui-même, surtout en classée. Bronze Planner n'utilise que l'API locale officielle et ce qui est déjà visible à l'écran :
- **Les builds, les compétences et le CS/min** sont des données publiques ou les tiennes, comme celles de n'importe quel site de builds.
- **L'écart d'or** est calculé uniquement avec les objets que le jeu affiche pendant que tu vois chaque adversaire, et il retient les derniers vus, comme le fait le tableau des scores.
- **Il ne fait pas** ce que Riot interdit : chronomètres de sorts, d'ultimes ou de jungle, estimations de MMR, ni affichage de données de joueurs que Riot masque. En sélection des champions en classée, les noms sont masqués ; les étiquettes et les premades n'apparaissent donc que sur l'écran de chargement, quand le jeu les affiche déjà.
- **Accepter la partie** répond uniquement à l'invite du client et est désactivé par défaut.

Malgré cela, Riot n'a pas expressément approuvé l'écart d'or (ni celui de l'équipe), donc **il n'est pas affiché en classée**. Il le sait grâce à la file indiquée par le client, et s'il ne peut pas la connaître, il ne l'affiche pas non plus. Si tu veux le voir là aussi, active-le dans **Paramètres → En partie → Aussi en classée**, sous ta responsabilité. En normale, ARAM et les autres files, il fonctionne toujours.

## Confidentialité et sécurité

Il se connecte uniquement à ces services, toujours en HTTPS :

| Destination | Pourquoi | Quand |
|---|---|---|
| `127.0.0.1` (LCU et port 2999) | Client et partie | Quand LoL est ouvert |
| `mcp-api.op.gg` | Builds, rangs et historique | Pendant la sélection des champions et lors de la recherche de profils |
| `raw.communitydragon.org` | Icônes et noms des runes, objets et champions | Uniquement quand le client est fermé ; quand il est ouvert, ils sont lus depuis le client lui-même |
| `amitilted.com` | Table de CS par rang | Tous les 7 jours (réglable ; 0 = jamais) |
| `api.github.com` et `github.com` | Rechercher et télécharger les nouvelles versions de Bronze Planner | Au démarrage et une fois par jour (désactivable) |

- L'historique des LP (`lp.json`) et la configuration sont stockés uniquement sur ton ordinateur.
- Pas de télémétrie, de comptes ni de clés d'API. Il ne stocke aucun mot de passe : celui de la LCU est généré par le client à chaque session, lu depuis le `lockfile` et utilisé uniquement vers `127.0.0.1`.
- Le certificat autosigné du client n'est accepté que pour `127.0.0.1`. Les connexions externes valident TLS normalement, et les connexions locales ne suivent pas les redirections.
- Avant la publication, un audit de sécurité du code a été réalisé, et la CI exécute `cargo audit` et `clippy -D warnings` à chaque modification.

## Sources de données

- **Builds, profils et historique :** [OP.GG](https://op.gg), via son serveur MCP public.
- **Icônes :** client LoL et [CommunityDragon](https://communitydragon.org).
- **CS par minute de référence par rang et par rôle :** [amitilted.com — CS per minute by rank](https://amitilted.com/stats/cs-per-minute). Ce sont des parties en solo/duo d'Amérique du Nord, calculées à partir de l'API officielle de Riot.
  - Le programme inclut une copie de la table (patchs 25.24–26.20) et la met à jour depuis la page tous les X jours (configurable dans Paramètres).
  - La comparaison se fait avec le « joueur typique » (la médiane) du rang choisi.

## Auteur

Créé par **Andoni Rueda** ([@AndoniRueda](https://github.com/AndoniRueda)).

## Licence

[MIT](LICENSE) © 2026 Andoni Rueda.

<sub>Bronze Planner n'est pas approuvé par Riot Games et ne reflète pas les opinions de Riot Games ni de quiconque est officiellement impliqué dans la production ou la gestion des propriétés de Riot Games. Riot Games et toutes les propriétés associées sont des marques commerciales ou des marques déposées de Riot Games, Inc. OP.GG, U.GG et amitilted.com appartiennent à leurs propriétaires respectifs ; Bronze Planner n'est pas affilié à eux.</sub>
