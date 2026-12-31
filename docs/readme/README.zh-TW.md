<!-- Made by docs/readme/build.py. Change the words in docs/readme/text/zh-TW.json, not here. -->
<p align="center"><img src="../../docs/brand/hero.png" alt="WinBlood" width="100%"></p>

<p align="center">
  <a href="../../README.md"><img src="../../docs/brand/lang/en.svg" alt="English" height="32"></a> <a href="README.es.md"><img src="../../docs/brand/lang/es.svg" alt="Español" height="32"></a> <a href="README.pt.md"><img src="../../docs/brand/lang/pt.svg" alt="Português" height="32"></a> <a href="README.fr.md"><img src="../../docs/brand/lang/fr.svg" alt="Français" height="32"></a> <a href="README.de.md"><img src="../../docs/brand/lang/de.svg" alt="Deutsch" height="32"></a><br>
  <a href="README.pl.md"><img src="../../docs/brand/lang/pl.svg" alt="Polski" height="32"></a> <a href="README.cs.md"><img src="../../docs/brand/lang/cs.svg" alt="Čeština" height="32"></a> <a href="README.tr.md"><img src="../../docs/brand/lang/tr.svg" alt="Türkçe" height="32"></a> <a href="README.ru.md"><img src="../../docs/brand/lang/ru.svg" alt="Русский" height="32"></a> <a href="README.uk.md"><img src="../../docs/brand/lang/uk.svg" alt="Українська" height="32"></a><br>
  <a href="README.ar.md"><img src="../../docs/brand/lang/ar.svg" alt="العربية" height="32"></a> <a href="README.ja.md"><img src="../../docs/brand/lang/ja.svg" alt="日本語" height="32"></a> <a href="README.ko.md"><img src="../../docs/brand/lang/ko.svg" alt="한국어" height="32"></a> <a href="README.zh.md"><img src="../../docs/brand/lang/zh.svg" alt="简体中文" height="32"></a> <a href="README.zh-TW.md"><img src="../../docs/brand/lang/zh-TW-on.svg" alt="繁體中文" height="32"></a>
</p>

<p align="center"><b>同樣的 Windows，注入新血。</b><br>以 Rust 重寫的工作列、檔案總管、搜尋、設定和工作管理員：原生、輕巧、可還原。不用 .NET，不用 Electron。內建系統最佳化：減少背景處理程序，並可隨時還原。</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-E2382D?style=flat-square&labelColor=0D0D10" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-E2382D?style=flat-square&labelColor=0D0D10&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-E2382D?style=flat-square&labelColor=0D0D10" alt="No .NET, no Electron">
  <img src="https://img.shields.io/badge/languages-15-E2382D?style=flat-square&labelColor=0D0D10" alt="15">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-E2382D?style=flat-square&labelColor=0D0D10" alt="MIT | Apache-2.0">
</p>
<p align="center"><a href="#look"><b>螢幕截圖</b></a> · <a href="#features"><b>功能</b></a> · <a href="#speed"><b>系統最佳化</b></a> · <a href="#new"><b>新增內容</b></a> · <a href="#install"><b>安裝</b></a> · <a href="#remove"><b>移除</b></a> · <a href="#faq"><b>常見問題</b></a></p>

<h2 id="look">螢幕截圖</h2>

<p align="center"><img src="../../docs/brand/desktop.png" alt="桌面" width="100%"><br><sub><b>桌面</b></sub></p>
<table>
<tr>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/settings.webp" alt="設定"><br><sub><b>設定</b></sub></td>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/task-manager.webp" alt="工作管理員"><br><sub><b>工作管理員</b></sub></td>
</tr>
</table>
<p align="center"><sub>真實的 WinBlood 視窗，使用範例資料，拼成一張圖。</sub></p>

<h2 id="features">功能</h2>

<table>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/topbar.png" width="40" alt=""><br><b>工作列</b><br>開始功能表、系統匣、快速設定、通知和正在播放的內容。</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/files.png" width="40" alt=""><br><b>檔案總管</b><br>分頁、詳細資料窗格，內建 ZIP 支援。桌面也由它顯示。</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/search.png" width="40" alt=""><br><b>搜尋</b><br>按 <kbd>Alt</kbd>+<kbd>Space</kbd> 尋找程式和檔案，每個程式只會出現一次。</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/settings.png" width="40" alt=""><br><b>設定</b><br>顯示器、音效、網路、應用程式、桌布和佈景主題，都在同一個視窗裡。</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tasks.png" width="40" alt=""><br><b>工作管理員</b><br>處理程序、圖表、開機啟動程式，還有可以復原的加速開關。</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tools.png" width="40" alt=""><br><b>工具</b><br>磁碟地圖、相片檢視器、記事本、小算盤、媒體播放器等。</td>
</tr>
</table>
<p align="center"><a href="../../docs/components.md"><b>查看所有元件，以及它們對 Windows 的變更</b></a></p>

<h2 id="speed">系統最佳化</h2>

安裝程式中有 **系統最佳化** 選項，首次安裝時已預先選取。它會開啟第一個清單中的所有項目。每一項在工作管理員的 **速度** 頁面中也有各自的開關。

<p align="center"><img src="../../docs/brand/optimization.webp" alt="每項最佳化都有開關和說明" width="85%"><br><sub><b>每項最佳化都有開關和說明</b></sub></p>

<table>
<tr>
<td width="50%" valign="top"><b>安裝後開啟</b><ul><li><b>更少的 Windows 處理程序：</b> 服務共用處理程序，而不是各佔一個。不會關閉任何服務。</li><li><b>更安靜的背景：</b> 最小化的程式會讓出資源，已關閉的市集應用程式保持關閉，Chrome 和 Brave 會真正結束。</li><li><b>記憶體不足時：</b> 幾乎沒有可用記憶體時清理檔案快取，可能減少卡頓。</li><li><b>更少的更新程式：</b> 每週執行一次的 <code>winget</code> 取代 Adobe、Dropbox、Zoom 等的更新程式。</li><li><b>更少的磁碟作業和廣告：</b> NTFS 省去不必要的寫入，並封鎖約 170 個廣告和追蹤網域。</li></ul></td>
<td width="50%" valign="top"><b>預設關閉，由您選擇</b><ul><li><b>遊戲設定檔：</b> 開啟期間會停止 Windows Update、列印和遙測，並關閉 OneDrive、Teams 等程式。</li><li><b>關閉殘留處理程序：</b> 關閉沒有視窗、也沒有執行遊戲的 Steam、Epic、Riot、Battle.net 等啟動器。</li><li><b>關閉 VBS 和記憶體完整性：</b> 可能提高 FPS，但會降低 Windows 的保護。</li><li><b>Defender 排除項目：</b> 遊戲載入時不再掃描，但 Defender 也不再檢查這些資料夾。</li></ul></td>
</tr>
</table>

<h3>FPS 會提高嗎？</h3>

取決於您的電腦。FPS 主要由顯示卡和處理器決定。當處理器或記憶體滿載時，關閉背景程式的幫助最大，您較可能感覺到卡頓減少，而不是數字大幅上升。在[Tom's Hardware 的測試](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090)中，關閉 VBS 平均提高約 5% 的 FPS，部分遊戲約 10%。我們沒有測量過使用 WinBlood 時的 FPS，因此不承諾具體數字。

> [!NOTE]
> 安裝後請重新啟動，讓所有設定生效。記憶體和背景控制需要 WinBlood 工作列。在安裝程式中移除 **系統最佳化** 會還原先前的 Windows 設定。

<h2 id="new">WinBlood 為 WinRust 增加了什麼</h2>

- **自己的外觀**：從第一次啟動開始，所有主要視窗都是黑底紅色。
- **虛擬桌面**：直接在工作列上新增、切換和管理。
- **更清爽的搜尋**：程式不再重複，`cmd` 在任何語言的 Windows 都能用。
- **更好的音樂播放器**：顯示標題和時間，位置也不會亂跑。
- **更多加速開關**：關掉遊戲啟動器和瀏覽器留在背景執行的東西。
- **修正**：視窗預覽、桌布點擊、滑桿和螢幕截圖。

<h2 id="install">安裝</h2>

> [!WARNING]
> WinBlood 會取代 Windows 桌面的部分功能，請先做好備份。安裝程式沒有簽章，Windows 可能會顯示警告。

1. 從 [Releases](../../../../releases) 下載 `WinBlood.exe`。
2. 開啟它。如果 Windows 顯示藍色警告，請選擇 **其他資訊**，然後選擇 **仍要執行**。
3. 選擇需要的部分，然後按 **安裝**。

只是好奇？選擇 **免安裝試用 15 分鐘**。

<details>
<summary><b>自行建置</b></summary>
<br>

1. 安裝 [Rust](https://rustup.rs) 1.95 或更新版本，以及 [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/)，並勾選 **使用 C++ 的桌面開發**。
2. 開啟 PowerShell 並執行：

   ```powershell
   git clone https://github.com/devzekk/WinBlood.git
   cd WinBlood
   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
   ```

3. 開啟 `target\release\WinBlood.exe`，選擇想要的部分，然後按 **安裝**。

</details>

<h2 id="remove">移除</h2>

開啟安裝程式，選擇 **移除 WinBlood**。它會還原變更過的 Windows 設定。唯一無法復原的，是你自己選擇移除的 Windows 內建應用程式。

> [!TIP]
> 螢幕上沒有工作列？按 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Del</kbd>，開啟工作管理員，選擇 **執行新工作**，然後輸入 `explorer.exe`。

<h2 id="faq">常見問題</h2>

<details>
<summary><b>WinRust 和 WinBlood 可以一起用嗎？</b></summary>
<br>
不行，它們使用相同的資料夾。直接在 WinRust 上安裝 WinBlood 會保留你的設定。
<br><br>
</details>
<details>
<summary><b>可以保留 Windows 原本的工作列嗎？</b></summary>
<br>
可以。只安裝其他部分就好，例如設定或相片檢視器。
<br><br>
</details>
<details>
<summary><b>要怎麼更新？</b></summary>
<br>
下載新的 <code>WinBlood.exe</code> 並開啟。
<br><br>
</details>
<details>
<summary><b>程式有中文嗎？</b></summary>
<br>
有。它支援 15 種語言，啟動時會使用你的 Windows 語言。還沒翻譯的文字會顯示為英文。
<br><br>
</details>

<h2 id="credits">致謝與授權</h2>

WinBlood 是 [WinRust](https://github.com/HuhDept/WinRust) 的修改版。原專案由 Lemxy (HuhDept) 和[各位貢獻者](https://github.com/HuhDept/WinRust/graphs/contributors)開發，大部分程式碼都出自他們之手。本專案是獨立專案，未獲 WinRust 官方認可。WinBlood 的問題請在這裡回報。

授權條款：[MIT](../../LICENSE-MIT) 或 [Apache-2.0](../../LICENSE-APACHE)，由你選擇。Windows 是 Microsoft 的商標。
