<!-- Made by docs/readme/build.py. Change the words in docs/readme/text/ja.json, not here. -->
<p align="center"><img src="../../docs/brand/hero.png" alt="WinBlood" width="100%"></p>

<p align="center">
  <a href="../../README.md"><img src="../../docs/brand/lang/en.svg" alt="English" height="32"></a> <a href="README.es.md"><img src="../../docs/brand/lang/es.svg" alt="Español" height="32"></a> <a href="README.pt.md"><img src="../../docs/brand/lang/pt.svg" alt="Português" height="32"></a> <a href="README.fr.md"><img src="../../docs/brand/lang/fr.svg" alt="Français" height="32"></a> <a href="README.de.md"><img src="../../docs/brand/lang/de.svg" alt="Deutsch" height="32"></a><br>
  <a href="README.pl.md"><img src="../../docs/brand/lang/pl.svg" alt="Polski" height="32"></a> <a href="README.cs.md"><img src="../../docs/brand/lang/cs.svg" alt="Čeština" height="32"></a> <a href="README.tr.md"><img src="../../docs/brand/lang/tr.svg" alt="Türkçe" height="32"></a> <a href="README.ru.md"><img src="../../docs/brand/lang/ru.svg" alt="Русский" height="32"></a> <a href="README.uk.md"><img src="../../docs/brand/lang/uk.svg" alt="Українська" height="32"></a><br>
  <a href="README.ar.md"><img src="../../docs/brand/lang/ar.svg" alt="العربية" height="32"></a> <a href="README.ja.md"><img src="../../docs/brand/lang/ja-on.svg" alt="日本語" height="32"></a> <a href="README.ko.md"><img src="../../docs/brand/lang/ko.svg" alt="한국어" height="32"></a> <a href="README.zh.md"><img src="../../docs/brand/lang/zh.svg" alt="简体中文" height="32"></a> <a href="README.zh-TW.md"><img src="../../docs/brand/lang/zh-TW.svg" alt="繁體中文" height="32"></a>
</p>

<p align="center"><b>いつもの Windows に、新しい血を。</b><br>タスク バー、エクスプローラー、検索、設定、タスク マネージャーを Rust で作り直しました。ネイティブで軽く、いつでも元に戻せます。.NET も Electron も使いません。最適化機能も内蔵し、バックグラウンドのプロセスを減らします。元に戻すこともできます。</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-E2382D?style=flat-square&labelColor=0D0D10" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-E2382D?style=flat-square&labelColor=0D0D10&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-E2382D?style=flat-square&labelColor=0D0D10" alt="No .NET, no Electron">
  <img src="https://img.shields.io/badge/languages-15-E2382D?style=flat-square&labelColor=0D0D10" alt="15">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-E2382D?style=flat-square&labelColor=0D0D10" alt="MIT | Apache-2.0">
</p>
<p align="center"><a href="#look"><b>スクリーンショット</b></a> · <a href="#features"><b>機能</b></a> · <a href="#speed"><b>最適化</b></a> · <a href="#new"><b>新機能</b></a> · <a href="#install"><b>インストール</b></a> · <a href="#remove"><b>削除</b></a> · <a href="#faq"><b>よくある質問</b></a></p>

<h2 id="look">スクリーンショット</h2>

<p align="center"><img src="../../docs/brand/desktop.png" alt="デスクトップ" width="100%"><br><sub><b>デスクトップ</b></sub></p>
<table>
<tr>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/settings.webp" alt="設定"><br><sub><b>設定</b></sub></td>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/task-manager.webp" alt="タスク マネージャー"><br><sub><b>タスク マネージャー</b></sub></td>
</tr>
</table>
<p align="center"><sub>実際の WinBlood の画面をサンプル データで表示し、1 枚の画像にまとめたものです。</sub></p>

<h2 id="features">機能</h2>

<table>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/topbar.png" width="40" alt=""><br><b>タスクバー</b><br>スタート メニュー、通知領域、クイック設定、通知、再生中の曲。</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/files.png" width="40" alt=""><br><b>エクスプローラー</b><br>タブ、詳細ウィンドウ、ZIP に標準対応。デスクトップの表示も担当します。</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/search.png" width="40" alt=""><br><b>検索</b><br><kbd>Alt</kbd>+<kbd>Space</kbd> を押すと、アプリやファイルを探せます。同じアプリが重複して出ることはありません。</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/settings.png" width="40" alt=""><br><b>設定</b><br>画面、サウンド、ネットワーク、アプリ、壁紙、テーマを 1 つのウィンドウで。</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tasks.png" width="40" alt=""><br><b>タスク マネージャー</b><br>プロセス、グラフ、スタートアップ アプリ、元に戻せる高速化スイッチ。</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tools.png" width="40" alt=""><br><b>ツール</b><br>ディスク マップ、フォト ビューアー、メモ帳、電卓、メディア プレーヤーなど。</td>
</tr>
</table>
<p align="center"><a href="../../docs/components.md"><b>すべてのコンポーネントと Windows への変更点を見る</b></a></p>

<h2 id="speed">最適化</h2>

インストーラーには **最適化** の項目があり、初回インストールでは最初から選択されています。最初の一覧の内容をすべて有効にします。各項目はタスク マネージャーの **速度** ページで個別に切り替えることもできます。

<p align="center"><img src="../../docs/brand/optimization.webp" alt="どの最適化にもスイッチと説明があります" width="85%"><br><sub><b>どの最適化にもスイッチと説明があります</b></sub></p>

<table>
<tr>
<td width="50%" valign="top"><b>インストール後に有効</b><ul><li><b>Windows のプロセスを削減:</b> サービスが 1 つずつではなくプロセスを共有します。停止するサービスはありません。</li><li><b>静かなバックグラウンド:</b> 最小化したプログラムは控えめに動き、閉じた Store アプリは閉じたまま、Chrome と Brave は完全に終了します。</li><li><b>メモリ不足のとき:</b> 空きメモリがほとんどなくなるとファイル キャッシュを解放し、カクつきを減らせることがあります。</li><li><b>アップデーターを削減:</b> 週 1 回の <code>winget</code> が Adobe、Dropbox、Zoom などのアップデーターに代わります。</li><li><b>ディスク処理と広告を削減:</b> NTFS は不要な書き込みを省き、約 170 の広告・追跡ドメインをブロックします。</li></ul></td>
<td width="50%" valign="top"><b>自分で選ぶまで無効</b><ul><li><b>ゲーム プロファイル:</b> 有効な間は Windows Update、印刷、テレメトリを止め、OneDrive や Teams などを終了します。</li><li><b>残ったプロセスを終了:</b> ウィンドウもゲームも開いていない Steam、Epic、Riot、Battle.net などのランチャーを終了します。</li><li><b>VBS とメモリ整合性をオフ:</b> FPS が上がることがありますが、Windows の保護は弱くなります。</li><li><b>Defender の除外:</b> ゲームは検査なしで読み込まれますが、Defender はそのフォルダーを確認しなくなります。</li></ul></td>
</tr>
</table>

<h3>FPS は上がりますか?</h3>

PC によります。FPS は主にグラフィック カードとプロセッサで決まります。バックグラウンドを減らす効果が大きいのはプロセッサやメモリに余裕がないときで、数値が大きく伸びるより、カクつきが減ったと感じるかもしれません。VBS をオフにすると、[Tom's Hardware のテスト](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090)では平均で約 5%、一部のゲームでは約 10% FPS が上がりました。WinBlood での FPS は測定していないため、数値はお約束しません。

> [!NOTE]
> すべてを反映するにはインストール後に再起動してください。メモリとバックグラウンドの制御には WinBlood のタスクバーが必要です。インストーラーで **最適化** を削除すると、以前の Windows の値に戻ります。

<h2 id="new">WinRust に WinBlood が加えたもの</h2>

- **独自のデザイン**：最初の起動から、主なウィンドウはすべて黒地に赤。
- **仮想デスクトップ**：作成、切り替え、管理がバーからできます。
- **すっきりした検索**：アプリの重複がなく、`cmd` は Windows がどの言語でも使えます。
- **使いやすい音楽プレーヤー**：曲名と時間を表示し、位置もずれません。
- **増えた高速化スイッチ**：ゲーム ランチャーやブラウザーが裏で動かし続けるものを終了できます。
- **修正**：ウィンドウのプレビュー、壁紙のクリック、スライダー、スクリーンショット。

<h2 id="install">インストール</h2>

> [!WARNING]
> WinBlood は Windows のデスクトップの一部を置き換えます。先にバックアップを取ってください。インストーラーには署名がないため、Windows が警告を表示することがあります。

1. [Releases](../../../../releases) から `WinBlood.exe` をダウンロードします。
2. ファイルを開きます。Windows の青い警告が出たら **詳細情報**、続いて **実行** を選びます。
3. 必要な項目を選び、**インストール** を押します。

ちょっと試したいだけなら、**インストールせずに 15 分間試す** を選んでください。

<details>
<summary><b>自分でビルドする</b></summary>
<br>

1. [Rust](https://rustup.rs) 1.95 以降と、**C++ によるデスクトップ開発** を選んだ [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) をインストールします。
2. PowerShell を開いて、次を実行します。

   ```powershell
   git clone https://github.com/devzekk/WinBlood.git
   cd WinBlood
   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
   ```

3. `target\release\WinBlood.exe` を開き、欲しいものを選んで **インストール** を押します。

</details>

<h2 id="remove">削除</h2>

インストーラーを開いて **WinBlood を削除** を選びます。変更した Windows の設定値は元に戻ります。元に戻せないのは、任意で選べる Windows 標準アプリの削除だけです。

> [!TIP]
> タスクバーが表示されないときは、<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Del</kbd> を押してタスク マネージャーを開き、**新しいタスクの実行** を選んで `explorer.exe` と入力してください。

<h2 id="faq">よくある質問</h2>

<details>
<summary><b>WinRust と WinBlood は一緒に使えますか？</b></summary>
<br>
いいえ、同じフォルダーを使うため併用できません。WinRust に WinBlood を上書きインストールしても、設定はそのまま残ります。
<br><br>
</details>
<details>
<summary><b>いつもの Windows のタスクバーを残せますか？</b></summary>
<br>
はい。設定やフォト ビューアーなど、ほかのものだけをインストールしてください。
<br><br>
</details>
<details>
<summary><b>更新するには？</b></summary>
<br>
新しい <code>WinBlood.exe</code> をダウンロードして開きます。
<br><br>
</details>
<details>
<summary><b>日本語で使えますか？</b></summary>
<br>
はい。15 の言語に対応し、お使いの Windows の言語で起動します。まだ翻訳されていない部分は英語で表示されます。
<br><br>
</details>

<h2 id="credits">クレジットとライセンス</h2>

WinBlood は、Lemxy (HuhDept) さんと [貢献者の皆さん](https://github.com/HuhDept/WinRust/graphs/contributors) による [WinRust](https://github.com/HuhDept/WinRust) の改変版で、大部分はその方々が書いたものです。独立したプロジェクトであり、WinRust の公認ではありません。WinBlood の不具合はこちらにお知らせください。

ライセンス：[MIT](../../LICENSE-MIT) または [Apache-2.0](../../LICENSE-APACHE) のどちらかを選べます。Windows は Microsoft の商標です。
