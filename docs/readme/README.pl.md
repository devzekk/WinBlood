<!-- Made by docs/readme/build.py. Change the words in docs/readme/text/pl.json, not here. -->
<p align="center"><img src="../../docs/brand/hero.png" alt="WinBlood" width="100%"></p>

<p align="center">
  <a href="../../README.md"><img src="../../docs/brand/lang/en.svg" alt="English" height="32"></a> <a href="README.es.md"><img src="../../docs/brand/lang/es.svg" alt="Español" height="32"></a> <a href="README.pt.md"><img src="../../docs/brand/lang/pt.svg" alt="Português" height="32"></a> <a href="README.fr.md"><img src="../../docs/brand/lang/fr.svg" alt="Français" height="32"></a> <a href="README.de.md"><img src="../../docs/brand/lang/de.svg" alt="Deutsch" height="32"></a><br>
  <a href="README.pl.md"><img src="../../docs/brand/lang/pl-on.svg" alt="Polski" height="32"></a> <a href="README.cs.md"><img src="../../docs/brand/lang/cs.svg" alt="Čeština" height="32"></a> <a href="README.tr.md"><img src="../../docs/brand/lang/tr.svg" alt="Türkçe" height="32"></a> <a href="README.ru.md"><img src="../../docs/brand/lang/ru.svg" alt="Русский" height="32"></a> <a href="README.uk.md"><img src="../../docs/brand/lang/uk.svg" alt="Українська" height="32"></a><br>
  <a href="README.ar.md"><img src="../../docs/brand/lang/ar.svg" alt="العربية" height="32"></a> <a href="README.ja.md"><img src="../../docs/brand/lang/ja.svg" alt="日本語" height="32"></a> <a href="README.ko.md"><img src="../../docs/brand/lang/ko.svg" alt="한국어" height="32"></a> <a href="README.zh.md"><img src="../../docs/brand/lang/zh.svg" alt="简体中文" height="32"></a> <a href="README.zh-TW.md"><img src="../../docs/brand/lang/zh-TW.svg" alt="繁體中文" height="32"></a>
</p>

<p align="center"><b>Ten sam Windows. Nowa krew.</b><br>Pasek zadań, Eksplorator plików, wyszukiwanie, Ustawienia i Menedżer zadań napisane od nowa w Rust: natywne, lekkie i w pełni odwracalne. Bez .NET i bez Electrona. Wbudowana optymalizacja: mniej procesów w tle, z możliwością cofnięcia.</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-E2382D?style=flat-square&labelColor=0D0D10" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-E2382D?style=flat-square&labelColor=0D0D10&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-E2382D?style=flat-square&labelColor=0D0D10" alt="No .NET, no Electron">
  <img src="https://img.shields.io/badge/languages-15-E2382D?style=flat-square&labelColor=0D0D10" alt="15">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-E2382D?style=flat-square&labelColor=0D0D10" alt="MIT | Apache-2.0">
</p>
<p align="center"><a href="#look"><b>Zrzuty ekranu</b></a> · <a href="#features"><b>Funkcje</b></a> · <a href="#speed"><b>Optymalizacja</b></a> · <a href="#new"><b>Co nowego</b></a> · <a href="#install"><b>Instalacja</b></a> · <a href="#remove"><b>Usuwanie</b></a> · <a href="#faq"><b>Pytania</b></a></p>

<h2 id="look">Zrzuty ekranu</h2>

<p align="center"><img src="../../docs/brand/desktop.png" alt="Pulpit" width="100%"><br><sub><b>Pulpit</b></sub></p>
<table>
<tr>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/settings.webp" alt="Ustawienia"><br><sub><b>Ustawienia</b></sub></td>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/task-manager.webp" alt="Menedżer zadań"><br><sub><b>Menedżer zadań</b></sub></td>
</tr>
</table>
<p align="center"><sub>Prawdziwe okna WinBlood z przykładowymi danymi, zebrane na jednym obrazku.</sub></p>

<h2 id="features">Funkcje</h2>

<table>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/topbar.png" width="40" alt=""><br><b>Pasek zadań</b><br>Menu Start, zasobnik, szybkie ustawienia, powiadomienia i to, co teraz gra.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/files.png" width="40" alt=""><br><b>Eksplorator plików</b><br>Karty, okienko szczegółów i wbudowana obsługa plików ZIP. Wyświetla też pulpit.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/search.png" width="40" alt=""><br><b>Wyszukiwanie</b><br>Naciśnij <kbd>Alt</kbd>+<kbd>Space</kbd>, aby znaleźć programy i pliki. Każdy program pojawia się tylko raz.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/settings.png" width="40" alt=""><br><b>Ustawienia</b><br>Ekran, dźwięk, sieć, aplikacje, tapety i motywy w jednym oknie.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tasks.png" width="40" alt=""><br><b>Menedżer zadań</b><br>Procesy, wykresy, programy startowe i przełączniki przyspieszające, które możesz cofnąć.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tools.png" width="40" alt=""><br><b>Narzędzia</b><br>Mapa dysku, przeglądarka zdjęć, Notatnik, Kalkulator, odtwarzacz multimediów i nie tylko.</td>
</tr>
</table>
<p align="center"><a href="../../docs/components.md"><b>Zobacz wszystkie składniki i to, co zmieniają w Windows</b></a></p>

<h2 id="speed">Optymalizacja</h2>

Instalator ma opcję **Optymalizacja**, zaznaczoną już przy pierwszej instalacji. Włącza ona wszystko z pierwszej listy. Każda pozycja ma też własny przełącznik w Menedżerze zadań, na stronie **Przyspieszenie**.

<p align="center"><img src="../../docs/brand/optimization.webp" alt="Każda optymalizacja ma przełącznik i opis działania" width="85%"><br><sub><b>Każda optymalizacja ma przełącznik i opis działania</b></sub></p>

<table>
<tr>
<td width="50%" valign="top"><b>Włączone po instalacji</b><ul><li><b>Mniej procesów Windows:</b> usługi dzielą procesy, zamiast zajmować po jednym. Żadna usługa nie jest wyłączana.</li><li><b>Spokojniejsze tło:</b> zminimalizowane programy ustępują miejsca, zamknięte aplikacje ze Sklepu pozostają zamknięte, a Chrome i Brave naprawdę się zamykają.</li><li><b>Pamięć, gdy jej brakuje:</b> pamięć podręczna plików jest czyszczona, gdy prawie nie ma wolnej pamięci, co może zmniejszyć przycięcia.</li><li><b>Mniej aktualizatorów:</b> cotygodniowy <code>winget</code> zastępuje aktualizatory Adobe, Dropbox, Zoom i innych.</li><li><b>Mniej pracy dysku, mniej reklam:</b> NTFS pomija zbędne zapisy, a około 170 domen reklamowych i śledzących jest blokowanych.</li></ul></td>
<td width="50%" valign="top"><b>Wyłączone, dopóki ich nie wybierzesz</b><ul><li><b>Profil gry:</b> gdy jest włączony, zatrzymują się Windows Update, drukowanie i telemetria, a OneDrive, Teams i podobne programy są zamykane.</li><li><b>Zamknij pozostałości:</b> zamyka Steam, Epic, Riot, Battle.net i inne programy uruchamiające bez okna i bez otwartej gry.</li><li><b>Wyłącz VBS i integralność pamięci:</b> może zwiększyć FPS, ale osłabia ochronę Windows.</li><li><b>Wykluczenia Defendera:</b> gry ładują się bez skanowania, ale Defender nie sprawdza już tych folderów.</li></ul></td>
</tr>
</table>

<h3>Czy będę mieć więcej FPS?</h3>

To zależy od komputera. FPS zależą głównie od karty graficznej i procesora. Zamykanie programów w tle pomaga najbardziej, gdy procesor lub pamięć są zapełnione, i wtedy zauważysz raczej mniej przycięć niż dużo wyższą liczbę. Wyłączenie VBS dało średnio około 5% więcej FPS w [teście Tom's Hardware](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090), a w niektórych grach około 10%. Nie mierzyliśmy FPS z WinBlood, więc nie obiecujemy żadnej liczby.

> [!NOTE]
> Po instalacji uruchom komputer ponownie, aby wszystko zadziałało. Kontrola pamięci i tła wymaga paska WinBlood. Usunięcie opcji **Optymalizacja** w instalatorze przywraca poprzednie wartości Windows.

<h2 id="new">Co WinBlood dodaje do WinRust</h2>

- **Własny wygląd:** czerwień na czerni w każdym głównym oknie, od pierwszego uruchomienia.
- **Pulpity wirtualne:** twórz je, przełączaj i porządkuj prosto z paska.
- **Czytelniejsze wyszukiwanie:** bez powtórzonych programów, a `cmd` działa w każdym języku Windows.
- **Lepszy odtwarzacz muzyki:** pokazuje tytuł i czas i nie zmienia miejsca.
- **Więcej przełączników przyspieszających:** zamknij to, co zostawiają w tle launchery gier i przeglądarki.
- **Poprawki:** podglądy okien, kliknięcia na tapecie, suwaki i zrzuty ekranu.

<h2 id="install">Instalacja</h2>

> [!WARNING]
> WinBlood zastępuje części pulpitu Windows. Najpierw zrób kopię zapasową. Instalator nie jest podpisany, więc Windows może pokazać ostrzeżenie.

1. Pobierz `WinBlood.exe` z [Releases](../../../../releases).
2. Otwórz plik. Jeśli Windows pokaże niebieskie ostrzeżenie, wybierz **Więcej informacji**, a potem **Uruchom mimo to**.
3. Wybierz potrzebne części i kliknij **Zainstaluj**.

Chcesz tylko zobaczyć, jak to działa? Wybierz **Wypróbuj przez 15 minut bez instalacji**.

<details>
<summary><b>Zbuduj samodzielnie</b></summary>
<br>

1. Zainstaluj [Rust](https://rustup.rs) 1.95 lub nowszy oraz [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) z pakietem **Programowanie aplikacji klasycznych w języku C++**.
2. Otwórz PowerShell i uruchom:

   ```powershell
   git clone https://github.com/devzekk/WinBlood.git
   cd WinBlood
   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
   ```

3. Otwórz `target\release\WinBlood.exe`, wybierz potrzebne części i naciśnij **Zainstaluj**.

</details>

<h2 id="remove">Usuwanie</h2>

Otwórz instalator i wybierz **Usuń WinBlood**. Przywróci on zmienione wartości Windows. Jedyne, czego nie może cofnąć, to opcjonalne usunięcie aplikacji wbudowanych w Windows.

> [!TIP]
> Na ekranie nie ma paska zadań? Naciśnij <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Del</kbd>, otwórz Menedżer zadań, wybierz **Uruchom nowe zadanie** i wpisz `explorer.exe`.

<h2 id="faq">Częste pytania</h2>

<details>
<summary><b>Czy mogę używać WinRust i WinBlood jednocześnie?</b></summary>
<br>
Nie, oba używają tych samych folderów. Jeśli zainstalujesz WinBlood na WinRust, zachowasz swoje ustawienia.
<br><br>
</details>
<details>
<summary><b>Czy mogę zostawić zwykły pasek zadań Windows?</b></summary>
<br>
Tak. Zainstaluj tylko inne części, na przykład Ustawienia albo przeglądarkę zdjęć.
<br><br>
</details>
<details>
<summary><b>Jak zaktualizować program?</b></summary>
<br>
Pobierz nowy <code>WinBlood.exe</code> i otwórz go.
<br><br>
</details>
<details>
<summary><b>Czy program jest w moim języku?</b></summary>
<br>
Zna 15 języków i uruchamia się w języku Twojego Windows. Teksty, które nie są jeszcze przetłumaczone, pojawiają się po angielsku.
<br><br>
</details>

<h2 id="credits">Autorzy i licencja</h2>

WinBlood to zmodyfikowana wersja [WinRust](https://github.com/HuhDept/WinRust), którego autorami są Lemxy (HuhDept) i [współtwórcy projektu](https://github.com/HuhDept/WinRust/graphs/contributors). To oni napisali większość kodu. Jest to niezależny projekt, niewspierany przez WinRust. Problemy z WinBlood zgłaszaj tutaj.

Licencja: [MIT](../../LICENSE-MIT) lub [Apache-2.0](../../LICENSE-APACHE), do wyboru. Windows jest znakiem towarowym firmy Microsoft.
