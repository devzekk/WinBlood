"""Writes README.md (English) and docs/readme/README.<code>.md from one layout and docs/readme/text/<code>.json.
    python docs/readme/build.py
Every language gets the same page: change the layout here, the words in the json files."""
import json,re,sys
from pathlib import Path
HERE=Path(__file__).resolve().parent; ROOT=HERE.parent.parent
CODES=['en','es','pt','fr','de','pl','cs','tr','ru','uk','ar','ja','ko','zh','zh-TW']
REPO='https://github.com/devzekk/WinBlood.git'
ANCHORS=['look','features','speed','new','install','remove','faq']
def page(code):
    t=json.loads((HERE/'text'/f'{code}.json').read_text('utf-8')); up='' if code=='en' else '../../'
    if code!='en':
        en=json.loads((HERE/'text'/'en.json').read_text('utf-8')); assert list(t)==list(en),(code,set(en)^set(t))
        for k in en:
            for what in (r'\{\w+\}',r'`[^`]+`'): assert sorted(re.findall(what,t[k]))==sorted(re.findall(what,en[k])),(code,k)
            assert t[k].count('**')==en[k].count('**'),(code,k)
    kbd=lambda *k:'+'.join(f'<kbd>{x}</kbd>' for x in k)
    links=dict(alt_space=kbd('Alt','Space'),cad=kbd('Ctrl','Alt','Del'),rust='[Rust](https://rustup.rs)',vs='[Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/)',
        winrust='[WinRust](https://github.com/HuhDept/WinRust)',contributors=f'[{t["contributors"]}](https://github.com/HuhDept/WinRust/graphs/contributors)',releases=f'[{t["releases"]}]({"../../releases" if code=="en" else "../../../../releases"})',vbs_test=f'[{t["vbs_test"]}](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090)',mit=f'[MIT]({up}LICENSE-MIT)',apache=f'[Apache-2.0]({up}LICENSE-APACHE)')
    T={k:re.sub(r'\{(\w+)\}',lambda m:links[m[1]],v) for k,v in t.items()}
    href=lambda c: (f'{up}README.md' if c=='en' else f'docs/readme/README.{c}.md' if code=='en' else f'README.{c}.md')
    names=dict(zip(CODES,['English','Español','Português','Français','Deutsch','Polski','Čeština','Türkçe','Русский','Українська','العربية','日本語','한국어','简体中文','繁體中文']))
    buttons='\n'.join('  '+' '.join(f'<a href="{href(c)}"><img src="{up}docs/brand/lang/{c}{"-on" if c==code else ""}.svg" alt="{names[c]}" height="32"></a>' for c in CODES[i:i+5])+('<br>' if i<10 else '') for i in range(0,15,5))
    badge=lambda text,name,color='E2382D': f'  <img src="https://img.shields.io/badge/{text}-{color}?style=flat-square&labelColor=0D0D10" alt="{name}">'
    badges='\n'.join((badge('Windows-10%20%7C%2011%20x64','Windows 10 | 11 x64'),badge('made%20with-Rust','Rust').replace('labelColor=0D0D10','labelColor=0D0D10&logo=rust&logoColor=white'),badge('no-.NET%20%C2%B7%20Electron','No .NET, no Electron'),badge('languages-15','15'),badge('license-MIT%20%7C%20Apache--2.0','MIT | Apache-2.0')))
    nav=' · '.join(f'<a href="#{a}"><b>{T["nav_"+a]}</b></a>' for a in ANCHORS)
    h=lambda a: f'<h2 id="{a}">{T[a+"_title"]}</h2>'
    b=lambda s: re.sub(r'\*\*(.+?)\*\*',r'<b>\1</b>',re.sub(r'`([^`]+)`',r'<code>\1</code>',re.sub(r'\[([^\]]+)\]\(([^)]+)\)',r'<a href="\2">\1</a>',s))) # inside html blocks
    points=lambda k,n: '<ul>'+''.join(f'<li>{b(T[f"{k}_{i}"])}</li>' for i in range(1,n+1))+'</ul>'
    icon=lambda n: f'<img src="{up}docs/brand/icons/{n}.png" width="40" alt="">'
    cell=lambda n,k: f'<td width="33%" valign="top">{icon(n)}<br><b>{T[k]}</b><br>{b(T[k+"_text"])}</td>'
    faq='\n'.join(f'<details>\n<summary><b>{T[f"faq_{k}_q"]}</b></summary>\n<br>\n{b(T[f"faq_{k}_a"])}\n<br><br>\n</details>' for k in ('both','keep','update','lang'))
    img=lambda n,k: f'<td width="50%" align="center" valign="top"><img src="{up}docs/brand/{n}.webp" alt="{T[k]}"><br><sub><b>{T[k]}</b></sub></td>'
    body=f'''<!-- Made by docs/readme/build.py. Change the words in docs/readme/text/{code}.json, not here. -->
<p align="center"><img src="{up}docs/brand/hero.png" alt="WinBlood" width="100%"></p>

<p align="center">
{buttons}
</p>

<p align="center"><b>{T["tagline"]}</b><br>{T["intro"]}</p>

<p align="center">
{badges}
</p>
<p align="center">{nav}</p>

{h("look")}

<p align="center"><img src="{up}docs/brand/desktop.png" alt="{T["cap_desktop"]}" width="100%"><br><sub><b>{T["cap_desktop"]}</b></sub></p>
<table>
<tr>
{img("settings","cap_settings")}
{img("task-manager","cap_tasks")}
</tr>
</table>
<p align="center"><sub>{T["look_note"]}</sub></p>

{h("features")}

<table>
<tr>
{cell("topbar","bar")}
{cell("files","files")}
{cell("search","search")}
</tr>
<tr>
{cell("settings","settings")}
{cell("tasks","tasks")}
{cell("tools","tools")}
</tr>
</table>
<p align="center"><a href="{up}docs/components.md"><b>{T["features_more"]}</b></a></p>

{h("speed")}

{T["speed_intro"]}

<p align="center"><img src="{up}docs/brand/optimization.webp" alt="{T["speed_cap"]}" width="85%"><br><sub><b>{T["speed_cap"]}</b></sub></p>

<table>
<tr>
<td width="50%" valign="top"><b>{T["speed_on_title"]}</b>{points("speed_on",5)}</td>
<td width="50%" valign="top"><b>{T["speed_you_title"]}</b>{points("speed_you",4)}</td>
</tr>
</table>

<h3>{T["speed_fps_title"]}</h3>

{T["speed_fps_text"]}

> [!NOTE]
> {T["speed_undo"]}

{h("new")}

'''+'\n'.join(f'- {T["new_"+k]}' for k in ('theme','desks','search','music','speed','fixes'))+f'''

{h("install")}

> [!WARNING]
> {T["install_warning"]}

1. {T["get_1"]}
2. {T["get_2"]}
3. {T["get_3"]}

{T["install_try"]}

<details>
<summary><b>{T["build_title"]}</b></summary>
<br>

1. {T["install_1"]}
2. {T["install_2"]}

   ```powershell
   git clone {REPO}
   cd WinBlood
   powershell -ExecutionPolicy Bypass -File scripts\\build-all.ps1
   ```

3. {T["install_3"]}

</details>

{h("remove")}

{T["remove_text"]}

> [!TIP]
> {T["remove_tip"]}

{h("faq")}

{faq}

<h2 id="credits">{T["credits_title"]}</h2>

{T["credits_text"]}

{T["license_text"]}
'''
    if code=='ar': body=body.replace('<p align="center"><b>','<div dir="rtl">\n\n<p align="center"><b>',1)+'\n</div>\n'
    return body
only=sys.argv[1:] or CODES
for c in only:
    if not (HERE/'text'/f'{c}.json').exists(): print('missing',c); continue
    (ROOT/'README.md' if c=='en' else HERE/f'README.{c}.md').write_text(page(c),encoding='utf-8',newline='\n'); print('ok',c)
