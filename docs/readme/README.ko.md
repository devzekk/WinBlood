<!-- Made by docs/readme/build.py. Change the words in docs/readme/text/ko.json, not here. -->
<p align="center"><img src="../../docs/brand/hero.png" alt="WinBlood" width="100%"></p>

<p align="center">
  <a href="../../README.md"><img src="../../docs/brand/lang/en.svg" alt="English" height="32"></a> <a href="README.es.md"><img src="../../docs/brand/lang/es.svg" alt="Español" height="32"></a> <a href="README.pt.md"><img src="../../docs/brand/lang/pt.svg" alt="Português" height="32"></a> <a href="README.fr.md"><img src="../../docs/brand/lang/fr.svg" alt="Français" height="32"></a> <a href="README.de.md"><img src="../../docs/brand/lang/de.svg" alt="Deutsch" height="32"></a><br>
  <a href="README.pl.md"><img src="../../docs/brand/lang/pl.svg" alt="Polski" height="32"></a> <a href="README.cs.md"><img src="../../docs/brand/lang/cs.svg" alt="Čeština" height="32"></a> <a href="README.tr.md"><img src="../../docs/brand/lang/tr.svg" alt="Türkçe" height="32"></a> <a href="README.ru.md"><img src="../../docs/brand/lang/ru.svg" alt="Русский" height="32"></a> <a href="README.uk.md"><img src="../../docs/brand/lang/uk.svg" alt="Українська" height="32"></a><br>
  <a href="README.ar.md"><img src="../../docs/brand/lang/ar.svg" alt="العربية" height="32"></a> <a href="README.ja.md"><img src="../../docs/brand/lang/ja.svg" alt="日本語" height="32"></a> <a href="README.ko.md"><img src="../../docs/brand/lang/ko-on.svg" alt="한국어" height="32"></a> <a href="README.zh.md"><img src="../../docs/brand/lang/zh.svg" alt="简体中文" height="32"></a> <a href="README.zh-TW.md"><img src="../../docs/brand/lang/zh-TW.svg" alt="繁體中文" height="32"></a>
</p>

<p align="center"><b>같은 Windows, 새로운 피.</b><br>작업 표시줄, 파일 탐색기, 검색, 설정, 작업 관리자를 Rust로 다시 만들었습니다. 네이티브로 가볍게 동작하고 언제든 되돌릴 수 있습니다. .NET도 Electron도 없습니다. 최적화 기능이 내장되어 백그라운드 프로세스를 줄이며, 되돌릴 수도 있습니다.</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-E2382D?style=flat-square&labelColor=0D0D10" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-E2382D?style=flat-square&labelColor=0D0D10&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-E2382D?style=flat-square&labelColor=0D0D10" alt="No .NET, no Electron">
  <img src="https://img.shields.io/badge/languages-15-E2382D?style=flat-square&labelColor=0D0D10" alt="15">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-E2382D?style=flat-square&labelColor=0D0D10" alt="MIT | Apache-2.0">
</p>
<p align="center"><a href="#look"><b>스크린샷</b></a> · <a href="#features"><b>기능</b></a> · <a href="#speed"><b>최적화</b></a> · <a href="#new"><b>새로운 점</b></a> · <a href="#install"><b>설치</b></a> · <a href="#remove"><b>제거</b></a> · <a href="#faq"><b>자주 묻는 질문</b></a></p>

<h2 id="look">스크린샷</h2>

<p align="center"><img src="../../docs/brand/desktop.png" alt="바탕 화면" width="100%"><br><sub><b>바탕 화면</b></sub></p>
<table>
<tr>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/settings.webp" alt="설정"><br><sub><b>설정</b></sub></td>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/task-manager.webp" alt="작업 관리자"><br><sub><b>작업 관리자</b></sub></td>
</tr>
</table>
<p align="center"><sub>실제 WinBlood 창에 예시 데이터를 넣어 한 장의 그림으로 모았습니다.</sub></p>

<h2 id="features">기능</h2>

<table>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/topbar.png" width="40" alt=""><br><b>작업 표시줄</b><br>시작 메뉴, 트레이, 빠른 설정, 알림, 지금 재생 중인 음악.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/files.png" width="40" alt=""><br><b>파일 탐색기</b><br>탭, 세부 정보 창, 기본 ZIP 지원. 바탕 화면도 표시합니다.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/search.png" width="40" alt=""><br><b>검색</b><br><kbd>Alt</kbd>+<kbd>Space</kbd>를 눌러 프로그램과 파일을 찾으세요. 같은 프로그램은 한 번만 나옵니다.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/settings.png" width="40" alt=""><br><b>설정</b><br>디스플레이, 소리, 네트워크, 앱, 배경 화면, 테마를 한 창에서.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tasks.png" width="40" alt=""><br><b>작업 관리자</b><br>프로세스, 그래프, 시작 프로그램, 되돌릴 수 있는 속도 향상 스위치.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tools.png" width="40" alt=""><br><b>도구</b><br>디스크 맵, 사진 뷰어, 메모장, 계산기, 미디어 플레이어 등.</td>
</tr>
</table>
<p align="center"><a href="../../docs/components.md"><b>모든 구성 요소와 Windows에서 바뀌는 점 보기</b></a></p>

<h2 id="speed">최적화</h2>

설치 프로그램에는 **최적화** 항목이 있으며, 처음 설치할 때 이미 선택되어 있습니다. 첫 번째 목록의 항목을 모두 켭니다. 각 항목은 작업 관리자의 **Speed** 페이지에서 따로 켜고 끌 수도 있습니다.

<p align="center"><img src="../../docs/brand/optimization.webp" alt="모든 최적화에는 스위치와 설명이 있습니다" width="85%"><br><sub><b>모든 최적화에는 스위치와 설명이 있습니다</b></sub></p>

<table>
<tr>
<td width="50%" valign="top"><b>설치 후 켜짐</b><ul><li><b>Windows 프로세스 감소:</b> 서비스가 하나씩 쓰는 대신 프로세스를 함께 씁니다. 꺼지는 서비스는 없습니다.</li><li><b>더 조용한 백그라운드:</b> 최소화한 프로그램은 물러나고, 닫은 Store 앱은 닫힌 채로 있으며, Chrome과 Brave는 정말로 종료됩니다.</li><li><b>메모리가 부족할 때:</b> 여유 메모리가 거의 없으면 파일 캐시를 비워 끊김을 줄일 수 있습니다.</li><li><b>업데이트 프로그램 감소:</b> 매주 한 번 실행되는 <code>winget</code>이 Adobe, Dropbox, Zoom 등의 업데이트 프로그램을 대신합니다.</li><li><b>디스크 작업과 광고 감소:</b> NTFS가 불필요한 쓰기를 건너뛰고, 광고 및 추적 도메인 약 170개를 차단합니다.</li></ul></td>
<td width="50%" valign="top"><b>직접 선택할 때까지 꺼짐</b><ul><li><b>게임 프로필:</b> 켜져 있는 동안 Windows Update, 인쇄, 원격 분석이 멈추고 OneDrive, Teams 같은 프로그램이 닫힙니다.</li><li><b>남은 프로세스 닫기:</b> 창도 실행 중인 게임도 없는 Steam, Epic, Riot, Battle.net 등의 런처를 닫습니다.</li><li><b>VBS 및 메모리 무결성 끄기:</b> FPS가 오를 수 있지만 Windows 보호가 약해집니다.</li><li><b>Defender 제외:</b> 게임이 검사 없이 로드되지만 Defender가 그 폴더를 더 이상 검사하지 않습니다.</li></ul></td>
</tr>
</table>

<h3>FPS가 오르나요?</h3>

PC에 따라 다릅니다. FPS는 주로 그래픽 카드와 프로세서가 결정합니다. 백그라운드를 닫는 것은 프로세서나 메모리가 가득 찼을 때 가장 도움이 되며, 숫자가 크게 오르기보다 끊김이 줄었다고 느낄 수 있습니다. VBS를 끄면 [Tom's Hardware 테스트](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090)에서 평균 약 5%, 일부 게임에서 약 10% FPS가 올랐습니다. WinBlood로 FPS를 측정하지 않았으므로 숫자를 약속하지 않습니다.

> [!NOTE]
> 모두 적용되려면 설치 후 다시 시작하세요. 메모리와 백그라운드 제어에는 WinBlood 작업 표시줄이 필요합니다. 설치 프로그램에서 **최적화** 항목을 제거하면 이전 Windows 값으로 돌아갑니다.

<h2 id="new">WinBlood가 WinRust에 더한 것</h2>

- **고유한 디자인:** 처음 실행할 때부터 모든 주요 창이 검정 바탕에 빨강입니다.
- **가상 데스크톱:** 작업 표시줄에서 만들고, 전환하고, 관리하세요.
- **더 깔끔한 검색:** 같은 프로그램이 반복되지 않고, `cmd`는 Windows가 어떤 언어여도 작동합니다.
- **더 좋아진 음악 플레이어:** 제목과 시간을 보여 주고 제자리에 그대로 있습니다.
- **더 많은 속도 향상 스위치:** 게임 런처와 브라우저가 계속 켜 두는 것들을 종료하세요.
- **수정:** 창 미리 보기, 배경 화면 클릭, 슬라이더, 스크린샷.

<h2 id="install">설치</h2>

> [!WARNING]
> WinBlood는 Windows 데스크톱의 일부를 바꿉니다. 먼저 백업해 두세요. 설치 프로그램에 서명이 없어서 Windows가 경고를 표시할 수 있습니다.

1. [Releases](../../../../releases)에서 `WinBlood.exe`를 다운로드합니다.
2. 파일을 엽니다. Windows에서 파란색 경고가 나타나면 **추가 정보**, **실행**을 차례로 선택합니다.
3. 원하는 항목을 고르고 **Install** 버튼을 누릅니다.

그냥 궁금하신가요? **설치 없이 15분 동안 사용해 보기** 항목을 선택하세요.

<details>
<summary><b>직접 빌드하기</b></summary>
<br>

1. [Rust](https://rustup.rs) 1.95 이상을 설치하고, [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/)를 **C++를 사용한 데스크톱 개발** 항목과 함께 설치하세요.
2. PowerShell을 열고 실행하세요.

   ```powershell
   git clone https://github.com/devzekk/WinBlood.git
   cd WinBlood
   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
   ```

3. `target\release\WinBlood.exe`를 열고 원하는 것을 고른 뒤 **Install** 버튼을 누르세요.

</details>

<h2 id="remove">제거</h2>

설치 프로그램을 열고 **WinBlood 제거** 항목을 선택하세요. 바꾼 Windows 값을 원래대로 되돌립니다. 되돌릴 수 없는 것은 직접 선택한 경우에만 하는 Windows 기본 앱 제거뿐입니다.

> [!TIP]
> 화면에 작업 표시줄이 없나요? <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Del</kbd>를 누르고 작업 관리자를 연 다음 **새 작업 실행** 버튼을 누르고 `explorer.exe`를 입력하세요.

<h2 id="faq">자주 묻는 질문</h2>

<details>
<summary><b>WinRust와 WinBlood를 함께 쓸 수 있나요?</b></summary>
<br>
아니요, 둘은 같은 폴더를 사용합니다. WinRust 위에 WinBlood를 설치하면 설정은 그대로 유지됩니다.
<br><br>
</details>
<details>
<summary><b>원래 Windows 작업 표시줄을 그대로 쓸 수 있나요?</b></summary>
<br>
네. 설정이나 사진 뷰어처럼 다른 것만 설치하세요.
<br><br>
</details>
<details>
<summary><b>업데이트는 어떻게 하나요?</b></summary>
<br>
새 <code>WinBlood.exe</code>를 다운로드해 엽니다.
<br><br>
</details>
<details>
<summary><b>한국어로 쓸 수 있나요?</b></summary>
<br>
네. 15개 언어를 지원하며 사용 중인 Windows 언어로 시작합니다. 아직 번역되지 않은 글은 영어로 나옵니다.
<br><br>
</details>

<h2 id="credits">만든 사람들과 라이선스</h2>

WinBlood는 Lemxy(HuhDept)와 [기여자들](https://github.com/HuhDept/WinRust/graphs/contributors)이 만든 [WinRust](https://github.com/HuhDept/WinRust)의 수정 버전이며, 대부분은 그분들이 작성했습니다. 독립적인 프로젝트이며 WinRust의 공식 승인을 받은 것은 아닙니다. WinBlood의 문제는 이곳에 알려 주세요.

라이선스: [MIT](../../LICENSE-MIT) 또는 [Apache-2.0](../../LICENSE-APACHE) 중에서 선택할 수 있습니다. Windows는 Microsoft의 상표입니다.
