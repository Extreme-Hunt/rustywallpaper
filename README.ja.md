<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <b>日本語</b> ·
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

Windows 11 x64 のデスクトップアイコンの奥に動く壁紙を置きます。動画、静止画、GIF、ウェブページ、Wallpaper Engine のシーンに対応し、選んだり調整したりするスタジオウィンドウが付いています。Explorer の下でも、rustyfiles のシェルモードでも動きます。

![スタジオ：ライブラリ、ステータスバーで再生中の壁紙、選択中の壁紙の操作](docs/screenshots/studio-installed.png) <!-- copy:ok -->

## インストール

[v0.5.1 リリース](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.1) からどちらかを選びます:

- **インストーラー**：`rustywallpaper-0.5.1-setup-x64.exe` を実行します。管理者権限は不要で、`%LOCALAPPDATA%\Programs\RustyWallpaper` にインストールし、スタートメニューのショートカット（デスクトップアイコンは任意）とアンインストールの項目を追加して、スタジオを起動するか尋ねます。`%LOCALAPPDATA%\RustyWallpaper` のライブラリと設定はアンインストールしても残ります。
- **ZIP**：`rustywallpaper-0.5.1-x64.zip` を好きなフォルダーに解凍して `rustywallpaper.exe` を実行します。`rustywallpaper.exe` と `rustywallpaper-engine.exe` は同じ場所に置いてください。エンジンはスタジオが自分で起動します。

Windows 11 x64 と Direct3D 11 対応の GPU が必要です。ウェブ壁紙は WebView2 を使い、Windows 11 には最初から入っています。実行ファイルにコード署名はないので、SmartScreen が一度尋ねることがあります。

## 0.5.1 の新着点

- タイトルバーのピルに壁紙が一時停止している理由が出ます（「一時停止中 · このディスプレイで全画面アプリが実行中」「一時停止中 · アプリのルールで一時停止」）。マウスを載せるとディスプレイごとの状態を一覧します。
- ライブラリのタイルに種類のバッジ（動画、シーン、ウェブ、GIF、画像）が付き、マウスを載せるとファイルサイズが出ます。
- Ctrl+Shift+P に加えて Ctrl+K でもコマンドパレットが開きます。壁紙の名前を入力すると一覧に出て、Enter で適用します。「ディスプレイへ移動」とミュート / ミュート解除も追加しました。
- プレイリストの削除・全消去、プレイリスト項目の削除、デフォルト設定のリセットのあとに、6 秒間「元に戻す」付きのトーストが出ます。
- ディスプレイページでは、マップの上の壁紙カードをドラッグできます。モニターの上に落とすと、その壁紙がその画面に付きます。
- パフォーマンスページを開くとまずライブコストカードが出ます。エンジン自身の CPU 使用率（1 コアに対する割合、2 秒ごとに採取）を直近 1 分間の棒グラフで示し、この PC の階層に合った画質プリセットをワンクリックで当てられます。
- ライブラリが空のときは真っ白ではなく、ファイルをここへドロップするよう促します。

## 使い方

- **壁紙の追加**：**+ 追加** を押すか、ファイルやフォルダーをウィンドウにドロップします。`%LOCALAPPDATA%\RustyWallpaper\library` に残ります。
- **適用** で選んだ壁紙を画面に出します。ディスプレイごとに壁紙やプレイリストを分けられ、複製とスパンのモードもあります。
- **Win+T** はどこからでも全画面の壁紙ピッカーを開きます。トレイアイコンでスタジオに戻れます。
- **設定**：クロスフェードかサークルリビールの切り替え、速度、フィット、5 つの見た目の調整、音、fps 上限と一時停止のルール、昼と夜の壁紙、アクセントカラー、スタートアップ、アップデート確認。
- **その他**：デスクトップウィジェット 31 種、インスペクターで編集するシーンのユーザープロパティ、大きすぎる動画向けの ffmpeg「軽量」コピー、パフォーマンスページの画質プリセットとライブカウンター。
- アップデート確認は新しい版があることを伝えるだけで、何も自動でダウンロードしたりインストールしたりしません。

## ベンチマーク

2026-12-23 にこのマシンで測定：i7-7700K、GTX 1080、メモリ 16 GB、3 台のディスプレイで合計 5040x1920。各実行は落ち着かせてから 10 秒間採取しました。CPU は 1 コアに対する割合、メモリはプライベートバイト数です。

| 壁紙 | CPU（1 コアの %） | プライベート MB |
|---|---|---|
| RustyWallpaper、4K 動画、3 出力 | 12.0 / 12.4 | 272 / 273 |
| RustyWallpaper、2 層アニメーションの `.pkg` シーン、3 出力 | 4.2 / 5.1 | 163 |
| RustyWallpaper、2 層静止の `.pkg` シーン、3 出力 | 1.2 / 1.2 | 156 |
| frame-rust 2.3.3 `frame-tools run-video`、同じ 4K 動画、3 出力 | 16.9 | 1877 |
| frame-rust 2.3.3 `frame-tools run-scene`、アニメーション `.pkg`、3 出力 | 1.4 / 1.6 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`、静止 `.pkg`、3 出力 | 0.0 / 0.3 | 145 |

- それぞれ 2 回実行。frame-rust の動画の行は同梱の `libmpv-2.dll`（libmpv 2.7）、バックエンド `gpu-next-zero-copy`、3 出力すべてハードウェアデコードで、16.9%、プライベート 1877 MB です。こちらは 12.0-12.4%、272-273 MB です。
- どちらも静止シーンは最初の 1 フレームを描いたあと止まります。1 回描いて GPU はアイドル、ワーキングセットを縮め、変化があるまで何もしません。frame-tools はイベントを待ち、このエンジンは 1 秒に 2 回見に行きます。

同じシーンで、ワーキングセットとプライベートメモリの比較（30 fps、3 出力）:

| プログラム | ワーキングセット MB | プライベート MB |
|---|---|---|
| RustyWallpaper エンジン、アニメーション `.pkg` | 112 | 163 |
| RustyWallpaper エンジン、静止 `.pkg` | 11 / 13 | 156 |
| frame-rust 2.3.3 `frame-tools run-scene`、アニメーション `.pkg` | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`、静止 `.pkg` | 2 / 4 | 145 |

実際の Wallpaper Engine シーン「Stray Feline」（Workshop 3085606089：レイヤー 13、エフェクト 2、パーティクル 2、パペット 1、スクリプト 8）、30 fps、70 秒落ち着かせてから 8 秒の採取を 5 回、中央値（範囲）:

| プログラム | ディスプレイ（解像度） | CPU（1 コアの %） | ワーキングセット MB | プライベート MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| RustyWallpaper エンジン | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| RustyWallpaper エンジン | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- どちらも既定では全ディスプレイを覆います。1 台の行は各エンジン自身の設定を使います。frame-rust は `--monitor`、このエンジンは `behavior.only_output` = `"primary"`（スタジオの単一出力の設定で、ディスプレイの安定した識別子も指定できます）。名前が一致しないときは全出力に戻ります。frame-tools は `--fps 30 --no-pause --mute`、このエンジンは既定の 30 fps で走らせました。
- 落ち着かせる待ちはワーキングセットに効きます。このエンジンは起動後と、その後は 60 秒ごとにワーキングセットを縮めるので、起動 12 秒の採取は落ち着いた 37-40 MB ではなく縮める前の値（3 台で 191-195 MB）を読んでしまいます。
- CPU の範囲は広く重なっていて、2 つのエンジンの差はこのシーンの実行ごとのばらつきの中に収まります。プライベートメモリは近いです。新しいシーンの最初の 1 フレームのあと、このエンジンはスクリプトのゴミを回収してワーキングセットを縮めます（frame-tools も読み込み時にそうします）。これで 3 台の値は 299-301 MB から 290-294 MB に下がり、frame-tools の 289-294 MB に並びました。1 台の値は変わりません（前後とも 259 MB）ので、3 台での利得は小さいと考えてください。1 台では 260 MB、frame-tools は 254 MB です。
- Wallpaper Engine 本体（`wallpaper64.exe`）はここに入っていないので、その行は測れません。frame-rust の README では同じシーンを別のマシン、Ryzen 9 8945H / Radeon 780M、1080p30 で、frame-rust がワーキングセット 44.9 MB / プライベート 226.0 MB、Wallpaper Engine が 202.3 / 308.6 MB としています。

## 制限

- Workshop やコミュニティのブラウザーはありません。設定を共有するには、メディアファイルと書き出した設定ファイルを一緒に渡します。
- アプリ型の Wallpaper Engine プロジェクトは動きません。ウェブとシーンのプロジェクトは動きます。
- ビルドとテストは Windows 11 x64 のみです。

## ビルド

```
cargo build --release
```

`rustywallpaper.exe`（スタジオ、ルートパッケージ）と `rustywallpaper-engine.exe`（`litewall-runtime`）ができます。`python tools/make_installer.py --version 0.5.1` でこの 2 つからセットアップ exe を作り（Inno Setup 6 が必要）、`python tools/package_addon.py` で zip を作ります。`--selector`、`--resident`、`--export-setup`、`--import-setup` はスタジオのフラグです。`rustywallpaper-engine.exe --status` はビルドと状態を出力し、`--help` はエンジンのコマンドを一覧します。

## コミュニティ

質問、アイデア、見せたい壁紙があれば [Discord へどうぞ](https://discord.gg/wj9ycNgHV6)。

## ライセンス

MIT。`LICENSE` を参照してください。移植したクレートとそのライセンスは `THIRD_PARTY_NOTICES.md` にあります。
