<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <b>Português (Brasil)</b> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets-logo/rustywallpaper-lockup-for-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets-logo/rustywallpaper-lockup-for-light.svg">
    <img src="assets-logo/rustywallpaper-lockup-for-light.svg" alt="RustyWallpaper" width="560">
  </picture>
</p>

<p align="center">
  <b>Papéis de parede animados para Windows 10 e 11, criados do zero no Rust.</b><br>
  Vídeo, imagens estáticas, GIFs, páginas da web e cenas Wallpaper Engine atrás dos ícones da área de trabalho.<br>
  Um estúdio para cada tela, 31 widgets de desktop e uma visão ao vivo do que o mecanismo está fazendo.
</p>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="Último lançamento"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 e 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="Licença MIT"></a>
</p>

<p align="center">
  <img src="docs/screenshots/studio-installed.png" alt="O estúdio: a biblioteca, o papel de parede tocando na barra de status, os controles da seleção" width="100%">
</p>

<p align="center">
  <a href="#install"><b>Instalação</b></a> ·
  <a href="#what-it-does"><b>O que isso faz</b></a> ·
  <a href="#screenshots"><b>Capturas de tela</b></a> ·
  <a href="#benchmarks"><b>Benchmarks</b></a> ·
  <a href="#build"><b>Compilação</b></a>
</p>

<a id="install"></a>
## Instalação

**Windows 10 (versão 2004 ou mais recente) ou Windows 11, x64, com uma GPU Direct3D 11.** Os papéis de parede da Web usam WebView2. Baixe da [versão v0.5.1](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.1):

| [Instalador](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.1/rustywallpaper-0.5.1-setup-x64.exe) | [Zip](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.1/rustywallpaper-0.5.1-x64.zip) |
|---|---|
| `rustywallpaper-0.5.1-setup-x64.exe` | `rustywallpaper-0.5.1-x64.zip` |
| Instalação por usuário no `%LOCALAPPDATA%\Programs\RustyWallpaper`, atalho no menu Iniciar, ícone opcional na área de trabalho e uma entrada de desinstalação. Sem direitos de administrador. | Descompacte em qualquer lugar e execute o `rustywallpaper.exe`. Mantenha `rustywallpaper.exe` e `rustywallpaper-engine.exe` juntos; o estúdio liga o motor sozinho. |

Sua biblioteca e configurações em `%LOCALAPPDATA%\RustyWallpaper` sobrevivem à desinstalação. Os binários não são assinados por código, portanto SmartScreen pode perguntar uma vez.

## Destaques

| Papéis de parede e cenas | Telas e listas de reprodução | Controles de reprodução |
|---|---|---|
| Vídeo, imagens estáticas, GIFs, páginas da web e cenas Wallpaper Engine, em uma biblioteca. Funciona atrás do Explorer e no modo shell do rustyfiles. | Papéis de parede e listas de reprodução por exibição, layouts Clone e Span, um mapa de monitor e um seletor de papel de parede no **Win+T** de qualquer lugar. | 31 widgets de desktop, 4 modos de ajuste, transições, velocidade, áudio, limite de quadro, regras de pausa, papel de parede dia/noite e cor de destaque. |

- **Um estúdio que mostra o estado.** A barra de título indica qual papel de parede está ativo e por que está pausado. Passe o mouse para ver cada exibição.
- **Teclado.** **Ctrl+K** abre a paleta de comandos; **Ctrl+Shift+P** abre Preferências; **Win+T** abre o seletor de papel de parede em tela cheia.
- **Uma página de desempenho com números reais.** CPU do mecanismo ativo (% de um núcleo), memória, taxa atual, contagem de decodificadores e tempo de atividade, com rastreamento de um minuto e a predefinição que este PC pode suportar.
- **Cópias mais leves para vídeos pesados.** Faça uma cópia ffmpeg menor, reproduza-a no lugar do original e mantenha o original intacto.
- **Cenas realmente editáveis.** Wallpaper Engine As cenas `.pkg` são executadas com suas camadas, efeitos, partículas e scripts; as propriedades do usuário da cena são editadas no Inspetor.
- **Memória em vídeo 4K.** Um vídeo 4K em três monitores usa 272–273 MB de memória privada aqui contra 1.877 MB para o pipeline libmpv da frame-rust; veja [Benchmarks](#benchmarks).
- **Mais controles.** Regras de pausa automática, regras de bateria e sessão remota, programações diurnas/noturnas, reprodução aleatória e repetida de listas de reprodução, exportação e importação de um arquivo de configuração.

<a id="screenshots"></a>
## Capturas de tela

| Widgets | Telas |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets: widgets ativos da área de trabalho e visualizações ao vivo" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Telas: mapa do monitor e cartões de papel de parede por exibição" width="100%"> |
| **31 widgets:** relógios, hora mundial, cartões equalizadores, editor de layout e visualizações ao vivo. | **Cada monitor por conta própria:** mapeie o layout, atribua um papel de parede por tela e arraste os papéis de parede para o mapa. |
| **Preferências** | **Desempenho** |
| <img src="docs/screenshots/studio-preferences.png" alt="Preferências: aparência, reprodução e cópias mais claras" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Desempenho: tendência do mecanismo ao vivo e predefinições de reprodução" width="100%"> |
| Cor de destaque, fonte, tamanho do texto, animações, transições, reprodução e cópias mais claras. | Rastreamento ativo de CPU e memória, predefinições de qualidade, taxa de quadros, tamanho de renderização e regulador de qualidade. |

<a id="what-it-does"></a>
## O que isso faz

- **Escolha papéis de parede.** Vídeo, imagens estáticas, GIFs, páginas da web e cenas Wallpaper Engine `.pkg`. Adicione-os com **+ Adicionar** ou solte arquivos ou pastas na janela; eles ficam em `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Aplicar e organizar.** Coloque o papel de parede selecionado na tela com **Aplicar**. Cada tela pode ter seu próprio papel de parede ou lista de reprodução, com os modos **Clone** e **Span** também.
- **Ajuste a reprodução.** Ajustar, preencher, esticar e centralizar; velocidade de reprodução; transições crossfade ou círculo revelador; cinco ajustes visuais; áudio; limite de taxa de quadros; regras de pausa; papel de parede dia/noite; cor de destaque.
- **Use widgets.** 31 widgets de desktop, incluindo relógios, hora mundial e um equalizador. Escolha o layout compartilhado ou o próprio papel de parede e edite a visualização e a posição de um widget.
- **Controle pelo teclado.** **Ctrl+K** abre a paleta de comandos: digite o nome de um papel de parede e pressione Enter para aplicá-lo; ele também adiciona **Vá para monitores** e **Ativar/desativar sons**. **Ctrl+Shift+P** abre Preferências; **Win+T** abre o seletor de papel de parede em qualquer lugar.
- **Desempenho.** A página abre com um cartão de custo ao vivo: CPU do mecanismo (% de um núcleo) no último minuto, taxa atual, memória, decodificadores e tempo de atividade, com a predefinição de qualidade que este PC suporta.
- **Cópias mais claras.** Faça uma cópia ffmpeg mais leve para vídeos grandes e reproduza-a.
- **Desfazer erros.** Excluir ou limpar uma lista de reprodução, remover um item da lista de reprodução e redefinir padrões deixa um brinde de desfazer de seis segundos.
- **Mantenha uma configuração portátil.** Atribua papéis de parede, salve uma lista de reprodução, exporte um arquivo de configuração e importe-o para outro PC. A verificação de atualização informa apenas uma versão mais recente; nada é baixado ou instalado sozinho.

### Novidades da 0.5.1

- A pílula da barra de título diz por que o papel de parede está pausado ("Pausado · tela cheia nesta tela", "Pausado · pausado por regra de aplicativo") e lista cada tela ao passar o mouse.
- Os cartões da biblioteca têm um selo de tipo (Vídeo, Cena, Web, GIF, Imagem) com o tamanho do arquivo ao passar o mouse.
- Ctrl+K abre a paleta de comandos ao lado de Ctrl+Shift+P; digitar o nome de um papel de parede o lista, e Enter o aplica. Também adiciona Ir para Telas e Silenciar / reativar o som.
- Excluir ou limpar uma playlist, remover um item dela e Restaurar os padrões deixam um aviso com Desfazer por seis segundos.
- Na página Telas, o cartão de Papéis de parede acima do mapa pode ser arrastado: solte um papel de parede num monitor e aquela tela fica com ele.
- Desempenho abre com um cartão de custo ao vivo: o uso de CPU do próprio motor (% de um núcleo, amostrado a cada 2 s) como um gráfico de barras do último minuto, e a predefinição de qualidade que o nível deste PC suporta, com um clique.
- Uma biblioteca vazia convida a soltar arquivos em vez de ficar em branco.

<a id="benchmarks"></a>
## Benchmarks

Medido em 2026-12-23 nesta máquina: i7-7700K, GTX 1080, 16 GB de RAM, três telas somando 5040x1920. Cada execução ficou assentada antes de uma amostra de 10 s. A CPU é a fatia de um núcleo; a memória, bytes privados.

| Carga de trabalho, três saídas | CPU RustyWallpaper | RustyWallpaper MB privado | CPU frame-rust 2.3.3 | frame-rust MB privado |
|---|--:|--:|--:|--:|
| Vídeo 4K | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| Cena `.pkg` animada de 2 camadas | 4.2 / 5.1% | 163 | 1.4 / 1.6% | 149 |
| Cena `.pkg` estática de 2 camadas | 1.2 / 1.2% | 156 | 0.0 / 0.3% | 145 |

- Duas execuções de cada. A linha de vídeo do frame-rust usa o `libmpv-2.dll` que vem com ele (libmpv 2.7), backend `gpu-next-zero-copy`, decodificação por hardware nas três saídas: 16.9 % e 1877 MB privados, contra 12.0-12.4 % e 272-273 MB aqui.
- Os dois estacionam uma cena estática depois do primeiro quadro: uma pintada, GPU ociosa, working set aparado, e depois nada até algo mudar. O frame-tools espera por eventos; este motor acorda duas vezes por segundo para olhar.

<details>
<summary><b>Cada medição e como foi feita</b></summary>

Mesmas cenas, working set contra memória privada (30 fps, 3 saídas):

| Programa | Working set MB | Privada MB |
|---|---|---|
| Motor RustyWallpaper, `.pkg` animada | 112 | 163 |
| Motor RustyWallpaper, `.pkg` estática | 11 / 13 | 156 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` animada | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` estática | 2 / 4 | 145 |

Cena real do Wallpaper Engine: "Stray Feline" (Workshop 3085606089: 13 camadas, 2 efeitos, 2 sistemas de partículas, 1 fantoche, 8 scripts), 30 fps, 70 s assentada e depois 5 amostras de 8 s, mediana (faixa):

| Programa | Telas (resolução) | CPU (% de um núcleo) | Working set MB | Privada MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| Motor RustyWallpaper | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| Motor RustyWallpaper | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- Os dois cobrem todas as telas por padrão. As linhas de uma tela usam o ajuste próprio de cada motor: frame-rust `--monitor`, este motor `behavior.only_output` = `"primary"` (a opção de saída única do estúdio, que também aceita a identidade estável de uma tela). Nome sem correspondência cai para todas as saídas. O frame-tools rodou com `--fps 30 --no-pause --mute`, este motor com os 30 fps padrão.
- A espera importa para o working set: este motor o apara depois de iniciar e depois a cada 60 s, então uma amostra tirada 12 s após o início lê o valor anterior ao aparo (191-195 MB em três telas) em vez dos 37-40 MB estáveis.
- As faixas de CPU são largas e se sobrepõem; a diferença entre os dois motores fica dentro da variação desta cena de uma execução para outra. A memória privada é próxima: depois do primeiro quadro de uma cena nova, este motor coleta seu lixo de scripts e apara o working set (como o frame-tools faz ao carregar). Isso levou o número de três telas de 299-301 MB para 290-294 MB, contra 289-294 MB do frame-tools; o número de uma tela não mudou (259 MB antes e depois), então o ganho em três telas é pequeno. Uma tela: 260 MB contra 254 MB do frame-tools.
- O próprio Wallpaper Engine (`wallpaper64.exe`) não está instalado aqui, então sua linha não pode ser medida. O README do frame-rust põe a mesma cena num Ryzen 9 8945H / Radeon 780M a 1080p30 (outra máquina) em 44.9 MB de working set / 226.0 MB privados para o frame-rust e 202.3 / 308.6 MB para o Wallpaper Engine.

</details>

## Uso

- **Adicionar papéis de parede** com **+ Adicionar** ou arrastando arquivos e pastas para a janela. Eles ficam em `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Aplicar** coloca o papel de parede selecionado na tela. Cada tela pode ter o seu próprio papel de parede ou playlist (também os modos Clonar e Estender).
- **Win+T** abre o seletor de papéis de parede em tela cheia de qualquer lugar. O ícone da bandeja traz o estúdio de volta.
- **Preferências**: transição de esmaecimento ou revelação circular, velocidade, ajuste, cinco ajustes visuais, áudio, limite de fps e regras de pausa, papel de parede dia/noite, cor de destaque, inicialização, verificação de atualizações.
- **Extras**: 31 widgets para a área de trabalho, propriedades de usuário da cena editadas no Inspetor, uma cópia "leve" do ffmpeg para vídeos grandes demais, predefinições de qualidade e contadores ao vivo na página Desempenho.
- A verificação de atualizações só avisa que há uma versão mais nova; nada baixa nem instala sozinho.

## Limites

- Sem navegador de Workshop ou da comunidade; compartilhar uma configuração significa enviar os arquivos de mídia com um arquivo de configuração exportado.
- Projetos do Wallpaper Engine do tipo aplicativo não rodam; os de tipo web e cena rodam.
- Construído e testado em Windows 11 x64. No Windows 10 o estúdio recorre ao visual Solid e ainda não foi executado no hardware Windows 10 real.

<a id="build"></a>
## Compilação

```
cargo build --release
```

Produz `rustywallpaper.exe` (o estúdio, o pacote raiz) e `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.1` monta o exe de instalação a partir desses dois binários (precisa do Inno Setup 6); `python tools/package_addon.py` monta o zip. `--selector`, `--resident`, `--export-setup` e `--import-setup` são as opções do estúdio; `rustywallpaper-engine.exe --status` imprime a compilação e o estado e `--help` lista os comandos do motor.

## Comunidade

Perguntas, ideias ou um papel de parede que valha mostrar? [Entre no Discord](https://discord.gg/wj9ycNgHV6).

## Licença

MIT; veja `LICENSE`. Os crates portados e suas licenças estão em `THIRD_PARTY_NOTICES.md`.
