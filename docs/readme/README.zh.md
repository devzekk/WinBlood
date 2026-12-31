<!-- Made by docs/readme/build.py. Change the words in docs/readme/text/zh.json, not here. -->
<p align="center"><img src="../../docs/brand/hero.png" alt="WinBlood" width="100%"></p>

<p align="center">
  <a href="../../README.md"><img src="../../docs/brand/lang/en.svg" alt="English" height="32"></a> <a href="README.es.md"><img src="../../docs/brand/lang/es.svg" alt="Español" height="32"></a> <a href="README.pt.md"><img src="../../docs/brand/lang/pt.svg" alt="Português" height="32"></a> <a href="README.fr.md"><img src="../../docs/brand/lang/fr.svg" alt="Français" height="32"></a> <a href="README.de.md"><img src="../../docs/brand/lang/de.svg" alt="Deutsch" height="32"></a><br>
  <a href="README.pl.md"><img src="../../docs/brand/lang/pl.svg" alt="Polski" height="32"></a> <a href="README.cs.md"><img src="../../docs/brand/lang/cs.svg" alt="Čeština" height="32"></a> <a href="README.tr.md"><img src="../../docs/brand/lang/tr.svg" alt="Türkçe" height="32"></a> <a href="README.ru.md"><img src="../../docs/brand/lang/ru.svg" alt="Русский" height="32"></a> <a href="README.uk.md"><img src="../../docs/brand/lang/uk.svg" alt="Українська" height="32"></a><br>
  <a href="README.ar.md"><img src="../../docs/brand/lang/ar.svg" alt="العربية" height="32"></a> <a href="README.ja.md"><img src="../../docs/brand/lang/ja.svg" alt="日本語" height="32"></a> <a href="README.ko.md"><img src="../../docs/brand/lang/ko.svg" alt="한국어" height="32"></a> <a href="README.zh.md"><img src="../../docs/brand/lang/zh-on.svg" alt="简体中文" height="32"></a> <a href="README.zh-TW.md"><img src="../../docs/brand/lang/zh-TW.svg" alt="繁體中文" height="32"></a>
</p>

<p align="center"><b>还是那个 Windows，换上新鲜血液。</b><br>用 Rust 重写的任务栏、文件资源管理器、搜索、设置和任务管理器：原生、轻巧、可还原。不用 .NET，不用 Electron。内置系统优化：减少后台进程，并可随时还原。</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-E2382D?style=flat-square&labelColor=0D0D10" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-E2382D?style=flat-square&labelColor=0D0D10&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-E2382D?style=flat-square&labelColor=0D0D10" alt="No .NET, no Electron">
  <img src="https://img.shields.io/badge/languages-15-E2382D?style=flat-square&labelColor=0D0D10" alt="15">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-E2382D?style=flat-square&labelColor=0D0D10" alt="MIT | Apache-2.0">
</p>
<p align="center"><a href="#look"><b>截图</b></a> · <a href="#features"><b>功能</b></a> · <a href="#speed"><b>系统优化</b></a> · <a href="#new"><b>新增内容</b></a> · <a href="#install"><b>安装</b></a> · <a href="#remove"><b>移除</b></a> · <a href="#faq"><b>常见问题</b></a></p>

<h2 id="look">截图</h2>

<p align="center"><img src="../../docs/brand/desktop.png" alt="桌面" width="100%"><br><sub><b>桌面</b></sub></p>
<table>
<tr>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/settings.webp" alt="设置"><br><sub><b>设置</b></sub></td>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/task-manager.webp" alt="任务管理器"><br><sub><b>任务管理器</b></sub></td>
</tr>
</table>
<p align="center"><sub>真实的 WinBlood 窗口，使用示例数据，拼成一张图。</sub></p>

<h2 id="features">功能</h2>

<table>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/topbar.png" width="40" alt=""><br><b>任务栏</b><br>开始菜单、托盘、快速设置、通知和正在播放的内容。</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/files.png" width="40" alt=""><br><b>文件资源管理器</b><br>标签页、详细信息窗格，自带 ZIP 支持。桌面也由它显示。</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/search.png" width="40" alt=""><br><b>搜索</b><br>按 <kbd>Alt</kbd>+<kbd>Space</kbd> 查找程序和文件，每个程序只出现一次。</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/settings.png" width="40" alt=""><br><b>设置</b><br>显示、声音、网络、应用、壁纸和主题，都在一个窗口里。</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tasks.png" width="40" alt=""><br><b>任务管理器</b><br>进程、图表、启动项，还有可以撤销的加速开关。</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tools.png" width="40" alt=""><br><b>工具</b><br>磁盘地图、图片查看器、记事本、计算器、媒体播放器等。</td>
</tr>
</table>
<p align="center"><a href="../../docs/components.md"><b>查看所有组件以及它们对 Windows 的改动</b></a></p>

<h2 id="speed">系统优化</h2>

安装程序中有 **系统优化** 选项，首次安装时已默认选中。它会启用第一个列表中的全部内容。每一项在任务管理器的 **速度** 页面中也有单独的开关。

<p align="center"><img src="../../docs/brand/optimization.webp" alt="每项优化都有开关和说明" width="85%"><br><sub><b>每项优化都有开关和说明</b></sub></p>

<table>
<tr>
<td width="50%" valign="top"><b>安装后启用</b><ul><li><b>更少的 Windows 进程：</b> 服务共用进程，而不是各占一个。不会关闭任何服务。</li><li><b>更安静的后台：</b> 最小化的程序会让出资源，已关闭的商店应用保持关闭，Chrome 和 Brave 会真正退出。</li><li><b>内存不足时：</b> 几乎没有可用内存时清理文件缓存，可能减少卡顿。</li><li><b>更少的更新程序：</b> 每周运行一次的 <code>winget</code> 取代 Adobe、Dropbox、Zoom 等的更新程序。</li><li><b>更少的磁盘操作和广告：</b> NTFS 省去不必要的写入，并拦截约 170 个广告和跟踪域名。</li></ul></td>
<td width="50%" valign="top"><b>默认关闭，由您选择</b><ul><li><b>游戏配置：</b> 启用期间会停止 Windows 更新、打印和遥测，并关闭 OneDrive、Teams 等程序。</li><li><b>关闭残留进程：</b> 关闭没有窗口、也没有运行游戏的 Steam、Epic、Riot、Battle.net 等启动器。</li><li><b>关闭 VBS 和内存完整性：</b> 可能提高 FPS，但会降低 Windows 的保护。</li><li><b>Defender 排除项：</b> 游戏加载时不再扫描，但 Defender 也不再检查这些文件夹。</li></ul></td>
</tr>
</table>

<h3>FPS 会提高吗？</h3>

取决于您的电脑。FPS 主要由显卡和处理器决定。当处理器或内存占满时，关闭后台程序的帮助最大，您更可能感觉到卡顿减少，而不是数字大幅上升。在[Tom's Hardware 的测试](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090)中，关闭 VBS 平均提高约 5% 的 FPS，部分游戏约 10%。我们没有测量过使用 WinBlood 时的 FPS，因此不承诺具体数字。

> [!NOTE]
> 安装后请重启，使全部设置生效。内存和后台控制需要 WinBlood 任务栏。在安装程序中移除 **系统优化** 会恢复之前的 Windows 设置。

<h2 id="new">WinBlood 在 WinRust 基础上增加了什么</h2>

- **自己的外观**：从第一次启动起，所有主要窗口都是黑底红色。
- **虚拟桌面**：直接在任务栏上新建、切换和管理。
- **更清爽的搜索**：程序不再重复，`cmd` 在任何语言的 Windows 里都能用。
- **更好的音乐播放器**：显示标题和时间，位置也不会乱跑。
- **更多加速开关**：关掉游戏启动器和浏览器留在后台运行的东西。
- **修复**：窗口预览、壁纸点击、滑块和截图。

<h2 id="install">安装</h2>

> [!WARNING]
> WinBlood 会替换 Windows 桌面的部分功能，请先做好备份。安装程序没有签名，Windows 可能会显示警告。

1. 从 [Releases](../../../../releases) 下载 `WinBlood.exe`。
2. 打开它。如果 Windows 显示蓝色警告，请选择 **更多信息**，然后选择 **仍要运行**。
3. 选择需要的部分，然后点击 **安装**。

只是好奇？选择 **免安装试用 15 分钟**。

<details>
<summary><b>自行构建</b></summary>
<br>

1. 安装 [Rust](https://rustup.rs) 1.95 或更高版本，以及 [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/)，并勾选 **使用 C++ 的桌面开发**。
2. 打开 PowerShell 并运行：

   ```powershell
   git clone https://github.com/devzekk/WinBlood.git
   cd WinBlood
   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
   ```

3. 打开 `target\release\WinBlood.exe`，选择想要的部分，然后点击 **安装**。

</details>

<h2 id="remove">移除</h2>

打开安装程序，选择 **移除 WinBlood**。它会恢复改动过的 Windows 设置。唯一无法撤销的，是你自己选择卸载的 Windows 自带应用。

> [!TIP]
> 屏幕上没有任务栏？按 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Del</kbd>，打开任务管理器，选择 **运行新任务**，然后输入 `explorer.exe`。

<h2 id="faq">常见问题</h2>

<details>
<summary><b>WinRust 和 WinBlood 可以一起用吗？</b></summary>
<br>
不可以，它们使用相同的文件夹。在 WinRust 上直接安装 WinBlood 会保留你的设置。
<br><br>
</details>
<details>
<summary><b>可以保留 Windows 原来的任务栏吗？</b></summary>
<br>
可以。只安装其他部分就行，比如设置或图片查看器。
<br><br>
</details>
<details>
<summary><b>怎么更新？</b></summary>
<br>
下载新的 <code>WinBlood.exe</code> 并打开。
<br><br>
</details>
<details>
<summary><b>程序有中文吗？</b></summary>
<br>
有。它支持 15 种语言，启动时会使用你的 Windows 语言。还没翻译的文字会显示为英文。
<br><br>
</details>

<h2 id="credits">致谢与许可</h2>

WinBlood 是 [WinRust](https://github.com/HuhDept/WinRust) 的修改版。原项目由 Lemxy (HuhDept) 和[各位贡献者](https://github.com/HuhDept/WinRust/graphs/contributors)开发，大部分代码都出自他们之手。本项目是独立项目，未获得 WinRust 官方认可。WinBlood 的问题请在这里反馈。

许可证：[MIT](../../LICENSE-MIT) 或 [Apache-2.0](../../LICENSE-APACHE)，任你选择。Windows 是 Microsoft 的商标。
