# WinBlood components

[Back to the main page](../README.md)

Each part is installed and removed on its own. The names in `code` are for the command line.

| Component | What you get | What changes in Windows |
|---|---|---|
| **Taskbar**<br>`topbar` | The bar, its menus, desktop hotkeys, the music widget and optional synced lyrics | The stock taskbar is hidden |
| **Explorer replacement**<br>`rust-explorer` | File manager and desktop. Needs `topbar` | Explorer stops being the shell; some service settings change |
| **File search**<br>`rust-search` | Search on <kbd>Alt</kbd>+<kbd>Space</kbd> | Windows Search is turned off, so search in Start, Explorer and Outlook stops working |
| **Task Manager**<br>`rtaskmgr-win32` | Replacement Task Manager | `taskmgr.exe` opens this one |
| **Settings**<br>`rust-settings` | Settings window | <kbd>Win</kbd>+<kbd>I</kbd> opens this one |
| **Disk analysis**<br>`wiztree` | A map of what fills a drive | Nothing; adds a shortcut |
| **Photo viewer**<br>`photoview` | Fast viewer for common image formats | Added to "Open with" |
| **Shortcuts**<br>`rust-shortcuts` | Editor for keyboard shortcuts, with conflict checks | Nothing; adds a shortcut |

## Optional extras

Installed only when you ask for them.

| Component | What you get | What changes in Windows |
|---|---|---|
| **File manager only**<br>`rust-explorer-app` | The file manager beside the normal Windows taskbar | Nothing; adds a shortcut |
| **Notepad, Calculator & co.**<br>`wintools` | Notepad, Calculator, Registry Editor, Event Viewer, Device Manager, Disk Management, media player and notifications | The Windows versions of the first seven open these instead |
| **Optimization**<br>`optimizer` | Fewer Windows, background and updater processes; needs Task Manager. Already selected on a first install | Service, browser, NTFS and background settings and the hosts file change; removing it restores the old values |
| **Turn off the junk**<br>`debloat` | Telemetry, Copilot, Recall, Start ads and background Edge off | Services and policies change; old values are saved |
| **Remove apps**<br>`purge` | Removes bundled apps such as Clipchamp, News and Solitaire | **Cannot be undone.** Apps are removed for every user |

## Command line

Run these from a terminal **opened as administrator**, in the `WinBlood` folder:

```powershell
.\target\release\WinBlood.exe list                        # what is installed
.\target\release\WinBlood.exe install topbar              # only prints what would change
.\target\release\WinBlood.exe install topbar --yes        # installs it
.\target\release\WinBlood.exe try 15                      # the bar for 15 minutes
```

`install all --yes` installs the default components. Add `--lang es` (or another language code) to set the language.

## Undo

WinBlood saves the Windows values it changes and puts them back when you uninstall. The one exception is `purge`, which cannot be undone.

| To remove | Do this |
|---|---|
| **All of it** | Open the installer and choose **Remove WinBlood**, or uninstall **WinBlood** from the Windows list of installed apps |
| **All of it, by command** | `.\target\release\WinBlood.exe rollback --yes` |
| **One component** | Click it in the installer, or run `.\target\release\WinBlood.exe uninstall topbar` |

Remove `rust-explorer` before `topbar`, because it needs the bar. Your settings stay unless you add `--settings` to `rollback --yes`.

The installer also asks Windows for a restore point. Windows makes one only if System Protection is on, and at most once every 24 hours.

What WinBlood stores and sends: [Privacy](privacy.md).

## Internal names

Folders, registry keys and some internal files keep the name WinRust on purpose. That keeps existing settings working and makes it easier to bring in WinRust's improvements.

## Thanks

- **Virtual desktops without Explorer:** Donatien Byakombe ([WinRust #4768](https://github.com/HuhDept/WinRust/pull/4768), still under review there)
- **Window preview fix:** Istiak Mahmud ([WinRust #4867](https://github.com/HuhDept/WinRust/pull/4867))
- **View Bar Spotify**, the music widget: [jefimdev](https://github.com/jefimdev). Not affiliated with Spotify
- **Rusty lyrics**, the synced lyrics: [Mindus1](https://github.com/Mindus1)
- **Oxid**, the glass dock style: [@bloodyhill](https://github.com/bloodyhill)

