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

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets-logo/rustywallpaper-lockup-for-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets-logo/rustywallpaper-lockup-for-light.svg">
    <img src="assets-logo/rustywallpaper-lockup-for-light.svg" alt="RustyWallpaper" width="560">
  </picture>
</p>

<p align="center">
  <b>Rust でゼロから構築された、Windows 10 および 11 用のライブ壁紙。</b><br>
  ビデオ、静止画像、GIF、Web ページ、デスクトップ アイコンの背後にある Wallpaper Engine シーン。<br>
  すべてのディスプレイのスタジオ、31 個のデスクトップ ウィジェット、エンジンの動作をライブで確認できます。
</p>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="最新リリース"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 と 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="MITライセンス"></a>
</p>

<p align="center">
  <img src="docs/screenshots/studio-installed.png" alt="スタジオ：ライブラリ、ステータスバーで再生中の壁紙、選択中の壁紙の操作" width="100%">
</p>

<p align="center">
  <a href="#install"><b>インストール</b></a> ·
  <a href="#what-it-does"><b>主な機能</b></a> ·
  <a href="#screenshots"><b>スクリーンショット</b></a> ·
  <a href="#benchmarks"><b>ベンチマーク</b></a> ·
  <a href="#build"><b>ビルド</b></a>
</p>

<a id="install"></a>
## インストール

**Windows 10 (バージョン 2004 以降) または Direct3D 11 GPU を搭載した Windows 11、x64。** Web 壁紙は WebView2 を使用します。 [v0.5.2 リリース](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.2) からダウンロードします。

| [インストーラー](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-setup-x64.exe) | [ZIP](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-x64.zip) |
|---|---|
| `rustywallpaper-0.5.2-setup-x64.exe` | `rustywallpaper-0.5.2-x64.zip` |
| `%LOCALAPPDATA%\Programs\RustyWallpaper` へのユーザーごとのインストール、[スタート] メニューのショートカット、オプションのデスクトップ アイコン、およびアンインストール エントリ。管理者権限がありません。 | 任意の場所に解凍して、`rustywallpaper.exe` を実行します。 `rustywallpaper.exe` と `rustywallpaper-engine.exe` は一緒に保管してください。スタジオ自体がエンジンを始動します。 |

`%LOCALAPPDATA%\RustyWallpaper` のライブラリと設定はアンインストール後も残ります。バイナリはコード署名されていないため、SmartScreen は一度尋ねる可能性があります。

## ハイライト

| 壁紙とシーン | ディスプレイとプレイリスト | 再生コントロール |
|---|---|---|
| ビデオ、静止画、GIF、Web ページ、Wallpaper Engine シーンを 1 つのライブラリにまとめました。 Explorer の背後および rustyfiles シェル モードで動作します。 | ディスプレイごとの壁紙とプレイリスト、クローンとスパンのレイアウト、モニター マップ、および **Win+T** の壁紙ピッカーをどこからでも利用できます。 | 31 個のデスクトップ ウィジェット、4 つのフィット モード、トランジション、速度、オーディオ、フレーム キャップ、一時停止ルール、昼/夜の壁紙、アクセント カラー。 |

- **状態を示すスタジオ** タイトル バーの丸印には、どの壁紙がライブであり、なぜ一時停止されているかが示されます。カーソルを置くと各表示が表示されます。
- **キーボード** **Ctrl+K** はコマンド パレットを開きます。 **Ctrl+Shift+P** は設定を開きます。 **Win+T** は全画面の壁紙ピッカーを開きます。
- **実数値を含むパフォーマンス ページ。** ライブ エンジンの CPU (1 コアの %)、メモリ、存在率、デコーダー数、稼働時間、1 分間のトレースとこの PC が処理できるプリセット。
- **重いビデオには軽いコピー。** 小さい ffmpeg コピーを作成し、オリジナルの代わりに再生し、オリジナルはそのままにしておきます。
- **実際に編集可能なシーン。** Wallpaper Engine `.pkg` シーンは、レイヤー、エフェクト、パーティクル、スクリプトとともに実行されます。シーンのユーザー プロパティはインスペクターで編集されます。
- **4K ビデオのメモリ。** 3 つのディスプレイ上の 4K ビデオは、frame-rust の libmpv パイプラインの 1,877 MB に対して、ここでは 272 ～ 273 MB のプライベート メモリを使用します。 [ベンチマーク](#benchmarks)を参照してください。
- **さらなるコントロール。** 自動一時停止ルール、バッテリーおよびリモート セッション ルール、昼/夜のスケジュール、プレイリストのシャッフルとループ、セットアップ ファイルのエクスポートとインポート。

<a id="screenshots"></a>
## スクリーンショット

| ウィジェット | ディスプレイ |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="ウィジェット: アクティブなデスクトップ ウィジェットとライブ プレビュー" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="ディスプレイ: モニターマップとディスプレイごとの壁紙カード" width="100%"> |
| **31 ウィジェット:** 時計、ワールドタイム、イコライザー カード、レイアウト エディター、ライブ プレビュー。 | **各モニターを個別に:** レイアウトをマッピングし、ディスプレイごとに壁紙を割り当て、壁紙をマップ上にドラッグします。 |
| **設定** | **パフォーマンス** |
| <img src="docs/screenshots/studio-preferences.png" alt="設定: 外観、再生、軽量コピー" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="パフォーマンス: ライブエンジントレンドと再生プリセット" width="100%"> |
| アクセントカラー、フォント、テキストサイズ、アニメーション、トランジション、再生、軽量コピー。 | ライブ CPU とメモリのトレース、画質プリセット、フレーム レート、レンダリング サイズ、品質ガバナ。 |

<a id="what-it-does"></a>
## 主な機能

- **壁紙を選択します。** ビデオ、静止画像、GIF、Web ページ、および Wallpaper Engine `.pkg` シーン。 **+ 追加** を使って追加するか、ファイルやフォルダーをウィンドウにドロップします。`%LOCALAPPDATA%\RustyWallpaper\library`に残ります。
- **適用して配置します。** **適用**を使用して、選択した壁紙を画面に配置します。各ディスプレイには独自の壁紙やプレイリストを設定でき、**クローン** モードや **スパン** モードも使用できます。
- **再生を調整。** フィット、フィル、ストレッチ、中央揃え。再生速度、クロスフェードまたはサークルリビールの切り替え、5 つの見た目の調整、音、fps 上限、一時停止ルール、昼と夜の壁紙、アクセントカラー。
- **ウィジェットを使用します。** 時計、ワールドタイム、イコライザーを含む 31 個のデスクトップ ウィジェット。共有レイアウトまたは独自の壁紙を選択し、ウィジェットのプレビューと位置を編集します。
- **キーボードから制御します。** **Ctrl+K** はコマンド パレットを開きます。壁紙の名前を入力し、Enter キーを押して適用します。また、**ディスプレイに移動** と **サウンドのミュート/ミュート解除** も追加されます。 **Ctrl+Shift+P** は設定を開きます。 **Win+T** はどこでも壁紙ピッカーを開きます。
- **パフォーマンス。** このページには、ライブ コスト カードが表示されます。直近 1 分間のエンジン CPU (1 コアの %)、現在のレート、メモリ、デコーダー、稼働時間、およびこの PC がサポートする品質プリセットが表示されます。
- **軽量のコピー。** サイズが大きいビデオ用に軽量の ffmpeg コピーを作成し、代わりにそれを再生します。
- **操作を取り消す。** プレイリストの削除またはクリア、プレイリスト項目の削除、デフォルト設定のリセットのあとに、6 秒間「元に戻す」付きのトーストが出ます。
- **設定を持ち運ぶ。** 壁紙を割り当て、プレイリストを保存し、セットアップ ファイルをエクスポートして、別の PC にインポートします。更新チェックでは、新しいバージョンのみが報告されます。それ自体は何もダウンロードまたはインストールされません。

### 0.5.1 の新着点

- タイトルバーのピルに壁紙が一時停止している理由が出ます（「一時停止中 · このディスプレイで全画面アプリが実行中」「一時停止中 · アプリのルールで一時停止」）。マウスを載せるとディスプレイごとの状態を一覧します。
- ライブラリのタイルに種類のバッジ（動画、シーン、ウェブ、GIF、画像）が付き、マウスを載せるとファイルサイズが出ます。
- Ctrl+Shift+P に加えて Ctrl+K でもコマンドパレットが開きます。壁紙の名前を入力すると一覧に出て、Enter で適用します。「ディスプレイへ移動」とミュート / ミュート解除も追加しました。
- プレイリストの削除・全消去、プレイリスト項目の削除、デフォルト設定のリセットのあとに、6 秒間「元に戻す」付きのトーストが出ます。
- ディスプレイページでは、マップの上の壁紙カードをドラッグできます。モニターの上に落とすと、その壁紙がその画面に付きます。
- パフォーマンスページを開くとまずライブコストカードが出ます。エンジン自身の CPU 使用率（1 コアに対する割合、2 秒ごとに採取）を直近 1 分間の棒グラフで示し、この PC の階層に合った画質プリセットをワンクリックで当てられます。
- ライブラリが空のときは真っ白ではなく、ファイルをここへドロップするよう促します。

<a id="benchmarks"></a>
## ベンチマーク

2026-12-23 にこのマシンで測定：i7-7700K、GTX 1080、メモリ 16 GB、3 台のディスプレイで合計 5040x1920。各実行は落ち着かせてから 10 秒間採取しました。CPU は 1 コアに対する割合、メモリはプライベートバイト数です。

| ワークロード、3 つの出力 | RustyWallpaper CPU | RustyWallpaperプライベートMB | frame-rust 2.3.3 CPU | frame-rustプライベートMB |
|---|--:|--:|--:|--:|
| 4Kビデオ | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| アニメーション化された 2 レイヤー `.pkg` シーン | 4.2 / 5.1% | 163 | 1.4 / 1.6% | 149 |
| 静的 2 レイヤー `.pkg` シーン | 1.2 / 1.2% | 156 | 0.0 / 0.3% | 145 |

- それぞれ 2 回実行。frame-rust の動画の行は同梱の `libmpv-2.dll`（libmpv 2.7）、バックエンド `gpu-next-zero-copy`、3 出力すべてハードウェアデコードで、16.9%、プライベート 1877 MB です。こちらは 12.0-12.4%、272-273 MB です。
- どちらも静止シーンは最初の 1 フレームを描いたあと止まります。1 回描いて GPU はアイドル、ワーキングセットを縮め、変化があるまで何もしません。frame-tools はイベントを待ち、このエンジンは 1 秒に 2 回見に行きます。

<details>
<summary><b>あらゆる測定とその測定方法</b></summary>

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

</details>

## 使い方

- **壁紙の追加**：**+ 追加** を押すか、ファイルやフォルダーをウィンドウにドロップします。`%LOCALAPPDATA%\RustyWallpaper\library` に残ります。
- **適用** で選んだ壁紙を画面に出します。ディスプレイごとに壁紙やプレイリストを分けられ、複製とスパンのモードもあります。
- **Win+T** はどこからでも全画面の壁紙ピッカーを開きます。トレイアイコンでスタジオに戻れます。
- **設定**：クロスフェードかサークルリビールの切り替え、速度、フィット、5 つの見た目の調整、音、fps 上限と一時停止のルール、昼と夜の壁紙、アクセントカラー、スタートアップ、アップデート確認。
- **その他**：デスクトップウィジェット 31 種、インスペクターで編集するシーンのユーザープロパティ、大きすぎる動画向けの ffmpeg「軽量」コピー、パフォーマンスページの画質プリセットとライブカウンター。
- アップデート確認は新しい版があることを伝えるだけで、何も自動でダウンロードしたりインストールしたりしません。

## 制限

- Workshop やコミュニティのブラウザーはありません。設定を共有するには、メディアファイルと書き出した設定ファイルを一緒に渡します。
- アプリ型の Wallpaper Engine プロジェクトは動きません。ウェブとシーンのプロジェクトは動きます。
- Windows 11 x64 で構築およびテストされました。 Windows 10 では、スタジオはソリッドの外観に戻り、実際の Windows 10 ハードウェアではまだ実行されていません。

<a id="build"></a>
## ビルド

```
cargo build --release
```

`rustywallpaper.exe`（スタジオ、ルートパッケージ）と `rustywallpaper-engine.exe`（`litewall-runtime`）ができます。`python tools/make_installer.py --version 0.5.2` でこの 2 つからセットアップ exe を作り（Inno Setup 6 が必要）、`python tools/package_addon.py` で zip を作ります。`--selector`、`--resident`、`--export-setup`、`--import-setup` はスタジオのフラグです。`rustywallpaper-engine.exe --status` はビルドと状態を出力し、`--help` はエンジンのコマンドを一覧します。

## コミュニティ

質問、アイデア、見せたい壁紙があれば [Discord へどうぞ](https://discord.gg/wj9ycNgHV6)。

## ライセンス

MIT。`LICENSE` を参照してください。移植したクレートとそのライセンスは `THIRD_PARTY_NOTICES.md` にあります。
