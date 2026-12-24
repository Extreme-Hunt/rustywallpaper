<p align="center">
  <a href="README.md">English</a> ·
  <b>简体中文</b> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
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
  <b>Windows 10 和 11 的动态壁纸，在 Rust 中从头开始构建。</b><br>
  桌面图标背后的视频、静态图像、GIF、网页和 Wallpaper Engine 场景。<br>
  每个显示器都有一个工作室，31 个桌面小部件，并且可以实时查看引擎正在做什么。
</p>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="最新发布"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 和 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="麻省理工学院许可证"></a>
</p>

<p align="center">
  <img src="docs/screenshots/studio-installed.png" alt="工作室：壁纸库、状态栏里的正在播放的壁纸、所选壁纸的控制项" width="100%">
</p>

<p align="center">
  <a href="#install"><b>安装</b></a> ·
  <a href="#what-it-does"><b>它能做什么</b></a> ·
  <a href="#screenshots"><b>截图</b></a> ·
  <a href="#benchmarks"><b>性能测试</b></a> ·
  <a href="#build"><b>构建</b></a>
</p>

<a id="install"></a>
## 安装

**Windows 10（2004 版或更高版本）或 Windows 11、x64，带有 Direct3D 11 GPU。** 网页壁纸使用 WebView2。从 [v0.5.2 版本](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.2) 下载：

| [安装程序](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-setup-x64.exe) | [压缩包](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-x64.zip) |
|---|---|
| `rustywallpaper-0.5.2-setup-x64.exe` | `rustywallpaper-0.5.2-x64.zip` |
| 每用户安装到 `%LOCALAPPDATA%\Programs\RustyWallpaper`、开始菜单快捷方式、可选桌面图标和卸载条目。没有管理员权限。 | 解压到任意位置并运行 `rustywallpaper.exe`。将 `rustywallpaper.exe` 和`rustywallpaper-engine.exe`放在一起；工作室自行启动引擎。 |

`%LOCALAPPDATA%\RustyWallpaper` 中的媒体库和设置在卸载后仍然有效。二进制文件没有代码签名，因此 SmartScreen 可能会询问一次。

## 亮点

| 壁纸和场景 | 显示器与播放列表 | 播放控制 |
|---|---|---|
| 视频、静态图像、GIF、网页和 Wallpaper Engine 场景尽在一个库中。在资源管理器后面和 rustyfiles 的 shell 模式下工作。 | 每台显示器独立的壁纸和播放列表、克隆与跨屏布局、显示器地图，以及随处可用的 **Win+T** 壁纸选择器。 | 31 个桌面小部件、4 种适配模式、过渡、速度、音频、帧上限、暂停规则、日/夜壁纸和强调色。 |

- **显示状态的工作室。** 标题栏的状态胶囊显示哪个壁纸处于活动状态以及为何暂停。将鼠标悬停其上可查看每台显示器。
- **键盘。** **Ctrl+K** 打开命令面板； **Ctrl+Shift+P** 打开首选项； **Win+T** 打开全屏壁纸选择器。
- **有真实数据的性能页面。** 实时引擎 CPU（单核百分比）、内存、当前速率、解码器数量和运行时间，附最近一分钟的轨迹，以及这台 PC 支持的预设。
- **给大体积视频做更轻的副本。** 制作更小的 ffmpeg 副本，用它代替原文件播放，并且不改动原文件。
- **真正可编辑的场景。** Wallpaper Engine `.pkg` 场景与其图层、效果、粒子和脚本一起运行；场景的用户属性在检查器中编辑。
- **4K 视频上的内存。** 三台显示器上的 4K 视频使用 272–273 MB 专用内存，而 frame-rust 的 libmpv 管道则使用 1,877 MB；请参阅[基准](#benchmarks)。
- **更多控制。** 自动暂停规则、电源和远程会话规则、日/夜时间表、播放列表随机播放和循环、导出和导入设置文件。

<a id="screenshots"></a>
## 截图

| 小部件 | 显示器 |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="小部件: 活动桌面小部件和实时预览" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="显示器: 监控地图和每台显示器的壁纸卡" width="100%"> |
| **31 个小部件：** 时钟、世界时间、均衡器卡、布局编辑器和实时预览。 | **每个显示器都有自己的：**映射布局，为每台显示器分配壁纸，再把壁纸拖到地图上。 |
| **偏好设置** | **性能** |
| <img src="docs/screenshots/studio-preferences.png" alt="偏好设置: 外观、播放和更轻的副本" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="性能: 实时引擎趋势和播放预设" width="100%"> |
| 强调色、字体、文本大小、动画、过渡、播放和更轻的副本。 | 实时 CPU 和内存轨迹、质量预设、帧率、渲染大小和质量调节。 |

<a id="what-it-does"></a>
## 它能做什么

- **选择壁纸。** 视频、静态图像、GIF、网页和 Wallpaper Engine `.pkg` 场景。使用 **+ 添加** 添加它们或将文件或文件夹拖放到窗口上；它们保存在`%LOCALAPPDATA%\RustyWallpaper\library`。
- **应用并排列。**使用**应用**将选定的壁纸放在屏幕上。每台显示器都可以有自己的壁纸或播放列表，也有**克隆**和**跨屏**模式。
- **调整播放。** 适应、填充、拉伸和居中；播放速度；交叉淡入淡出或圆形显示过渡；五种画面调整；音频；帧率上限；暂停规则；日/夜壁纸；强调色。
- **使用小部件。** 31 个桌面小部件，包括时钟、世界时间和均衡器。选择共享布局或壁纸自己的布局，然后编辑小部件的预览和位置。
- **键盘操作。** **Ctrl+K** 打开命令面板：输入壁纸名称后按 Enter 即可应用；命令面板还包含"转到显示器"和"静音/取消静音"。 **Ctrl+Shift+P** 打开首选项； **Win+T** 在任何地方打开壁纸选择器。
- **性能。** 该页面将打开一个实时开销卡片：最近一分钟的引擎 CPU（单核百分比）、当前速率、内存、解码器数量和运行时间，以及这台 PC 支持的质量预设。
- **更轻的副本。** 为超大视频制作更轻的 ffmpeg 副本并播放它。
- **撤销操作。** 删除或清空播放列表、移除播放列表条目以及重置默认值后，会显示带"撤销"的六秒提示。
- **让设置可以带走。** 分配壁纸、保存播放列表、导出设置文件并将其导入到另一台电脑上。更新检查仅报告较新的版本；没有任何内容会自行下载或安装。

### 0.5.1 的新内容

- 标题栏的状态胶囊会说明壁纸为什么暂停（"已暂停 · 此显示器上有全屏应用""已暂停 · 被应用规则暂停"），悬停时列出每台显示器。
- 壁纸库的方块上有类型徽标（视频、场景、网页、GIF、图片），悬停时显示文件大小。
- 除 Ctrl+Shift+P 外，Ctrl+K 也能打开命令面板；输入壁纸名字会列出来，按 Enter 即应用。另外新增"前往显示器"和静音 / 取消静音。
- 删除或清空播放列表、移除播放列表条目、重置默认设置后，都会留下一个带"撤销"的提示条，持续六秒。
- 在显示器页面，地图上方的壁纸卡片可以拖动：把壁纸拖到某台显示器上，就把这块屏幕交给它。
- 性能页面打开时最先看到的是实时开销卡片：引擎自己的 CPU 占用（单核百分比，每 2 秒采样一次）以柱状曲线显示最近一分钟，并提供这台电脑档位支持的质量预设，一键应用。
- 壁纸库为空时会邀请你拖入文件，不再只是一片空白。

<a id="benchmarks"></a>
## 性能测试

2026-12-23 在本机测得：i7-7700K、GTX 1080、16 GB 内存，三台显示器合计 5040x1920。每次运行先稳定下来，再采样 10 秒。CPU 是单核的占比；内存是私有字节。

| 工作负载（三路输出） | RustyWallpaper CPU | RustyWallpaper 私有内存 MB | frame-rust 2.3.3 CPU | frame-rust 私有内存 MB |
|---|--:|--:|--:|--:|
| 4K 视频 | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| 动画 2 层 `.pkg` 场景 | 4.2 / 5.1% | 163 | 1.4 / 1.6% | 149 |
| 静态 2 层 `.pkg` 场景 | 1.2 / 1.2% | 156 | 0.0 / 0.3% | 145 |

- 每项各跑两次。frame-rust 的视频那一行用的是它自带的 `libmpv-2.dll`（libmpv 2.7），后端 `gpu-next-zero-copy`，三路输出全部硬件解码：16.9% 和 1877 MB 私有内存，本程序是 12.0-12.4% 和 272-273 MB。
- 两者在静态场景画完第一帧后都会停下：只画一次，GPU 空闲，修剪工作集，之后有变化才动。frame-tools 等待事件；本引擎每秒醒两次查看。

<details>
<summary><b>每次测量以及测量方法</b></summary>

同样的场景，工作集与私有内存对比（30 fps，3 路输出）：

| 程序 | 工作集 MB | 私有内存 MB |
|---|---|---|
| RustyWallpaper 引擎，动态 `.pkg` | 112 | 163 |
| RustyWallpaper 引擎，静态 `.pkg` | 11 / 13 | 156 |
| frame-rust 2.3.3 `frame-tools run-scene`，动态 `.pkg` | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`，静态 `.pkg` | 2 / 4 | 145 |

真实的 Wallpaper Engine 场景："Stray Feline"（创意工坊 3085606089：13 个图层、2 个特效、2 个粒子系统、1 个布偶、8 个脚本），30 fps，稳定 70 秒后再取 5 个 8 秒样本，中位数（范围）：

| 程序 | 显示器（分辨率） | CPU（单核百分比） | 工作集 MB | 私有内存 MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| RustyWallpaper 引擎 | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| RustyWallpaper 引擎 | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- 两者默认覆盖所有显示器。单显示器那几行用的是各自的设置：frame-rust 用 `--monitor`，本引擎用 `behavior.only_output` = `"primary"`（工作室的单输出选项，也接受显示器的稳定标识）。名字对不上时退回全部输出。frame-tools 用 `--fps 30 --no-pause --mute` 运行，本引擎用默认的 30 fps。
- 稳定等待对工作集很重要：本引擎在启动后以及之后每 60 秒修剪工作集，所以启动 12 秒时采样读到的是修剪前的值（三台显示器 191-195 MB），而不是稳定的 37-40 MB。
- CPU 的范围很宽而且相互重叠；两个引擎之间的差距在这个场景的逐次波动范围内。私有内存很接近：新场景画完第一帧后，本引擎会回收脚本垃圾并修剪工作集（frame-tools 在加载时也这么做）。这让三台显示器的数字从 299-301 MB 降到 290-294 MB，frame-tools 是 289-294 MB；单显示器的数字没有变化（前后都是 259 MB），所以三台显示器的这点收益只能算小。单台显示器：260 MB，frame-tools 为 254 MB。
- Wallpaper Engine 本身（`wallpaper64.exe`）这里没有安装，所以它的数据无法测量。frame-rust 的 README 把同一个场景放在另一台机器 Ryzen 9 8945H / Radeon 780M、1080p30 上：frame-rust 是 44.9 MB 工作集 / 226.0 MB 私有内存，Wallpaper Engine 是 202.3 / 308.6 MB。

</details>

## 使用

- **添加壁纸**：点 **+ 添加**，或者把文件、文件夹拖到窗口上。它们会留在 `%LOCALAPPDATA%\RustyWallpaper\library`。
- **应用** 把选中的壁纸放到屏幕上。每台显示器可以有各自的壁纸或播放列表（还有克隆和跨屏模式）。
- **Win+T** 在任何地方都能打开全屏壁纸选择器。托盘图标可以把工作室叫回来。
- **偏好设置**：淡入淡出或圆形展开过渡、速度、填充方式、五项画面调整、声音、帧率上限和暂停规则、日夜壁纸、主题色、开机启动、更新检查。
- **更多功能**：31 个桌面小部件、在检查器里编辑场景的用户属性、给超大视频用的 ffmpeg"轻量"副本、性能页面上的质量预设和实时计数。
- 更新检查只会提示有新版本，不会自行下载或安装任何东西。

## 限制

- 没有创意工坊或社区浏览；分享一套设置要把媒体文件和导出的设置文件一起发给对方。
- 应用类型的 Wallpaper Engine 项目无法运行；网页和场景项目可以。
- 在 Windows 11 x64 上构建并测试。在 Windows 10 上，工作室退回到 Solid 外观，并且尚未在真正的 Windows 10 硬件上运行。

<a id="build"></a>
## 构建

```
cargo build --release
```

产出 `rustywallpaper.exe`（工作室，根包）和 `rustywallpaper-engine.exe`（`litewall-runtime`）。`python tools/make_installer.py --version 0.5.2` 用这两个文件生成安装程序（需要 Inno Setup 6）；`python tools/package_addon.py` 生成压缩包。`--selector`、`--resident`、`--export-setup` 和 `--import-setup` 是工作室的参数；`rustywallpaper-engine.exe --status` 打印版本和状态，`--help` 列出引擎的命令。

## 社区

有问题、想法，或者有值得展示的壁纸：[来 Discord 聊聊](https://discord.gg/wj9ycNgHV6)。

## 许可证

MIT，见 `LICENSE`。移植的 crate 及其许可证列在 `THIRD_PARTY_NOTICES.md`。
