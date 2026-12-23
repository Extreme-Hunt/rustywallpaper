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

# RustyWallpaper

Papéis de parede animados atrás dos ícones da área de trabalho no Windows 11 x64: vídeo, imagens fixas, GIFs, páginas web e cenas do Wallpaper Engine, com um estúdio para escolher e ajustar. Funciona sob o Explorer e no modo shell do rustyfiles.

![O estúdio: a biblioteca, o papel de parede tocando na barra de status, os controles da seleção](docs/screenshots/studio-installed.png) <!-- copy:ok -->

## Instalação

Na [versão v0.5.1](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.1), escolha uma das duas:

- **Instalador**: execute `rustywallpaper-0.5.1-setup-x64.exe`. Não pede privilégios de administrador, instala em `%LOCALAPPDATA%\Programs\RustyWallpaper`, cria um atalho no menu Iniciar (ícone na área de trabalho opcional) e uma entrada de desinstalação, e oferece abrir o estúdio. A biblioteca e as configurações em `%LOCALAPPDATA%\RustyWallpaper` continuam depois de desinstalar.
- **Zip**: descompacte `rustywallpaper-0.5.1-x64.zip` em qualquer pasta e execute `rustywallpaper.exe`. Mantenha `rustywallpaper.exe` e `rustywallpaper-engine.exe` juntos: o estúdio inicia o motor sozinho.

Precisa do Windows 11 x64 e de uma GPU com Direct3D 11; papéis de parede web usam o WebView2, que o Windows 11 já traz. Os binários não têm assinatura de código, então o SmartScreen pode perguntar uma vez.

## Novidades da 0.5.1

- A pílula da barra de título diz por que o papel de parede está pausado ("Pausado · tela cheia nesta tela", "Pausado · pausado por regra de aplicativo") e lista cada tela ao passar o mouse.
- Os cartões da biblioteca têm um selo de tipo (Vídeo, Cena, Web, GIF, Imagem) com o tamanho do arquivo ao passar o mouse.
- Ctrl+K abre a paleta de comandos ao lado de Ctrl+Shift+P; digitar o nome de um papel de parede o lista, e Enter o aplica. Também adiciona Ir para Telas e Silenciar / reativar o som.
- Excluir ou limpar uma playlist, remover um item dela e Restaurar os padrões deixam um aviso com Desfazer por seis segundos.
- Na página Telas, o cartão de Papéis de parede acima do mapa pode ser arrastado: solte um papel de parede num monitor e aquela tela fica com ele.
- Desempenho abre com um cartão de custo ao vivo: o uso de CPU do próprio motor (% de um núcleo, amostrado a cada 2 s) como um gráfico de barras do último minuto, e a predefinição de qualidade que o nível deste PC suporta, com um clique.
- Uma biblioteca vazia convida a soltar arquivos em vez de ficar em branco.

## Uso

- **Adicionar papéis de parede** com **+ Adicionar** ou arrastando arquivos e pastas para a janela. Eles ficam em `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Aplicar** coloca o papel de parede selecionado na tela. Cada tela pode ter o seu próprio papel de parede ou playlist (também os modos Clonar e Estender).
- **Win+T** abre o seletor de papéis de parede em tela cheia de qualquer lugar. O ícone da bandeja traz o estúdio de volta.
- **Preferências**: transição de esmaecimento ou revelação circular, velocidade, ajuste, cinco ajustes visuais, áudio, limite de fps e regras de pausa, papel de parede dia/noite, cor de destaque, inicialização, verificação de atualizações.
- **Extras**: 31 widgets para a área de trabalho, propriedades de usuário da cena editadas no Inspetor, uma cópia "leve" do ffmpeg para vídeos grandes demais, predefinições de qualidade e contadores ao vivo na página Desempenho.
- A verificação de atualizações só avisa que há uma versão mais nova; nada baixa nem instala sozinho.

## Benchmarks

Medido em 2026-12-23 nesta máquina: i7-7700K, GTX 1080, 16 GB de RAM, três telas somando 5040x1920. Cada execução ficou assentada antes de uma amostra de 10 s. A CPU é a fatia de um núcleo; a memória, bytes privados.

| Papel de parede | CPU (% de um núcleo) | Privada MB |
|---|---|---|
| RustyWallpaper, vídeo 4K, 3 saídas | 12.0 / 12.4 | 272 / 273 |
| RustyWallpaper, cena `.pkg` animada de 2 camadas, 3 saídas | 4.2 / 5.1 | 163 |
| RustyWallpaper, cena `.pkg` estática de 2 camadas, 3 saídas | 1.2 / 1.2 | 156 |
| frame-rust 2.3.3 `frame-tools run-video`, mesmo vídeo 4K, 3 saídas | 16.9 | 1877 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` animada, 3 saídas | 1.4 / 1.6 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` estática, 3 saídas | 0.0 / 0.3 | 145 |

- Duas execuções de cada. A linha de vídeo do frame-rust usa o `libmpv-2.dll` que vem com ele (libmpv 2.7), backend `gpu-next-zero-copy`, decodificação por hardware nas três saídas: 16.9 % e 1877 MB privados, contra 12.0-12.4 % e 272-273 MB aqui.
- Os dois estacionam uma cena estática depois do primeiro quadro: uma pintada, GPU ociosa, working set aparado, e depois nada até algo mudar. O frame-tools espera por eventos; este motor acorda duas vezes por segundo para olhar.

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

## Limites

- Sem navegador de Workshop ou da comunidade; compartilhar uma configuração significa enviar os arquivos de mídia com um arquivo de configuração exportado.
- Projetos do Wallpaper Engine do tipo aplicativo não rodam; os de tipo web e cena rodam.
- Compilado e testado só no Windows 11 x64.

## Compilação

```
cargo build --release
```

Produz `rustywallpaper.exe` (o estúdio, o pacote raiz) e `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.1` monta o exe de instalação a partir desses dois binários (precisa do Inno Setup 6); `python tools/package_addon.py` monta o zip. `--selector`, `--resident`, `--export-setup` e `--import-setup` são as opções do estúdio; `rustywallpaper-engine.exe --status` imprime a compilação e o estado e `--help` lista os comandos do motor.

## Comunidade

Perguntas, ideias ou um papel de parede que valha mostrar? [Entre no Discord](https://discord.gg/wj9ycNgHV6).

## Licença

MIT; veja `LICENSE`. Os crates portados e suas licenças estão em `THIRD_PARTY_NOTICES.md`.
