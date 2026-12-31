//! What game launchers leave behind once their window is closed: whole families of helper processes. A family is closed
//! only when none of it has an open window and nothing else (a game) was started by it or runs beside it.
use crate::sys;
use std::{collections::{HashMap, HashSet}, sync::Mutex, time::{Duration, Instant}};

/// (name, its processes, programs that need it even when it did not start them).
type Family = (&'static str, &'static [&'static str], &'static [&'static str]);

const FAMILIES: &[Family] = &[
    ("Epic Games", &["epicgameslauncher.exe", "epicwebhelper.exe", "epiconlineservicesuserhelper.exe", "eosoverlayrenderer-win64-shipping.exe"], &["fortniteclient-win64-shipping.exe", "rocketleague.exe"]),
    ("Battle.net", &["battle.net.exe", "agent.exe"], &["overwatch.exe", "wow.exe", "wowclassic.exe", "diablo iv.exe", "hearthstone.exe", "cod.exe", "sc2_x64.exe"]),
    ("Riot", &["riotclientservices.exe", "riotclientcrashhandler.exe", "riotclientux.exe", "riotclientuxrender.exe", "riot client.exe"], &["valorant.exe", "valorant-win64-shipping.exe", "leagueclient.exe", "leagueclientux.exe", "league of legends.exe", "2xko.exe", "lor.exe"]),
    ("Steam", &["steam.exe", "steamwebhelper.exe", "gameoverlayui.exe", "gameoverlayui64.exe"], &["cs2.exe", "dota2.exe"]),
    ("EA", &["eadesktop.exe", "ealauncher.exe", "ealocalhostsvc.exe"], &[]),
    ("Ubisoft", &["upc.exe", "uplaywebcore.exe", "ubisoftconnect.exe"], &[]),
    ("GOG", &["galaxyclient.exe", "galaxyclient helper.exe"], &[]),
    ("Overwolf", &["overwolf.exe", "overwolfbrowser.exe", "overwolfhelper.exe", "overwolfhelper64.exe"], &["valorant-win64-shipping.exe", "league of legends.exe", "fortniteclient-win64-shipping.exe", "cs2.exe"]),
    ("LDPlayer", &["dnmultiplayerex.exe", "dnmultiplayer.exe"], &["dnplayer.exe", "ld9boxheadless.exe", "ldboxheadless.exe"]),
];

/// Helpers any program may own; as children they are not a game.
const NEUTRAL: &[&str] = &["conhost.exe", "crashpad_handler.exe", "werfault.exe"];

struct Proc {
    pid: u32,
    parent: u32,
    started: u64,
    name: String,
    path: String,
}

fn processes() -> Vec<Proc> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
    let Ok(mut s) = System::new() else { return vec![] };
    s.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_exe(UpdateKind::Always));
    s.processes().iter().map(|(pid, p)| Proc {
        pid: pid.as_u32(),
        parent: p.parent().map_or(0, |x| x.as_u32()),
        started: p.start_time(),
        name: p.name().to_string_lossy().to_lowercase(),
        path: p.exe().map_or(String::new(), |e| e.display().to_string().to_lowercase()),
    }).collect()
}

/// `agent.exe` is a common name: only Blizzard's own is Battle.net's.
fn is_member(family: &Family, p: &Proc) -> bool {
    family.1.contains(&p.name.as_str()) && (p.name != "agent.exe" || p.path.contains(r"\battle.net\"))
}

/// (family, pids) of every family that can go.
fn pick(procs: &[Proc], open: impl Fn(u32) -> bool) -> Vec<(&'static str, Vec<u32>)> {
    let by_pid: HashMap<u32, &Proc> = procs.iter().map(|p| (p.pid, p)).collect();
    FAMILIES.iter().filter_map(|family| {
        let pids: HashSet<u32> = procs.iter().filter(|p| is_member(family, p)).map(|p| p.pid).collect();
        // Windows reuses pids: a "parent" that started later is not one
        let child = |p: &Proc| pids.contains(&p.parent) && by_pid.get(&p.parent).is_some_and(|parent| parent.started <= p.started);
        let used = pids.iter().any(|&p| open(p))
            || procs.iter().any(|p| !pids.contains(&p.pid) && (family.2.contains(&p.name.as_str()) || (child(p) && !NEUTRAL.contains(&p.name.as_str()))));
        let mut pids: Vec<u32> = pids.into_iter().collect();
        pids.sort_unstable();
        (!pids.is_empty() && !used).then_some((family.0, pids))
    }).collect()
}

fn found() -> Vec<(&'static str, Vec<u32>)> {
    let titles = sys::window_titles();
    pick(&processes(), |pid| titles.contains_key(&pid))
}

static LAST: Mutex<Option<(Instant, String)>> = Mutex::new(None);

/// What would be closed now, for the page's row; looked up at most every five seconds, the page asks on each repaint.
pub(super) fn summary() -> String {
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, text)) = &*last && at.elapsed() < Duration::from_secs(5) {
        return text.clone();
    }
    let list = found();
    let text = if list.is_empty() {
        t!("ничего лишнего", "nothing left over", ar: "لا شيء زائد", ja: "余分なものはありません", pt: "não sobra nada", zh: "没有残留", es: "no sobra nada", de: "nichts übrig", fr: "rien de superflu", tr: "fazlalık yok", tw: "沒有殘留", uk: "нічого зайвого", pl: "nic zbędnego").to_string()
    } else {
        list.iter().map(|(name, pids)| format!("{name} {}", pids.len())).collect::<Vec<_>>().join(", ")
    };
    *last = Some((Instant::now(), text.clone()));
    text
}

pub(super) fn close() -> Result<String, String> {
    let list = found();
    let (mut closed, mut names) = (0, vec![]);
    for (name, pids) in &list {
        let n = pids.iter().filter(|&&p| sys::kill(p)).count();
        if n > 0 {
            closed += n;
            names.push(*name);
        }
    }
    *LAST.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let names = names.join(", ");
    match (list.is_empty(), closed) {
        (true, _) => Ok(t!("ничего лишнего", "nothing left over", ar: "لا شيء زائد", ja: "余分なものはありません", pt: "não sobra nada", zh: "没有残留", es: "no sobra nada", de: "nichts übrig", fr: "rien de superflu", tr: "fazlalık yok", tw: "沒有殘留", uk: "нічого зайвого", pl: "nic zbędnego").into()),
        (_, 0) => Err(t!("Windows не дала закрыть процессы", "Windows did not let them be closed", ar: "لم يسمح Windows بإغلاقها", ja: "Windows により終了できませんでした", pt: "o Windows não deixou fechá-los", zh: "Windows 不允许关闭它们", es: "Windows no dejó cerrarlos", de: "Windows hat das Beenden nicht zugelassen", fr: "Windows n’a pas permis de les fermer", tr: "Windows kapatılmalarına izin vermedi", tw: "Windows 不允許關閉它們", uk: "Windows не дозволила їх закрити", pl: "Windows nie pozwolił ich zamknąć").into()),
        _ => Ok(tf!("закрыто процессов: {closed} ({names})", "{closed} processes closed ({names})", ar: "أُغلقت {closed} عملية ({names})", ja: "{closed} 個のプロセスを終了しました ({names})", pt: "{closed} processos fechados ({names})", zh: "已关闭 {closed} 个进程（{names}）", es: "{closed} procesos cerrados ({names})", de: "{closed} Prozesse beendet ({names})", fr: "{closed} processus fermés ({names})", tr: "{closed} işlem kapatıldı ({names})", tw: "已關閉 {closed} 個處理程序（{names}）", uk: "закрито процесів: {closed} ({names})", pl: "zamknięte procesy: {closed} ({names})")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(pid: u32, parent: u32, started: u64, name: &str) -> Proc {
        Proc { pid, parent, started, name: name.into(), path: format!(r"c:\x\{name}") }
    }

    #[test]
    fn a_family_without_windows_or_games_goes_whole() {
        let procs = [p(1, 0, 1, "epicgameslauncher.exe"), p(2, 1, 2, "epicwebhelper.exe"), p(3, 2, 3, "conhost.exe"), p(9, 0, 1, "svchost.exe")];
        assert_eq!(pick(&procs, |_| false), [("Epic Games", vec![1, 2])]);
        assert!(pick(&procs, |pid| pid == 1).is_empty(), "its window is open");
    }

    #[test]
    fn a_running_game_keeps_its_launcher() {
        let child = [p(1, 0, 1, "steam.exe"), p(2, 1, 5, "some game.exe")];
        assert!(pick(&child, |_| false).is_empty(), "a game it started");
        let reused = [p(1, 0, 9, "steam.exe"), p(2, 1, 5, "some game.exe")];
        assert_eq!(pick(&reused, |_| false).len(), 1, "older than its 'parent': not started by it");
        let beside = [p(1, 0, 1, "riotclientservices.exe"), p(2, 0, 5, "valorant-win64-shipping.exe")];
        assert!(pick(&beside, |_| false).is_empty(), "a game that needs it");
    }

    #[test]
    fn only_blizzards_agent_is_taken_and_names_are_lower_case() {
        let mut agent = p(1, 0, 1, "agent.exe");
        assert!(pick(std::slice::from_ref(&agent), |_| false).is_empty());
        agent.path = r"c:\programdata\battle.net\agent\agent.9922\agent.exe".into();
        assert_eq!(pick(&[agent], |_| false), [("Battle.net", vec![1])]);
        for name in FAMILIES.iter().flat_map(|f| f.1.iter().chain(f.2)).chain(NEUTRAL) {
            assert_eq!(*name, name.to_lowercase());
        }
    }
}
