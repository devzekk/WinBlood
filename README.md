<!-- Made by docs/readme/build.py. Change the words in docs/readme/text/en.json, not here. -->
<p align="center"><img src="docs/brand/hero.png" alt="WinBlood" width="100%"></p>

<p align="center">
  <a href="README.md"><img src="docs/brand/lang/en-on.svg" alt="English" height="32"></a> <a href="docs/readme/README.es.md"><img src="docs/brand/lang/es.svg" alt="Español" height="32"></a> <a href="docs/readme/README.pt.md"><img src="docs/brand/lang/pt.svg" alt="Português" height="32"></a> <a href="docs/readme/README.fr.md"><img src="docs/brand/lang/fr.svg" alt="Français" height="32"></a> <a href="docs/readme/README.de.md"><img src="docs/brand/lang/de.svg" alt="Deutsch" height="32"></a><br>
  <a href="docs/readme/README.pl.md"><img src="docs/brand/lang/pl.svg" alt="Polski" height="32"></a> <a href="docs/readme/README.cs.md"><img src="docs/brand/lang/cs.svg" alt="Čeština" height="32"></a> <a href="docs/readme/README.tr.md"><img src="docs/brand/lang/tr.svg" alt="Türkçe" height="32"></a> <a href="docs/readme/README.ru.md"><img src="docs/brand/lang/ru.svg" alt="Русский" height="32"></a> <a href="docs/readme/README.uk.md"><img src="docs/brand/lang/uk.svg" alt="Українська" height="32"></a><br>
  <a href="docs/readme/README.ar.md"><img src="docs/brand/lang/ar.svg" alt="العربية" height="32"></a> <a href="docs/readme/README.ja.md"><img src="docs/brand/lang/ja.svg" alt="日本語" height="32"></a> <a href="docs/readme/README.ko.md"><img src="docs/brand/lang/ko.svg" alt="한국어" height="32"></a> <a href="docs/readme/README.zh.md"><img src="docs/brand/lang/zh.svg" alt="简体中文" height="32"></a> <a href="docs/readme/README.zh-TW.md"><img src="docs/brand/lang/zh-TW.svg" alt="繁體中文" height="32"></a>
</p>

<p align="center"><b>Same Windows. New blood.</b><br>The taskbar, File Explorer, search, Settings and Task Manager rebuilt in Rust: native, light and reversible. No .NET, no Electron. Built-in optimization cuts background processes, and you can undo it.</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-E2382D?style=flat-square&labelColor=0D0D10" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-E2382D?style=flat-square&labelColor=0D0D10&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-E2382D?style=flat-square&labelColor=0D0D10" alt="No .NET, no Electron">
  <img src="https://img.shields.io/badge/languages-15-E2382D?style=flat-square&labelColor=0D0D10" alt="15">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-E2382D?style=flat-square&labelColor=0D0D10" alt="MIT | Apache-2.0">
</p>
<p align="center"><a href="#look"><b>Screenshots</b></a> · <a href="#features"><b>Features</b></a> · <a href="#speed"><b>Optimization</b></a> · <a href="#new"><b>What's new</b></a> · <a href="#install"><b>Install</b></a> · <a href="#remove"><b>Remove</b></a> · <a href="#faq"><b>FAQ</b></a></p>

<h2 id="look">Screenshots</h2>

<p align="center"><img src="docs/brand/desktop.png" alt="The desktop" width="100%"><br><sub><b>The desktop</b></sub></p>
<table>
<tr>
<td width="50%" align="center" valign="top"><img src="docs/brand/settings.webp" alt="Settings"><br><sub><b>Settings</b></sub></td>
<td width="50%" align="center" valign="top"><img src="docs/brand/task-manager.webp" alt="Task Manager"><br><sub><b>Task Manager</b></sub></td>
</tr>
</table>
<p align="center"><sub>Real WinBlood windows with sample data, arranged into one picture.</sub></p>

<h2 id="features">Features</h2>

<table>
<tr>
<td width="33%" valign="top"><img src="docs/brand/icons/topbar.png" width="40" alt=""><br><b>Taskbar</b><br>Start menu, tray, quick settings, notifications and what is playing now.</td>
<td width="33%" valign="top"><img src="docs/brand/icons/files.png" width="40" alt=""><br><b>Files</b><br>Tabs, a details pane and built-in ZIP support. It also draws the desktop.</td>
<td width="33%" valign="top"><img src="docs/brand/icons/search.png" width="40" alt=""><br><b>Search</b><br>Press <kbd>Alt</kbd>+<kbd>Space</kbd> to find programs and files. Each program appears once.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/brand/icons/settings.png" width="40" alt=""><br><b>Settings</b><br>Display, sound, network, apps, wallpapers and themes in one window.</td>
<td width="33%" valign="top"><img src="docs/brand/icons/tasks.png" width="40" alt=""><br><b>Task Manager</b><br>Processes, graphs, startup programs and speed switches you can undo.</td>
<td width="33%" valign="top"><img src="docs/brand/icons/tools.png" width="40" alt=""><br><b>Tools</b><br>Disk map, photo viewer, Notepad, Calculator, media player and more.</td>
</tr>
</table>
<p align="center"><a href="docs/components.md"><b>See every component and what it changes in Windows</b></a></p>

<h2 id="speed">Optimization</h2>

The installer has an **Optimization** option, already selected on a first install. It turns on everything in the first list below. Each item also has its own switch in Task Manager, on the **Speed** page.

<p align="center"><img src="docs/brand/optimization.webp" alt="Every optimization has a switch and says what it does" width="85%"><br><sub><b>Every optimization has a switch and says what it does</b></sub></p>

<table>
<tr>
<td width="50%" valign="top"><b>On after installing</b><ul><li><b>Fewer Windows processes:</b> services share processes instead of using one each. No service is turned off.</li><li><b>A quieter background:</b> minimized programs step back, closed Store apps stay closed, and Chrome and Brave really quit.</li><li><b>Memory when it runs short:</b> the file cache is cleared when almost no memory is free, which can reduce stutter.</li><li><b>Fewer updaters:</b> one weekly <code>winget</code> run replaces the updaters of Adobe, Dropbox, Zoom and others.</li><li><b>Less disk work, fewer ads:</b> NTFS skips writes nobody needs, and about 170 ad and tracker domains are blocked.</li></ul></td>
<td width="50%" valign="top"><b>Off until you choose them</b><ul><li><b>Game profile:</b> while it is on, Windows Update, printing and telemetry stop, and OneDrive, Teams and similar programs are closed.</li><li><b>Close leftovers:</b> closes Steam, Epic, Riot, Battle.net and other launchers that have no window and no game open.</li><li><b>Turn off VBS and memory integrity:</b> can raise FPS, but lowers the protection of Windows.</li><li><b>Defender exclusions:</b> games load without a scan, but Defender no longer checks those folders.</li></ul></td>
</tr>
</table>

<h3>Will I get more FPS?</h3>

It depends on your PC. FPS come mostly from your graphics card and processor. Closing what runs in the background helps most when the processor or the memory is full, and then you may notice fewer stutters rather than a much higher number. Turning off VBS gave about 5% more FPS on average in [a Tom's Hardware test](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090), and around 10% in some games. We have not measured FPS with WinBlood, so we do not promise a number.

> [!NOTE]
> Restart after installing so that everything takes effect. Memory and background control need the WinBlood taskbar. Removing **Optimization** in the installer restores the previous Windows values.

<h2 id="new">What WinBlood adds to WinRust</h2>

- **Its own look:** red on black in every main window, from the first start.
- **Virtual desktops:** create, switch and manage them from the bar.
- **A cleaner search:** no repeated programs, and `cmd` works in any Windows language.
- **A better music player:** shows the title and the time, and stays in place.
- **More speed switches:** close what game launchers and browsers leave running.
- **Fixes:** window previews, clicks on the wallpaper, sliders and screenshots.

<h2 id="install">Install</h2>

> [!WARNING]
> WinBlood replaces parts of the Windows desktop. Make a backup first. The installer is not signed, so Windows may show a warning.

1. Download `WinBlood.exe` from [Releases](../../releases).
2. Open it. If Windows shows a blue warning, choose **More info** and then **Run anyway**.
3. Choose the parts you want and press **Install**.

Just curious? Choose **Try for 15 minutes without installing**.

<details>
<summary><b>Build it yourself</b></summary>
<br>

1. Install [Rust](https://rustup.rs) 1.95 or later and the [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) with **Desktop development with C++**.
2. Open PowerShell and run:

   ```powershell
   git clone https://github.com/devzekk/WinBlood.git
   cd WinBlood
   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
   ```

3. Open `target\release\WinBlood.exe`, choose the parts you want and press **Install**.

</details>

<h2 id="remove">Remove</h2>

Open the installer and choose **Remove WinBlood**. It puts back the Windows values it changed. The only thing it cannot undo is the optional removal of Windows' own apps.

> [!TIP]
> No taskbar on screen? Press <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Del</kbd>, open Task Manager, choose **Run new task** and type `explorer.exe`.

<h2 id="faq">FAQ</h2>

<details>
<summary><b>Can I use WinRust and WinBlood together?</b></summary>
<br>
No, they use the same folders. Installing WinBlood over WinRust keeps your settings.
<br><br>
</details>
<details>
<summary><b>Can I keep the normal Windows taskbar?</b></summary>
<br>
Yes. Install only the other parts, such as Settings or the photo viewer.
<br><br>
</details>
<details>
<summary><b>How do I update?</b></summary>
<br>
Download the new <code>WinBlood.exe</code> and open it.
<br><br>
</details>
<details>
<summary><b>Is the program in my language?</b></summary>
<br>
It speaks 15 languages and starts in the language of your Windows. Texts that are not translated yet appear in English.
<br><br>
</details>

<h2 id="credits">Credits and license</h2>

WinBlood is a modified version of [WinRust](https://github.com/HuhDept/WinRust) by Lemxy (HuhDept) and [its contributors](https://github.com/HuhDept/WinRust/graphs/contributors), who wrote most of it. It is an independent project, not endorsed by WinRust. Please report WinBlood's problems here.

License: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice. Windows is a trademark of Microsoft.
