//! Registry groups that debloat applies and the task manager's Speed page shows.
use crate::{reg, t};

/// Telemetry scheduled tasks (Tiny11 deletes the same ones). purge deletes them for good; debloat disables every task whose path starts
/// with one of these ("... Appraiser Exp" on newer builds).
pub const TELEMETRY_TASKS: &[&str] = &[
    r"\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser",
    r"\Microsoft\Windows\Application Experience\ProgramDataUpdater",
    r"\Microsoft\Windows\Application Experience\StartupAppTask",
    r"\Microsoft\Windows\Customer Experience Improvement Program\Consolidator",
    r"\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip",
    r"\Microsoft\Windows\Customer Experience Improvement Program\KernelCeipTask",
    r"\Microsoft\Windows\Feedback\Siuf\DmClient",
    r"\Microsoft\Windows\Feedback\Siuf\DmClientOnScenarioDownload",
    r"\Microsoft\Windows\Windows Error Reporting\QueueReporting",
];

// (key, value, DWORD data, what it does). A function, not a `const`: `t!` needs the language at run time.
pub fn ntfs_regs() -> Vec<(&'static str, &'static str, u32, &'static str)> {
    vec![
        (r"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisableLastAccessUpdate", 0x8000_0001, t!("время последнего доступа не пишется при каждом чтении", "no last-access time written on every read", ar: "لا يُكتب وقت آخر وصول عند كل قراءة", ja: "読み取りのたびに最終アクセス日時を書き込まない", pt: "o horário do último acesso não é gravado a cada leitura", zh: "每次读取时不写入最后访问时间", es: "no se escribe la hora del último acceso en cada lectura", de: "keine Zeitstempel des letzten Zugriffs bei jedem Lesevorgang", fr: "Aucune date de dernier accès écrite à chaque lecture", tr: "her okumada son erişim tarihi yazılmasın", tw: "每次讀取時不寫入最後存取時間", uk: "час останнього доступу не записується під час кожного читання", pl: "bez zapisu czasu ostatniego dostępu przy każdym odczycie")),
        (r"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisable8dot3NameCreation", 1, t!("короткие имена 8.3 не создаются для новых файлов", "no 8.3 short name created with every new file", ar: "لا يُنشأ اسم قصير 8.3 مع كل ملف جديد", ja: "新しいファイルごとに 8.3 形式の短い名前を作成しない", pt: "nenhum nome curto 8.3 é criado para cada novo arquivo", zh: "不为每个新文件创建 8.3 短名称", es: "no se crea un nombre corto 8.3 con cada archivo nuevo", de: "kein 8.3-Kurzname für jede neue Datei", fr: "Aucun nom court 8.3 créé pour chaque nouveau fichier", tr: "her yeni dosyada 8.3 kısa ad oluşturulmasın", tw: "新增檔案時不建立 8.3 短檔名", uk: "короткі імена 8.3 не створюються для нових файлів", pl: "bez tworzenia krótkich nazw 8.3 dla każdego nowego pliku")),
    ]
}

pub fn bg_regs() -> Vec<(&'static str, &'static str, u32, &'static str)> {
    vec![
        (r"HKLM\SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", "LetAppsRunInBackground", 2, t!("приложения Store не работают в фоне (уведомления закрытых приложений не приходят)", "Store apps do not run in the background (closed apps send no notifications)", ar: "تطبيقات المتجر لا تعمل في الخلفية (التطبيقات المغلقة لا ترسل إشعارات)", ja: "ストア アプリをバックグラウンドで実行しない (閉じたアプリの通知は届きません)", pt: "apps da Store não rodam em segundo plano (apps fechados não enviam notificações)", zh: "商店应用不在后台运行（已关闭的应用不会发送通知）", es: "las apps de la Store no se ejecutan en segundo plano (las apps cerradas no envían notificaciones)", de: "Store-Apps laufen nicht im Hintergrund (geschlossene Apps senden keine Benachrichtigungen)", fr: "Les applications du Store ne s’exécutent pas en arrière-plan (les applications fermées n’envoient aucune notification)", tr: "Store uygulamaları arka planda çalışmasın (kapalı uygulamalar bildirim göndermez)", tw: "Microsoft Store 應用程式不在背景執行（關閉後不傳送通知）", uk: "програми Store не працюють у фоні (сповіщення закритих програм не надходять)", pl: "aplikacje ze Sklepu nie działają w tle (zamknięte aplikacje nie wysyłają powiadomień)")),
        (r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", 0, t!("обновления не раздаются другим компьютерам через ваш интернет", "updates are not shared with other PCs over your connection", ar: "لا تُشارك التحديثات مع أجهزة كمبيوتر أخرى عبر اتصالك", ja: "更新プログラムを回線経由で他の PC と共有しない", pt: "atualizações não são compartilhadas com outros PCs pela sua conexão", zh: "不通过你的网络向其他电脑分享更新", es: "las actualizaciones no se comparten con otros PC a través de tu conexión", de: "Updates werden nicht über Ihre Verbindung an andere PCs weitergegeben", fr: "Les mises à jour ne sont pas partagées avec d’autres PC via votre connexion", tr: "güncellemeler bağlantın üzerinden diğer bilgisayarlarla paylaşılmasın", tw: "不透過您的網路向其他電腦分享更新", uk: "оновлення не роздаються іншим комп'ютерам через ваш інтернет", pl: "aktualizacje nie są udostępniane innym komputerom przez Twoje łącze")),
        (r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "StartupDelayInMSec", 0, t!("автозагрузка без задержки ~10 с после входа", "startup apps without the ~10 s delay after sign-in", ar: "تطبيقات بدء التشغيل دون تأخير ~10 s بعد تسجيل الدخول", ja: "サインイン後のスタートアップ アプリの約 10 秒の遅延をなくす", pt: "apps de inicialização sem o atraso de ~10 s após entrar", zh: "登录后启动应用不再延迟约 10 秒", es: "apps de inicio sin la espera de ~10 s tras iniciar sesión", de: "Autostart-Apps ohne die Verzögerung von ca. 10 s nach der Anmeldung", fr: "Applications au démarrage sans le délai d’environ 10 s après la connexion", tr: "oturum açılışındaki yaklaşık 10 sn gecikme olmadan başlangıç uygulamaları", tw: "登入後開機啟動應用程式不再延遲約 10 秒", uk: "автозапуск без затримки ~10 с після входу", pl: "aplikacje autostartu bez ok. 10 s opóźnienia po zalogowaniu")),
        (r"HKLM\SOFTWARE\Policies\Microsoft\Windows Defender\Scan", "LowCpuPriority", 1, t!("плановые проверки Defender с низким приоритетом процессора", "Defender's scheduled scans at low CPU priority", ar: "عمليات فحص Defender المجدولة بأولوية CPU منخفضة", ja: "Defender の定期スキャンを低い CPU 優先度で実行", pt: "verificações agendadas do Defender com baixa prioridade de CPU", zh: "Defender 计划扫描使用低 CPU 优先级", es: "análisis programados de Defender con prioridad baja de CPU", de: "geplante Defender-Scans mit niedriger CPU-Priorität", fr: "Analyses planifiées de Defender avec une priorité processeur basse", tr: "Defender'ın zamanlanmış taramaları düşük CPU önceliğiyle", tw: "Defender 排程掃描使用低 CPU 優先順序", uk: "планові перевірки Defender з низьким пріоритетом процесора", pl: "zaplanowane skanowania Defendera z niskim priorytetem procesora")),
    ]
}

pub fn vbs_regs() -> Vec<(&'static str, &'static str, u32, &'static str)> {
    vec![
        (r"HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard", "EnableVirtualizationBasedSecurity", 0, t!("безопасность на основе виртуализации выключена", "virtualization-based security off", ar: "الأمان المستند إلى المحاكاة الافتراضية متوقف", ja: "仮想化ベースのセキュリティをオフ", pt: "segurança baseada em virtualização desligada", zh: "关闭基于虚拟化的安全性", es: "seguridad basada en virtualización desactivada", de: "virtualisierungsbasierte Sicherheit aus", fr: "Sécurité basée sur la virtualisation désactivée", tr: "sanallaştırma tabanlı güvenlik kapalı", tw: "關閉虛擬化型安全性", uk: "безпеку на основі віртуалізації вимкнено", pl: "zabezpieczenia oparte na wirtualizacji wyłączone")),
        (r"HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity", "Enabled", 0, t!("целостность памяти (HVCI) выключена", "memory integrity (HVCI) off", ar: "سلامة الذاكرة (HVCI) متوقفة", ja: "メモリ整合性 (HVCI) をオフ", pt: "integridade de memória (HVCI) desligada", zh: "关闭内存完整性 (HVCI)", es: "integridad de memoria (HVCI) desactivada", de: "Speicherintegrität (HVCI) aus", fr: "Intégrité de la mémoire (HVCI) désactivée", tr: "bellek bütünlüğü (HVCI) kapalı", tw: "關閉記憶體完整性（HVCI）", uk: "цілісність пам'яті (HVCI) вимкнено", pl: "integralność pamięci (HVCI) wyłączona")),
    ]
}

/// Windows gives each service its own svchost.exe on a PC with more memory than this many KB; 64 GB groups them on nearly every PC.
pub fn services_regs() -> Vec<(&'static str, &'static str, u32, &'static str)> {
    vec![
        (r"HKLM\SYSTEM\CurrentControlSet\Control", "SvcHostSplitThresholdInKB", 0x0400_0000, t!("службы Windows работают в общих процессах svchost", "Windows services share svchost processes", ar: "خدمات Windows تتشارك عمليات svchost", ja: "Windows サービスが svchost プロセスを共有", pt: "os serviços do Windows compartilham processos svchost", zh: "Windows 服务共用 svchost 进程", es: "los servicios de Windows comparten procesos svchost", de: "Windows-Dienste teilen sich svchost-Prozesse", fr: "les services Windows partagent des processus svchost", tr: "Windows hizmetleri svchost işlemlerini paylaşır", tw: "Windows 服務共用 svchost 處理程序", uk: "служби Windows працюють у спільних процесах svchost", pl: "usługi Windows współdzielą procesy svchost")),
    ]
}

/// Chromium browsers stay in memory after their last window closes, for extensions and web apps.
pub fn browser_regs() -> Vec<(&'static str, &'static str, u32, &'static str)> {
    vec![
        (r"HKLM\SOFTWARE\Policies\BraveSoftware\Brave", "BackgroundModeEnabled", 0, t!("Brave не работает после закрытия", "Brave does not run after it is closed", ar: "لا يعمل Brave بعد إغلاقه", ja: "閉じた後に Brave を実行しない", pt: "o Brave não continua aberto depois de fechado", zh: "Brave 关闭后不再运行", es: "Brave no sigue abierto después de cerrarlo", de: "Brave läuft nach dem Schließen nicht weiter", fr: "Brave ne reste pas actif après sa fermeture", tr: "Brave kapatıldıktan sonra çalışmaz", tw: "Brave 關閉後不再執行", uk: "Brave не працює після закриття", pl: "Brave nie działa po zamknięciu")),
        (r"HKLM\SOFTWARE\Policies\Google\Chrome", "BackgroundModeEnabled", 0, t!("Chrome не работает после закрытия", "Chrome does not run after it is closed", ar: "لا يعمل Chrome بعد إغلاقه", ja: "閉じた後に Chrome を実行しない", pt: "o Chrome não continua aberto depois de fechado", zh: "Chrome 关闭后不再运行", es: "Chrome no sigue abierto después de cerrarlo", de: "Chrome läuft nach dem Schließen nicht weiter", fr: "Chrome ne reste pas actif après sa fermeture", tr: "Chrome kapatıldıktan sonra çalışmaz", tw: "Chrome 關閉後不再執行", uk: "Chrome не працює після закриття", pl: "Chrome nie działa po zamknięciu")),
    ]
}

/// Every value of the group already has the wanted data, whoever set it. False for groups that are not plain registry values.
pub fn already_set(group: &str) -> bool {
    let regs = match group {
        "ntfs" => ntfs_regs(),
        "background" => bg_regs(),
        "vbs" => vbs_regs(),
        "services" => services_regs(),
        "browsers" => browser_regs(),
        _ => return false,
    };
    regs.iter().all(|(key, value, data, _)| reg::get_dword(&reg::user_path(key), value) == Some(*data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_without_registry_values_are_never_already_set() {
        for g in ["updaters", "defender", "dns", "extras", "", "no-such-group"] {
            assert!(!already_set(g), "{g}");
        }
    }
}
