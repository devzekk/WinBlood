<!-- Made by docs/readme/build.py. Change the words in docs/readme/text/ru.json, not here. -->
<p align="center"><img src="../../docs/brand/hero.png" alt="WinBlood" width="100%"></p>

<p align="center">
  <a href="../../README.md"><img src="../../docs/brand/lang/en.svg" alt="English" height="32"></a> <a href="README.es.md"><img src="../../docs/brand/lang/es.svg" alt="Español" height="32"></a> <a href="README.pt.md"><img src="../../docs/brand/lang/pt.svg" alt="Português" height="32"></a> <a href="README.fr.md"><img src="../../docs/brand/lang/fr.svg" alt="Français" height="32"></a> <a href="README.de.md"><img src="../../docs/brand/lang/de.svg" alt="Deutsch" height="32"></a><br>
  <a href="README.pl.md"><img src="../../docs/brand/lang/pl.svg" alt="Polski" height="32"></a> <a href="README.cs.md"><img src="../../docs/brand/lang/cs.svg" alt="Čeština" height="32"></a> <a href="README.tr.md"><img src="../../docs/brand/lang/tr.svg" alt="Türkçe" height="32"></a> <a href="README.ru.md"><img src="../../docs/brand/lang/ru-on.svg" alt="Русский" height="32"></a> <a href="README.uk.md"><img src="../../docs/brand/lang/uk.svg" alt="Українська" height="32"></a><br>
  <a href="README.ar.md"><img src="../../docs/brand/lang/ar.svg" alt="العربية" height="32"></a> <a href="README.ja.md"><img src="../../docs/brand/lang/ja.svg" alt="日本語" height="32"></a> <a href="README.ko.md"><img src="../../docs/brand/lang/ko.svg" alt="한국어" height="32"></a> <a href="README.zh.md"><img src="../../docs/brand/lang/zh.svg" alt="简体中文" height="32"></a> <a href="README.zh-TW.md"><img src="../../docs/brand/lang/zh-TW.svg" alt="繁體中文" height="32"></a>
</p>

<p align="center"><b>Та же Windows. Новая кровь.</b><br>Панель задач, Проводник, поиск, Параметры и Диспетчер задач, заново написанные на Rust: нативные, лёгкие, и всё можно вернуть назад. Без .NET и Electron. Встроенная оптимизация: меньше фоновых процессов, и всё можно вернуть.</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-E2382D?style=flat-square&labelColor=0D0D10" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-E2382D?style=flat-square&labelColor=0D0D10&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-E2382D?style=flat-square&labelColor=0D0D10" alt="No .NET, no Electron">
  <img src="https://img.shields.io/badge/languages-15-E2382D?style=flat-square&labelColor=0D0D10" alt="15">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-E2382D?style=flat-square&labelColor=0D0D10" alt="MIT | Apache-2.0">
</p>
<p align="center"><a href="#look"><b>Скриншоты</b></a> · <a href="#features"><b>Возможности</b></a> · <a href="#speed"><b>Оптимизация</b></a> · <a href="#new"><b>Что нового</b></a> · <a href="#install"><b>Установка</b></a> · <a href="#remove"><b>Удаление</b></a> · <a href="#faq"><b>Вопросы</b></a></p>

<h2 id="look">Скриншоты</h2>

<p align="center"><img src="../../docs/brand/desktop.png" alt="Рабочий стол" width="100%"><br><sub><b>Рабочий стол</b></sub></p>
<table>
<tr>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/settings.webp" alt="Параметры"><br><sub><b>Параметры</b></sub></td>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/task-manager.webp" alt="Диспетчер задач"><br><sub><b>Диспетчер задач</b></sub></td>
</tr>
</table>
<p align="center"><sub>Настоящие окна WinBlood с примерами данных, собранные в одну картинку.</sub></p>

<h2 id="features">Возможности</h2>

<table>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/topbar.png" width="40" alt=""><br><b>Панель задач</b><br>Меню «Пуск», значки в трее, быстрые параметры, уведомления и то, что сейчас играет.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/files.png" width="40" alt=""><br><b>Проводник</b><br>Вкладки, область сведений и встроенная поддержка ZIP. Он же рисует рабочий стол.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/search.png" width="40" alt=""><br><b>Поиск</b><br>Нажмите <kbd>Alt</kbd>+<kbd>Space</kbd>, чтобы найти программы и файлы. Каждая программа показана один раз.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/settings.png" width="40" alt=""><br><b>Параметры</b><br>Экран, звук, сеть, приложения, обои и темы в одном окне.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tasks.png" width="40" alt=""><br><b>Диспетчер задач</b><br>Процессы, графики, автозагрузка и переключатели для ускорения, которые можно вернуть обратно.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tools.png" width="40" alt=""><br><b>Инструменты</b><br>Карта диска, просмотр фото, Блокнот, Калькулятор, медиаплеер и другое.</td>
</tr>
</table>
<p align="center"><a href="../../docs/components.md"><b>Все компоненты и что они меняют в Windows</b></a></p>

<h2 id="speed">Оптимизация</h2>

В установщике есть пункт **Оптимизация**, при первой установке он уже выбран. Он включает всё из первого списка. У каждого пункта есть и свой переключатель в Диспетчере задач, на странице **Ускорение**.

<p align="center"><img src="../../docs/brand/optimization.webp" alt="У каждой оптимизации есть переключатель и описание" width="85%"><br><sub><b>У каждой оптимизации есть переключатель и описание</b></sub></p>

<table>
<tr>
<td width="50%" valign="top"><b>Включено после установки</b><ul><li><b>Меньше процессов Windows:</b> службы работают в общих процессах, а не каждая в своём. Ни одна служба не отключается.</li><li><b>Спокойный фон:</b> свёрнутые программы уступают место, закрытые приложения Store остаются закрытыми, а Chrome и Brave действительно завершаются.</li><li><b>Память при нехватке:</b> кэш файлов очищается, когда свободной памяти почти нет, это может уменьшить рывки.</li><li><b>Меньше обновляторов:</b> еженедельный <code>winget</code> заменяет обновляторы Adobe, Dropbox, Zoom и других программ.</li><li><b>Меньше работы диска и рекламы:</b> NTFS пропускает ненужные записи, а около 170 рекламных и следящих доменов заблокировано.</li></ul></td>
<td width="50%" valign="top"><b>Выключено, пока вы не выберете</b><ul><li><b>Профиль «Игра»:</b> пока он включён, Windows Update, печать и телеметрия остановлены, а OneDrive, Teams и похожие программы закрыты.</li><li><b>Закрыть остатки:</b> закрывает Steam, Epic, Riot, Battle.net и другие лаунчеры без окна и без запущенной игры.</li><li><b>Выключить VBS и целостность памяти:</b> может поднять FPS, но снижает защиту Windows.</li><li><b>Исключения Defender:</b> игры загружаются без проверки, но Defender больше не проверяет эти папки.</li></ul></td>
</tr>
</table>

<h3>Будет ли больше FPS?</h3>

Зависит от компьютера. FPS зависят прежде всего от видеокарты и процессора. Закрытие фоновых программ помогает больше всего, когда процессор или память загружены полностью, и тогда вы скорее заметите меньше рывков, чем намного большее число. Отключение VBS дало в среднем около 5 % FPS в [тесте Tom's Hardware](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090) и примерно 10 % в некоторых играх. Мы не измеряли FPS с WinBlood и поэтому не обещаем цифр.

> [!NOTE]
> После установки перезагрузите компьютер, чтобы всё заработало. Для управления памятью и фоном нужна панель WinBlood. Если убрать **Оптимизация** в установщике, вернутся прежние значения Windows.

<h2 id="new">Что WinBlood добавляет к WinRust</h2>

- **Свой стиль:** красное на чёрном во всех основных окнах с первого запуска.
- **Виртуальные рабочие столы:** создавайте их, переключайтесь и управляйте ими прямо с панели.
- **Аккуратный поиск:** программы не повторяются, а `cmd` работает на любом языке Windows.
- **Удобный музыкальный плеер:** показывает название и время и не прыгает с места на место.
- **Больше переключателей для ускорения:** закрывайте то, что оставляют работать игровые лаунчеры и браузеры.
- **Исправления:** миниатюры окон, щелчки по обоям, ползунки и снимки экрана.

<h2 id="install">Установка</h2>

> [!WARNING]
> WinBlood заменяет части рабочего стола Windows. Сначала сделайте резервную копию. Установщик не подписан, поэтому Windows может показать предупреждение.

1. Скачайте `WinBlood.exe` на странице [Releases](../../../../releases).
2. Откройте файл. Если Windows покажет синее предупреждение, выберите **Подробнее**, затем **Выполнить в любом случае**.
3. Выберите нужные части и нажмите **Установить**.

Просто любопытно? Выберите **Попробовать 15 минут без установки**.

<details>
<summary><b>Собрать самостоятельно</b></summary>
<br>

1. Установите [Rust](https://rustup.rs) 1.95 или новее и [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) с компонентом **Разработка классических приложений на C++**.
2. Откройте PowerShell и выполните:

   ```powershell
   git clone https://github.com/devzekk/WinBlood.git
   cd WinBlood
   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
   ```

3. Откройте `target\release\WinBlood.exe`, выберите нужные части и нажмите **Установить**.

</details>

<h2 id="remove">Удаление</h2>

Откройте установщик и выберите **Удалить WinBlood**. Он вернёт изменённые параметры Windows. Не получится отменить только одно: удаление встроенных приложений Windows, если вы сами его выбрали.

> [!TIP]
> Панель задач пропала с экрана? Нажмите <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Del</kbd>, откройте Диспетчер задач, выберите **Запустить новую задачу** и введите `explorer.exe`.

<h2 id="faq">Вопросы и ответы</h2>

<details>
<summary><b>Можно ли пользоваться WinRust и WinBlood одновременно?</b></summary>
<br>
Нет, они используют одни и те же папки. Если установить WinBlood поверх WinRust, ваши настройки сохранятся.
<br><br>
</details>
<details>
<summary><b>Можно ли оставить обычную панель задач Windows?</b></summary>
<br>
Да. Установите только другие части, например Параметры или просмотр фото.
<br><br>
</details>
<details>
<summary><b>Как обновить?</b></summary>
<br>
Скачайте новый <code>WinBlood.exe</code> и откройте его.
<br><br>
</details>
<details>
<summary><b>Есть ли программа на моём языке?</b></summary>
<br>
Она знает 15 языков и запускается на языке вашей Windows. То, что ещё не переведено, показывается на английском.
<br><br>
</details>

<h2 id="credits">Авторы и лицензия</h2>

WinBlood — это изменённая версия [WinRust](https://github.com/HuhDept/WinRust). Сам WinRust создали Lemxy (HuhDept) и [другие участники](https://github.com/HuhDept/WinRust/graphs/contributors), и большая часть кода написана ими. Это независимый проект, WinRust его не одобрял и не поддерживает. О проблемах WinBlood, пожалуйста, сообщайте здесь.

Лицензия: [MIT](../../LICENSE-MIT) или [Apache-2.0](../../LICENSE-APACHE), на ваш выбор. Windows является товарным знаком Microsoft.
