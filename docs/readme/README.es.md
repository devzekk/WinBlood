<!-- Made by docs/readme/build.py. Change the words in docs/readme/text/es.json, not here. -->
<p align="center"><img src="../../docs/brand/hero.png" alt="WinBlood" width="100%"></p>

<p align="center">
  <a href="../../README.md"><img src="../../docs/brand/lang/en.svg" alt="English" height="32"></a> <a href="README.es.md"><img src="../../docs/brand/lang/es-on.svg" alt="Español" height="32"></a> <a href="README.pt.md"><img src="../../docs/brand/lang/pt.svg" alt="Português" height="32"></a> <a href="README.fr.md"><img src="../../docs/brand/lang/fr.svg" alt="Français" height="32"></a> <a href="README.de.md"><img src="../../docs/brand/lang/de.svg" alt="Deutsch" height="32"></a><br>
  <a href="README.pl.md"><img src="../../docs/brand/lang/pl.svg" alt="Polski" height="32"></a> <a href="README.cs.md"><img src="../../docs/brand/lang/cs.svg" alt="Čeština" height="32"></a> <a href="README.tr.md"><img src="../../docs/brand/lang/tr.svg" alt="Türkçe" height="32"></a> <a href="README.ru.md"><img src="../../docs/brand/lang/ru.svg" alt="Русский" height="32"></a> <a href="README.uk.md"><img src="../../docs/brand/lang/uk.svg" alt="Українська" height="32"></a><br>
  <a href="README.ar.md"><img src="../../docs/brand/lang/ar.svg" alt="العربية" height="32"></a> <a href="README.ja.md"><img src="../../docs/brand/lang/ja.svg" alt="日本語" height="32"></a> <a href="README.ko.md"><img src="../../docs/brand/lang/ko.svg" alt="한국어" height="32"></a> <a href="README.zh.md"><img src="../../docs/brand/lang/zh.svg" alt="简体中文" height="32"></a> <a href="README.zh-TW.md"><img src="../../docs/brand/lang/zh-TW.svg" alt="繁體中文" height="32"></a>
</p>

<p align="center"><b>El mismo Windows. Sangre nueva.</b><br>La barra de tareas, el Explorador de archivos, la búsqueda, la Configuración y el Administrador de tareas reconstruidos en Rust: nativos, ligeros y reversibles. Sin .NET ni Electron. Incluye optimización: menos procesos en segundo plano, y se puede deshacer.</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-E2382D?style=flat-square&labelColor=0D0D10" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-E2382D?style=flat-square&labelColor=0D0D10&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-E2382D?style=flat-square&labelColor=0D0D10" alt="No .NET, no Electron">
  <img src="https://img.shields.io/badge/languages-15-E2382D?style=flat-square&labelColor=0D0D10" alt="15">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-E2382D?style=flat-square&labelColor=0D0D10" alt="MIT | Apache-2.0">
</p>
<p align="center"><a href="#look"><b>Capturas</b></a> · <a href="#features"><b>Funciones</b></a> · <a href="#speed"><b>Optimización</b></a> · <a href="#new"><b>Novedades</b></a> · <a href="#install"><b>Instalar</b></a> · <a href="#remove"><b>Quitar</b></a> · <a href="#faq"><b>Preguntas</b></a></p>

<h2 id="look">Capturas</h2>

<p align="center"><img src="../../docs/brand/desktop.png" alt="El escritorio" width="100%"><br><sub><b>El escritorio</b></sub></p>
<table>
<tr>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/settings.webp" alt="Configuración"><br><sub><b>Configuración</b></sub></td>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/task-manager.webp" alt="Administrador de tareas"><br><sub><b>Administrador de tareas</b></sub></td>
</tr>
</table>
<p align="center"><sub>Ventanas reales de WinBlood con datos de ejemplo, reunidas en una sola imagen.</sub></p>

<h2 id="features">Funciones</h2>

<table>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/topbar.png" width="40" alt=""><br><b>Barra de tareas</b><br>Menú Inicio, bandeja, ajustes rápidos, notificaciones y lo que está sonando.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/files.png" width="40" alt=""><br><b>Explorador de archivos</b><br>Pestañas, panel de detalles y soporte para ZIP incluido. También muestra el escritorio.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/search.png" width="40" alt=""><br><b>Búsqueda</b><br>Presiona <kbd>Alt</kbd>+<kbd>Space</kbd> para encontrar programas y archivos. Cada programa aparece una sola vez.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/settings.png" width="40" alt=""><br><b>Configuración</b><br>Pantalla, sonido, red, aplicaciones, fondos y temas en una sola ventana.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tasks.png" width="40" alt=""><br><b>Administrador de tareas</b><br>Procesos, gráficos, programas de inicio y ajustes de velocidad que puedes deshacer.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tools.png" width="40" alt=""><br><b>Herramientas</b><br>Mapa del disco, visor de fotos, Bloc de notas, Calculadora, reproductor multimedia y más.</td>
</tr>
</table>
<p align="center"><a href="../../docs/components.md"><b>Mira todos los componentes y lo que cada uno cambia en Windows</b></a></p>

<h2 id="speed">Optimización</h2>

El instalador tiene una opción de **Optimización**, ya marcada en la primera instalación. Activa todo lo de la primera lista. Cada cosa tiene además su propio interruptor en el Administrador de tareas, en la página **Velocidad**.

<p align="center"><img src="../../docs/brand/optimization.webp" alt="Cada optimización tiene su interruptor y explica qué hace" width="85%"><br><sub><b>Cada optimización tiene su interruptor y explica qué hace</b></sub></p>

<table>
<tr>
<td width="50%" valign="top"><b>Activado al instalar</b><ul><li><b>Menos procesos de Windows:</b> los servicios comparten procesos en vez de usar uno cada uno. No se apaga ningún servicio.</li><li><b>Segundo plano más tranquilo:</b> los programas minimizados ceden el paso, las apps de la Store cerradas siguen cerradas, y Chrome y Brave se cierran de verdad.</li><li><b>Memoria cuando falta:</b> la caché de archivos se limpia cuando casi no queda memoria libre, lo que puede reducir los tirones.</li><li><b>Menos actualizadores:</b> <code>winget</code>, una vez por semana, sustituye a los de Adobe, Dropbox, Zoom y otros.</li><li><b>Menos trabajo de disco y menos anuncios:</b> NTFS se ahorra escrituras que nadie necesita y se bloquean unos 170 dominios de anuncios y rastreo.</li></ul></td>
<td width="50%" valign="top"><b>Apagado hasta que tú lo elijas</b><ul><li><b>Perfil Juego:</b> mientras está activo, se detienen Windows Update, la impresión y la telemetría, y se cierran OneDrive, Teams y programas parecidos.</li><li><b>Cerrar sobrantes:</b> cierra Steam, Epic, Riot, Battle.net y otros lanzadores que no tengan ventana ni juego abierto.</li><li><b>Apagar VBS y la integridad de memoria:</b> puede subir los FPS, pero baja la protección de Windows.</li><li><b>Exclusiones de Defender:</b> los juegos cargan sin análisis, pero Defender deja de revisar esas carpetas.</li></ul></td>
</tr>
</table>

<h3>¿Tendré más FPS?</h3>

Depende de tu PC. Los FPS dependen sobre todo de la tarjeta gráfica y del procesador. Cerrar lo que hay en segundo plano ayuda más cuando el procesador o la memoria están al límite, y entonces puedes notar menos tirones más que un número mucho mayor. Apagar VBS dio alrededor de un 5 % más de FPS de media en [una prueba de Tom's Hardware](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090), y cerca de un 10 % en algunos juegos. No hemos medido los FPS con WinBlood, así que no prometemos ningún número.

> [!NOTE]
> Reinicia después de instalar para que todo haga efecto. El control de la memoria y del segundo plano necesita la barra de WinBlood. Si quitas **Optimización** en el instalador, vuelven los valores anteriores de Windows.

<h2 id="new">Lo que WinBlood agrega a WinRust</h2>

- **Estilo propio:** rojo sobre negro en todas las ventanas principales, desde el primer inicio.
- **Escritorios virtuales:** créalos, cámbialos y organízalos desde la barra.
- **Una búsqueda más limpia:** sin programas repetidos, y `cmd` funciona en cualquier idioma de Windows.
- **Un mejor reproductor de música:** muestra el título y el tiempo, y se queda en su lugar.
- **Más ajustes de velocidad:** cierra lo que los launchers de juegos y los navegadores dejan abierto.
- **Correcciones:** vistas previas de ventanas, clics en el fondo, controles deslizantes y capturas de pantalla.

<h2 id="install">Instalar</h2>

> [!WARNING]
> WinBlood reemplaza partes del escritorio de Windows. Haz primero una copia de seguridad. El instalador no está firmado, así que Windows puede mostrar una advertencia.

1. Descarga `WinBlood.exe` desde [Releases](../../../../releases).
2. Ábrelo. Si Windows muestra un aviso azul, elige **Más información** y luego **Ejecutar de todas formas**.
3. Elige las partes que quieras y pulsa **Instalar**.

¿Solo tienes curiosidad? Elige **Probar 15 minutos sin instalar**.

<details>
<summary><b>Compilarlo tú mismo</b></summary>
<br>

1. Instala [Rust](https://rustup.rs) 1.95 o posterior y [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) con **Desarrollo para el escritorio con C++**.
2. Abre PowerShell y ejecuta:

   ```powershell
   git clone https://github.com/devzekk/WinBlood.git
   cd WinBlood
   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
   ```

3. Abre `target\release\WinBlood.exe`, elige las partes que quieras y presiona **Instalar**.

</details>

<h2 id="remove">Quitar</h2>

Abre el instalador y elige **Quitar WinBlood**. Así vuelven los valores de Windows que había cambiado. Lo único que no puede deshacer es la eliminación opcional de las aplicaciones propias de Windows.

> [!TIP]
> ¿No aparece la barra de tareas? Presiona <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Del</kbd>, abre el Administrador de tareas, elige **Ejecutar nueva tarea** y escribe `explorer.exe`.

<h2 id="faq">Preguntas frecuentes</h2>

<details>
<summary><b>¿Puedo usar WinRust y WinBlood juntos?</b></summary>
<br>
No, porque usan las mismas carpetas. Si instalas WinBlood sobre WinRust, conservas tu configuración.
<br><br>
</details>
<details>
<summary><b>¿Puedo conservar la barra de tareas normal de Windows?</b></summary>
<br>
Sí. Instala solo las otras partes, como Configuración o el visor de fotos.
<br><br>
</details>
<details>
<summary><b>¿Cómo actualizo?</b></summary>
<br>
Descarga el nuevo <code>WinBlood.exe</code> y ábrelo.
<br><br>
</details>
<details>
<summary><b>¿El programa está en mi idioma?</b></summary>
<br>
Habla 15 idiomas y se abre en el idioma de tu Windows. Los textos que aún no están traducidos aparecen en inglés.
<br><br>
</details>

<h2 id="credits">Créditos y licencia</h2>

WinBlood es una versión modificada de [WinRust](https://github.com/HuhDept/WinRust), de Lemxy (HuhDept) y [sus colaboradores](https://github.com/HuhDept/WinRust/graphs/contributors), que escribieron la mayor parte. Es un proyecto independiente, sin respaldo de WinRust. Por favor, reporta aquí los problemas de WinBlood.

Licencia: [MIT](../../LICENSE-MIT) o [Apache-2.0](../../LICENSE-APACHE), la que prefieras. Windows es una marca registrada de Microsoft.
