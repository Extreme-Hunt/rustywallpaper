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

# RustyWallpaper

在 Windows 11 x64 上把动态壁纸放在桌面图标后面：视频、静态图片、GIF、网页和 Wallpaper Engine 场景，配一个工作室窗口来挑选和调整。支持 Explorer，也支持 rustyfiles 的 shell 模式。

![工作室：壁纸库、状态栏里的正在播放的壁纸、所选壁纸的控制项](docs/screenshots/studio-installed.png) <!-- copy:ok -->

## 安装

在 [v0.5.1 发行版](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.1) 里任选一个：

- **安装程序**：运行 `rustywallpaper-0.5.1-setup-x64.exe`。不需要管理员权限，安装到 `%LOCALAPPDATA%\Programs\RustyWallpaper`，添加开始菜单快捷方式（桌面图标可选）和卸载项，并询问是否启动工作室。卸载后 `%LOCALAPPDATA%\RustyWallpaper` 里的壁纸库和设置会保留。
- **压缩包**：把 `rustywallpaper-0.5.1-x64.zip` 解压到任意文件夹，运行 `rustywallpaper.exe`。`rustywallpaper.exe` 和 `rustywallpaper-engine.exe` 要放在一起：工作室会自己启动引擎。

需要 Windows 11 x64 和支持 Direct3D 11 的显卡；网页壁纸使用 WebView2，Windows 11 已自带。可执行文件没有代码签名，SmartScreen 可能会问一次。

## 0.5.1 的新内容

- 标题栏的状态胶囊会说明壁纸为什么暂停（"已暂停 · 此显示器上有全屏应用""已暂停 · 被应用规则暂停"），悬停时列出每台显示器。
- 壁纸库的方块上有类型徽标（视频、场景、网页、GIF、图片），悬停时显示文件大小。
- 除 Ctrl+Shift+P 外，Ctrl+K 也能打开命令面板；输入壁纸名字会列出来，按 Enter 即应用。另外新增"前往显示器"和静音 / 取消静音。
- 删除或清空播放列表、移除播放列表条目、重置默认设置后，都会留下一个带"撤销"的提示条，持续六秒。
- 在显示器页面，地图上方的壁纸卡片可以拖动：把壁纸拖到某台显示器上，就把这块屏幕交给它。
- 性能页面打开时最先看到的是实时开销卡片：引擎自己的 CPU 占用（单核百分比，每 2 秒采样一次）以柱状曲线显示最近一分钟，并提供这台电脑档位支持的质量预设，一键应用。
- 壁纸库为空时会邀请你拖入文件，不再只是一片空白。

## 使用

- **添加壁纸**：点 **+ 添加**，或者把文件、文件夹拖到窗口上。它们会留在 `%LOCALAPPDATA%\RustyWallpaper\library`。
- **应用** 把选中的壁纸放到屏幕上。每台显示器可以有各自的壁纸或播放列表（还有克隆和跨屏模式）。
- **Win+T** 在任何地方都能打开全屏壁纸选择器。托盘图标可以把工作室叫回来。
- **偏好设置**：淡入淡出或圆形展开过渡、速度、填充方式、五项画面调整、声音、帧率上限和暂停规则、日夜壁纸、主题色、开机启动、更新检查。
- **更多功能**：31 个桌面小部件、在检查器里编辑场景的用户属性、给超大视频用的 ffmpeg"轻量"副本、性能页面上的质量预设和实时计数。
- 更新检查只会提示有新版本，不会自行下载或安装任何东西。

## 性能测试

2026-12-23 在本机测得：i7-7700K、GTX 1080、16 GB 内存，三台显示器合计 5040x1920。每次运行先稳定下来，再采样 10 秒。CPU 是单核的占比；内存是私有字节。

| 壁纸 | CPU（单核百分比） | 私有内存 MB |
|---|---|---|
| RustyWallpaper，4K 视频，3 路输出 | 12.0 / 12.4 | 272 / 273 |
| RustyWallpaper，两层动态 `.pkg` 场景，3 路输出 | 4.2 / 5.1 | 163 |
| RustyWallpaper，两层静态 `.pkg` 场景，3 路输出 | 1.2 / 1.2 | 156 |
| frame-rust 2.3.3 `frame-tools run-video`，同一个 4K 视频，3 路输出 | 16.9 | 1877 |
| frame-rust 2.3.3 `frame-tools run-scene`，动态 `.pkg`，3 路输出 | 1.4 / 1.6 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`，静态 `.pkg`，3 路输出 | 0.0 / 0.3 | 145 |

- 每项各跑两次。frame-rust 的视频那一行用的是它自带的 `libmpv-2.dll`（libmpv 2.7），后端 `gpu-next-zero-copy`，三路输出全部硬件解码：16.9% 和 1877 MB 私有内存，本程序是 12.0-12.4% 和 272-273 MB。
- 两者在静态场景画完第一帧后都会停下：只画一次，GPU 空闲，修剪工作集，之后有变化才动。frame-tools 等待事件；本引擎每秒醒两次查看。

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

## 限制

- 没有创意工坊或社区浏览；分享一套设置要把媒体文件和导出的设置文件一起发给对方。
- 应用类型的 Wallpaper Engine 项目无法运行；网页和场景项目可以。
- 只在 Windows 11 x64 上构建和测试。

## 构建

```
cargo build --release
```

产出 `rustywallpaper.exe`（工作室，根包）和 `rustywallpaper-engine.exe`（`litewall-runtime`）。`python tools/make_installer.py --version 0.5.1` 用这两个文件生成安装程序（需要 Inno Setup 6）；`python tools/package_addon.py` 生成压缩包。`--selector`、`--resident`、`--export-setup` 和 `--import-setup` 是工作室的参数；`rustywallpaper-engine.exe --status` 打印版本和状态，`--help` 列出引擎的命令。

## 社区

有问题、想法，或者有值得展示的壁纸：[来 Discord 聊聊](https://discord.gg/wj9ycNgHV6)。

## 许可证

MIT，见 `LICENSE`。移植的 crate 及其许可证列在 `THIRD_PARTY_NOTICES.md`。
