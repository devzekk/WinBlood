<!-- Made by docs/readme/build.py. Change the words in docs/readme/text/de.json, not here. -->
<p align="center"><img src="../../docs/brand/hero.png" alt="WinBlood" width="100%"></p>

<p align="center">
  <a href="../../README.md"><img src="../../docs/brand/lang/en.svg" alt="English" height="32"></a> <a href="README.es.md"><img src="../../docs/brand/lang/es.svg" alt="Español" height="32"></a> <a href="README.pt.md"><img src="../../docs/brand/lang/pt.svg" alt="Português" height="32"></a> <a href="README.fr.md"><img src="../../docs/brand/lang/fr.svg" alt="Français" height="32"></a> <a href="README.de.md"><img src="../../docs/brand/lang/de-on.svg" alt="Deutsch" height="32"></a><br>
  <a href="README.pl.md"><img src="../../docs/brand/lang/pl.svg" alt="Polski" height="32"></a> <a href="README.cs.md"><img src="../../docs/brand/lang/cs.svg" alt="Čeština" height="32"></a> <a href="README.tr.md"><img src="../../docs/brand/lang/tr.svg" alt="Türkçe" height="32"></a> <a href="README.ru.md"><img src="../../docs/brand/lang/ru.svg" alt="Русский" height="32"></a> <a href="README.uk.md"><img src="../../docs/brand/lang/uk.svg" alt="Українська" height="32"></a><br>
  <a href="README.ar.md"><img src="../../docs/brand/lang/ar.svg" alt="العربية" height="32"></a> <a href="README.ja.md"><img src="../../docs/brand/lang/ja.svg" alt="日本語" height="32"></a> <a href="README.ko.md"><img src="../../docs/brand/lang/ko.svg" alt="한국어" height="32"></a> <a href="README.zh.md"><img src="../../docs/brand/lang/zh.svg" alt="简体中文" height="32"></a> <a href="README.zh-TW.md"><img src="../../docs/brand/lang/zh-TW.svg" alt="繁體中文" height="32"></a>
</p>

<p align="center"><b>Dasselbe Windows. Frisches Blut.</b><br>Taskleiste, Datei-Explorer, Suche, Einstellungen und Task-Manager, neu gebaut in Rust: nativ, schlank und rückgängig zu machen. Kein .NET, kein Electron. Mit eingebauter Optimierung: weniger Hintergrundprozesse, jederzeit umkehrbar.</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-E2382D?style=flat-square&labelColor=0D0D10" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-E2382D?style=flat-square&labelColor=0D0D10&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-E2382D?style=flat-square&labelColor=0D0D10" alt="No .NET, no Electron">
  <img src="https://img.shields.io/badge/languages-15-E2382D?style=flat-square&labelColor=0D0D10" alt="15">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-E2382D?style=flat-square&labelColor=0D0D10" alt="MIT | Apache-2.0">
</p>
<p align="center"><a href="#look"><b>Screenshots</b></a> · <a href="#features"><b>Funktionen</b></a> · <a href="#speed"><b>Optimierung</b></a> · <a href="#new"><b>Neu dabei</b></a> · <a href="#install"><b>Installieren</b></a> · <a href="#remove"><b>Entfernen</b></a> · <a href="#faq"><b>FAQ</b></a></p>

<h2 id="look">Screenshots</h2>

<p align="center"><img src="../../docs/brand/desktop.png" alt="Der Desktop" width="100%"><br><sub><b>Der Desktop</b></sub></p>
<table>
<tr>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/settings.webp" alt="Einstellungen"><br><sub><b>Einstellungen</b></sub></td>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/task-manager.webp" alt="Task-Manager"><br><sub><b>Task-Manager</b></sub></td>
</tr>
</table>
<p align="center"><sub>Echte WinBlood-Fenster mit Beispieldaten, zu einem Bild zusammengestellt.</sub></p>

<h2 id="features">Funktionen</h2>

<table>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/topbar.png" width="40" alt=""><br><b>Taskleiste</b><br>Startmenü, Infobereich, Schnelleinstellungen, Benachrichtigungen und was gerade läuft.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/files.png" width="40" alt=""><br><b>Explorer</b><br>Tabs, Detailbereich und eingebaute ZIP-Unterstützung. Er zeigt auch den Desktop an.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/search.png" width="40" alt=""><br><b>Suche</b><br>Mit <kbd>Alt</kbd>+<kbd>Space</kbd> findest du Programme und Dateien. Jedes Programm erscheint nur einmal.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/settings.png" width="40" alt=""><br><b>Einstellungen</b><br>Anzeige, Sound, Netzwerk, Apps, Hintergrundbilder und Designs in einem Fenster.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tasks.png" width="40" alt=""><br><b>Task-Manager</b><br>Prozesse, Diagramme, Autostart-Programme und Tempo-Schalter, die du rückgängig machen kannst.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tools.png" width="40" alt=""><br><b>Werkzeuge</b><br>Speicherplatz-Karte, Fotoanzeige, Editor, Rechner, Medienplayer und mehr.</td>
</tr>
</table>
<p align="center"><a href="../../docs/components.md"><b>Alle Komponenten ansehen und was sie in Windows ändern</b></a></p>

<h2 id="speed">Optimierung</h2>

Das Installationsprogramm hat eine Option **Optimierung**, bei der ersten Installation schon ausgewählt. Sie schaltet alles aus der ersten Liste ein. Jeder Punkt hat außerdem einen eigenen Schalter im Task-Manager auf der Seite **Beschleunigung**.

<p align="center"><img src="../../docs/brand/optimization.webp" alt="Jede Optimierung hat einen Schalter und erklärt, was sie tut" width="85%"><br><sub><b>Jede Optimierung hat einen Schalter und erklärt, was sie tut</b></sub></p>

<table>
<tr>
<td width="50%" valign="top"><b>Nach der Installation an</b><ul><li><b>Weniger Windows-Prozesse:</b> Dienste teilen sich Prozesse, statt je einen zu belegen. Kein Dienst wird abgeschaltet.</li><li><b>Ruhigerer Hintergrund:</b> Minimierte Programme treten zurück, geschlossene Store-Apps bleiben geschlossen, Chrome und Brave beenden sich wirklich.</li><li><b>Speicher, wenn er knapp wird:</b> Der Dateicache wird geleert, wenn kaum noch Speicher frei ist. Das kann Ruckler verringern.</li><li><b>Weniger Updater:</b> Ein wöchentlicher <code>winget</code>-Lauf ersetzt die Updater von Adobe, Dropbox, Zoom und anderen.</li><li><b>Weniger Plattenarbeit, weniger Werbung:</b> NTFS spart unnötige Schreibvorgänge, und rund 170 Werbe- und Tracker-Domains werden blockiert.</li></ul></td>
<td width="50%" valign="top"><b>Aus, bis du sie wählst</b><ul><li><b>Spielprofil:</b> Solange es an ist, halten Windows Update, Drucken und Telemetrie an, und OneDrive, Teams und ähnliche Programme werden geschlossen.</li><li><b>Reste schließen:</b> schließt Steam, Epic, Riot, Battle.net und andere Launcher ohne Fenster und ohne offenes Spiel.</li><li><b>VBS und Speicherintegrität abschalten:</b> kann die FPS erhöhen, verringert aber den Schutz von Windows.</li><li><b>Defender-Ausnahmen:</b> Spiele laden ohne Prüfung, aber Defender kontrolliert diese Ordner nicht mehr.</li></ul></td>
</tr>
</table>

<h3>Bekomme ich mehr FPS?</h3>

Das hängt von deinem PC ab. FPS kommen vor allem von Grafikkarte und Prozessor. Hintergrundprogramme zu schließen hilft am meisten, wenn Prozessor oder Speicher ausgelastet sind; dann merkst du eher weniger Ruckler als eine viel höhere Zahl. VBS abzuschalten brachte in [einem Test von Tom's Hardware](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090) im Schnitt etwa 5 % mehr FPS, in einigen Spielen rund 10 %. Wir haben die FPS mit WinBlood nicht gemessen und versprechen deshalb keine Zahl.

> [!NOTE]
> Starte nach der Installation neu, damit alles wirkt. Speicher- und Hintergrundsteuerung brauchen die WinBlood-Taskleiste. Wenn du **Optimierung** im Installationsprogramm entfernst, kommen die alten Windows-Werte zurück.

<h2 id="new">Was WinBlood gegenüber WinRust mitbringt</h2>

- **Eigener Look:** Rot auf Schwarz in allen Hauptfenstern, vom ersten Start an.
- **Virtuelle Desktops:** direkt in der Leiste erstellen, wechseln und verwalten.
- **Aufgeräumte Suche:** keine doppelten Programme, und `cmd` klappt in jeder Windows-Sprache.
- **Besserer Musikplayer:** zeigt Titel und Zeit an und bleibt an seinem Platz.
- **Mehr Tempo-Schalter:** beende, was Spiele-Launcher und Browser im Hintergrund laufen lassen.
- **Behobene Fehler:** Fenstervorschauen, Klicks auf den Hintergrund, Schieberegler und Screenshots.

<h2 id="install">Installieren</h2>

> [!WARNING]
> WinBlood ersetzt Teile des Windows-Desktops. Mach vorher ein Backup. Das Installationsprogramm ist nicht signiert, deshalb zeigt Windows vielleicht eine Warnung an.

1. Lade `WinBlood.exe` unter [Releases](../../../../releases) herunter.
2. Öffne die Datei. Zeigt Windows eine blaue Warnung, wähle **Weitere Informationen** und dann **Trotzdem ausführen**.
3. Wähle die gewünschten Teile und klicke auf **Installieren**.

Nur neugierig? Wähle **15 Minuten ohne Installation testen**.

<details>
<summary><b>Selbst kompilieren</b></summary>
<br>

1. Installiere [Rust](https://rustup.rs) 1.95 oder neuer und die [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) mit **Desktopentwicklung mit C++**.
2. Öffne PowerShell und führe Folgendes aus:

   ```powershell
   git clone https://github.com/devzekk/WinBlood.git
   cd WinBlood
   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
   ```

3. Öffne `target\release\WinBlood.exe`, wähle die gewünschten Teile aus und klicke auf **Installieren**.

</details>

<h2 id="remove">Entfernen</h2>

Öffne das Installationsprogramm und wähle **WinBlood entfernen**. Es stellt die geänderten Windows-Werte wieder her. Nur eines lässt sich nicht rückgängig machen: das optionale Entfernen der Windows-eigenen Apps.

> [!TIP]
> Keine Taskleiste zu sehen? Drücke <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Del</kbd>, öffne den Task-Manager, wähle **Neuen Task ausführen** und gib `explorer.exe` ein.

<h2 id="faq">Häufige Fragen</h2>

<details>
<summary><b>Kann ich WinRust und WinBlood zusammen verwenden?</b></summary>
<br>
Nein, beide nutzen dieselben Ordner. Wenn du WinBlood über WinRust installierst, bleiben deine Einstellungen erhalten.
<br><br>
</details>
<details>
<summary><b>Kann ich die normale Windows-Taskleiste behalten?</b></summary>
<br>
Ja. Installiere einfach nur die anderen Teile, zum Beispiel die Einstellungen oder die Fotoanzeige.
<br><br>
</details>
<details>
<summary><b>Wie aktualisiere ich?</b></summary>
<br>
Lade die neue <code>WinBlood.exe</code> herunter und öffne sie.
<br><br>
</details>
<details>
<summary><b>Gibt es das Programm in meiner Sprache?</b></summary>
<br>
Es spricht 15 Sprachen und startet in der Sprache deines Windows. Noch nicht übersetzte Texte erscheinen auf Englisch.
<br><br>
</details>

<h2 id="credits">Danksagung und Lizenz</h2>

WinBlood ist eine veränderte Version von [WinRust](https://github.com/HuhDept/WinRust) von Lemxy (HuhDept) und [allen Mitwirkenden](https://github.com/HuhDept/WinRust/graphs/contributors), die den größten Teil geschrieben haben. Es ist ein unabhängiges Projekt und wird nicht von WinRust unterstützt. Bitte melde Probleme mit WinBlood hier.

Lizenz: [MIT](../../LICENSE-MIT) oder [Apache-2.0](../../LICENSE-APACHE), ganz nach Wahl. Windows ist eine Marke von Microsoft.
