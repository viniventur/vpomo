<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="96" alt="O ícone do vPomo: um quadrado branco de cantos arredondados com o contorno em tinta e dois ponteiros em ciano, em V, saindo do eixo no centro">

# vPomo

**O pomodoro na bandeja do Windows.**

Foco, pausa curta e pausa longa, as tarefas com os pomodoros de cada uma, a hora em que tudo termina<br>
e a contagem na barra de tarefas, ao lado do relógio do Windows, sem abrir janela nenhuma.

<br>

[![Baixar para Windows](https://img.shields.io/badge/Baixar_para_Windows-0088B0?style=for-the-badge&logo=data:image/svg%2bxml;base64,PHN2ZyB4bWxucz0naHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmcnIHZpZXdCb3g9JzAgMCAyNCAyNCcgZmlsbD0nbm9uZScgc3Ryb2tlPSd3aGl0ZScgc3Ryb2tlLXdpZHRoPScyLjQnIHN0cm9rZS1saW5lY2FwPSdyb3VuZCcgc3Ryb2tlLWxpbmVqb2luPSdyb3VuZCc+PHBhdGggZD0nTTEyIDN2MTInLz48cGF0aCBkPSdtNyAxMCA1IDUgNS01Jy8+PHBhdGggZD0nTTUgMjFoMTQnLz48L3N2Zz4=)](../../releases/latest)

![Windows 10 e 11](https://img.shields.io/badge/Windows-10%20%C2%B7%2011-4b4745?style=flat-square&labelColor=201E1D)
![Instalador de 1,5 MB](https://img.shields.io/badge/instalador-1%2C5%20MB-4b4745?style=flat-square&labelColor=201E1D)
![Licença MIT](https://img.shields.io/badge/licen%C3%A7a-MIT-4b4745?style=flat-square&labelColor=201E1D)
![Feito com Tauri 2, Rust e React](https://img.shields.io/badge/Tauri%202-Rust%20%2B%20React-4b4745?style=flat-square&labelColor=201E1D&logo=tauri&logoColor=white)

</div>

<br>

<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/tela-escuro.webp">
  <img src="docs/tela-claro.webp" width="420" alt="O vPomo: a aba Foco com 25:00, o botão Iniciar, três tarefas com 1/3, 0/1 e 2/2 pomodoros e, embaixo, Pomos 3/6 e a hora em que tudo termina">
</picture>
</p>

<p align="center">
  <a href="#baixar-e-instalar"><b>Baixar</b></a> &nbsp;·&nbsp;
  <a href="#primeiros-passos">Primeiros passos</a> &nbsp;·&nbsp;
  <a href="#o-que-ele-faz">O que ele faz</a> &nbsp;·&nbsp;
  <a href="#perguntas-frequentes">Perguntas</a> &nbsp;·&nbsp;
  <a href="#privacidade">Privacidade</a> &nbsp;·&nbsp;
  <a href="#desenvolver">Desenvolver</a>
</p>

<details>
<summary><b>In English</b></summary>
<br>

vPomo is a Pomodoro timer for Windows that lives in the system tray, inspired by pomofocus.io: focus,
short break and long break (25, 5 and 15 minutes, a long break every four focus sessions, all
adjustable), a task list with done/estimated pomodoros for each task and the time when everything will
be finished. The countdown shows on the taskbar as an mm:ss pill next to the notification area (click
it to start, pause or resume) and on the tray icon, in the color of the current mode. When a session
ends, a notification slides in at the top center of the screen (a Dynamic-Island-like pill) or in the
corner, with a chime, without stealing focus; if the next session doesn't start by itself, it carries a
Start button. The timer lives in the app's Rust core, so it keeps running with the window closed. No
account, no network. Built with Tauri 2, Rust and React; the interface is in Brazilian Portuguese.
[Download the latest installer](../../releases/latest).

</details>

## Por quê

O pomofocus é ótimo, mas mora numa aba do navegador: a aba se perde no meio das outras, o fim da sessão
avisa num canto que você não está olhando e, para saber quanto falta, é preciso ir até ela. O vPomo faz o
mesmo do jeito do Windows: a contagem fica na barra de tarefas, ao lado do relógio, o aviso aparece por
cima do que você estiver fazendo e o relógio continua correndo com a janela fechada.

## Baixar e instalar

1. **Baixe** o `vPomo_x.y.z_x64-setup.exe` na [página da versão mais recente](../../releases/latest).
2. **Abra o instalador.** Ele instala só para você, sem pedir administrador, em `%LOCALAPPDATA%\vPomo`.
3. **Abra o vPomo** pelo menu Iniciar.

> [!IMPORTANT]
> O instalador ainda não tem assinatura de código, por isso o Windows pode mostrar **"O Windows
> protegeu o computador"**. Clique em **Mais informações** e depois em **Executar assim mesmo**.

- **Sistema:** Windows 10 ou 11, de 64 bits. O WebView2 já vem no Windows 11; no 10, o instalador o
  baixa se faltar.
- **Atualizar:** quando sai uma versão, o vPomo avisa no topo da janela. Baixe e rode o instalador novo; as
  tarefas e as preferências ficam.
- **Desinstalar:** Configurações → Apps → vPomo.

## Primeiros passos

1. **Escreva o que vai fazer.** Em **Adicionar tarefa**, dê um nome e quantos pomodoros você acha que ela
   leva. A primeira vira a ativa, a que ganha cada foco concluído.
2. **Clique em Iniciar** (ou aperte espaço). A contagem aparece na barra de tarefas, ao lado da área de
   notificação.
3. **Feche a janela.** O relógio segue na bandeja; quando o foco acabar, o aviso chama você para a pausa.
   Para ver como ele é, use o **Testar** nos Ajustes.

## O que ele faz

### O relógio

<p align="center">
  <img src="docs/iniciar.webp" width="480" alt="O Iniciar começa o foco e a contagem anda; as abas Pausa curta e Pausa longa trocam o modo, e a tela muda de cor, do vermelho do foco para o verde-azulado e o azul das pausas">
</p>

Foco, pausa curta e pausa longa, cada um com a sua cor: o **vermelho do foco**, o **verde-azulado da pausa
curta** e o **azul da pausa longa**, os do pomofocus. A pausa longa vem a cada quatro focos (dá para mudar),
o "#2" conta os focos que você já fez, e o botão ao lado do Pausar **pula para a próxima** sessão.

O relógio mora no núcleo do app, não na tela: com a janela fechada, ele continua correndo, avisando e
contando os pomodoros.

### A contagem na barra de tarefas

<p align="center">
  <img src="docs/barra.png" width="438" alt="A barra de tarefas do Windows: o botão do vPomo, a pílula 46:55 em vermelho sobre o branco, à esquerda da setinha da área de notificação, e o relógio do Windows">
</p>

O que falta fica numa **pílula, à esquerda da área de notificação**, numa linha só e na cor do modo:
**sólida, com os números brancos, quando o relógio corre**, e o inverso, branca, quando ele está parado.

- **Um clique** inicia, pausa ou continua, sem abrir a janela.
- **Passar o mouse** mostra a mesma dica do ícone da bandeja: o modo, a tarefa ativa com os pomodoros dela
  e a hora em que tudo termina.
- **Com os pomodoros da tarefa** ligado nos Ajustes (vem desligado), ela mostra o n/n da tarefa ativa antes
  do tempo: `1/2 45:33`.
- **O botão direito** tem **Pular para a próxima**, **Mostrar o vPomo**, **Esconder da barra de tarefas**
  (ela volta nos Ajustes) e **Sair do vPomo**.

<p align="center">
  <img src="docs/bandeja.png" width="560" alt="Os ícones da bandeja a 24 px, na barra clara e na escura: 24 sobre 59 em branco no vermelho cheio, 18 sobre 30 em vermelho no branco, e o mesmo no verde-azulado e no azul">
</p>

O **ícone da bandeja** mostra o mesmo `mm:ss`, os minutos em cima e os segundos embaixo, numa fonte de
pixels feita para os 16 px do ícone. Passar o mouse mostra o modo, a tarefa ativa com os pomodoros dela e
**a hora em que todas as tarefas terminam** ("Tudo pronto às 17:15 (1,4 h)"). O botão direito tem
**Iniciar / Pausar / Continuar**, **Pular para a próxima**, **Abrir com o Windows** e **Sair**. Para o
ícone ficar sempre à vista, arraste-o da setinha `^` para a barra.

### O aviso do fim de cada sessão

<p align="center">
  <img src="docs/aviso-topo.webp" width="440" alt="A ilha escura do topo entrando: Foco concluído, Hora de uma pausa curta · 5 min, a tarefa com 2/3 e os botões Iniciar a pausa e Pular a pausa">
</p>

Quando uma sessão acaba, o aviso aparece numa **ilha escura no meio do topo da tela** ou num **cartão no
canto**, como a pergunta do [vAgents](https://github.com/viniventur/vagents): sem roubar o foco da janela em
que você está e com um toque diferente para o fim do foco e para o fim da pausa (seis toques, à escolha).

<img src="docs/aviso-canto.webp" width="330" align="right" alt="O aviso no canto: A pausa acabou, Hora de focar · 25 min, a tarefa e o botão Iniciar o foco, com a linha embaixo encolhendo até ele sumir">

- **A próxima não começa sozinha** (o padrão): o aviso traz o **Iniciar a pausa** (ou **Iniciar o foco**)
  e o **Pular a pausa**. Enter inicia, Esc fecha.
- **A próxima começa sozinha** (uma opção para a pausa e outra para o foco): o aviso mostra a contagem,
  com o **Pausar**.
- **No canto, ele some sozinho** em 15 s (ajustável), com uma linha embaixo mostrando quanto falta. Com o
  mouse em cima, ele espera.
- Com o Windows em apresentação, num jogo ou vídeo em tela cheia, ou com a tela bloqueada, o aviso espera
  o Windows deixar.

<br clear="right">

### As tarefas e a previsão de término

<p align="center">
  <img src="docs/tarefas.webp" width="480" alt="A primeira tarefa, Revisar o relatório do trimestre, arrastada até o fim da lista; depois, um clique em Responder os e-mails da manhã faz dela a ativa, com a borda escura">
</p>

Cada tarefa tem os **pomodoros feitos e os estimados** (`1/3`) e, se quiser, uma nota. A **ativa** (a da
borda) ganha o pomodoro quando o foco acaba, mesmo com a janela fechada. **Arraste** uma tarefa para mudar
a ordem (ou use Alt+↑/↓), e clique numa para trabalhar nela. Nos Ajustes, a tarefa pode se marcar como
feita ao chegar na estimativa e passar a vez para a próxima.

<p align="center">
  <img src="docs/formulario.webp" width="480" alt="Os três pontinhos de uma tarefa abrem a edição: o título, os pomodoros feitos e estimados lado a lado, as setinhas que somam um à estimativa, Pôr uma nota, a lixeira, Cancelar e Salvar">
</p>

Os três pontinhos abrem a edição, como a do pomofocus: os **feitos e os estimados lado a lado**, as
setinhas para somar e tirar, a nota, a lixeira, **Cancelar** e **Salvar**. O menu das tarefas tira as
feitas, zera os pomodoros ou limpa a lista.

Embaixo, **Pomos: 3/8 · Termina às 16:45 (2,3 h)**: a hora em que os pomodoros que faltam terminam,
contando o que falta da sessão de agora e as pausas entre eles, a longa na vez dela.

### Do seu jeito

<img src="docs/ajustes.webp" width="360" align="right" alt="Os Ajustes: os minutos de cada sessão, a pausa longa a cada quatro, o começar sozinha, as tarefas, o aviso com a posição, o tempo para sumir e o Testar, os toques, o tema, a contagem na barra de tarefas e o abrir com o Windows">

- **Tempo:** os minutos do foco e das pausas e a pausa longa a cada quantos focos.
- **Começar sozinha:** a pausa e o foco têm cada um a sua opção.
- **Tarefas:** marcar como feita ao chegar na estimativa e passar para a próxima.
- **Aviso:** ligado ou não, na ilha do topo ou no canto, em quantos segundos some, com um **Testar**.
- **Som:** seis toques, um para o fim do foco e outro para o fim da pausa, com o **ouvir** ao lado.
- **O app:** o tema (do Windows, claro ou escuro), a contagem na barra de tarefas (com o n/n da tarefa, se
  quiser), o aviso de versão nova e
  o abrir com o Windows (aí ele começa só na bandeja, sem a janela).

O atalho **espaço** inicia e pausa com a janela aberta.

<br clear="right">

## Perguntas frequentes

<details>
<summary><b>É de graça?</b></summary>
<br>

Sim. O código é aberto, com a [licença MIT](LICENSE).

</details>

<details>
<summary><b>O relógio para se eu fechar a janela?</b></summary>
<br>

Não. Fechar a janela só a tira da memória; o relógio, os avisos, o som e a contagem na barra continuam. Só o
**Sair**, no menu da bandeja ou no botão direito da pílula da barra de tarefas, encerra o vPomo.

</details>

<details>
<summary><b>A pílula da barra de tarefas não apareceu.</b></summary>
<br>

Ela fica à esquerda da área de notificação e some junto com a barra quando um app está em tela cheia.
Confira nos Ajustes se **A contagem na barra de tarefas** está ligada. Se o Explorer reiniciar, ela volta
sozinha em alguns segundos.

</details>

<details>
<summary><b>Funciona no Mac ou no Linux?</b></summary>
<br>

Ainda não. A bandeja, a pílula da barra de tarefas, o aviso e o som foram feitos e testados no Windows.

</details>

## Privacidade

- **Nada seu sai do computador.** Sem conta e sem telemetria. As tarefas, as preferências e o relógio
  ficam em `%APPDATA%\br.com.viniciusventura.vpomo`, em JSON.
- **A única coisa que vai para a rede** é a consulta à última versão, na API pública do GitHub
  (`api.github.com/repos/viniventur/vpomo/releases/latest`), no máximo a cada 6 h. Ela não manda nada seu
  e dá para desligar nos Ajustes. Instalar a versão nova é com você: o vPomo só avisa.
- **A interface é fechada**: só conversa com o núcleo pelo IPC do Tauri, a política de conteúdo (CSP) só
  aceita o que vem do próprio app (e a consulta à API do GitHub) e a janela não navega para fora dele. Um link abre no seu navegador.
- **"Abrir com o Windows"** grava a entrada de sempre em `HKCU\...\Run`, e só quando você liga.

## Desenvolver

Precisa do Windows, do [Node](https://nodejs.org) 22+ com o [pnpm](https://pnpm.io) e do
[Rust](https://rustup.rs) com o toolchain MSVC.

```sh
pnpm install
pnpm app          # o vPomo em desenvolvimento (Tauri + Vite, com recarga)
pnpm dev          # só a interface no navegador, com um relógio de exemplo (?rapido: um minuto vira um segundo)
pnpm app:build    # o instalador, em src-tauri\target\release\bundle\nsis\
```

```sh
pnpm test && pnpm typecheck
pnpm test:rust    # o relógio, as tarefas, as preferências, os toques, o ícone da bandeja e a pílula
```

Em `pnpm dev`, `?versao-nova` mostra a pílula de versão nova; `?aviso`, o aviso de exemplo; `?aviso=pausa`, o do fim da pausa; `?aviso=iniciou`, o
que já começou sozinho; `&posicao=canto` o põe no canto.

<details>
<summary><b>Publicar uma versão</b></summary>
<br>

Suba a versão em `package.json`, `src-tauri/Cargo.toml` e `src-tauri/tauri.conf.json`, anote no
[CHANGELOG](CHANGELOG.md), gere o instalador com `pnpm app:build` e anexe-o a uma Release do GitHub:

```sh
gh release create v0.3.1 src-tauri/target/release/bundle/nsis/vPomo_0.3.1_x64-setup.exe --title "vPomo 0.3.1" --notes-file docs/release-0.3.1.md
```

O botão "Baixar para Windows" aponta para a Release mais recente, e o app de quem já instalou avisa da nova
em até 6 h.

</details>

<details>
<summary><b>Por dentro</b></summary>
<br>

- **[Tauri 2](https://tauri.app)**: o núcleo em Rust guarda o relógio, confere o fim de cada sessão a cada
  200 ms, desenha o ícone da bandeja e a pílula da barra de tarefas, mostra o aviso e toca o som. O Tauri usa o WebView2 que já vem no
  Windows.
- **React 19, Vite e Tailwind 4** na interface. As preferências, as tarefas e o relógio são JSON, sem banco,
  em `%APPDATA%\br.com.viniciusventura.vpomo`.

```
src-tauri/src/
  lib.rs             o estado, os comandos, as ações do relógio e a linha que o vigia
  relogio.rs         o relógio: os modos, o correr e o parar, o fim de cada sessão e a pausa longa
  tarefas.rs         o foco que conta para a tarefa ativa, o marcar como feita e o passar a vez
  bandeja.rs         a bandeja, o menu, o ícone com o mm:ss (uma fonte de pixels 4×6) e a janela
  barra.rs           a pílula com o mm:ss na barra de tarefas (uma janela-filha da barra do Windows)
  aviso.rs           o aviso na ilha do topo ou no canto e o "não incomodar" do Windows
  toques.rs          os toques, sintetizados na hora (os mesmos do vAgents)
  preferencias.rs    o preferencias.json e o gravar sem deixar arquivo pela metade
src/
  App.tsx            o relógio, as abas e o resumo; Tarefas.tsx, as tarefas; Ajustes.tsx, os Ajustes
  Aviso.tsx          o aviso
  lib/versao.ts      a versão nova: comparar e ler a Release (a consulta está em lib/novaVersao.ts)
  lib/tempo.ts       o que falta, o mm:ss e a previsão de término
  demo.ts            o relógio de exemplo do pnpm dev
```

</details>

## Licença

O código é [MIT](LICENSE). O símbolo e a identidade visual são da marca
[Vinícius Ventura](https://viniciusventura.com.br) e não entram na licença: num fork, troque o ícone
(`src-tauri/icons/fonte.svg`, que o `pnpm tauri icon` transforma no resto e o `pnpm icone`, depois dele, no
`icon.ico` com todos os tamanhos do Windows), o símbolo (`src/Marca.tsx`) e o crédito (`src/Credito.tsx`).

Inspirado no [pomofocus.io](https://pomofocus.io), sem ligação com ele. A fonte é a
[Source Serif 4](https://github.com/adobe-fonts/source-serif) (SIL Open Font License) e os ícones são do
[Phosphor](https://phosphoricons.com) (MIT). As tarefas nas imagens são de exemplo. A Técnica Pomodoro® é
uma marca de Francesco Cirillo.

<br>

<p align="center">
  <sub>Feito por <a href="https://viniciusventura.com.br">Vinícius Ventura</a></sub>
</p>
