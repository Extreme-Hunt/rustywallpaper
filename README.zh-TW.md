<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <b>繁體中文</b> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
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
  <b>Windows 10 和 11 的動態壁紙，在 Rust 中從頭開始建造。</b><br>
  桌面圖示背後的影片、靜態圖像、GIF、網頁和 Wallpaper Engine 場景。<br>
  每個顯示器都有一個工作室，31 個桌面小工具，並且可以即時查看引擎正在做什麼。
</p>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="最新發布"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 與 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="麻省理工學院許可證"></a>
</p>

<p align="center">
  <img src="docs/screenshots/studio-installed.png" alt="工作室：桌布庫、狀態列裡正在播放的桌布、所選桌布的控制項" width="100%">
</p>

<p align="center">
  <a href="#install"><b>安裝</b></a> ·
  <a href="#what-it-does"><b>它能做什麼</b></a> ·
  <a href="#screenshots"><b>截圖</b></a> ·
  <a href="#benchmarks"><b>效能測試</b></a> ·
  <a href="#build"><b>建置</b></a>
</p>

<a id="install"></a>
## 安裝

**Windows 10（2004 年版或更高版本）或 Windows 11、x64，附 Direct3D 11 GPU。 ** 網頁桌布使用 WebView2。從 [v0.5.2 版本](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.2) 下載：

| [安裝程式](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-setup-x64.exe) | [壓縮檔](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-x64.zip) |
|---|---|
| `rustywallpaper-0.5.2-setup-x64.exe` | `rustywallpaper-0.5.2-x64.zip` |
| 每位使用者安裝到 `%LOCALAPPDATA%\Programs\RustyWallpaper`、開始功能表捷徑、選用桌面圖示和解除安裝項目。沒有管理員權限。 | 解壓縮到任意位置並執行 `rustywallpaper.exe`。將 `rustywallpaper.exe` 和`rustywallpaper-engine.exe`放在一起；工作室自行啟動引擎。 |

`%LOCALAPPDATA%\RustyWallpaper` 中的媒體庫與設定在卸載後仍然有效。二進位檔案沒有程式碼簽章，因此 SmartScreen 可能會詢問一次。

## 亮點

| 壁紙和場景 | 螢幕與播放清單 | 播放控制 |
|---|---|---|
| 影片、靜態圖像、GIF、網頁和 Wallpaper Engine 場景盡在一個媒體庫中。在檔案總管後面和 rustyfiles 的 shell 模式下工作。 | 每台螢幕各自獨立的桌布與播放清單、複製與跨螢幕版面、顯示器地圖，以及隨處可用的 **Win+T** 桌布選擇器。 | 31 個桌面小工具、4 種縮放模式、過渡、速度、音訊、幀上限、暫停規則、日/夜壁紙和強調色。 |

- **會顯示狀態的工作室。** 標題列狀態膠囊顯示哪張桌布正在播放以及為何暫停。將滑鼠移上去可查看每台螢幕。
- **鍵盤。 ** **Ctrl+K** 開啟指令面板； **Ctrl+Shift+P** 開啟首選項； **Win+T** 開啟全螢幕桌布選擇器。
- **有真實數字的效能頁面。** 即時引擎 CPU（單核百分比）、記憶體、目前速率、解碼器數量和運作時間，附最近一分鐘的軌跡，以及這台 PC 支援的預設。
- **給大影片做更輕的副本。** 製作較小的 ffmpeg 副本，用它代替原檔播放，並且不改動原檔。
- **真正可編輯的場景。 ** Wallpaper Engine `.pkg` 場景與其圖層、效果、粒子和腳本一起運作；場景的使用者屬性在檢查器中編輯。
- **4K 影片上的記憶體。 ** 三台顯示器上的 4K 視訊使用 272–273 MB 專用內存，而 frame-rust 的 libmpv 管道則使用 1,877 MB；請參閱[基準](#benchmarks)。
- **更多控制。 ** 自動暫停規則、電源和遠端工作階段規則、日/夜時間表、播放清單隨機播放和循環、匯出和匯入設定檔。

<a id="screenshots"></a>
## 截圖

| 小工具 | 螢幕 |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="小工具: 活動桌面小工具和即時預覽" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="螢幕: 監控地圖和每台顯示器的桌布卡" width="100%"> |
| **31 個小工具：** 時鐘、世界時間、均衡器卡、佈局編輯器和即時預覽。 | **每台螢幕分開設定：** 規劃版面、為每台螢幕指派桌布，再把桌布拖到地圖上。 |
| **偏好設定** | **效能** |
| <img src="docs/screenshots/studio-preferences.png" alt="偏好設定: 外觀、播放和更輕的副本" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="效能: 即時引擎趨勢與播放預設" width="100%"> |
| 強調色、字體、文字大小、動畫、過渡、播放和更輕的副本。 | 即時 CPU 和記憶體軌跡、品質預設、影格率、渲染大小和品質調節。 |

<a id="what-it-does"></a>
## 它能做什麼

- **選擇壁紙。 ** 影片、靜態圖像、GIF、網頁和 Wallpaper Engine `.pkg` 場景。使用 **+ 新增** 新增它們或將檔案或資料夾拖放到視窗上；它們會留在`%LOCALAPPDATA%\RustyWallpaper\library`。
- **套用並排列。** 使用**套用**把選定的桌布放上螢幕。每台螢幕都可以有自己的桌布或播放清單，也有**複製**和**跨螢幕**模式。
- **調整播放。** 調整大小、填滿、延展和置中；播放速度；淡入淡出或圓形揭示轉場；五種畫面調整；音訊；影格率上限；暫停規則；日/夜桌布；強調色。
- **使用小部件。 ** 31 個桌面小工具，包括時鐘、世界時間和均衡器。選擇共用佈局或桌布自己的佈局，然後編輯小工具的預覽和位置。
- **鍵盤操作。** **Ctrl+K** 開啟命令面板：輸入桌布名稱後按 Enter 即可套用；命令面板還包含「前往螢幕」和「靜音/取消靜音」。**Ctrl+Shift+P** 開啟偏好設定；**Win+T** 在任何地方開啟桌布選擇器。
- **效能。** 頁面會開啟即時開銷卡片：最近一分鐘的引擎 CPU（單核百分比）、目前速率、記憶體、解碼器數量和運作時間，以及這台 PC 支援的品質預設。
- **更輕的副本。** 為超大影片製作更輕的 ffmpeg 副本並播放它。
- **復原操作。** 刪除或清空播放清單、移除播放清單項目以及重設預設值，會顯示帶「復原」的六秒提示。
- **讓設定可以帶著走。** 指派桌布、儲存播放清單、匯出設定檔並將其匯入到另一台電腦上。更新檢查僅報告較新的版本；沒有任何內容會自行下載或安裝。

### 0.5.1 的新內容

- 標題列的狀態膠囊會說明桌布為什麼暫停（「已暫停 · 此螢幕上有全螢幕應用程式」「已暫停 · 被應用程式規則暫停」），滑過去時列出每台螢幕。
- 桌布庫的方塊上有類型徽章（影片、場景、網頁、GIF、圖片），滑過去時顯示檔案大小。
- 除了 Ctrl+Shift+P，Ctrl+K 也能開啟命令面板；輸入桌布名稱會列出來，按 Enter 即套用。另外新增「前往螢幕」和靜音 / 取消靜音。
- 刪除或清空播放清單、移除播放清單項目、重設預設設定後，都會留下一個帶「復原」的提示列，持續六秒。
- 在螢幕頁面，地圖上方的桌布卡片可以拖曳：把桌布拖到某台螢幕上，就把這塊螢幕交給它。
- 效能頁面開啟時最先看到的是即時開銷卡片：引擎自己的 CPU 使用率（單核百分比，每 2 秒取樣一次）以長條曲線顯示最近一分鐘，並提供這台電腦等級支援的品質預設，一鍵套用。
- 桌布庫是空的時候會邀請你拖入檔案，不再只是一片空白。

<a id="benchmarks"></a>
## 效能測試

2026-12-23 在本機測得：i7-7700K、GTX 1080、16 GB 記憶體，三台螢幕合計 5040x1920。每次執行先穩定下來，再取樣 10 秒。CPU 是單核的佔比；記憶體是私有位元組。

| 工作負載（三路輸出） | RustyWallpaper CPU | RustyWallpaper 私有記憶體 MB | frame-rust 2.3.3 CPU | frame-rust 私有記憶體 MB |
|---|--:|--:|--:|--:|
| 4K 影片 | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| 動畫 2 層 `.pkg` 場景 | 4.2 / 5.1% | 163 | 1.4 / 1.6% | 149 |
| 靜態 2 層 `.pkg` 場景 | 1.2 / 1.2% | 156 | 0.0 / 0.3% | 145 |

- 每項各跑兩次。frame-rust 的影片那一列用的是它內建的 `libmpv-2.dll`（libmpv 2.7），後端 `gpu-next-zero-copy`，三路輸出全部硬體解碼：16.9% 和 1877 MB 私有記憶體，本程式是 12.0-12.4% 和 272-273 MB。
- 兩者在靜態場景畫完第一格後都會停下來：只畫一次，GPU 閒置，修剪工作集，之後有變化才動。frame-tools 等待事件；本引擎每秒醒來兩次查看。

<details>
<summary><b>每次測量以及測量方法</b></summary>

同樣的場景，工作集與私有記憶體對比（30 fps，3 路輸出）：

| 程式 | 工作集 MB | 私有記憶體 MB |
|---|---|---|
| RustyWallpaper 引擎，動態 `.pkg` | 112 | 163 |
| RustyWallpaper 引擎，靜態 `.pkg` | 11 / 13 | 156 |
| frame-rust 2.3.3 `frame-tools run-scene`，動態 `.pkg` | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`，靜態 `.pkg` | 2 / 4 | 145 |

真實的 Wallpaper Engine 場景：「Stray Feline」（創意工坊 3085606089：13 個圖層、2 個特效、2 個粒子系統、1 個布偶、8 個腳本），30 fps，穩定 70 秒後再取 5 個 8 秒樣本，中位數（範圍）：

| 程式 | 螢幕（解析度） | CPU（單核百分比） | 工作集 MB | 私有記憶體 MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| RustyWallpaper 引擎 | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| RustyWallpaper 引擎 | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- 兩者預設涵蓋所有螢幕。單螢幕那幾列用的是各自的設定：frame-rust 用 `--monitor`，本引擎用 `behavior.only_output` = `"primary"`（工作室的單輸出選項，也接受螢幕的穩定識別）。名稱對不上時退回全部輸出。frame-tools 以 `--fps 30 --no-pause --mute` 執行，本引擎用預設的 30 fps。
- 穩定等待對工作集很重要：本引擎在啟動後以及之後每 60 秒修剪工作集，所以啟動 12 秒時取樣讀到的是修剪前的值（三台螢幕 191-195 MB），而不是穩定的 37-40 MB。
- CPU 的範圍很寬而且互相重疊；兩個引擎之間的差距在這個場景的逐次波動範圍內。私有記憶體很接近：新場景畫完第一格後，本引擎會回收腳本垃圾並修剪工作集（frame-tools 在載入時也這麼做）。這讓三台螢幕的數字從 299-301 MB 降到 290-294 MB，frame-tools 是 289-294 MB；單螢幕的數字沒有變（前後都是 259 MB），所以三台螢幕的這點收益只能算小。單台螢幕：260 MB，frame-tools 為 254 MB。
- Wallpaper Engine 本身（`wallpaper64.exe`）這裡沒有安裝，所以它的數據無法量測。frame-rust 的 README 把同一個場景放在另一台機器 Ryzen 9 8945H / Radeon 780M、1080p30 上：frame-rust 是 44.9 MB 工作集 / 226.0 MB 私有記憶體，Wallpaper Engine 是 202.3 / 308.6 MB。

</details>

## 使用

- **新增桌布**：按 **+ 新增**，或者把檔案、資料夾拖到視窗上。它們會留在 `%LOCALAPPDATA%\RustyWallpaper\library`。
- **套用** 把選取的桌布放到螢幕上。每台螢幕可以有各自的桌布或播放清單（還有複製和跨螢幕模式）。
- **Win+T** 在任何地方都能開啟全螢幕桌布選擇器。系統匣圖示可以把工作室叫回來。
- **偏好設定**：淡入淡出或圓形展開轉場、速度、填滿方式、五項畫面調整、聲音、影格率上限和暫停規則、日夜桌布、主題色、開機啟動、更新檢查。
- **更多功能**：31 個桌面小工具、在檢查器裡編輯場景的使用者屬性、給超大影片用的 ffmpeg「輕量」複本、效能頁面上的品質預設和即時計數。
- 更新檢查只會提示有新版本，不會自行下載或安裝任何東西。

## 限制

- 沒有創意工坊或社群瀏覽；分享一套設定要把媒體檔案和匯出的設定檔一起傳給對方。
- 應用程式類型的 Wallpaper Engine 專案無法執行；網頁和場景專案可以。
- 在 Windows 11 x64 上建置並測試。在 Windows 10 上，工作室退回到 Solid 外觀，並且尚未在真正的 Windows 10 硬體上運行。

<a id="build"></a>
## 建置

```
cargo build --release
```

產出 `rustywallpaper.exe`（工作室，根套件）和 `rustywallpaper-engine.exe`（`litewall-runtime`）。`python tools/make_installer.py --version 0.5.2` 用這兩個檔案產生安裝程式（需要 Inno Setup 6）；`python tools/package_addon.py` 產生壓縮檔。`--selector`、`--resident`、`--export-setup` 和 `--import-setup` 是工作室的參數；`rustywallpaper-engine.exe --status` 列印版本和狀態，`--help` 列出引擎的命令。

## 社群

有問題、想法，或是有值得展示的桌布：[來 Discord 聊聊](https://discord.gg/wj9ycNgHV6)。

## 授權

MIT，見 `LICENSE`。移植的 crate 及其授權列在 `THIRD_PARTY_NOTICES.md`。
