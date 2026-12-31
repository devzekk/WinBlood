//! Страница «Ускорение»: профили «Игра»/«Работа», кэш памяти, лишние процессы оболочки и группы debloat
//! (апдейтеры, исключения Defender, NTFS, блокировка рекламы в hosts, фоновая работа, VBS). Всё обратимо; долгие действия идут в фоновом потоке,
//! результат забирает такт окна (`take_done`).
use std::{
    fs,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::Command,
    sync::Mutex,
};

mod leftovers;
mod profiles;
mod shell;

#[cfg(test)]
pub use profiles::parse_profile;
use profiles::{active_profile, donor_pids, profile_off, profile_on};
use shell::{shell_any_blocked, shell_blocked, shell_set};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Id {
    Game,
    Work,
    Leftovers,
    Services,
    MemNow,
    MemAuto,
    Calm,
    Shell,
    Updaters,
    Defender,
    Ntfs,
    Dns,
    Background,
    Vbs,
    Browsers,
    Extras,
}

pub const ALL: [Id; 16] = [Id::Leftovers, Id::Services, Id::Game, Id::Work, Id::MemNow, Id::MemAuto, Id::Calm, Id::Shell, Id::Updaters, Id::Defender, Id::Ntfs, Id::Dns, Id::Background, Id::Browsers, Id::Extras, Id::Vbs];

impl Id {
    pub fn key(self) -> &'static str {
        match self {
            Id::Game => "game",
            Id::Work => "work",
            Id::Leftovers => "leftovers",
            Id::Services => "services",
            Id::MemNow => "memnow",
            Id::MemAuto => "memauto",
            Id::Calm => "calm",
            Id::Shell => "shell",
            Id::Updaters => "updaters",
            Id::Defender => "defender",
            Id::Ntfs => "ntfs",
            Id::Dns => "dns",
            Id::Background => "background",
            Id::Vbs => "vbs",
            Id::Browsers => "browsers",
            Id::Extras => "extras",
        }
    }
    pub fn from_key(k: &str) -> Option<Id> {
        ALL.iter().copied().find(|i| i.key() == k)
    }
    pub fn title(self) -> &'static str {
        match self {
            Id::Game => t!("Профиль «Игра»", "'Game' profile", ar: "ملف 'الألعاب'", ja: "「ゲーム」プロファイル", pt: "Perfil 'Jogo'", zh: "「游戏」配置", es: "Perfil «Juego»", de: "Profil „Spiel“", fr: "Profil « Jeu »", tr: "'Oyun' profili", tw: "「遊戲」設定檔", uk: "Профіль «Гра»", pl: "Profil „Gra”"),
            Id::Work => t!("Профиль «Работа»", "'Work' profile", ar: "ملف 'العمل'", ja: "「作業」プロファイル", pt: "Perfil 'Trabalho'", zh: "「工作」配置", es: "Perfil «Trabajo»", de: "Profil „Arbeit“", fr: "Profil « Travail »", tr: "'İş' profili", tw: "「工作」設定檔", uk: "Профіль «Робота»", pl: "Profil „Praca”"),
            Id::Leftovers => t!("Закрыть оставшиеся процессы программ", "Close leftover processes", ar: "إغلاق العمليات المتبقية", ja: "残ったプロセスを終了", pt: "Fechar processos que sobraram", zh: "关闭残留进程", es: "Cerrar procesos sobrantes", de: "Übrig gebliebene Prozesse beenden", fr: "Fermer les processus restants", tr: "Kalan işlemleri kapat", tw: "關閉殘留處理程序", uk: "Закрити зайві процеси", pl: "Zamknij pozostałe procesy"),
            Id::Services => t!("Объединить службы Windows", "Group Windows services", ar: "تجميع خدمات Windows", ja: "Windows サービスをまとめる", pt: "Agrupar serviços do Windows", zh: "合并 Windows 服务", es: "Agrupar servicios de Windows", de: "Windows-Dienste zusammenfassen", fr: "Regrouper les services Windows", tr: "Windows hizmetlerini grupla", tw: "合併 Windows 服務", uk: "Об'єднати служби Windows", pl: "Grupuj usługi Windows"),
            Id::Browsers => t!("Браузеры не работают после закрытия", "Browsers quit when closed", ar: "إنهاء المتصفحات عند إغلاقها", ja: "閉じたらブラウザーを終了", pt: "Encerrar os navegadores ao fechar", zh: "关闭窗口后退出浏览器", es: "Cerrar del todo los navegadores", de: "Browser beim Schließen ganz beenden", fr: "Quitter vraiment les navigateurs à la fermeture", tr: "Tarayıcılar kapatılınca tamamen kapansın", tw: "關閉視窗後結束瀏覽器", uk: "Браузери не працюють після закриття", pl: "Przeglądarki kończą pracę po zamknięciu"),
            Id::Extras => t!("Редко нужные службы — по запросу", "Rarely used services on request", ar: "الخدمات قليلة الاستخدام عند الطلب", ja: "あまり使わないサービスは必要なときだけ", pt: "Serviços pouco usados só quando necessário", zh: "少用的服务按需启动", es: "Servicios poco usados, solo si hacen falta", de: "Selten genutzte Dienste nur bei Bedarf", fr: "Services peu utilisés à la demande", tr: "Az kullanılan hizmetler gerektiğinde", tw: "少用的服務依需求啟動", uk: "Рідко потрібні служби — на запит", pl: "Rzadko używane usługi na żądanie"),
            Id::MemNow => t!("Очистить кэш памяти сейчас", "Clear memory cache now", ar: "مسح مخزن الذاكرة المؤقت الآن", ja: "メモリ キャッシュを今すぐクリア", pt: "Limpar o cache de memória agora", zh: "立即清理内存缓存", es: "Vaciar la caché de memoria ahora", de: "Arbeitsspeicher-Cache jetzt leeren", fr: "Vider le cache mémoire maintenant", tr: "Bellek önbelleğini şimdi temizle", tw: "立即清除記憶體快取", uk: "Очистити кеш пам'яті зараз", pl: "Wyczyść pamięć podręczną RAM teraz"),
            Id::MemAuto => t!("Очищать кэш памяти при нехватке", "Clear memory cache when it runs short", ar: "مسح مخزن الذاكرة المؤقت عند نقصها", ja: "メモリ不足時にメモリ キャッシュをクリア", pt: "Limpar o cache de memória quando ele ficar escasso", zh: "内存不足时清理内存缓存", es: "Vaciar la caché de memoria cuando falte", de: "Arbeitsspeicher-Cache leeren, wenn der Speicher knapp wird", fr: "Vider le cache mémoire lorsque la mémoire disponible devient insuffisante", tr: "Bellek azalınca önbelleği temizle", tw: "記憶體不足時自動清除快取", uk: "Очищувати кеш пам'яті за нестачі", pl: "Czyść pamięć podręczną RAM, gdy zaczyna jej brakować"),
            Id::Calm => t!("Умный фон", "Quiet background programs", ar: "برامج خلفية هادئة", ja: "バックグラウンドのプログラムを抑える", pt: "Programas em segundo plano discretos", zh: "安静的后台程序", es: "Segundo plano inteligente", de: "Ruhige Hintergrundprogramme", fr: "Programmes discrets en arrière-plan", tr: "Sessiz arka plan programları", tw: "安靜的背景程式", uk: "Розумний фон", pl: "Wyciszaj programy w tle"),
            Id::Shell => t!("Не запускать лишние процессы оболочки", "Block unneeded shell processes", ar: "حظر عمليات الواجهة غير اللازمة", ja: "不要なシェル プロセスをブロック", pt: "Bloquear processos de shell desnecessários", zh: "阻止不需要的外壳进程", es: "Bloquear procesos innecesarios del escritorio de Windows", de: "Unnötige Shell-Prozesse blockieren", fr: "Bloquer les processus shell inutiles", tr: "Gereksiz kabuk işlemlerini engelle", tw: "封鎖不需要的殼層處理程序", uk: "Не запускати зайві процеси оболонки", pl: "Blokuj zbędne procesy powłoki"),
            Id::Updaters => t!("Один обновлятор через winget", "One updater through winget", ar: "محدّث واحد عبر winget", ja: "winget による一括アップデーター", pt: "Um único atualizador via winget", zh: "通过 winget 统一更新", es: "Un solo actualizador mediante winget", de: "Ein Updater über winget", fr: "Un seul programme de mise à jour via winget", tr: "winget ile tek güncelleyici", tw: "透過 winget 統一更新", uk: "Один засіб оновлення через winget", pl: "Jeden aktualizator przez winget"),
            Id::Defender => t!("Исключения Defender для сборок и игр", "Defender exclusions for builds and games", ar: "استثناءات Defender للبناء والألعاب", ja: "ビルドとゲーム用の Defender 除外", pt: "Exclusões do Defender para compilações e jogos", zh: "为编译和游戏添加 Defender 排除项", es: "Exclusiones de Defender para compilaciones y juegos", de: "Defender-Ausnahmen für Builds und Spiele", fr: "Exclusions Defender pour les compilations et les jeux", tr: "Derleme ve oyunlar için Defender istisnaları", tw: "為建置與遊戲新增 Defender 排除項目", uk: "Виключення Defender для збірок та ігор", pl: "Wykluczenia Defendera dla kompilacji i gier"),
            Id::Ntfs => t!("Быстрее NTFS", "Faster NTFS", ar: "NTFS أسرع", ja: "高速 NTFS", pt: "NTFS mais rápido", zh: "加速 NTFS", es: "NTFS más rápido", de: "Schnelleres NTFS", fr: "NTFS plus rapide", tr: "Daha hızlı NTFS", tw: "加速 NTFS", uk: "Швидша NTFS", pl: "Szybszy NTFS"),
            Id::Dns => t!("Блокировать рекламу (hosts)", "Block ads (hosts)", ar: "حظر الإعلانات (hosts)", ja: "広告をブロック (hosts)", pt: "Bloquear anúncios (hosts)", zh: "拦截广告（hosts）", es: "Bloquear anuncios (hosts)", de: "Werbung blockieren (hosts)", fr: "Bloquer les publicités (fichier hosts)", tr: "Reklamları engelle (hosts)", tw: "封鎖廣告（hosts）", uk: "Блокувати рекламу (hosts)", pl: "Blokuj reklamy (hosts)"),
            Id::Background => t!("Меньше фоновой работы", "Less background work", ar: "عمل أقل في الخلفية", ja: "バックグラウンド処理を減らす", pt: "Menos trabalho em segundo plano", zh: "减少后台活动", es: "Menos trabajo en segundo plano", de: "Weniger Hintergrundarbeit", fr: "Réduire les tâches en arrière-plan", tr: "Arka planda daha az işlem", tw: "減少背景作業", uk: "Менше фонової роботи", pl: "Mniej pracy w tle"),
            Id::Vbs => t!("Выключить VBS и целостность памяти", "Turn off VBS and memory integrity", ar: "إيقاف VBS وسلامة الذاكرة", ja: "VBS とメモリ整合性をオフ", pt: "Desligar VBS e integridade de memória", zh: "关闭 VBS 和内存完整性", es: "Desactivar VBS e integridad de memoria", de: "VBS und Speicherintegrität ausschalten", fr: "Désactiver VBS et l’intégrité de la mémoire", tr: "VBS ve bellek bütünlüğünü kapat", tw: "關閉 VBS 與記憶體完整性", uk: "Вимкнути VBS і цілісність пам'яті", pl: "Wyłącz VBS i integralność pamięci"),
        }
    }
    pub fn desc(self) -> &'static str {
        match self {
            Id::Game => t!("Останавливает Windows Update, BITS, оптимизацию доставки, печать, телеметрию; закрывает OneDrive, Teams, Dropbox, Google Drive, Phone Link, виджеты; пока профиль включён, фоновые программы, занявшие больше половины ядра, переходят в режим эффективности (нужна панель topbar). «Выключить» всё запускает обратно.", "Stops Windows Update, BITS, Delivery Optimization, printing, telemetry; closes OneDrive, Teams, Dropbox, Google Drive, Phone Link, widgets; while it is on, background programs that use over half a core get efficiency mode (needs the topbar). 'Disable' starts everything again.", ar: "يوقف Windows Update وBITS وDelivery Optimization والطباعة والقياس عن بُعد؛ ويغلق OneDrive وTeams وDropbox وGoogle Drive وPhone Link والأدوات؛ وأثناء عمله، تحصل برامج الخلفية التي تستخدم أكثر من نصف نواة على وضع الكفاءة (يحتاج topbar). و'تعطيل' يعيد تشغيل كل شيء.", ja: "Windows Update、BITS、配信の最適化、印刷、テレメトリを停止し、OneDrive、Teams、Dropbox、Google Drive、スマートフォン連携、ウィジェットを終了します。有効な間、コアの半分以上を使うバックグラウンドのプログラムは効率モードになります (topbar が必要)。「無効にする」とすべて再開します。", pt: "Para o Windows Update, o BITS, a Otimização de Entrega, a impressão e a telemetria; fecha OneDrive, Teams, Dropbox, Google Drive, Phone Link e widgets; enquanto ativo, programas em segundo plano que usam mais de meio núcleo entram no modo de eficiência (requer a topbar). 'Desativar' inicia tudo de novo.", zh: "停止 Windows Update、BITS、传递优化、打印、遥测；关闭 OneDrive、Teams、Dropbox、Google Drive、手机连接、小组件；开启期间，占用超过半个核心的后台程序会进入效率模式（需要 topbar）。「禁用」会重新启动所有项目。", es: "Detiene Windows Update, BITS, Optimización de distribución, la impresión y la telemetría; cierra OneDrive, Teams, Dropbox, Google Drive, Vínculo móvil y los widgets; mientras está activo, los programas en segundo plano que usan más de medio núcleo pasan al modo de eficiencia (necesita topbar). «Deshabilitar» lo vuelve a iniciar todo.", de: "Beendet Windows Update, BITS, Übermittlungsoptimierung, Drucken und Telemetrie; schließt OneDrive, Teams, Dropbox, Google Drive, Phone Link und Widgets; solange das Profil aktiv ist, erhalten Hintergrundprogramme, die mehr als einen halben Kern nutzen, den Effizienzmodus (erfordert topbar). „Deaktivieren“ startet alles wieder.", fr: "Arrête Windows Update, BITS, Delivery Optimization, l’impression et la télémétrie ; ferme OneDrive, Teams, Dropbox, Google Drive, Phone Link et les widgets. Tant que cette option est activée, les programmes en arrière-plan qui utilisent plus d’un demi-cœur passent en mode efficacité (nécessite la topbar). « Désactiver » redémarre tous les services et programmes.", tr: "Windows Update, BITS, Teslim İyileştirme, yazdırma ve telemetriyi durdurur; OneDrive, Teams, Dropbox, Google Drive, Telefon Bağlantısı ve widget'ları kapatır. Açıkken yarım çekirdekten fazla kullanan arka plan programları verimlilik moduna alınır (topbar gerekir). 'Devre dışı bırak' her şeyi yeniden başlatır.", tw: "停止 Windows Update、BITS、傳遞最佳化、列印與遙測；關閉 OneDrive、Teams、Dropbox、Google Drive、手機連結與小工具；開啟期間，使用超過半個核心的背景程式會套用效率模式（需搭配 topbar）。按一下「停用」會重新啟動所有項目。", uk: "Зупиняє Windows Update, BITS, оптимізацію доставки, друк, телеметрію; закриває OneDrive, Teams, Dropbox, Google Drive, Phone Link, віджети; поки профіль увімкнено, фонові програми, що займають понад половину ядра, переходять у режим ефективності (потрібна панель topbar). «Вимкнути» запускає все назад.", pl: "Zatrzymuje Windows Update, BITS, Optymalizację dostarczania, drukowanie i telemetrię; zamyka OneDrive, Teams, Dropbox, Google Drive, Łącze z telefonem i widżety; gdy jest włączony, programy w tle zużywające ponad pół rdzenia przechodzą w tryb wydajności (wymaga topbar). „Wyłącz” uruchamia wszystko ponownie."),
            Id::Work => t!("Закрывает Steam, Epic, Battle.net, EA, Ubisoft, GOG, Overwolf, Xbox и Game Bar, останавливает их службы. «Выключить» запускает лаунчеры обратно.", "Closes Steam, Epic, Battle.net, EA, Ubisoft, GOG, Overwolf, Xbox and Game Bar, stops their services. 'Disable' starts the launchers again.", ar: "يغلق Steam وEpic وBattle.net وEA وUbisoft وGOG وOverwolf وXbox وGame Bar، ويوقف خدماتها. و'تعطيل' يعيد تشغيل المشغّلات.", ja: "Steam、Epic、Battle.net、EA、Ubisoft、GOG、Overwolf、Xbox、Game Bar を終了し、それらのサービスを停止します。「無効にする」とランチャーを再び起動します。", pt: "Fecha Steam, Epic, Battle.net, EA, Ubisoft, GOG, Overwolf, Xbox e Game Bar e para os serviços deles. 'Desativar' inicia os lançadores de novo.", zh: "关闭 Steam、Epic、Battle.net、EA、Ubisoft、GOG、Overwolf、Xbox 和 Game Bar，并停止其服务。「禁用」会重新启动这些启动器。", es: "Cierra Steam, Epic, Battle.net, EA, Ubisoft, GOG, Overwolf, Xbox y Game Bar, y detiene sus servicios. «Deshabilitar» vuelve a abrir los lanzadores.", de: "Schließt Steam, Epic, Battle.net, EA, Ubisoft, GOG, Overwolf, Xbox und Game Bar und beendet deren Dienste. „Deaktivieren“ startet die Launcher wieder.", fr: "Ferme Steam, Epic, Battle.net, EA, Ubisoft, GOG, Overwolf, Xbox et Game Bar, et arrête leurs services. « Désactiver » relance les lanceurs.", tr: "Steam, Epic, Battle.net, EA, Ubisoft, GOG, Overwolf, Xbox ve Game Bar'ı kapatıp hizmetlerini durdurur. 'Devre dışı bırak' başlatıcıları geri açar.", tw: "關閉 Steam、Epic、Battle.net、EA、Ubisoft、GOG、Overwolf、Xbox 與 Game Bar，並停止其相關服務。按一下「停用」會重新啟動這些啟動器。", uk: "Закриває Steam, Epic, Battle.net, EA, Ubisoft, GOG, Overwolf, Xbox та Game Bar, зупиняє їхні служби. «Вимкнути» запускає лаунчери знову.", pl: "Zamyka Steam, Epic, Battle.net, EA, Ubisoft, GOG, Overwolf, Xbox i Game Bar, zatrzymuje ich usługi. „Wyłącz” uruchamia launchery ponownie."),
            Id::Leftovers => t!("Закрывает Epic, Battle.net, Riot, Steam, EA, Ubisoft, GOG, Overwolf и LDPlayer, если у них нет открытых окон и запущенных игр. Процессы Windows, антивирус и античит не трогает. Загрузки игр в этих программах прервутся.", "Closes Epic, Battle.net, Riot, Steam, EA, Ubisoft, GOG, Overwolf and LDPlayer when they have no open window and no game running. Leaves Windows, antivirus and anti-cheat processes alone. Game downloads in those programs stop.", ar: "يغلق Epic وBattle.net وRiot وSteam وEA وUbisoft وGOG وOverwolf وLDPlayer إذا لم تكن لها نافذة مفتوحة أو لعبة قيد التشغيل. لا يمس عمليات Windows أو مكافحة الفيروسات أو مكافحة الغش. تتوقف تنزيلات الألعاب في هذه البرامج.", ja: "Epic、Battle.net、Riot、Steam、EA、Ubisoft、GOG、Overwolf、LDPlayer を、開いているウィンドウも実行中のゲームもないときに終了します。Windows、ウイルス対策、チート対策のプロセスには触れません。これらのアプリでのゲームのダウンロードは中断されます。", pt: "Fecha Epic, Battle.net, Riot, Steam, EA, Ubisoft, GOG, Overwolf e LDPlayer quando não têm janela aberta nem jogo em execução. Não mexe no Windows, no antivírus nem no anti-cheat. Os downloads de jogos nesses programas são interrompidos.", zh: "在没有打开的窗口且没有运行中的游戏时，关闭 Epic、Battle.net、Riot、Steam、EA、Ubisoft、GOG、Overwolf 和 LDPlayer。不影响 Windows、杀毒软件和反作弊进程。这些程序中的游戏下载会中断。", es: "Cierra Epic, Battle.net, Riot, Steam, EA, Ubisoft, GOG, Overwolf y LDPlayer si no tienen ventanas abiertas ni juegos en marcha. No toca Windows, el antivirus ni el antitrampas. Se interrumpen las descargas de juegos de esos programas.", de: "Beendet Epic, Battle.net, Riot, Steam, EA, Ubisoft, GOG, Overwolf und LDPlayer, wenn sie kein offenes Fenster haben und kein Spiel läuft. Windows, Virenschutz und Anti-Cheat bleiben unberührt. Spieledownloads in diesen Programmen werden unterbrochen.", fr: "Ferme Epic, Battle.net, Riot, Steam, EA, Ubisoft, GOG, Overwolf et LDPlayer s’ils n’ont aucune fenêtre ouverte ni jeu en cours. Ne touche ni à Windows, ni à l’antivirus, ni à l’anti-triche. Les téléchargements de jeux dans ces programmes s’interrompent.", tr: "Açık penceresi ve çalışan oyunu yoksa Epic, Battle.net, Riot, Steam, EA, Ubisoft, GOG, Overwolf ve LDPlayer'ı kapatır. Windows, antivirüs ve hile koruması işlemlerine dokunmaz. Bu programlardaki oyun indirmeleri kesilir.", tw: "在沒有開啟的視窗且沒有執行中的遊戲時，關閉 Epic、Battle.net、Riot、Steam、EA、Ubisoft、GOG、Overwolf 和 LDPlayer。不影響 Windows、防毒軟體和反作弊處理程序。這些程式中的遊戲下載會中斷。", uk: "Закриває Epic, Battle.net, Riot, Steam, EA, Ubisoft, GOG, Overwolf і LDPlayer, якщо в них немає відкритих вікон і запущених ігор. Процеси Windows, антивірус і античит не чіпає. Завантаження ігор у цих програмах перерветься.", pl: "Zamyka Epic, Battle.net, Riot, Steam, EA, Ubisoft, GOG, Overwolf i LDPlayer, gdy nie mają otwartego okna ani uruchomionej gry. Nie rusza procesów Windows, antywirusa ani anty-cheata. Pobieranie gier w tych programach zostanie przerwane."),
            Id::Services => t!("Службы Windows работают в общих процессах svchost, и процессов становится намного меньше: в одном опубликованном тесте 126 вместо 224, у вас может быть иначе. Ни одна служба не отключается. Если одна служба упадёт, вместе с ней перезапустятся соседние. Действует после перезагрузки.", "Windows services share svchost processes, so there are far fewer of them: 126 instead of 224 in one published test, yours may differ. No service is turned off. If one service crashes, those sharing its process restart too. Takes effect after a reboot.", ar: "تتشارك خدمات Windows عمليات svchost، فيقل عددها كثيرًا: 126 بدلًا من 224 في اختبار منشور، وقد تختلف النتيجة لديك. لا تُعطَّل أي خدمة. إذا تعطلت خدمة، يُعاد تشغيل الخدمات التي تشاركها العملية. يسري بعد إعادة التشغيل.", ja: "Windows サービスが svchost プロセスを共有するため、プロセス数が大きく減ります。公開されたテストでは 224 から 126 になりましたが、結果は環境により異なります。サービスは無効になりません。1 つが停止すると、同じプロセスのサービスも再起動します。再起動後に有効になります。", pt: "Os serviços do Windows compartilham processos svchost, então há bem menos deles: 126 em vez de 224 em um teste publicado; no seu PC pode variar. Nenhum serviço é desligado. Se um falhar, os que dividem o processo com ele também reiniciam. Vale após reiniciar.", zh: "Windows 服务共用 svchost 进程，因此进程数会少很多：某次公开测试中从 224 个降到 126 个，你的结果可能不同。不会停用任何服务。若某个服务崩溃，同一进程中的其他服务也会重启。重启后生效。", es: "Los servicios de Windows comparten procesos svchost, así que hay muchos menos: en una prueba publicada bajaron de 224 a 126; en tu PC puede variar. No se desactiva ningún servicio. Si uno falla, también se reinician los que comparten su proceso. Surte efecto tras reiniciar.", de: "Windows-Dienste teilen sich svchost-Prozesse, daher gibt es deutlich weniger: 126 statt 224 in einem veröffentlichten Test, bei Ihnen kann es abweichen. Kein Dienst wird abgeschaltet. Stürzt ein Dienst ab, starten auch die im selben Prozess neu. Wirkt nach einem Neustart.", fr: "Les services Windows partagent des processus svchost, il y en a donc bien moins : 126 au lieu de 224 dans un test publié, le résultat peut varier chez vous. Aucun service n’est désactivé. Si l’un plante, ceux du même processus redémarrent aussi. Prend effet après redémarrage.", tr: "Windows hizmetleri svchost işlemlerini paylaşır, bu yüzden sayıları çok azalır: yayımlanan bir testte 224 yerine 126; sizde farklı olabilir. Hiçbir hizmet kapatılmaz. Biri çökerse aynı işlemi paylaşanlar da yeniden başlar. Yeniden başlatınca uygulanır.", tw: "Windows 服務共用 svchost 處理程序，因此數量會少很多：某次公開測試中從 224 個降到 126 個，您的結果可能不同。不會停用任何服務。若某個服務當掉，同一處理程序中的其他服務也會重新啟動。重新開機後生效。", uk: "Служби Windows працюють у спільних процесах svchost, тож процесів стає значно менше: в одному опублікованому тесті 126 замість 224, у вас може бути інакше. Жодна служба не вимикається. Якщо одна впаде, перезапустяться й сусідні. Діє після перезавантаження.", pl: "Usługi Windows współdzielą procesy svchost, więc jest ich znacznie mniej: 126 zamiast 224 w opublikowanym teście, u Ciebie może być inaczej. Żadna usługa nie jest wyłączana. Gdy jedna ulegnie awarii, uruchomią się ponownie też te z tego samego procesu. Działa po ponownym uruchomieniu."),
            Id::Browsers => t!("Brave и Chrome не остаются в памяти после закрытия последнего окна. Уведомления сайтов приходят, только пока браузер открыт. В его настройках появится надпись, что им управляет организация: это из-за этого параметра.", "Brave and Chrome do not stay in memory after their last window closes. Website notifications arrive only while the browser is open. Its settings will say it is managed by an organization: that is this option.", ar: "لا يبقى Brave وChrome في الذاكرة بعد إغلاق آخر نافذة. تصل إشعارات المواقع فقط والمتصفح مفتوح. ستظهر في إعداداته عبارة أنه مُدار من مؤسسة: سببها هذا الخيار.", ja: "Brave と Chrome は最後のウィンドウを閉じるとメモリに残りません。サイトの通知はブラウザーを開いている間だけ届きます。設定に「組織によって管理されています」と表示されますが、このオプションによるものです。", pt: "O Brave e o Chrome não ficam na memória depois de fechar a última janela. As notificações de sites só chegam com o navegador aberto. Nas configurações aparecerá que ele é gerenciado por uma organização: é por causa desta opção.", zh: "关闭最后一个窗口后，Brave 和 Chrome 不会留在内存中。只有浏览器打开时才会收到网站通知。其设置中会显示“由组织管理”，这是此选项造成的。", es: "Brave y Chrome no se quedan en memoria al cerrar su última ventana. Los avisos de las webs solo llegan con el navegador abierto. En sus ajustes verás que lo «administra una organización»: es por esta opción.", de: "Brave und Chrome bleiben nach dem Schließen des letzten Fensters nicht im Speicher. Website-Benachrichtigungen kommen nur bei geöffnetem Browser an. In dessen Einstellungen steht dann, dass er von einer Organisation verwaltet wird: Das liegt an dieser Option.", fr: "Brave et Chrome ne restent pas en mémoire après la fermeture de leur dernière fenêtre. Les notifications des sites n’arrivent que lorsque le navigateur est ouvert. Ses paramètres indiqueront qu’il est géré par une organisation : c’est dû à cette option.", tr: "Brave ve Chrome son pencereleri kapandıktan sonra bellekte kalmaz. Site bildirimleri yalnızca tarayıcı açıkken gelir. Ayarlarında bir kuruluş tarafından yönetildiği yazar: nedeni bu seçenektir.", tw: "關閉最後一個視窗後，Brave 和 Chrome 不會留在記憶體中。只有瀏覽器開啟時才會收到網站通知。其設定中會顯示「由貴機構管理」，這是此選項造成的。", uk: "Brave і Chrome не залишаються в пам'яті після закриття останнього вікна. Сповіщення сайтів надходять, лише поки браузер відкритий. У його налаштуваннях з'явиться напис, що ним керує організація: це через цей параметр.", pl: "Brave i Chrome nie zostają w pamięci po zamknięciu ostatniego okna. Powiadomienia stron przychodzą tylko przy otwartej przeglądarce. W jej ustawieniach pojawi się informacja, że zarządza nią organizacja: to przez tę opcję."),
            Id::Extras => t!("Службы сканера, корпусов MSI и Google Play Игр не запускаются вместе с Windows. Не включайте, если у вас есть сканер или MSI Center управляет вентиляторами корпуса.", "The scanner, MSI case and Google Play Games services do not start with Windows. Leave this off if you have a scanner or MSI Center controls your case fans.", ar: "لا تبدأ خدمات الماسح الضوئي وصناديق MSI وألعاب Google Play مع Windows. اتركه متوقفًا إن كان لديك ماسح ضوئي أو كان MSI Center يتحكم بمراوح الصندوق.", ja: "スキャナー、MSI ケース、Google Play Games のサービスは Windows と同時に起動しません。スキャナーがある場合や MSI Center でケースファンを制御している場合はオフのままにしてください。", pt: "Os serviços de scanner, gabinetes MSI e Google Play Games não iniciam com o Windows. Deixe desligado se você tem um scanner ou se o MSI Center controla as ventoinhas do gabinete.", zh: "扫描仪、MSI 机箱和 Google Play 游戏的服务不随 Windows 启动。如果你有扫描仪，或由 MSI Center 控制机箱风扇，请不要开启。", es: "Los servicios de escáner, cajas MSI y Google Play Games no arrancan con Windows. No la actives si tienes un escáner o si MSI Center controla los ventiladores de tu caja.", de: "Die Dienste für Scanner, MSI-Gehäuse und Google Play Spiele starten nicht mit Windows. Lassen Sie dies aus, wenn Sie einen Scanner haben oder MSI Center Ihre Gehäuselüfter steuert.", fr: "Les services du scanner, des boîtiers MSI et de Google Play Jeux ne démarrent pas avec Windows. Laissez désactivé si vous avez un scanner ou si MSI Center contrôle les ventilateurs du boîtier.", tr: "Tarayıcı, MSI kasa ve Google Play Games hizmetleri Windows ile başlamaz. Tarayıcınız varsa veya kasa fanlarını MSI Center yönetiyorsa kapalı bırakın.", tw: "掃描器、MSI 機殼和 Google Play 遊戲的服務不隨 Windows 啟動。如果您有掃描器，或由 MSI Center 控制機殼風扇，請勿開啟。", uk: "Служби сканера, корпусів MSI та Google Play Ігор не запускаються разом із Windows. Не вмикайте, якщо маєте сканер або MSI Center керує вентиляторами корпусу.", pl: "Usługi skanera, obudów MSI i Gier Google Play nie uruchamiają się z Windows. Nie włączaj, jeśli masz skaner lub MSI Center steruje wentylatorami obudowy."),
            Id::MemNow => t!("Сбрасывает список standby (кэш файлов, который никто не держит), как ISLC. Помогает от рывков в играх, когда свободной памяти нет.", "Drops the standby list (cached file data nobody holds), like ISLC. Helps against stutter in games when no memory is free.", ar: "يُسقط قائمة الاستعداد (بيانات ملفات مخزّنة مؤقتًا لا يمسكها أحد)، مثل ISLC. يساعد ضد التقطّع في الألعاب عندما لا توجد ذاكرة حرة.", ja: "ISLC のように、スタンバイ リスト (誰も使っていないキャッシュ済みのファイル データ) を破棄します。空きメモリがないときのゲームのカクつきに効果があります。", pt: "Descarta a lista de espera (dados de arquivos em cache que ninguém usa), como o ISLC. Ajuda contra engasgos em jogos quando não há memória livre.", zh: "清空备用列表（无人持有的缓存文件数据），类似 ISLC。在没有可用内存时有助于缓解游戏卡顿。", es: "Vacía la lista en espera (datos de archivos en caché que nadie usa), como ISLC. Ayuda contra los tirones en juegos cuando no queda memoria libre.", de: "Leert die Standby-Liste (zwischengespeicherte Dateidaten, die niemand hält), wie ISLC. Hilft gegen Ruckeln in Spielen, wenn kein Speicher frei ist.", fr: "Vide la liste d’attente (données de fichiers en cache non utilisées), comme ISLC. Réduit les saccades dans les jeux lorsque la mémoire libre est épuisée.", tr: "ISLC gibi standby listesini (kimsenin kullanmadığı önbellek verisi) temizler. Boş bellek azaldığında oyun takılmalarını azaltabilir.", tw: "清空待命清單（無人持有的快取檔案資料），類似 ISLC。當可用記憶體不足時，有助於減少遊戲卡頓。", uk: "Скидає список standby (кеш файлів, який ніхто не утримує), як ISLC. Допомагає від ривків в іграх, коли немає вільної пам'яті.", pl: "Opróżnia listę rezerwową (dane plików w pamięci podręcznej, których nikt nie używa), jak ISLC. Pomaga na przycięcia w grach, gdy brakuje wolnej pamięci."),
            Id::MemAuto => t!("Панель topbar каждые 10 с проверяет память и сбрасывает кэш, если свободно меньше 5% (не меньше 512 МБ), а кэш больше 1 ГБ; не чаще раза в минуту.", "The topbar checks memory every 10 s and drops the cache when less than 5% (at least 512 MB) is free and the cache holds over 1 GB; at most once a minute.", ar: "يفحص topbar الذاكرة كل 10 ثوانٍ ويفرّغ ذاكرة التخزين المؤقت عندما تقل الذاكرة الحرة عن 5% (512 MB على الأقل) وتحتوي الذاكرة المؤقتة على أكثر من 1 GB؛ مرة واحدة في الدقيقة كحد أقصى.", ja: "topbar は 10 秒ごとにメモリを確認し、空きが 5% (最低 512 MB) 未満でキャッシュが 1 GB を超えているときにキャッシュを破棄します。最大で 1 分に 1 回です。", pt: "A topbar verifica a memória a cada 10 s e descarta o cache quando há menos de 5% livre (no mínimo 512 MB) e o cache passa de 1 GB; no máximo uma vez por minuto.", zh: "topbar 每 10 秒检查一次内存，当可用内存低于 5%（至少 512 MB）且缓存超过 1 GB 时清理缓存；每分钟最多一次。", es: "La topbar revisa la memoria cada 10 s y vacía la caché cuando queda libre menos del 5% (al menos 512 MB) y la caché ocupa más de 1 GB; como mucho una vez por minuto.", de: "topbar prüft alle 10 s den Speicher und leert den Cache, wenn weniger als 5 % (mindestens 512 MB) frei sind und der Cache über 1 GB groß ist; höchstens einmal pro Minute.", fr: "La topbar vérifie la mémoire toutes les 10 s et vide le cache lorsqu’il reste moins de 5 % de mémoire libre (au moins 512 Mo) et que le cache dépasse 1 Go ; au maximum une fois par minute.", tr: "topbar belleği 10 saniyede bir kontrol eder; boş alan %5'in (en az 512 MB) altındaysa ve önbellek 1 GB'ı aşıyorsa en fazla dakikada bir temizler.", tw: "topbar 每 10 秒檢查一次記憶體，當可用記憶體低於 5%（至少 512 MB）且快取超過 1 GB 時自動清除快取；每分鐘最多執行一次。", uk: "Панель topbar кожні 10 с перевіряє пам'ять і скидає кеш, якщо вільно менше 5% (щонайменше 512 МБ), а кеш перевищує 1 ГБ; не частіше разу на хвилину.", pl: "topbar sprawdza pamięć co 10 s i opróżnia pamięć podręczną, gdy wolne jest mniej niż 5% (co najmniej 512 MB), a pamięć podręczna zajmuje ponad 1 GB; najwyżej raz na minutę."),
            Id::Calm => t!("Программы, у которых свёрнуты все окна, переходят в режим эффективности, и при нехватке памяти Windows забирает её сначала у них. Развернули окно: сразу полная скорость. Не трогает то, что играет или записывает звук, занято работой или сидит только в трее.", "Programs with all windows minimized get efficiency mode, and when memory runs short Windows takes it from them first. Restore a window and the program is at full speed at once. Leaves alone what plays or records sound, is busy working, or sits only in the tray.", ar: "البرامج التي صُغّرت كل نوافذها تنتقل إلى وضع الكفاءة، وعند نقص الذاكرة يأخذها Windows منها أولًا. عند استعادة النافذة يعود البرنامج فورًا إلى سرعته الكاملة. لا يمس ما يشغّل الصوت أو يسجّله، أو المشغول بالعمل، أو الموجود في علبة النظام فقط.", ja: "すべてのウィンドウを最小化したプログラムは効率モードになり、メモリ不足時には Windows がそこから先にメモリを回収します。ウィンドウを元に戻すとすぐに通常の速度に戻ります。音声を再生・録音中、処理中、またはトレイだけにあるプログラムには影響しません。", pt: "Programas com todas as janelas minimizadas entram no modo de eficiência e, quando falta memória, o Windows a retira primeiro deles. Ao restaurar a janela, o programa volta na hora à velocidade total. Não mexe no que reproduz ou grava som, está ocupado ou fica só na bandeja.", zh: "所有窗口都已最小化的程序会进入效率模式，内存不足时 Windows 会先从它们那里回收内存。还原窗口后立即恢复全速。不影响正在播放或录制声音、正在忙碌或仅在托盘中的程序。", es: "Los programas con todas las ventanas minimizadas pasan al modo de eficiencia y, si falta memoria, Windows se la quita primero a ellos. Al restaurar la ventana vuelven al instante a toda velocidad. No toca lo que reproduce o graba sonido, está ocupado o solo está en la bandeja.", de: "Programme, deren Fenster alle minimiert sind, wechseln in den Effizienzmodus, und bei knappem Speicher entzieht Windows ihnen zuerst Arbeitsspeicher. Beim Wiederherstellen des Fensters läuft das Programm sofort wieder mit voller Geschwindigkeit. Unberührt bleibt, was Ton abspielt oder aufnimmt, beschäftigt ist oder nur im Infobereich sitzt.", fr: "Les programmes dont toutes les fenêtres sont réduites passent en mode efficacité et, si la mémoire manque, Windows la reprend d’abord chez eux. Dès qu’une fenêtre est restaurée, le programme retrouve sa pleine vitesse. Sans effet sur ce qui lit ou enregistre du son, travaille ou n’est que dans la zone de notification.", tr: "Tüm pencereleri simge durumuna küçültülmüş programlar verimlilik moduna geçer ve bellek azalınca Windows önce onlardan alır. Pencere geri açılınca program hemen tam hıza döner. Ses çalan veya kaydeden, yoğun çalışan ya da yalnızca tepside duran programlara dokunmaz.", tw: "所有視窗皆已最小化的程式會進入效率模式，記憶體不足時 Windows 會先從它們回收記憶體。還原視窗後立即恢復全速。不影響正在播放或錄製聲音、忙碌中或僅在系統匣中的程式。", uk: "Програми, у яких згорнуто всі вікна, переходять у режим ефективності, і за нестачі пам'яті Windows забирає її спершу в них. Розгорнули вікно: одразу повна швидкість. Не чіпає те, що відтворює чи записує звук, зайняте роботою або є лише в треї.", pl: "Programy ze wszystkimi oknami zminimalizowanymi przechodzą w tryb wydajności, a gdy brakuje pamięci, Windows odbiera ją najpierw im. Po przywróceniu okna program od razu działa z pełną szybkością. Nie dotyczy programów, które odtwarzają lub nagrywają dźwięk, intensywnie pracują albo działają tylko w zasobniku."),
            Id::Shell => t!("Меню «Пуск» Windows, виджеты и Связь с телефоном не запускаются (их заменяет topbar). Уведомления и ввод текста не трогаются.", "The Windows Start menu, widgets and Phone Link do not start (topbar replaces them). Notifications and text input are not touched.", ar: "لا تبدأ قائمة ابدأ في Windows ولا الأدوات المصغّرة ولا Phone Link (يحل topbar محلها). لا يتم المساس بالإشعارات وإدخال النص.", ja: "Windows のスタート メニュー、ウィジェット、スマートフォン連携は起動しません (topbar が代わりを務めます)。通知とテキスト入力には影響しません。", pt: "O menu Iniciar do Windows, os widgets e o Phone Link não iniciam (a topbar os substitui). Notificações e entrada de texto não são afetadas.", zh: "Windows 开始菜单、小组件和手机连接不会启动（由 topbar 取代）。通知和文本输入不受影响。", es: "No se inician el menú Inicio de Windows, los widgets ni Vínculo móvil (la topbar los reemplaza). No se tocan las notificaciones ni la entrada de texto.", de: "Das Windows-Startmenü, Widgets und Phone Link starten nicht (topbar ersetzt sie). Benachrichtigungen und Texteingabe bleiben unberührt.", fr: "Le menu Démarrer de Windows, les widgets et Phone Link ne démarrent pas (la topbar les remplace). Les notifications et la saisie de texte ne sont pas affectées.", tr: "Windows Başlat menüsü, widget'lar ve Telefon Bağlantısı açılmaz (yerlerini topbar alır). Bildirimlere ve metin girişine dokunulmaz.", tw: "Windows 開始功能表、小工具與手機連結將不會啟動（由 topbar 取代）。通知與文字輸入不受影響。", uk: "Меню «Пуск» Windows, віджети та Зв'язок із телефоном не запускаються (їх замінює topbar). Сповіщення та введення тексту не зачіпаються.", pl: "Menu Start systemu Windows, widżety i Łącze z telefonem nie uruchamiają się (zastępuje je topbar). Powiadomienia i wprowadzanie tekstu pozostają nienaruszone."),
            Id::Updaters => t!("Отключает службы и задачи обновления Adobe, Mozilla, Dropbox, CCleaner, Opera, Apple, Zoom, OneDrive; раз в неделю winget обновляет все программы. Браузеры обновляются сами, как раньше.", "Disables updater services and tasks of Adobe, Mozilla, Dropbox, CCleaner, Opera, Apple, Zoom, OneDrive; winget updates every app once a week. Browsers keep updating themselves.", ar: "يعطّل خدمات ومهام محدّثات Adobe وMozilla وDropbox وCCleaner وOpera وApple وZoom وOneDrive؛ ويحدّث winget كل تطبيق مرة أسبوعيًا. وتواصل المتصفحات تحديث نفسها.", ja: "Adobe、Mozilla、Dropbox、CCleaner、Opera、Apple、Zoom、OneDrive のアップデーター サービスとタスクを無効にし、winget がすべてのアプリを週に 1 回更新します。ブラウザーは引き続き自動更新されます。", pt: "Desativa os serviços e tarefas de atualização de Adobe, Mozilla, Dropbox, CCleaner, Opera, Apple, Zoom e OneDrive; o winget atualiza todos os apps uma vez por semana. Os navegadores continuam se atualizando sozinhos.", zh: "禁用 Adobe、Mozilla、Dropbox、CCleaner、Opera、Apple、Zoom、OneDrive 的更新服务和任务；winget 每周更新一次所有应用。浏览器会自行更新。", es: "Desactiva los servicios y tareas de actualización de Adobe, Mozilla, Dropbox, CCleaner, Opera, Apple, Zoom y OneDrive; winget actualiza todas las apps una vez por semana. Los navegadores siguen actualizándose solos.", de: "Deaktiviert Updater-Dienste und -Aufgaben von Adobe, Mozilla, Dropbox, CCleaner, Opera, Apple, Zoom und OneDrive; winget aktualisiert alle Apps einmal pro Woche. Browser aktualisieren sich weiterhin selbst.", fr: "Désactive les services et tâches de mise à jour d’Adobe, Mozilla, Dropbox, CCleaner, Opera, Apple, Zoom et OneDrive ; winget met à jour chaque application une fois par semaine. Les navigateurs continuent à se mettre à jour eux-mêmes.", tr: "Adobe, Mozilla, Dropbox, CCleaner, Opera, Apple, Zoom ve OneDrive güncelleme hizmetleri/görevleri kapatılır; winget haftada bir tüm uygulamaları günceller. Tarayıcılar kendini güncellemeye devam eder.", tw: "停用 Adobe、Mozilla、Dropbox、CCleaner、Opera、Apple、Zoom、OneDrive 的更新服務與排程工作；改由 winget 每週統一更新所有應用程式。瀏覽器仍會自行更新。", uk: "Вимикає служби та завдання оновлення Adobe, Mozilla, Dropbox, CCleaner, Opera, Apple, Zoom, OneDrive; раз на тиждень winget оновлює всі програми. Браузери оновлюються самі, як раніше.", pl: "Wyłącza usługi i zadania aktualizatorów Adobe, Mozilla, Dropbox, CCleaner, Opera, Apple, Zoom, OneDrive; winget raz w tygodniu aktualizuje wszystkie aplikacje. Przeglądarki nadal aktualizują się same."),
            Id::Defender => t!("Defender перестаёт проверять кэши cargo, rustup, npm, pip, NuGet, Gradle и библиотеки Steam/Epic, а также cargo.exe и rustc.exe. Сборка и загрузка игр быстрее, но эти папки не сканируются.", "Defender stops scanning the caches of cargo, rustup, npm, pip, NuGet, Gradle and the Steam/Epic libraries, and cargo.exe and rustc.exe. Builds and game loading get faster, but those folders are not scanned.", ar: "يتوقف Defender عن فحص ذاكرات cargo وrustup وnpm وpip وNuGet وGradle المؤقتة ومكتبات Steam/Epic، وcargo.exe وrustc.exe. يصبح البناء وتحميل الألعاب أسرع، لكن تلك المجلدات لا تُفحص.", ja: "Defender は cargo、rustup、npm、pip、NuGet、Gradle、Steam/Epic ライブラリのキャッシュと、cargo.exe および rustc.exe のスキャンを停止します。ビルドとゲームの読み込みが速くなりますが、これらのフォルダーはスキャンされません。", pt: "O Defender deixa de verificar os caches de cargo, rustup, npm, pip, NuGet, Gradle e as bibliotecas do Steam/Epic, além de cargo.exe e rustc.exe. Compilações e carregamento de jogos ficam mais rápidos, mas essas pastas não são verificadas.", zh: "Defender 将不再扫描 cargo、rustup、npm、pip、NuGet、Gradle 的缓存以及 Steam/Epic 库，还有 cargo.exe 和 rustc.exe。编译和游戏加载会更快，但这些文件夹不会被扫描。", es: "Defender deja de analizar las cachés de cargo, rustup, npm, pip, NuGet y Gradle, las bibliotecas de Steam/Epic, y cargo.exe y rustc.exe. Las compilaciones y la carga de juegos se aceleran, pero esas carpetas no se analizan.", de: "Defender prüft die Caches von cargo, rustup, npm, pip, NuGet und Gradle sowie die Steam-/Epic-Bibliotheken und cargo.exe und rustc.exe nicht mehr. Builds und das Laden von Spielen werden schneller, aber diese Ordner werden nicht gescannt.", fr: "Defender cesse d’analyser les caches de cargo, rustup, npm, pip, NuGet et Gradle, les bibliothèques Steam/Epic, ainsi que cargo.exe et rustc.exe. Les compilations et le chargement des jeux sont plus rapides, mais ces dossiers ne sont plus analysés.", tr: "Defender; cargo, rustup, npm, pip, NuGet, Gradle önbelleklerini, Steam/Epic kitaplıklarını ve cargo.exe/rustc.exe dosyalarını taramaz. Derleme ve oyun açılışı hızlanabilir ama bu konumlar taranmaz.", tw: "Defender 將停止掃描 cargo、rustup、npm、pip、NuGet、Gradle 的快取、Steam/Epic 遊戲庫，以及 cargo.exe 與 rustc.exe。編譯與遊戲載入速度會更快，但這些資料夾將不會被掃描。", uk: "Defender перестає перевіряти кеші cargo, rustup, npm, pip, NuGet, Gradle і бібліотеки Steam/Epic, а також cargo.exe і rustc.exe. Збірка та запуск ігор прискорюються, але ці теки не скануються.", pl: "Defender przestaje skanować pamięci podręczne cargo, rustup, npm, pip, NuGet, Gradle i biblioteki Steam/Epic oraz cargo.exe i rustc.exe. Kompilacje i wczytywanie gier przyspieszają, ale te foldery nie są skanowane."),
            Id::Ntfs => t!("NTFS не пишет время последнего доступа при каждом чтении и не создаёт короткие имена 8.3. Действует после перезагрузки.", "NTFS stops writing the last-access time on every read and creating 8.3 short names. Takes effect after a reboot.", ar: "يتوقف NTFS عن كتابة وقت آخر وصول عند كل قراءة وإنشاء أسماء قصيرة 8.3. ويسري بعد إعادة التشغيل.", ja: "NTFS は読み取りのたびに最終アクセス日時を書き込むことと、8.3 形式の短い名前の作成をやめます。再起動後に有効になります。", pt: "O NTFS para de gravar o horário do último acesso a cada leitura e de criar nomes curtos 8.3. Vale após reiniciar.", zh: "NTFS 不再在每次读取时写入最后访问时间，也不再创建 8.3 短名称。重启后生效。", es: "NTFS deja de escribir la hora del último acceso en cada lectura y de crear nombres cortos 8.3. Surte efecto tras reiniciar.", de: "NTFS schreibt bei jedem Lesen nicht mehr den Zeitstempel des letzten Zugriffs und erstellt keine 8.3-Kurznamen. Wirksam nach einem Neustart.", fr: "NTFS cesse d’écrire la date de dernier accès à chaque lecture et de créer des noms courts 8.3. La modification prend effet après redémarrage.", tr: "NTFS her okumada son erişim tarihini yazmayı ve 8.3 kısa adlarını oluşturmayı bırakır. Yeniden başlatınca uygulanır.", tw: "NTFS 將停止在每次讀取時寫入最後存取時間，也不再建立 8.3 短檔名。重新啟動後生效。", uk: "NTFS не записує час останнього доступу під час кожного читання і не створює короткі імена 8.3. Набуде чинності після перезавантаження.", pl: "NTFS przestaje zapisywać czas ostatniego dostępu przy każdym odczycie i tworzyć krótkie nazwy 8.3. Działa po ponownym uruchomieniu."),
            Id::Dns => t!("Около 170 рекламных и следящих доменов ведут в никуда через файл hosts (домены Microsoft не трогаются).", "About 170 ad and tracker domains lead nowhere through the hosts file (Microsoft domains are left alone).", ar: "نحو 170 نطاق إعلانات وتتبّع لا تؤدي إلى أي مكان عبر ملف hosts (تُترك نطاقات Microsoft وشأنها).", ja: "約 170 の広告・トラッカーのドメインを hosts ファイルで無効化します (Microsoft のドメインは対象外)。", pt: "Cerca de 170 domínios de anúncios e rastreadores não levam a lugar nenhum pelo arquivo hosts (domínios da Microsoft são preservados).", zh: "hosts 文件让约 170 个广告和跟踪域名无法访问（Microsoft 域名保持原样）。", es: "Unos 170 dominios de anuncios y rastreo dejan de funcionar mediante el archivo hosts (los dominios de Microsoft no se tocan).", de: "Etwa 170 Werbe- und Tracker-Domains führen über die hosts-Datei ins Leere (Microsoft-Domains bleiben unberührt).", fr: "Environ 170 domaines publicitaires et de suivi sont redirigés vers nulle part via le fichier hosts (les domaines Microsoft ne sont pas concernés).", tr: "Yaklaşık 170 reklam/izleme alan adı hosts dosyasıyla engellenir (Microsoft alan adlarına dokunulmaz).", tw: "透過 hosts 檔案阻斷約 170 個廣告與追蹤網域（Microsoft 網域保留不動）。", uk: "Близько 170 рекламних і трекінгових доменів спрямовуються в нікуди через файл hosts (домени Microsoft не змінюються).", pl: "Około 170 domen reklamowych i śledzących prowadzi donikąd przez plik hosts (domeny Microsoftu pozostają bez zmian)."),
            Id::Background => t!("Приложения Store не работают в фоне (закрытые не присылают уведомлений), Windows не раздаёт обновления другим компьютерам через ваш интернет, программы автозагрузки стартуют без задержки ~10 с. Плановые проверки Defender идут с низким приоритетом.", "Store apps stay out of the background (closed ones send no notifications), Windows does not share updates with other PCs over your connection, startup apps start without the ~10 s delay. Defender's scheduled scans run at low priority.", ar: "تبقى تطبيقات المتجر خارج الخلفية (المغلقة لا ترسل إشعارات)، ولا يشارك Windows التحديثات مع أجهزة كمبيوتر أخرى عبر اتصالك، وتبدأ تطبيقات بدء التشغيل دون تأخير ~10 s. وتعمل فحوص Defender المجدولة بأولوية منخفضة.", ja: "ストア アプリをバックグラウンドで実行せず (閉じたアプリは通知を送りません)、Windows は回線経由で他の PC と更新を共有せず、スタートアップ アプリは約 10 秒の遅延なしで起動します。Defender の定期スキャンは低い優先度で実行されます。", pt: "Apps da Store ficam fora do segundo plano (os fechados não enviam notificações), o Windows não compartilha atualizações com outros PCs pela sua conexão e os apps de inicialização abrem sem o atraso de ~10 s. As verificações agendadas do Defender rodam com baixa prioridade.", zh: "商店应用不在后台运行（已关闭的应用不发送通知），Windows 不通过你的网络向其他电脑分享更新，启动应用不再延迟约 10 秒。Defender 计划扫描以低优先级运行。", es: "Las apps de la Store no quedan en segundo plano (las cerradas no envían notificaciones), Windows no comparte actualizaciones con otros PC a través de tu conexión y las apps de inicio arrancan sin la espera de ~10 s. Los análisis programados de Defender se ejecutan con prioridad baja.", de: "Store-Apps laufen nicht im Hintergrund (geschlossene senden keine Benachrichtigungen), Windows gibt Updates nicht über Ihre Verbindung an andere PCs weiter, Autostart-Apps starten ohne die Verzögerung von ca. 10 s. Geplante Defender-Scans laufen mit niedriger Priorität.", fr: "Les applications du Store restent hors arrière-plan (les applications fermées n’envoient plus de notifications), Windows ne partage pas les mises à jour avec d’autres PC via votre connexion et les applications de démarrage se lancent sans délai d’environ 10 s. Les analyses planifiées de Defender s’exécutent en priorité basse.", tr: "Store uygulamaları arka planda çalışmaz (kapalıyken bildirim göndermez), Windows bağlantını başka bilgisayarlara güncelleme dağıtmak için kullanmaz, başlangıç uygulamaları yaklaşık 10 saniye beklemeden açılır. Defender'ın zamanlanmış taramaları düşük öncelikle çalışır.", tw: "Microsoft Store 應用程式不在背景執行（關閉後不傳送通知）、Windows 不透過您的網路向其他電腦分享更新，且開機啟動應用程式不再延遲約 10 秒。Defender 排程掃描以低優先順序執行。", uk: "Програми Store не працюють у фоні (закриті не надсилають сповіщень), Windows не роздає оновлення іншим комп'ютерам через ваш інтернет, програми автозавантаження стартують без затримки ~10 с. Планові перевірки Defender йдуть з низьким пріоритетом.", pl: "Aplikacje ze Sklepu nie działają w tle (zamknięte nie wysyłają powiadomień), Windows nie udostępnia aktualizacji innym komputerom przez Twoje łącze, aplikacje autostartu uruchamiają się bez ok. 10 s opóźnienia. Zaplanowane skanowania Defendera działają z niskim priorytetem."),
            Id::Vbs => t!("Игры обычно на 5–10% быстрее, но защита ядра от вредоносных драйверов слабее (и Credential Guard, если он был). После перезагрузки. Не действует, если VBS закреплён в UEFI.", "Games are usually 5-10% faster, but the kernel is less protected from malicious drivers (and Credential Guard is off, if it was on). After a reboot. Has no effect when VBS is locked in UEFI.", ar: "عادة ما تكون الألعاب أسرع بنسبة 5-10%، لكن النواة أقل حماية من برامج التشغيل الضارة (وCredential Guard متوقف، إن كان يعمل). بعد إعادة التشغيل. ولا أثر له عندما يكون VBS مقفلًا في UEFI.", ja: "ゲームは通常 5～10% 速くなりますが、悪意のあるドライバーからのカーネル保護は弱くなります (Credential Guard も無効)。再起動後に有効。UEFI で VBS がロックされている場合は効果がありません。", pt: "Jogos costumam ficar 5-10% mais rápidos, mas o kernel fica menos protegido contra drivers maliciosos (e o Credential Guard é desligado, se estava ativo). Após reiniciar. Sem efeito se o VBS estiver travado na UEFI.", zh: "游戏通常快 5-10%，但内核对恶意驱动的防护变弱（若启用了 Credential Guard 也会关闭）。重启后生效。若 VBS 在 UEFI 中锁定则无效。", es: "Los juegos suelen ir un 5-10 % más rápido, pero el kernel queda menos protegido frente a controladores maliciosos (y Credential Guard se desactiva, si estaba activo). Tras reiniciar. No tiene efecto si VBS está bloqueado en la UEFI.", de: "Spiele sind meist 5–10 % schneller, aber der Kernel ist weniger gegen schädliche Treiber geschützt (und Credential Guard ist aus, falls aktiviert). Nach einem Neustart. Ohne Wirkung, wenn VBS in UEFI gesperrt ist.", fr: "Les jeux sont généralement 5 à 10 % plus rapides, mais le noyau est moins protégé contre les pilotes malveillants (et Credential Guard est désactivé s’il était actif). Prend effet après redémarrage. Sans effet si VBS est verrouillé dans l’UEFI.", tr: "Oyunlar genelde %5-10 hızlanır; fakat çekirdek kötü amaçlı sürücülere karşı daha az korunur (açıksa Credential Guard da kapanır). Yeniden başlatınca uygulanır. VBS UEFI'de kilitliyse etkisi yoktur.", tw: "遊戲效能通常可提升 5–10%，但核心對惡意驅動程式的防護會降低（若原本有開啟 Credential Guard 也會一併關閉）。重新啟動後生效。若 UEFI 中已鎖定 VBS 則無效。", uk: "Ігри зазвичай на 5–10% швидші, але захист ядра від шкідливих драйверів слабший (і Credential Guard вимкнено, якщо він був увімкнений). Після перезавантаження. Не діє, якщо VBS закріплено в UEFI.", pl: "Gry działają zwykle o 5-10% szybciej, ale jądro jest słabiej chronione przed złośliwymi sterownikami (a Credential Guard zostaje wyłączony, jeśli był włączony). Po ponownym uruchomieniu. Nie działa, gdy VBS jest zablokowane w UEFI."),
        }
    }
    fn debloat_group(self) -> Option<&'static str> {
        matches!(self, Id::Services | Id::Updaters | Id::Defender | Id::Ntfs | Id::Dns | Id::Background | Id::Vbs | Id::Browsers | Id::Extras).then(|| self.key())
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum State {
    On,
    AlreadySet, // всё уже так настроено, но не нами: файла отмены нет, выключать нечего
    Off,
    Busy,
    Info(String),        // разовое действие: что сейчас
    Unavailable(String), // почему нельзя
}

static BUSY: Mutex<Vec<Id>> = Mutex::new(vec![]);
static DONE: Mutex<Vec<String>> = Mutex::new(vec![]);

pub fn take_done() -> Vec<String> {
    std::mem::take(&mut *DONE.lock().unwrap())
}

fn program_files() -> PathBuf {
    PathBuf::from(std::env::var_os("ProgramFiles").unwrap_or_else(|| r"C:\Program Files".into()))
}

pub(super) fn program_data() -> PathBuf {
    PathBuf::from(std::env::var_os("ProgramData").unwrap_or_else(|| r"C:\ProgramData".into()))
}

fn topbar_installed() -> bool {
    program_files().join(r"topbar\topbar.exe").is_file()
}

/// debloat.exe: установленный плагин или копия рядом с диспетчером (её кладёт установщик).
fn debloat_exe() -> Option<PathBuf> {
    let near = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("debloat.exe")));
    [Some(program_files().join(r"debloat\debloat.exe")), near].into_iter().flatten().find(|p| p.is_file())
}

fn debloat_applied(group: &str) -> bool {
    program_data().join("winrust-debloat").join(format!("undo-{group}.txt")).is_file()
}

fn is_profile(id: Id) -> bool {
    matches!(id, Id::Game | Id::Work)
}

/// Профили «Игра» и «Работа» делят один файл отмены и взаимно исключают друг друга.
fn is_busy_for(busy: &[Id], id: Id) -> bool {
    busy.iter().any(|&x| x == id || (is_profile(x) && is_profile(id)))
}

fn busy_err() -> String {
    t!("уже выполняется", "already running", ar: "يعمل بالفعل", ja: "すでに実行中", pt: "já em execução", zh: "已在运行", es: "ya está en marcha", de: "läuft bereits", fr: "déjà en cours d’exécution", tr: "zaten çalışıyor", tw: "已在執行中", uk: "уже виконується", pl: "już w toku").into()
}

pub fn state(id: Id, is_admin: bool) -> State {
    if is_busy_for(&BUSY.lock().unwrap_or_else(|e| e.into_inner()), id) {
        return State::Busy;
    }
    if !is_admin {
        return State::Unavailable(t!("нужен администратор", "administrator needed", ar: "يلزم المسؤول", ja: "管理者権限が必要です", pt: "requer administrador", zh: "需要管理员权限", es: "se necesita administrador", de: "Administrator erforderlich", fr: "droits d’administrateur requis", tr: "yönetici izni gerekiyor", tw: "需要系統管理員權限", uk: "потрібен адміністратор", pl: "wymagany administrator").into());
    }
    let on = |b: bool| if b { State::On } else { State::Off };
    match id {
        Id::Game | Id::Work => on(active_profile() == Some(id)),
        Id::Leftovers => State::Info(leftovers::summary()),
        Id::MemNow => match winrust_common::mem::lists() {
            Some(l) => State::Info(tf!("свободно {}, кэш {}", "free {}, cache {}", ar: "حر {}، مخزن مؤقت {}", ja: "空き {}、キャッシュ {}", pt: "livre {}, cache {}", zh: "可用 {}，缓存 {}", es: "libre {}, caché {}", de: "frei {}, Cache {}", fr: "libre {}, cache {}", tr: "boş {}, önbellek {}", tw: "可用 {}，快取 {}", uk: "вільно {}, кеш {}", pl: "wolne {}, pamięć podręczna {}", crate::ui::fmt_mem(l.free), crate::ui::fmt_mem(l.standby))),
            None => State::Unavailable(t!("нет права SeProfileSingleProcess", "no SeProfileSingleProcess right", ar: "لا يوجد حق SeProfileSingleProcess", ja: "SeProfileSingleProcess 権限がありません", pt: "sem o direito SeProfileSingleProcess", zh: "缺少 SeProfileSingleProcess 权限", es: "falta el privilegio SeProfileSingleProcess", de: "Recht SeProfileSingleProcess fehlt", fr: "droit SeProfileSingleProcess manquant", tr: "SeProfileSingleProcess yetkisi yok", tw: "缺少 SeProfileSingleProcess 權限", uk: "немає права SeProfileSingleProcess", pl: "brak uprawnienia SeProfileSingleProcess").into()),
        },
        Id::MemAuto | Id::Calm if !topbar_installed() => State::Unavailable(t!("нужна панель topbar", "needs the topbar", ar: "يحتاج topbar", ja: "topbar が必要です", pt: "requer a topbar", zh: "需要 topbar", es: "necesita la topbar", de: "erfordert topbar", fr: "nécessite la topbar", tr: "topbar gerekiyor", tw: "需要 topbar", uk: "потрібна панель topbar", pl: "wymaga topbar").into()),
        Id::MemAuto => on(winrust_common::mem::auto_on()),
        Id::Calm => on(winrust_common::calm::auto_on()),
        // blocked while the bar was there: it must be possible to switch that off
        Id::Shell if !topbar_installed() && !shell_any_blocked() => State::Unavailable(t!("нужна панель topbar (без неё не будет меню «Пуск»)", "needs the topbar (no Start menu without it)", ar: "يحتاج topbar (لا قائمة ابدأ بدونه)", ja: "topbar が必要です (なければスタート メニューがありません)", pt: "requer a topbar (sem ela não há menu Iniciar)", zh: "需要 topbar（没有它就没有开始菜单）", es: "necesita la topbar (sin ella no hay menú Inicio)", de: "erfordert topbar (ohne sie gibt es kein Startmenü)", fr: "nécessite la topbar (sans elle, le menu Démarrer est indisponible)", tr: "topbar gerekiyor (onsuz Başlat menüsü yok)", tw: "需要 topbar（否則將沒有開始功能表）", uk: "потрібна панель topbar (без неї не буде меню «Пуск»)", pl: "wymaga topbar (bez niego nie ma menu Start)").into()),
        Id::Shell => on(shell_blocked() || (!topbar_installed() && shell_any_blocked())),
        // still "on" while an undo file exists, so that it can be turned off
        Id::Defender if !debloat_applied("defender") && !winrust_common::svc::exists("WinDefend") => State::Unavailable(t!("Microsoft Defender не установлен", "Microsoft Defender is not installed", ar: "Microsoft Defender غير مثبّت", ja: "Microsoft Defender がインストールされていません", pt: "o Microsoft Defender não está instalado", zh: "未安装 Microsoft Defender", es: "Microsoft Defender no está instalado", de: "Microsoft Defender ist nicht installiert", fr: "Microsoft Defender n’est pas installé", tr: "Microsoft Defender yüklü değil", tw: "未安裝 Microsoft Defender", uk: "Microsoft Defender не встановлено", pl: "Microsoft Defender nie jest zainstalowany").into()),
        _ => match (id.debloat_group(), debloat_exe()) {
            (Some(g), Some(_)) if !debloat_applied(g) && winrust_common::tweaks::already_set(g) => State::AlreadySet,
            (Some(g), Some(_)) => on(debloat_applied(g)),
            _ => State::Unavailable(t!("нет debloat.exe (переустановите диспетчер задач)", "no debloat.exe (reinstall the task manager)", ar: "لا يوجد debloat.exe (أعد تثبيت إدارة المهام)", ja: "debloat.exe がありません (タスク マネージャーを再インストールしてください)", pt: "sem debloat.exe (reinstale o gerenciador de tarefas)", zh: "找不到 debloat.exe（请重新安装任务管理器）", es: "falta debloat.exe (reinstala el administrador de tareas)", de: "debloat.exe fehlt (Task-Manager neu installieren)", fr: "debloat.exe introuvable (réinstallez le Gestionnaire des tâches)", tr: "debloat.exe yok (Görev Yöneticisi'ni yeniden yükle)", tw: "找不到 debloat.exe（請重新安裝工作管理員）", uk: "немає debloat.exe (перевстановіть диспетчер завдань)", pl: "brak debloat.exe (zainstaluj ponownie menedżera zadań)").into()),
        },
    }
}

/// Запускает включение/выключение в фоне. Err — сразу понятно, что нельзя (текст для подсказки).
pub fn start(id: Id, on: bool, donors: Vec<u32>) -> Result<(), String> {
    match state(id, true) {
        State::Busy => return Err(busy_err()),
        State::Unavailable(why) => return Err(why),
        State::AlreadySet => return Err(t!("уже настроено не здесь: менять и отменять нечего", "already set, but not from here: nothing to change or undo", ar: "مضبوط بالفعل، لكن ليس من هنا: لا شيء لتغييره أو التراجع عنه", ja: "ここ以外ですでに設定済みです: 変更や取り消しは不要です", pt: "já definido, mas não por aqui: nada a alterar ou desfazer", zh: "已在别处设置：没有可更改或撤销的内容", es: "ya establecido, pero no desde aquí: nada que cambiar ni deshacer", de: "bereits anderweitig eingerichtet: nichts zu ändern oder rückgängig zu machen", fr: "déjà configuré, mais pas depuis ici : rien à modifier ni à annuler", tr: "zaten ayarlı, ancak buradan değil: değiştirilecek veya geri alınacak bir şey yok", tw: "已在別處設定：沒有可變更或還原的內容", uk: "уже налаштовано не тут: змінювати й скасовувати нічого", pl: "już ustawione, ale nie stąd: nie ma czego zmieniać ani cofać").into()),
        _ => {}
    }
    if matches!(id, Id::MemNow | Id::Leftovers) && !on {
        return Err(t!("это разовое действие: выключать нечего", "a one-time action: nothing to disable", ar: "إجراء لمرة واحدة: لا شيء لتعطيله", ja: "一度きりの操作です: 無効にするものはありません", pt: "uma ação única: nada a desativar", zh: "一次性操作：没有可禁用的项目", es: "es una acción única: no hay nada que deshabilitar", de: "eine einmalige Aktion: nichts zu deaktivieren", fr: "action ponctuelle : rien à désactiver", tr: "tek seferlik işlem: devre dışı bırakılacak bir şey yok", tw: "一次性動作：無可停用的項目", uk: "це одноразова дія: вимикати нічого", pl: "działanie jednorazowe: nie ma czego wyłączać").into());
    }
    {
        let mut busy = BUSY.lock().unwrap_or_else(|e| e.into_inner());
        if is_busy_for(&busy, id) {
            return Err(busy_err());
        }
        busy.push(id);
    }
    std::thread::spawn(move || {
        let r = run(id, on, &donors);
        BUSY.lock().unwrap_or_else(|e| e.into_inner()).retain(|&x| x != id);
        let head = id.title();
        DONE.lock().unwrap_or_else(|e| e.into_inner()).push(match r {
            Ok(msg) => format!("{head}: {msg}"),
            Err(e) => tf!("{head}: ошибка — {e}", "{head}: error - {e}", ar: "{head}: خطأ - {e}", ja: "{head}: エラー - {e}", pt: "{head}: erro - {e}", zh: "{head}：错误——{e}", es: "{head}: error: {e}", de: "{head}: Fehler - {e}", fr: "{head} : erreur — {e}", tr: "{head}: hata - {e}", tw: "{head}：錯誤——{e}", uk: "{head}: помилка — {e}", pl: "{head}: błąd – {e}"),
        });
    });
    Ok(())
}

fn run(id: Id, on: bool, donors: &[u32]) -> Result<String, String> {
    match id {
        Id::Game | Id::Work if on => profile_on(id, donors),
        Id::Game | Id::Work => profile_off(donors),
        Id::Leftovers => leftovers::close(),
        Id::MemNow => {
            let before = winrust_common::mem::lists();
            winrust_common::mem::purge_standby().map_err(|st| tf!("NTSTATUS 0x{:08X}", "NTSTATUS 0x{:08X}", ar: "NTSTATUS 0x{:08X}", ja: "NTSTATUS 0x{:08X}", pt: "NTSTATUS 0x{:08X}", zh: "NTSTATUS 0x{:08X}", es: "NTSTATUS 0x{:08X}", fr: "NTSTATUS 0x{ :08X}", tw: "NTSTATUS 0x{:08X}", uk: "NTSTATUS 0x{:08X}", de: "NTSTATUS 0x{:08X}", pl: "NTSTATUS 0x{:08X}", st as u32))?;
            let freed = match (before, winrust_common::mem::lists()) {
                (Some(a), Some(b)) => b.free.saturating_sub(a.free),
                _ => 0,
            };
            Ok(tf!("освобождено {}", "{} freed", ar: "تم تحرير {}", ja: "{} 解放", pt: "{} liberados", zh: "已释放 {}", es: "{} liberados", de: "{} freigegeben", fr: "{} libérés", tr: "{} boşaltıldı", tw: "已釋放 {}", uk: "звільнено {}", pl: "zwolniono {}", crate::ui::fmt_mem(freed)))
        }
        Id::MemAuto | Id::Calm => {
            let f = if id == Id::Calm { winrust_common::calm::auto_file() } else { winrust_common::mem::auto_file() }.ok_or("ProgramData?")?;
            if on {
                fs::create_dir_all(f.parent().unwrap()).and_then(|_| fs::write(&f, "1")).map_err(|e| e.to_string())?;
                Ok(t!("включено (работает, пока запущена панель)", "on (works while the bar runs)", ar: "يعمل (أثناء عمل الشريط)", ja: "オン (バーの実行中に動作)", pt: "ligado (funciona enquanto a barra estiver em execução)", zh: "开（仅在 topbar 运行时有效）", es: "activado (funciona mientras la barra esté en marcha)", de: "an (wirkt, solange die Leiste läuft)", fr: "activé (fonctionne tant que la barre est active)", tr: "açık (çubuk çalışırken etkili)", tw: "開啟（於 topbar 執行期間生效）", uk: "увімкнено (працює, поки запущена панель)", pl: "włączone (działa, gdy działa pasek)").into())
            } else {
                let _ = fs::remove_file(&f);
                if id == Id::Calm {
                    winrust_common::calm::wake_all(); // the bar may not be running
                }
                Ok(t!("выключено", "off", ar: "إيقاف", ja: "オフ", pt: "desligado", zh: "关", es: "desactivado", de: "aus", fr: "désactivé", tr: "kapalı", tw: "關閉", uk: "вимкнено", pl: "wyłączone").into())
            }
        }
        Id::Shell => shell_set(on),
        _ => {
            let exe = debloat_exe().ok_or("debloat.exe")?;
            let g = id.debloat_group().unwrap();
            let o = Command::new(&exe).args([if on { "--apply" } else { "--undo" }, g]).creation_flags(0x0800_0000).output().map_err(|e| e.to_string())?;
            if o.status.success() {
                Ok(if on { t!("включено", "on", ar: "تشغيل", ja: "オン", pt: "ligado", zh: "开", es: "activado", de: "an", fr: "activé", tr: "açık", tw: "開啟", uk: "увімкнено", pl: "włączone") } else { t!("возвращено как было", "restored", ar: "تمت الاستعادة", ja: "復元しました", pt: "restaurado", zh: "已恢复", es: "restaurado", de: "wiederhergestellt", fr: "restauré", tr: "geri yüklendi", tw: "已還原", uk: "повернуто як було", pl: "przywrócono") }.into())
            } else {
                let err = String::from_utf8_lossy(&o.stderr);
                Err(err.lines().last().unwrap_or("debloat").to_string())
            }
        }
    }
}

/// What the installer's "Optimization" switches on. Left for the user to choose: what weakens the protection (Vbs, Defender),
/// what may stop hardware from working (Extras: scanners, the fans of MSI cases), the profiles and the one-time actions.
pub const RECOMMENDED: [Id; 9] = [Id::Services, Id::Browsers, Id::MemAuto, Id::Calm, Id::Shell, Id::Background, Id::Updaters, Id::Ntfs, Id::Dns];

/// Switches the recommended actions on, one after another, and prints how each went. False when none of them is on.
pub fn optimize() -> bool {
    if !crate::sys::is_admin() {
        eprintln!("administrator needed");
        return false;
    }
    let mut any = false;
    for id in RECOMMENDED {
        let said = match state(id, true) {
            State::On | State::AlreadySet => Ok("already on".to_string()),
            State::Unavailable(why) => Err(why),
            _ => run(id, true, &[]),
        };
        any |= said.is_ok();
        println!("{}: {}", id.key(), said.unwrap_or_else(|e| format!("skipped - {e}")));
    }
    any
}

/// Возвращает всё включённое здесь (удаление диспетчера). Синхронно; список ошибок.
pub fn undo_all() -> Vec<String> {
    let mut errs = vec![];
    for id in ALL {
        let applied = match id {
            Id::Game => active_profile() == Some(Id::Game),
            Id::Work => active_profile() == Some(Id::Work),
            Id::MemNow | Id::Leftovers => false, // очистка — разовое действие
            Id::MemAuto => winrust_common::mem::auto_on(),
            Id::Calm => winrust_common::calm::auto_on(),
            Id::Shell => shell_any_blocked(),
            _ => id.debloat_group().is_some_and(debloat_applied),
        };
        if applied {
            let donors = if is_profile(id) { donor_pids() } else { vec![] };
            if let Err(e) = run(id, false, &donors) {
                errs.push(format!("{}: {e}", id.title()));
            }
        }
    }
    errs
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use super::profiles::{GAME_PROCS, WORK_PROCS, admin_owned, profile_text};

    #[test]
    fn profile_file_round_trip() {
        let t = "game\nsvc|wuauserv\nrun|\"C:\\Users\\a\\OneDrive.exe\" /background\nsvc|BITS\n";
        let (id, svcs, runs) = parse_profile(t).unwrap();
        assert_eq!(id, Id::Game);
        assert_eq!(svcs, ["wuauserv", "BITS"]);
        assert_eq!(runs, ["\"C:\\Users\\a\\OneDrive.exe\" /background"]);
        assert_eq!(parse_profile("junk\n"), None);
        assert_eq!(parse_profile(""), None);
        let written = profile_text(Id::Work, &["BITS"], &["\"a.exe\"".into()]);
        assert_eq!(parse_profile(&written), Some((Id::Work, vec!["BITS".into()], vec!["\"a.exe\"".into()])));
        assert!(!admin_owned(Path::new(r"C:\no such file")));
    }

    #[test]
    fn keys_round_trip_and_lists_are_lower_case() {
        for id in ALL {
            assert_eq!(Id::from_key(id.key()), Some(id));
            assert!(!id.title().is_empty() && !id.desc().is_empty());
        }
        for (p, _) in GAME_PROCS.iter().chain(WORK_PROCS) {
            assert_eq!(*p, p.to_lowercase(), "имена процессов сравниваются в нижнем регистре");
        }
        assert!(shell::ours(r"C:\WINDOWS\System32\systray.exe") && !shell::ours("cmd.exe /c exit"));
    }

    #[test]
    fn optimize_leaves_protection_and_hardware_alone() {
        for id in [Id::Vbs, Id::Defender, Id::Extras, Id::Game, Id::Work, Id::Leftovers, Id::MemNow] {
            assert!(!RECOMMENDED.contains(&id), "{id:?}");
        }
        assert_eq!(RECOMMENDED.len() + 7, ALL.len(), "a new action: decide whether the installer switches it on");
    }

    #[test]
    fn needs_admin_without_it() {
        assert!(matches!(state(Id::Game, false), State::Unavailable(_)));
    }

    #[test]
    fn profile_busy_is_mutually_exclusive() {
        for id in ALL {
            assert!(!is_busy_for(&[], id));
        }
        assert!(is_busy_for(&[Id::Game], Id::Game));
        assert!(is_busy_for(&[Id::Game], Id::Work));
        assert!(!is_busy_for(&[Id::Game], Id::MemNow));
        assert!(!is_busy_for(&[Id::Game], Id::Shell));

        assert!(is_busy_for(&[Id::Work], Id::Work));
        assert!(is_busy_for(&[Id::Work], Id::Game));
        assert!(!is_busy_for(&[Id::Work], Id::Dns));

        assert!(is_busy_for(&[Id::Shell], Id::Shell));
        assert!(!is_busy_for(&[Id::Shell], Id::Game));
        assert!(!is_busy_for(&[Id::Shell], Id::Work));
    }
}
