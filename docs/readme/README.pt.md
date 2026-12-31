<!-- Made by docs/readme/build.py. Change the words in docs/readme/text/pt.json, not here. -->
<p align="center"><img src="../../docs/brand/hero.png" alt="WinBlood" width="100%"></p>

<p align="center">
  <a href="../../README.md"><img src="../../docs/brand/lang/en.svg" alt="English" height="32"></a> <a href="README.es.md"><img src="../../docs/brand/lang/es.svg" alt="Español" height="32"></a> <a href="README.pt.md"><img src="../../docs/brand/lang/pt-on.svg" alt="Português" height="32"></a> <a href="README.fr.md"><img src="../../docs/brand/lang/fr.svg" alt="Français" height="32"></a> <a href="README.de.md"><img src="../../docs/brand/lang/de.svg" alt="Deutsch" height="32"></a><br>
  <a href="README.pl.md"><img src="../../docs/brand/lang/pl.svg" alt="Polski" height="32"></a> <a href="README.cs.md"><img src="../../docs/brand/lang/cs.svg" alt="Čeština" height="32"></a> <a href="README.tr.md"><img src="../../docs/brand/lang/tr.svg" alt="Türkçe" height="32"></a> <a href="README.ru.md"><img src="../../docs/brand/lang/ru.svg" alt="Русский" height="32"></a> <a href="README.uk.md"><img src="../../docs/brand/lang/uk.svg" alt="Українська" height="32"></a><br>
  <a href="README.ar.md"><img src="../../docs/brand/lang/ar.svg" alt="العربية" height="32"></a> <a href="README.ja.md"><img src="../../docs/brand/lang/ja.svg" alt="日本語" height="32"></a> <a href="README.ko.md"><img src="../../docs/brand/lang/ko.svg" alt="한국어" height="32"></a> <a href="README.zh.md"><img src="../../docs/brand/lang/zh.svg" alt="简体中文" height="32"></a> <a href="README.zh-TW.md"><img src="../../docs/brand/lang/zh-TW.svg" alt="繁體中文" height="32"></a>
</p>

<p align="center"><b>O mesmo Windows. Sangue novo.</b><br>A barra de tarefas, o Explorador de Arquivos, a pesquisa, as Configurações e o Gerenciador de Tarefas refeitos em Rust: nativos, leves e reversíveis. Sem .NET nem Electron. Inclui otimização: menos processos em segundo plano, e dá para desfazer.</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-E2382D?style=flat-square&labelColor=0D0D10" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-E2382D?style=flat-square&labelColor=0D0D10&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-E2382D?style=flat-square&labelColor=0D0D10" alt="No .NET, no Electron">
  <img src="https://img.shields.io/badge/languages-15-E2382D?style=flat-square&labelColor=0D0D10" alt="15">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-E2382D?style=flat-square&labelColor=0D0D10" alt="MIT | Apache-2.0">
</p>
<p align="center"><a href="#look"><b>Capturas de tela</b></a> · <a href="#features"><b>Recursos</b></a> · <a href="#speed"><b>Otimização</b></a> · <a href="#new"><b>Novidades</b></a> · <a href="#install"><b>Instalar</b></a> · <a href="#remove"><b>Remover</b></a> · <a href="#faq"><b>Dúvidas</b></a></p>

<h2 id="look">Capturas de tela</h2>

<p align="center"><img src="../../docs/brand/desktop.png" alt="A área de trabalho" width="100%"><br><sub><b>A área de trabalho</b></sub></p>
<table>
<tr>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/settings.webp" alt="Configurações"><br><sub><b>Configurações</b></sub></td>
<td width="50%" align="center" valign="top"><img src="../../docs/brand/task-manager.webp" alt="Gerenciador de Tarefas"><br><sub><b>Gerenciador de Tarefas</b></sub></td>
</tr>
</table>
<p align="center"><sub>Janelas reais do WinBlood com dados de exemplo, reunidas em uma só imagem.</sub></p>

<h2 id="features">Recursos</h2>

<table>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/topbar.png" width="40" alt=""><br><b>Barra de tarefas</b><br>Menu Iniciar, bandeja, configurações rápidas, notificações e o que está tocando agora.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/files.png" width="40" alt=""><br><b>Explorador de Arquivos</b><br>Abas, painel de detalhes e suporte a ZIP já incluído. Também mostra a área de trabalho.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/search.png" width="40" alt=""><br><b>Pesquisa</b><br>Pressione <kbd>Alt</kbd>+<kbd>Space</kbd> para encontrar programas e arquivos. Cada programa aparece uma vez só.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="../../docs/brand/icons/settings.png" width="40" alt=""><br><b>Configurações</b><br>Tela, som, rede, aplicativos, papéis de parede e temas em uma só janela.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tasks.png" width="40" alt=""><br><b>Gerenciador de Tarefas</b><br>Processos, gráficos, programas de inicialização e ajustes de velocidade que você pode desfazer.</td>
<td width="33%" valign="top"><img src="../../docs/brand/icons/tools.png" width="40" alt=""><br><b>Ferramentas</b><br>Mapa do disco, visualizador de fotos, Bloco de Notas, Calculadora, reprodutor de mídia e mais.</td>
</tr>
</table>
<p align="center"><a href="../../docs/components.md"><b>Veja todos os componentes e o que cada um muda no Windows</b></a></p>

<h2 id="speed">Otimização</h2>

O instalador tem uma opção de **Otimização**, já marcada na primeira instalação. Ela ativa tudo da primeira lista. Cada item também tem seu próprio botão no Gerenciador de Tarefas, na página **Velocidade**.

<p align="center"><img src="../../docs/brand/optimization.webp" alt="Cada otimização tem um botão e explica o que faz" width="85%"><br><sub><b>Cada otimização tem um botão e explica o que faz</b></sub></p>

<table>
<tr>
<td width="50%" valign="top"><b>Ativado ao instalar</b><ul><li><b>Menos processos do Windows:</b> os serviços compartilham processos em vez de usar um para cada. Nenhum serviço é desligado.</li><li><b>Segundo plano mais calmo:</b> programas minimizados cedem a vez, apps da Store fechados continuam fechados, e o Chrome e o Brave fecham de verdade.</li><li><b>Memória quando falta:</b> o cache de arquivos é limpo quando quase não há memória livre, o que pode reduzir travadinhas.</li><li><b>Menos atualizadores:</b> o <code>winget</code>, uma vez por semana, substitui os da Adobe, Dropbox, Zoom e outros.</li><li><b>Menos trabalho de disco e menos anúncios:</b> o NTFS evita gravações desnecessárias e cerca de 170 domínios de anúncios e rastreio são bloqueados.</li></ul></td>
<td width="50%" valign="top"><b>Desligado até você escolher</b><ul><li><b>Perfil Jogo:</b> enquanto está ativo, Windows Update, impressão e telemetria param, e OneDrive, Teams e programas parecidos são fechados.</li><li><b>Fechar sobras:</b> fecha Steam, Epic, Riot, Battle.net e outros launchers sem janela e sem jogo aberto.</li><li><b>Desligar VBS e integridade de memória:</b> pode aumentar o FPS, mas reduz a proteção do Windows.</li><li><b>Exclusões do Defender:</b> os jogos carregam sem verificação, mas o Defender deixa de checar essas pastas.</li></ul></td>
</tr>
</table>

<h3>Vou ter mais FPS?</h3>

Depende do seu PC. O FPS vem principalmente da placa de vídeo e do processador. Fechar o que roda em segundo plano ajuda mais quando o processador ou a memória estão no limite, e aí você pode notar menos travadinhas, mais do que um número muito maior. Desligar o VBS deu cerca de 5% a mais de FPS em média em [um teste do Tom's Hardware](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090), e perto de 10% em alguns jogos. Não medimos o FPS com o WinBlood, então não prometemos um número.

> [!NOTE]
> Reinicie depois de instalar para tudo valer. O controle da memória e do segundo plano precisa da barra do WinBlood. Remover **Otimização** no instalador restaura os valores anteriores do Windows.

<h2 id="new">O que o WinBlood acrescenta ao WinRust</h2>

- **Visual próprio:** vermelho no preto em todas as janelas principais, desde a primeira vez que você abre.
- **Áreas de trabalho virtuais:** crie, alterne e organize direto da barra.
- **Uma pesquisa mais limpa:** sem programas repetidos, e `cmd` funciona em qualquer idioma do Windows.
- **Um player de música melhor:** mostra o título e o tempo, e fica no lugar.
- **Mais ajustes de velocidade:** feche o que os launchers de jogos e os navegadores deixam rodando.
- **Correções:** prévias de janelas, cliques no papel de parede, controles deslizantes e capturas de tela.

<h2 id="install">Instalar</h2>

> [!WARNING]
> O WinBlood substitui partes da área de trabalho do Windows. Faça um backup antes. O instalador não é assinado, então o Windows pode mostrar um aviso.

1. Baixe o `WinBlood.exe` em [Releases](../../../../releases).
2. Abra. Se o Windows mostrar um aviso azul, escolha **Mais informações** e depois **Executar assim mesmo**.
3. Escolha as partes que quiser e clique em **Instalar**.

Só está curioso? Escolha **Testar por 15 minutos sem instalar**.

<details>
<summary><b>Compilar você mesmo</b></summary>
<br>

1. Instale o [Rust](https://rustup.rs) 1.95 ou mais recente e o [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) com **Desenvolvimento para desktop com C++**.
2. Abra o PowerShell e execute:

   ```powershell
   git clone https://github.com/devzekk/WinBlood.git
   cd WinBlood
   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
   ```

3. Abra `target\release\WinBlood.exe`, escolha as partes que quiser e clique em **Instalar**.

</details>

<h2 id="remove">Remover</h2>

Abra o instalador e escolha **Remover a WinBlood**. Ele restaura os valores do Windows que foram alterados. A única coisa que não dá para desfazer é a remoção opcional dos aplicativos do próprio Windows.

> [!TIP]
> A barra de tarefas sumiu? Pressione <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Del</kbd>, abra o Gerenciador de Tarefas, escolha **Executar nova tarefa** e digite `explorer.exe`.

<h2 id="faq">Perguntas frequentes</h2>

<details>
<summary><b>Posso usar o WinRust e o WinBlood juntos?</b></summary>
<br>
Não, eles usam as mesmas pastas. Se você instalar o WinBlood por cima do WinRust, suas configurações são mantidas.
<br><br>
</details>
<details>
<summary><b>Posso manter a barra de tarefas normal do Windows?</b></summary>
<br>
Sim. Instale só as outras partes, como as Configurações ou o visualizador de fotos.
<br><br>
</details>
<details>
<summary><b>Como eu atualizo?</b></summary>
<br>
Baixe o novo <code>WinBlood.exe</code> e abra.
<br><br>
</details>
<details>
<summary><b>O programa está no meu idioma?</b></summary>
<br>
Ele fala 15 idiomas e abre no idioma do seu Windows. Os textos que ainda não foram traduzidos aparecem em inglês.
<br><br>
</details>

<h2 id="credits">Créditos e licença</h2>

O WinBlood é uma versão modificada do [WinRust](https://github.com/HuhDept/WinRust), de Lemxy (HuhDept) e [seus colaboradores](https://github.com/HuhDept/WinRust/graphs/contributors), que escreveram a maior parte dele. É um projeto independente, sem endosso do WinRust. Por favor, relate os problemas do WinBlood aqui.

Licença: [MIT](../../LICENSE-MIT) ou [Apache-2.0](../../LICENSE-APACHE), à sua escolha. Windows é uma marca registrada da Microsoft.
