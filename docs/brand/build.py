"""Draws hero.png, desktop.png, social-preview.png and the language buttons. After changing docs/assets/logo.svg run:
    python docs/brand/build.py
Needs Microsoft Edge and Pillow (pip install pillow)."""
import base64,io,os,re,subprocess,tempfile
from pathlib import Path
from PIL import Image
HERE=os.path.dirname(os.path.abspath(__file__))
R,BG,P,T,D='#E2382D','#0D0D10','#16161B','#F2F2F4','#A2A2AB'
LOGO=re.sub(r'<\?xml.*?\?>|<!DOCTYPE.*?>|<!--.*?-->','',open(os.path.join(HERE,'..','assets','logo.svg'),encoding='utf-8').read(),flags=re.S).strip()
def logo(x,y,s): # docs/assets/logo.svg, nested as it is: any square SVG with a viewBox fits
    tag=re.sub(r'\s(?:x|y|width|height)="[^"]*"','',LOGO[:LOGO.index('>')+1])
    return tag.replace('<svg',f'<svg x="{x}" y="{y}" width="{100*s}" height="{100*s}"',1)+LOGO[LOGO.index('>')+1:]
def rr(x,y,w,h,r,f,st=None): return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{f}"'+(f' stroke="{st}" stroke-width="1.5"' if st else '')+'/>'
def tx(x,y,s,t,f=T,w=400,a='start',sp=0): return f'<text x="{x}" y="{y}" font-size="{s}" fill="{f}" font-weight="{w}" text-anchor="{a}" letter-spacing="{sp}">{t}</text>'
DEFS=f'''<defs><radialGradient id="g" cx=".78" cy=".45" r=".62"><stop offset="0" stop-color="{R}" stop-opacity=".42"/><stop offset=".5" stop-color="{R}" stop-opacity=".11"/><stop offset="1" stop-color="{R}" stop-opacity="0"/></radialGradient>
<pattern id="d" width="26" height="26" patternUnits="userSpaceOnUse"><circle cx="2" cy="2" r="1.3" fill="#fff" opacity=".055"/></pattern>
<linearGradient id="a" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{R}" stop-opacity=".45"/><stop offset="1" stop-color="{R}" stop-opacity="0"/></linearGradient>
<filter id="s" x="-20%" y="-20%" width="140%" height="150%"><feDropShadow dx="0" dy="18" stdDeviation="22" flood-color="#000" flood-opacity=".6"/></filter></defs>'''
def shot(name,x,y,w): # a real window of WinBlood (docs/brand/<name>.webp: sample data, no account or hardware names)
    im=Image.open(os.path.join(HERE,name+'.webp')).convert('RGB'); b=io.BytesIO(); im.save(b,'PNG'); h=w*im.height/im.width
    return f'<g filter="url(#s)">{rr(x,y,w,h,10,BG)}</g><clipPath id="{name}{w}"><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="10"/></clipPath><image clip-path="url(#{name}{w})" x="{x}" y="{y}" width="{w}" height="{h}" href="data:image/png;base64,{base64.b64encode(b.getvalue()).decode()}"/>'+rr(x,y,w,h,10,'none','#4A1D1A')
ICONS=['rust-explorer','rtaskmgr-win32','rust-settings','photoview','wiztree'] # the programs' own icons
def icon(name,x,y,z):
    b=io.BytesIO(); Image.open(os.path.join(HERE,'..','..','plugins',name,'app.ico')).convert('RGBA').resize((96,96),Image.LANCZOS).save(b,'PNG')
    return f'<image x="{x-z/2}" y="{y-z/2}" width="{z}" height="{z}" href="data:image/png;base64,{base64.b64encode(b.getvalue()).decode()}"/>'
def bar(w,bottom,s): # WinBlood's bar as it is on screen (48 px high, full width), with sample numbers and a sample clock
    W=w/s; o=f'<g transform="translate(0 {bottom-48*s}) scale({s})">'+rr(0,0,W,48,0,BG)+f'<path d="M0 .5h{W}" stroke="#4A1D1A"/>'
    g=lambda x,y,z,c,f: f'<text x="{x}" y="{y+z*.5}" font-size="{z}" font-family="Segoe Fluent Icons,Segoe MDL2 Assets" fill="{f}" text-anchor="middle">{chr(c)}</text>'
    o+=g(24,24,17,0xE713,'#C4544D'); m=W/2-(len(ICONS)+2)*22
    o+=g(m,24,15,0xE721,'#C4544D')+g(m+44,24,16,0xE7C4,'#C4544D')
    for c in (0,1):
        for r in (0,1): o+=rr(m+77.5+c*11,13.5+r*11,10,10,1.5,'#EE6B62' if r==0 else R)
    for i,n in enumerate(ICONS):
        x=m+132+i*44
        if i==0: o+=rr(x-20,4,40,40,4,'#5C1D19')
        o+=icon(n,x,22.5,24)+(rr(x-9,40,18,3,1.5,R) if i==0 else rr(x-3,40,6,3,1.5,'#A2A2AB') if i<4 else '')
    r=W-1920; b=lambda x,t,z=12.5,c=T,q=600,y=28.5: tx(x+r,y,z,t,c,q,'middle')
    o+=f'<path d="M{1346.5+r} 10v28" stroke="#4A1D1A"/>'+g(1363+r,24,12,0xE70E,R)
    for x,z in ((1379,77),(1460,119),(1583,91)): o+=rr(x+r,8,z,32,4,'#201318')
    for i,h in enumerate((3,2,4,7,4,3,5,3,2,3)): o+=rr(1474+r+i*4,16,3,16,.5,'#3B3035')+rr(1474+r+i*4,32-h,3,h,.5,'#A2A2AB')
    o+=f'<circle cx="{1600+r}" cy="24" r="6" fill="none" stroke="#4A4045" stroke-width="2.4"/><path d="M{1600+r} 18a6 6 0 0 1 2 11.6" fill="none" stroke="{T}" stroke-width="2.4"/>'
    o+=b(1417.5,'GPU 3%')+b(1541,'CPU 12%')+b(1638,'RAM 40%')+b(1699,'ENG')
    o+=g(1731+r,24,13,0xE839,T)+g(1756+r,24,14,0xE767,T)+g(1790+r,24,17,0xE777,R)+g(1822+r,24,17,0xE7E8,R)
    return o+b(1878,'12:00',13,T,600,19.5)+b(1878,'01-01-2027',11.5,'#C9C9D2',400,37)+'</g>'
def svg(w,h,body,r=0): return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" font-family="\'Segoe UI Variable Display\',\'Segoe UI\',system-ui,sans-serif">{DEFS}<clipPath id="c"><rect width="{w}" height="{h}" rx="{r}"/></clipPath><g clip-path="url(#c)"><rect width="{w}" height="{h}" fill="{BG}"/><rect width="{w}" height="{h}" fill="url(#g)"/><rect width="{w}" height="{h}" fill="url(#d)"/>{body}</g></svg>'
def chips(x,y,l,s=24):
    o=''
    for t,w in l: o+=rr(x,y,w,s*1.9,s*.95,'#1B1B21','#3A3A44')+tx(x+w/2,y+s*1.28,s,t,'#D8D8DE',600,'middle'); x+=w+12
    return o
hero=svg(1600,640,logo(80,44,1.3)+tx(80,302,124,'WinBlood',T,700,sp=-3)+tx(84,366,38,'The Windows shell, rebuilt in Rust.','#E4E4E9',600)+tx(84,414,28,'Bar, files, search, settings and task manager.',D)+chips(84,456,[('Windows 10 / 11',216),('15 languages',178),('Based on WinRust',230)])+shot('task-manager',980,36,590)+shot('explorer',800,176,590)+bar(1600,640,1.08),28)
social=svg(1280,640,logo(72,84,1.15)+tx(70,304,104,'WinBlood',T,700,sp=-2.5)+tx(74,366,33,'The Windows shell,','#E4E4E9',600)+tx(74,408,33,'rebuilt in Rust.','#E4E4E9',600)+chips(74,452,[('Windows 10 / 11',192),('15 languages',158)],21)+tx(74,560,22,'Based on WinRust',D)+shot('task-manager',740,40,510)+shot('explorer',600,196,510)+bar(1280,640,.85))
desk=svg(1600,900,shot('settings',800,60,760)+shot('explorer',60,150,900)+bar(1600,900,1.0),0)
L=['English','Русский','日本語','Português','简体中文','Čeština','Español','Deutsch','Français','Türkçe','繁體中文','한국어','Українська','العربية','Polski']
CODES=['en','ru','ja','pt','zh','cs','es','de','fr','tr','zh-TW','ko','uk','ar','pl']
os.makedirs(os.path.join(HERE,'lang'),exist_ok=True)
for c,n in zip(CODES,L): # one button per language; the "-on" one marks the page you are reading
    for on in (False,True):
        open(os.path.join(HERE,'lang',c+('-on' if on else '')+'.svg'),'w',encoding='utf-8',newline='\n').write(f'<svg xmlns="http://www.w3.org/2000/svg" width="136" height="38" viewBox="0 0 136 38"><rect x="1" y="1" width="134" height="36" rx="10" fill="{R if on else "#17171C"}" stroke="{R if on else "#4A1D1A"}" stroke-width="1.5"/><text x="68" y="24.5" font-family="Segoe UI,Noto Sans,Helvetica,Arial,sans-serif" font-size="15" font-weight="600" fill="{"#FFFFFF" if on else T}" text-anchor="middle">{n}</text></svg>\n')

EDGE=next(p for p in (os.path.join(os.environ.get(v,''),r'Microsoft\Edge\Application\msedge.exe') for v in ('ProgramFiles(x86)','ProgramFiles')) if os.path.isfile(p))
with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
    for name,art,w,h in (('hero',hero,1600,640),('social-preview',social,1280,640),('desktop',desk,1600,900)):
        page,png=Path(tmp,name+'.html'),Path(tmp,name+'.png')
        page.write_text('<!doctype html><meta charset=utf-8><style>*{margin:0}html{background:transparent}body>svg{display:block}</style>'+art,encoding='utf-8')
        subprocess.run([EDGE,'--headless=new','--disable-gpu','--hide-scrollbars','--default-background-color=00000000','--force-device-scale-factor=1',f'--user-data-dir={tmp}/edge',f'--window-size={w},{h}',f'--screenshot={png}',page.as_uri()],check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        im=Image.open(png).convert('RGB' if name in ('social-preview','desktop') else 'RGBA')
        Image.frombytes(im.mode,im.size,im.tobytes()).save(os.path.join(HERE,name+'.png'),optimize=True) # pixels only, no metadata
        print(name+'.png',im.size)
