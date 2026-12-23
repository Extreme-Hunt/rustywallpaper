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

# RustyWallpaper

在 Windows 11 x64 上把動態桌布放在桌面圖示後面：影片、靜態圖片、GIF、網頁和 Wallpaper Engine 場景，配上一個工作室視窗來挑選和調整。支援 Explorer，也支援 rustyfiles 的 shell 模式。

![工作室：桌布庫、狀態列裡正在播放的桌布、所選桌布的控制項](docs/screenshots/studio-installed.png) <!-- copy:ok -->

## 安裝

在 [v0.5.1 發行版](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.1) 裡任選一個：

- **安裝程式**：執行 `rustywallpaper-0.5.1-setup-x64.exe`。不需要系統管理員權限，安裝到 `%LOCALAPPDATA%\Programs\RustyWallpaper`，新增開始功能表捷徑（桌面圖示可選）和解除安裝項目，並詢問是否啟動工作室。解除安裝後 `%LOCALAPPDATA%\RustyWallpaper` 裡的桌布庫和設定會保留。
- **壓縮檔**：把 `rustywallpaper-0.5.1-x64.zip` 解壓縮到任意資料夾，執行 `rustywallpaper.exe`。`rustywallpaper.exe` 和 `rustywallpaper-engine.exe` 要放在一起：工作室會自己啟動引擎。

需要 Windows 11 x64 和支援 Direct3D 11 的顯示卡；網頁桌布使用 WebView2，Windows 11 已內建。執行檔沒有程式碼簽章，SmartScreen 可能會問一次。

## 0.5.1 的新內容

- 標題列的狀態膠囊會說明桌布為什麼暫停（「已暫停 · 此螢幕上有全螢幕應用程式」「已暫停 · 被應用程式規則暫停」），滑過去時列出每台螢幕。
- 桌布庫的方塊上有類型徽章（影片、場景、網頁、GIF、圖片），滑過去時顯示檔案大小。
- 除了 Ctrl+Shift+P，Ctrl+K 也能開啟命令面板；輸入桌布名稱會列出來，按 Enter 即套用。另外新增「前往螢幕」和靜音 / 取消靜音。
- 刪除或清空播放清單、移除播放清單項目、重設預設設定後，都會留下一個帶「復原」的提示列，持續六秒。
- 在螢幕頁面，地圖上方的桌布卡片可以拖曳：把桌布拖到某台螢幕上，就把這塊螢幕交給它。
- 效能頁面開啟時最先看到的是即時開銷卡片：引擎自己的 CPU 使用率（單核百分比，每 2 秒取樣一次）以長條曲線顯示最近一分鐘，並提供這台電腦等級支援的品質預設，一鍵套用。
- 桌布庫是空的時候會邀請你拖入檔案，不再只是一片空白。

## 使用

- **新增桌布**：按 **+ 新增**，或者把檔案、資料夾拖到視窗上。它們會留在 `%LOCALAPPDATA%\RustyWallpaper\library`。
- **套用** 把選取的桌布放到螢幕上。每台螢幕可以有各自的桌布或播放清單（還有複製和跨螢幕模式）。
- **Win+T** 在任何地方都能開啟全螢幕桌布選擇器。系統匣圖示可以把工作室叫回來。
- **偏好設定**：淡入淡出或圓形展開轉場、速度、填滿方式、五項畫面調整、聲音、影格率上限和暫停規則、日夜桌布、主題色、開機啟動、更新檢查。
- **更多功能**：31 個桌面小工具、在檢查器裡編輯場景的使用者屬性、給超大影片用的 ffmpeg「輕量」複本、效能頁面上的品質預設和即時計數。
- 更新檢查只會提示有新版本，不會自行下載或安裝任何東西。

## 效能測試

2026-12-23 在本機測得：i7-7700K、GTX 1080、16 GB 記憶體，三台螢幕合計 5040x1920。每次執行先穩定下來，再取樣 10 秒。CPU 是單核的佔比；記憶體是私有位元組。

| 桌布 | CPU（單核百分比） | 私有記憶體 MB |
|---|---|---|
| RustyWallpaper，4K 影片，3 路輸出 | 12.0 / 12.4 | 272 / 273 |
| RustyWallpaper，兩層動態 `.pkg` 場景，3 路輸出 | 4.2 / 5.1 | 163 |
| RustyWallpaper，兩層靜態 `.pkg` 場景，3 路輸出 | 1.2 / 1.2 | 156 |
| frame-rust 2.3.3 `frame-tools run-video`，同一個 4K 影片，3 路輸出 | 16.9 | 1877 |
| frame-rust 2.3.3 `frame-tools run-scene`，動態 `.pkg`，3 路輸出 | 1.4 / 1.6 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`，靜態 `.pkg`，3 路輸出 | 0.0 / 0.3 | 145 |

- 每項各跑兩次。frame-rust 的影片那一列用的是它內建的 `libmpv-2.dll`（libmpv 2.7），後端 `gpu-next-zero-copy`，三路輸出全部硬體解碼：16.9% 和 1877 MB 私有記憶體，本程式是 12.0-12.4% 和 272-273 MB。
- 兩者在靜態場景畫完第一格後都會停下來：只畫一次，GPU 閒置，修剪工作集，之後有變化才動。frame-tools 等待事件；本引擎每秒醒來兩次查看。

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

## 限制

- 沒有創意工坊或社群瀏覽；分享一套設定要把媒體檔案和匯出的設定檔一起傳給對方。
- 應用程式類型的 Wallpaper Engine 專案無法執行；網頁和場景專案可以。
- 只在 Windows 11 x64 上建置和測試。

## 建置

```
cargo build --release
```

產出 `rustywallpaper.exe`（工作室，根套件）和 `rustywallpaper-engine.exe`（`litewall-runtime`）。`python tools/make_installer.py --version 0.5.1` 用這兩個檔案產生安裝程式（需要 Inno Setup 6）；`python tools/package_addon.py` 產生壓縮檔。`--selector`、`--resident`、`--export-setup` 和 `--import-setup` 是工作室的參數；`rustywallpaper-engine.exe --status` 列印版本和狀態，`--help` 列出引擎的命令。

## 社群

有問題、想法，或是有值得展示的桌布：[來 Discord 聊聊](https://discord.gg/wj9ycNgHV6)。

## 授權

MIT，見 `LICENSE`。移植的 crate 及其授權列在 `THIRD_PARTY_NOTICES.md`。
