# Privacy

[Back to the main page](../README.md)

WinBlood has no telemetry, analytics or accounts. Its programs use the network only for this:

| When | Where | What for |
|---|---|---|
| Windows reports that there is no internet while the bar runs | `1.1.1.1` or `8.8.8.8`, port 443, no data sent | To check the network icon |
| You install a mod | GitHub (`raw.githubusercontent.com`) | The mod list and mod files |
| You use the app store | GitHub, and the download address of the app | To show and install community apps |
| You switch on synced lyrics and Spotify plays a song | [LRCLIB](https://lrclib.net) | The song's artist, title and length, to find its lyrics |
| A mod you installed asks for data | The addresses named in the mod's `net:` permission | What the mod does |
| You set an upload address for screenshots | That address | To upload your screenshot |
| You turn on the weekly `winget upgrade` | The sources set in winget | To update your apps |

The servers above see your IP address, as with any web request.

Community `.txt` mods run commands and can use the network in any way. Read a mod before you install it.
