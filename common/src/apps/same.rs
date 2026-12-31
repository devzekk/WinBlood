//! One row for one program. Windows lists a program under every shortcut that starts it and once more, in its own language,
//! in the Apps folder: cmd.exe is "Command Prompt" and "Símbolo del sistema". They are joined by the file they start, and
//! that file's name finds the program in any language.

use super::App;

/// `target` (lower case) when it says which app a shortcut without arguments starts: most of what Windows' hosts open is not
/// theirs.
pub fn own_program(target: String) -> String {
    let file = target.rsplit('\\').next().unwrap_or_default();
    if file.ends_with(".exe") && !["explorer.exe", "rundll32.exe", "mmc.exe", "control.exe"].contains(&file) { target } else { String::new() }
}

/// Whether `q` starts the file name of `program`: "regedit" and "regedit.exe" find Registry Editor. A shorter one than
/// three letters would bring too many, so it counts only when it is the whole name.
pub fn runs(program: &str, q: &str) -> bool {
    let file = file_of(program);
    file.starts_with(q) && (q.chars().count() >= 3 || file.strip_suffix(".exe") == Some(q))
}

/// Whether `q` is the whole file name of `program`, with or without ".exe": such a program leads the list.
pub fn is_exact(program: &str, q: &str) -> bool {
    let file = file_of(program);
    !q.is_empty() && (file == q || file.strip_suffix(".exe") == Some(q))
}

fn file_of(path: &str) -> &str { path.rsplit('\\').next().unwrap_or_default() }

/// Joins the apps that start the same program. The Apps folder's entry stays: its name is in Windows' language. The names and
/// rows of the others are kept with it, so they still find it.
#[cfg(any(feature = "apps", test))]
pub(super) fn merge(apps: Vec<App>) -> Vec<App> {
    let mut out: Vec<App> = Vec::with_capacity(apps.len());
    let mut at = std::collections::HashMap::<String, usize>::new();
    for mut a in apps {
        if a.program.is_empty() { out.push(a); continue; }
        let Some(&i) = at.get(&a.program) else {
            at.insert(a.program.clone(), out.len());
            out.push(a);
            continue;
        };
        let first = &mut out[i];
        if super::id_of(&first.row).is_none() && super::id_of(&a.row).is_some() { std::mem::swap(first, &mut a); }
        first.also.push((a.lower, a.initials));
        first.also.append(&mut a.also);
        first.rows.push(a.row.to_lowercase());
        first.rows.append(&mut a.rows);
    }
    out
}

/// The apps among `apps` that the search rows `rows` show.
pub fn shown<'a>(rows: &[String], apps: &'a [App]) -> Vec<&'a App> {
    apps.iter().filter(|a| rows.iter().any(|r| r.eq_ignore_ascii_case(&a.row))).collect()
}

/// Whether a suggested command (`run`: "cmd", "regedit") with this title only repeats an app that is already in the list.
pub fn repeats(shown: &[&App], run: &str, title: &str) -> bool {
    let (run, title) = (run.to_lowercase(), title.to_lowercase());
    shown.iter().any(|a| is_exact(&a.program, &run) || a.lower == title)
}

/// Takes out of the files `found` what only repeats the apps `shown`: their program file, other shortcuts of the same name,
/// and Windows' spare copies of a program (SysWOW64, WinSxS), of which one stays. A query that names such a folder gets all.
pub fn drop_copies(found: &mut Vec<String>, shown: &[&App], q: &str) {
    let q = q.to_lowercase();
    if q.contains('\\') || ["winsxs", "syswow64", "system32"].iter().any(|f| q.contains(f)) { return; }
    // 0: where Windows starts it from, 1: its 32-bit twin, 2: the stores of old and new versions. None: not a program of Windows
    let copy = |l: &str| {
        let rest = l.get(1..)?.strip_prefix(r":\windows\").filter(|r| r.ends_with(".exe"))?;
        let dir = rest.rsplit_once('\\').map_or("", |d| d.0);
        Some(match dir { "" | "system32" => 0, "syswow64" => 1, _ => 2 })
    };
    let lower: Vec<String> = found.iter().map(|p| p.to_lowercase()).collect();
    let mut best = std::collections::HashMap::<&str, (u8, usize)>::new();
    for (i, l) in lower.iter().enumerate() {
        let Some(rank) = copy(l) else { continue };
        let b = best.entry(file_of(l)).or_insert((rank, i));
        *b = (*b).min((rank, i));
    }
    let mut keep = lower.iter().enumerate().map(|(i, l)| {
        let file = file_of(l);
        if shown.iter().any(|a| a.program == *l) { return false; }
        if let Some(stem) = file.strip_suffix(".lnk") && shown.iter().any(|a| a.is_called(stem)) { return false; }
        copy(l).is_none() || best.get(file).is_some_and(|b| b.1 == i)
            && !shown.iter().any(|a| file_of(&a.program) == file && copy(&a.program).is_some())
    });
    found.retain(|_| keep.next().unwrap_or(true));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::{app_rows_in, join};

    const MENU: &str = r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\";
    const CMD: &str = r"c:\windows\system32\cmd.exe";

    fn apps() -> Vec<App> {
        let mut v = join(
            ["Command Prompt", "Git CMD", "Riot Client", "Cliente de Riot"].map(|n| format!("{MENU}{n}.lnk")),
            [("Símbolo del sistema".to_string(), r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\cmd.exe".to_string())],
        );
        for a in &mut v {
            a.program = match a.lower.as_str() {
                "command prompt" | "símbolo del sistema" => CMD.into(),
                "riot client" | "cliente de riot" => r"c:\riot\client.exe".into(),
                _ => String::new(), // Git CMD has arguments
            };
        }
        merge(v)
    }

    fn rows(q: &str, found: &mut Vec<String>) -> Vec<String> {
        app_rows_in(found, &apps(), q, &[], |_| 0)
    }

    #[test]
    fn a_program_with_two_names_is_one_row_found_by_both_and_by_its_file() {
        let prompt = r"shell:AppsFolder\{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\cmd.exe".to_string();
        for q in ["command prompt", "símbolo", "Command", "cmd.exe"] {
            assert_eq!(rows(q, &mut vec![]), std::slice::from_ref(&prompt), "{q}");
        }
        assert_eq!(rows("cmd", &mut vec![format!("{MENU}Git CMD.lnk")]), [prompt, format!("{MENU}Git CMD.lnk")]); // what was typed leads
        // the file search finds the shortcut that was joined away: the same row, once
        assert_eq!(rows("riot", &mut vec![format!("{MENU}Cliente de Riot.lnk"), format!("{MENU}Riot Client.lnk")]), [format!("{MENU}Riot Client.lnk")]);
    }

    #[test]
    fn spare_copies_of_windows_and_repeated_files_go() {
        let apps = apps();
        let shown = shown(&[apps.iter().find(|a| a.program == CMD).unwrap().row.clone()], &apps);
        let list = || [r"C:\Windows\SysWOW64\cmd.exe", r"C:\Windows\System32\cmd.exe", r"C:\Src\cmd.bat", r"C:\Windows\WinSxS\a\cmd.exe", r"D:\Old\cmd.exe",
            r"C:\Windows\SysWOW64\cmdkey.exe", r"C:\Windows\System32\cmdkey.exe", r"C:\Windows\WinSxS\b\cmdiag.exe", r"C:\Users\A\Desktop\Command Prompt.lnk"].map(String::from).to_vec();
        let mut found = list();
        drop_copies(&mut found, &shown, "cmd");
        assert_eq!(found, [r"C:\Src\cmd.bat", r"D:\Old\cmd.exe", r"C:\Windows\System32\cmdkey.exe", r"C:\Windows\WinSxS\b\cmdiag.exe"]);
        let mut found = list();
        drop_copies(&mut found, &[], "cmd");
        assert_eq!(found.iter().filter(|p| p.ends_with(r"\cmd.exe")).count(), 2); // no app shown: Windows' one and D:'s
        let mut found = list();
        drop_copies(&mut found, &shown, "winsxs cmd");
        assert_eq!(found, list());
        assert!(repeats(&shown, "cmd", "") && repeats(&shown, "x", "SÍMBOLO del sistema") && !repeats(&shown, "cmdkey", "Credenciales"));
    }

    #[test]
    fn only_a_programs_own_file_joins() {
        assert_eq!(own_program(CMD.into()), CMD);
        assert_eq!(own_program(r"c:\windows\system32\mmc.exe".into()), "");
        assert_eq!(own_program(r"c:\x\readme.txt".into()), "");
        assert!(is_exact(CMD, "cmd") && is_exact(CMD, "cmd.exe") && !is_exact(CMD, "cm") && !is_exact("", ""));
    }
}
