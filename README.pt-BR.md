<div align="center">

[Español](README.md) · [English](README.en.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [简体中文](README.zh-CN.md) · [한국어](README.ko.md)

<img src="assets/logo_256.png" width="112" alt="Logo do Bronze Planner">

# Bronze Planner

**Builds do OP.GG importadas automaticamente e overlays in-game para League of Legends, em um único executável de 5 MB que usa 2 MB de RAM.**

[![Release](https://img.shields.io/github/v/release/AndoniRueda/BronzePlanner?color=d68c42&label=release)](https://github.com/AndoniRueda/BronzePlanner/releases/latest)
[![CI](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml/badge.svg)](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml)
[![Licença: MIT](https://img.shields.io/badge/licen%C3%A7a-MIT-d68c42.svg)](LICENSE)
![Plataforma](https://img.shields.io/badge/plataforma-Windows%2010%2F11-0c0f14.svg)
![Rust](https://img.shields.io/badge/feito%20com-Rust-b7410e.svg)

<img src="docs/img/ingame.jpg" width="860" alt="Partida com os overlays do Bronze Planner: diferença de ouro embaixo de cada KDA, CS por minuto no canto superior direito e a seta da habilidade que deve ser upada em destaque">

</div>

---

## O que faz

Ao travar o campeão, o Bronze Planner importa a build mais jogada do OP.GG para o client, sem você precisar mexer em nada. Na partida, adiciona três overlays discretos:

| | |
|---|---|
| **Runas** | Cria a página `BP <campeão> <posição>` e substitui apenas as próprias páginas. Se não restar nenhum espaço livre, substitui a página que você tiver selecionada (como U.GG ou Porofessor). |
| **Itens** | Adiciona um conjunto de itens na loja com itens iniciais, itens principais e opções para o 4º, 5º e 6º item. |
| **Feitiços** | Coloca os do OP.GG, com Flash na tecla que você escolher (D ou F). |
| **Habilidades** | Um brilho bronze pulsante sobre a seta de subir de nível da habilidade que deve ser upada segundo a build. Se ajusta sozinho ao tamanho da HUD. |
| **Diferença de ouro** | Embaixo do KDA de cada jogador ao apertar TAB, em relação ao rival da mesma linha do placar (+ em azul, − em vermelho). Acompanha o placar se você arrastá-lo ou se as linhas forem reordenadas. **Em ranqueadas vem desativada por padrão** ([por quê](#regras-da-riot)). |
| **CS por minuto** | Sempre visível: seu CS/min em relação à média de um elo (por padrão, dois acima do seu). |
| **Perfis** | Os 10 jogadores da partida, seu perfil e um buscador com elo, campeões mais jogados e histórico. |
| **Seleção de campeões** | Junto à build: sua confiabilidade (winrate, partidas, tier do OP.GG), os confrontos a favor e contra (destacando os campeões que o rival já escolheu) e sua maestria e winrate com esse campeão. Com um clique, a build específica contra cada campeão rival, com sua dica. Você pode escolher de quais elos vêm os dados (Esmeralda+ por padrão). Antes de escolher, a tier list da sua posição com sugestões de banimento. |
| **Partida** | Na tela de carregamento, etiquetas "Main" e "Sequência" e um ponto colorido para quem joga junto (premades). Ao terminar, um resumo da sua partida: KDA, CS/min em relação ao seu elo, dano, visão e PDL ganhos ou perdidos. |
| **Histórico de PDL** | Registra os PDL de cada partida ranqueada e o saldo do dia, na aba Perfil. |
| **Mais overlays** | Ícone do próximo item do núcleo que falta, CS objetivo no próximo marco (10, 15, 20… min), diferença de ouro total da equipe com TAB (mesmas regras da de cada jogador) e **Ctrl+Shift+O** para ocultá-los todos. |
| **Bandeja** | Reimportar a build ou buscar atualizações pelo menu do ícone. Se uma importação falhar, avisa o motivo. Opcionalmente, aceita apenas a partida encontrada (desativado por padrão). |
| **Teclado** | **Ctrl+1…5** troca de aba, **Ctrl+F** busca um invocador e **Ctrl + / Ctrl − / Ctrl+0** ajustam o zoom da janela. |
| **Idiomas** | A janela, o ícone da bandeja e o conjunto de itens estão em espanhol, inglês, português, francês, alemão, italiano, russo, chinês simplificado e coreano. Por padrão usa o idioma do Windows; mude em **Configurações → Idioma**. |

Detecta a fila (ranqueada, normal, ARAM, URF ou Nexus Blitz) e a posição atribuída. Em partidas às cegas usa a posição mais jogada do campeão.

## Capturas de tela

<table>
<tr>
<td align="center"><img src="docs/img/ui_build.png" width="270" alt="Aba Build"><br><sub>Build importada</sub></td>
<td align="center"><img src="docs/img/ui_search.png" width="270" alt="Buscador de perfis"><br><sub>Buscador de perfis</sub></td>
<td align="center"><img src="docs/img/ui_settings.png" width="270" alt="Configurações"><br><sub>Configurações</sub></td>
</tr>
</table>

<p align="center">
<img src="docs/img/scoreboard.jpg" width="860" alt="Placar com a diferença de ouro embaixo de cada KDA"><br>
<sub>Diferença de ouro em relação ao rival da mesma linha. Fica oculta se for 0 e aparece a partir da primeira vez que você vê o inimigo.</sub>
</p>

<p align="center">
<img src="docs/img/skills.png" height="150" alt="Seta de subir de nível em destaque">
&nbsp;&nbsp;
<img src="docs/img/cs.png" height="44" alt="Overlay de CS por minuto">
</p>

## Desempenho

<p align="center"><img src="docs/img/benchmark.svg" width="860" alt="Comparativo de RAM, processos, CPU e disco entre o Bronze Planner e o U.GG"></p>

| | Bronze Planner | U.GG | Diferença |
|---|---:|---:|---:|
| RAM privada em segundo plano | **1,9 MB** | 1.876 MB | ~990× menos |
| RAM privada com a janela aberta | **12,7 MB** | 1.876 MB | ~148× menos |
| Processos | **1** (2 com a janela) | 32–42 | |
| CPU média em repouso | **0 %** | 0,83 % (picos de 12,5 %) | |
| Disco | **5,1 MB** | 446 MB de programa + 2,3 GB de dados | ~555× menos |
| Até a janela aparecer | **0,04 s** | ~1,0 s | |

<details>
<summary>Como foi medido</summary>

- **Equipamento:** AMD Ryzen 7 9800X3D, AMD Radeon RX 9070 XT e Windows 11, em dezembro de 2026.
- **Condições:** client do LoL fechado e ambos os aplicativos em repouso após iniciar.
- **Amostragem:** a cada segundo durante 60 s, de todos os processos de cada aplicativo, com `Get-Process`. A RAM é memória **privada** (`PrivateMemorySize64`), que não conta duas vezes as DLLs compartilhadas. A CPU é a porcentagem do total de núcleos lógicos.
- **Inicialização:** tempo até o processo ter uma janela. No U.GG é a primeira janela, antes de carregar o conteúdo.
- **Disco:** U.GG em `%LOCALAPPDATA%\Programs\U.GG` e `%APPDATA%\U.GG`. No Bronze Planner são o executável e sua pasta de dados.

São medições de um único equipamento e servem apenas como referência. O U.GG oferece mais funções (overlays dentro do jogo, tier lists, etc.).
</details>

**Por que é tão leve:**
- Rust, sem runtime nem navegador embutido.
- A janela é desenhada pela CPU com [egui](https://github.com/emilk/egui) + `egui_software_backend`, sem carregar o driver gráfico (cerca de 250 MB com OpenGL na AMD). Além disso, é um processo separado que só existe enquanto a janela está aberta.
- Os overlays são janelas em camadas do Win32 desenhadas com GDI.

## Instalação

**Requisitos:** Windows 10 ou 11 de 64 bits e League of Legends. Não é preciso instalar mais nada: é um único `.exe` sem dependências. Não usa .NET, Electron, navegador nem Visual C++ Redistributable, porque o runtime de C já vem incluído e o resto são DLLs do Windows.

1. Baixe o `bronzeplanner.exe` da [última release](https://github.com/AndoniRueda/BronzePlanner/releases/latest).
2. **Dê um clique duplo.** Na primeira vez ele se instala sozinho e abre a janela:
   - é copiado para `%LOCALAPPDATA%\bronzePlanner`;
   - é adicionado ao menu Iniciar, então você o encontra pesquisando "Bronze Planner" no Windows;
   - é adicionado à inicialização do Windows, só para o seu usuário e sem permissões de administrador;
   - fica em execução com um ícone na bandeja.

   Depois você pode apagar o arquivo baixado.

> O executável não é assinado, então o Windows SmartScreen pode avisar na primeira vez: "Mais informações" → "Executar assim mesmo". Você pode conferir o SHA-256 que consta na release. Se quiser saber exatamente o que ele faz, o código está aqui: o `.exe` de cada release é compilado pelo GitHub Actions a partir deste repositório, e você mesmo pode compilá-lo (veja [Compilar](#compilar)).

- **Atualizar:** é automático desde a v0.1.3 ([como funciona](#atualizações-automáticas)). Se você vem de uma versão anterior, dê um clique duplo no novo `.exe` mais uma vez: ele substitui o anterior e mantém suas configurações.
- **Abrir a janela:** clique no ícone da bandeja.
- **Desinstalar:** em **Configurações do Windows → Aplicativos → Aplicativos instalados**, ou com o botão **Desinstalar** em **Configurações**. Também apaga a configuração e o histórico.

Pelo terminal também há comandos:

| Comando | O que faz |
|---|---|
| `bronzeplanner.exe` | O mesmo que o clique duplo. |
| `bronzeplanner.exe install` | Instala (ou atualiza), ativa a inicialização com o Windows e inicia, sem abrir a janela. |
| `bronzeplanner.exe uninstall` | Desinstala por completo: para o programa e o remove da inicialização do Windows, do menu Iniciar e de "Aplicativos instalados", e apaga sua pasta. |
| `bronzeplanner.exe stop` | Para a instância em execução. |
| `bronzeplanner.exe ui` | Abre a janela. |
| `bronzeplanner.exe console` | Executa a partir da pasta atual mostrando o log (depuração, sem instalar). |

A configuração fica em `%LOCALAPPDATA%\bronzePlanner\config.json` e é editada pela aba **Configurações**. O log fica na mesma pasta.

### Compilar

Você precisa do Rust estável com a toolchain MSVC.

```powershell
cargo build --release      # target\release\bronzeplanner.exe
cargo test                 # tests unitarios
cargo test -- --ignored    # tests reales contra OP.GG y amitilted
```

As releases são assinadas com `cargo run --example release_sign -- sign <versión> bronzeplanner.exe`, que usa a chave privada do autor (fora do repositório) e cria o `.sig` que é enviado junto com o `.exe`. Uma release sem assinatura válida não se instala sozinha.

## Como funciona

```
 cliente de LoL ──LCU (127.0.0.1, WebSocket)──► Bronze Planner ──HTTPS──► OP.GG MCP (builds, perfiles)
                                                     │
 partida ──Live Client Data API (127.0.0.1:2999)─────┤──► overlays Win32 (habilidad, oro, CS)
                                                     │
                                                     ├──HTTPS──► amitilted.com (tabla de CS, cada X días)
                                                     │
                                                     └──HTTPS──► GitHub (versiones nuevas, firmadas)
```

- **Client.** Lê o `lockfile` do client e escuta seus eventos pela API local (LCU). Com o client fechado, apenas verifica o `lockfile` a cada 5 s.
- **Builds.** Pede ao servidor MCP público do OP.GG assim que você passa o mouse sobre um campeão e as aplica ao travá-lo.
- **Overlays.** Usam a [Live Client Data API](https://developer.riotgames.com/docs/lol#game-client-api_live-client-data-api) oficial da Riot: nível, itens, CS e ouro dos itens.
  - Para a diferença de ouro, procura o placar em uma captura de tela (os retratos dos campeões). Assim sabe onde ele está e em que ordem estão as linhas.
  - Todos os overlays são janelas transparentes a cliques que nunca tomam o foco.
- **Sem trapaças.** Não lê nem escreve na memória do jogo, não injeta código e não usa hooks de DirectX nem de teclado. Usa apenas APIs locais oficiais e o que já aparece na tela.

## Atualizações automáticas

O Bronze Planner se atualiza sozinho, sem você precisar fazer nada:

1. Ao iniciar e depois uma vez por dia, consulta o GitHub pela última release deste repositório.
2. Se houver uma versão mais nova, baixa o `.exe` e sua assinatura (`bronzeplanner.exe.sig`).
3. **Só a instala se a assinatura for do autor.** Cada versão é assinada com uma chave Ed25519 que não está no GitHub, e o programa leva dentro a chave pública para verificá-la. A assinatura cobre o conteúdo do `.exe` e seu número de versão. Assim, mesmo que alguém invadisse a conta do GitHub, não conseguiria enfiar um executável modificado nem fazer uma versão antiga passar por nova.
4. Instala com o LoL fechado ou no menu principal e com a janela do Bronze Planner fechada, **nunca na seleção de campeões nem em partida**. Leva menos de um segundo e mantém suas configurações.
5. Ao abrir a janela você verá "Atualizado para a v…", com as novidades da versão.

Pode ser desativado em **Configurações → Atualizações**, onde também há um botão **Buscar agora** (também no menu do ícone da bandeja). O que você buscar manualmente é instalado mesmo que a atualização automática esteja desativada.

## Regras da Riot

A Riot não permite ferramentas que deem informações da partida que o jogador não teria por conta própria, principalmente em ranqueadas. O Bronze Planner só usa a API local oficial e o que já aparece na tela:
- **Builds, habilidades e CS/min** são dados públicos ou seus, como os de qualquer site de builds.
- **A diferença de ouro** é calculada apenas com os itens que o jogo mostra enquanto você vê cada rival, e lembra os últimos vistos assim como o placar.
- **Não faz** o que a Riot proíbe: temporizadores de feitiços, ultimates ou selva, estimativas de MMR, nem mostrar dados de jogadores que a Riot oculta. Na seleção de campeões das ranqueadas os nomes ficam ocultos, então as etiquetas e os premades só aparecem na tela de carregamento, quando o jogo já os mostra.
- **Aceitar a partida** só responde ao aviso do client e vem desativado.

Mesmo assim, a Riot não aprovou expressamente a diferença de ouro (nem a da equipe), então **em ranqueadas ela não é exibida**. Ele sabe disso pela fila informada pelo client, e se não conseguir saber, também não a exibe. Se quiser vê-la também nessas filas, ative em **Configurações → Em partida → Também em ranqueadas** (Configurações → Em partida → Também em ranqueadas), por sua conta e risco. Em normais, ARAM e demais filas funciona sempre.

## Privacidade e segurança

Só se conecta a estes serviços, sempre por HTTPS:

| Destino | Para quê | Quando |
|---|---|---|
| `127.0.0.1` (LCU e porta 2999) | Client e partida | Com o LoL aberto |
| `mcp-api.op.gg` | Builds, elos e histórico | Na seleção de campeões e ao buscar perfis |
| `raw.communitydragon.org` | Ícones e nomes de runas, itens e campeões | Só com o client fechado; com ele aberto são lidos do próprio client |
| `amitilted.com` | Tabela de CS por elo | A cada 7 dias (ajustável; 0 = nunca) |
| `api.github.com` e `github.com` | Buscar e baixar novas versões do Bronze Planner | Ao iniciar e uma vez por dia (pode ser desativado) |

- O histórico de PDL (`lp.json`) e a configuração ficam guardados apenas no seu computador.
- Sem telemetria, contas nem chaves de API. Não guarda senhas: a da LCU é gerada pelo client a cada sessão, é lida do `lockfile` e só é usada contra `127.0.0.1`.
- O certificado autoassinado do client só é aceito para `127.0.0.1`. As conexões externas validam o TLS normalmente, e as locais não seguem redirecionamentos.
- Antes de publicá-lo foi feita uma auditoria de segurança do código, e a CI executa `cargo audit` e `clippy -D warnings` a cada mudança.

## Fontes de dados

- **Builds, perfis e histórico:** [OP.GG](https://op.gg), por meio de seu servidor MCP público.
- **Ícones:** client do LoL e [CommunityDragon](https://communitydragon.org).
- **CS por minuto de referência por elo e função:** [amitilted.com — CS per minute by rank](https://amitilted.com/stats/cs-per-minute). São partidas de solo/duo da América do Norte calculadas a partir da API oficial da Riot.
  - O programa inclui uma cópia da tabela (patches 25.24–26.20) e a atualiza a partir da página a cada X dias (configurável em Configurações).
  - É comparado com o "jogador típico" (a mediana) do elo escolhido.

## Autor

Criado por **Andoni Rueda** ([@AndoniRueda](https://github.com/AndoniRueda)).

## Licença

[MIT](LICENSE) © 2026 Andoni Rueda.

<sub>O Bronze Planner não é endossado pela Riot Games e não reflete as opiniões da Riot Games nem de ninguém oficialmente envolvido na produção ou gestão das propriedades da Riot Games. Riot Games e todas as propriedades associadas são marcas comerciais ou registradas da Riot Games, Inc. OP.GG, U.GG e amitilted.com são propriedade de seus respectivos donos; o Bronze Planner não é afiliado a eles.</sub>
