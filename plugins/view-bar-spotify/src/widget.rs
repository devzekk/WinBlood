//! O widget de uma barra: estado, animacoes, desenho e mouse. As medidas sao em DIP (1 = um pixel a 100%).
use crate::{app::{App, post_close}, backdrop, bars, design::*, gfx::*, media::{self, Do, Repeat}, settings, t, theme::Rgb};
use std::time::{Duration, Instant};
use windows::Win32::{Foundation::*, Graphics::Direct2D::ID2D1Bitmap, UI::WindowsAndMessaging::*};
use windows_numerics::Matrix3x2;

pub const WIDE: f64 = 270.0; // largura da janela; a pilula se ajusta ao titulo

#[derive(Clone, Copy, PartialEq)]
enum Level { Full, Name, Compact, Disc } // tudo; capa, nome e tempo; capa e ondas; so a capa
impl Level {
    /// O nome e o tempo aparecem.
    fn named(self) -> bool { matches!(self, Level::Full | Level::Name) }
}

/// Valor que desliza ate o destino, acelerando e freando.
#[derive(Clone, Copy)]
pub struct Anim { from: f64, to: f64, start: Instant, ms: f64 }
impl Anim {
    pub fn at(v: f64) -> Anim { Anim { from: v, to: v, start: Instant::now(), ms: 0.0 } }
    pub fn go(&mut self, to: f64, ms: u64, delay: u64) {
        if self.to == to { return }
        *self = Anim { from: self.now(), to, start: Instant::now() + Duration::from_millis(delay), ms: ms as f64 };
    }
    pub fn now(&self) -> f64 {
        let p = Instant::now().saturating_duration_since(self.start).as_secs_f64() * 1000.0 / self.ms.max(0.001);
        if p >= 1.0 { return self.to }
        let e = if p < 0.5 { 4.0 * p * p * p } else { 1.0 - (2.0 - 2.0 * p).powi(3) / 2.0 };
        self.from + (self.to - self.from) * e
    }
    pub fn moving(&self) -> bool { self.from != self.to && self.start.elapsed().as_secs_f64() * 1000.0 < self.ms }
}

/// Coisas marcadas para daqui a pouco; o numero descarta as que ficaram velhas.
#[derive(Clone, Copy, PartialEq)]
enum Later { Open(u32), Opened(u32), Gone(u32), Left(u32), Card(u32), Toast(u32) }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit { None, Body, Disc, Seek, Prev, Play, Next, Shuffle, Repeat }

pub struct Widget {
    pub index: usize, pub hwnd: HWND,
    surface: Option<Surface>, scale: f64, top: bool,
    x: i32, y: i32, w: i32, h: i32,
    pub shown: bool, visible: bool, expanded: bool, hover: bool, over: bool, controls: bool, dragging: bool,
    scene: u32, leave: u32, toasts: u32,
    later: Vec<(Instant, Later)>,
    small: f64, wide: f64, text_w: f64, level: Level, room: f64,
    offset: Option<i32>, group: Option<i32>, icons_end: i32, last_scan: Option<bars::Found>, aside: Option<i32>, steady: bool,
    fit: String, track: u32, next_tick: Instant, slide: Instant,
    title: Option<Text>, artist: Option<Text>, time: Option<Text>, times: String, time_w: f64, bar: Option<HWND>, toast: Option<Text>, cover: Option<ID2D1Bitmap>,
    root: Anim, pill: Anim, info: Anim, cover_a: Anim, controls_a: Anim, eq: Anim, fill: Anim, line_h: Anim, line_a: Anim, texts: Anim, right: Anim, toast_a: Anim,
    pub hot: Hit, down: Option<(Hit, i32, i32)>,
}

impl Widget {
    pub fn new(index: usize, hwnd: HWND) -> Widget {
        let now = Instant::now();
        let a = Anim::at;
        Widget {
            index, hwnd, surface: None, scale: 1.0, top: false, x: 0, y: 0, w: 0, h: 0,
            shown: false, visible: false, expanded: false, hover: false, over: false, controls: false, dragging: false,
            scene: 0, leave: 0, toasts: 0, later: vec![], small: 30.0, wide: WIDE, text_w: 50.0, level: Level::Full, room: f64::MAX,
            offset: settings::offset(index), group: None, icons_end: i32::MIN, last_scan: None, aside: None, steady: false, fit: String::new(), track: u32::MAX, next_tick: now, slide: now,
            title: None, artist: None, time: None, times: String::new(), time_w: 0.0, bar: None, toast: None, cover: None,
            root: a(0.0), pill: a(30.0), info: a(0.0), cover_a: a(0.0), controls_a: a(0.0), eq: a(1.0), fill: a(0.0), line_h: a(2.0), line_a: a(1.0), texts: a(1.0), right: a(1.0), toast_a: a(0.0),
            hot: Hit::None, down: None,
        }
    }

    fn anims(&self) -> [&Anim; 12] { [&self.root, &self.pill, &self.info, &self.cover_a, &self.controls_a, &self.eq, &self.fill, &self.line_h, &self.line_a, &self.texts, &self.right, &self.toast_a] }
    fn after(&mut self, ms: u64, l: Later) { self.later.push((Instant::now() + Duration::from_millis(ms), l)) }

    // ---------- o que esta tocando ----------

    pub fn on_media(&mut self, app: &mut App) {
        if !app.m.playing && !self.shown { return }
        if self.track != app.m.track { self.show_track(app) }
        if app.m.playing && !self.shown { self.appear(app) }
    }

    fn show_track(&mut self, app: &App) {
        self.track = app.m.track;
        self.cover = None;
        self.fit.clear();
        self.fit_width(app);
        if self.expanded { self.cover_a.go(if app.m.cover.is_some() { 1.0 } else { 0.0 }, 350, 0); self.wave(app) }
    }

    fn appear(&mut self, app: &mut App) {
        self.scene += 1;
        self.shown = true;
        self.scan(app, true);
        self.fit_width(app);
        self.place(app);
        self.root.go(1.0, 300, 0);
        self.after(900, Later::Open(self.scene));
        self.next_tick = Instant::now() + Duration::from_millis(500);
    }

    /// Tocando, as ondas; com o mouse em cima ou em pausa, os botoes.
    fn wave(&mut self, app: &App) { self.show_controls(buttons(self.over, app.m.playing)) }

    fn show_controls(&mut self, on: bool) {
        self.controls = on;
        let on = on && self.level == Level::Full; // no compacto ficam so as ondas
        self.controls_a.go(if on { 1.0 } else { 0.0 }, 300, 0);
        self.eq.go(if on { 0.0 } else { 1.0 }, 300, 0);
    }

    fn disappear(&mut self, app: &mut App) {
        self.scene += 1;
        (self.shown, self.expanded) = (false, false);
        app.close_card(self.index);
        self.info.go(0.0, 250, 0);
        self.cover_a.go(0.0, 350, 200);
        self.pill.go(self.small, 550, 0);
        self.root.go(0.0, 350, 650);
        self.after(1050, Later::Gone(self.scene));
    }

    /// Um quadro. Devolve em quantos milissegundos quer o proximo.
    pub fn frame(&mut self, app: &mut App) -> u32 {
        let now = Instant::now();
        let mut due = vec![];
        self.later.retain(|l| if l.0 <= now { due.push(l.1); false } else { true });
        for l in due { self.run(app, l) }
        if self.shown && now >= self.next_tick {
            self.next_tick = now + Duration::from_millis(500);
            self.tick(app);
        }
        if self.visible { self.write_time(app); self.draw(app) }
        let sliding = self.hover && self.level.named() && (self.title.as_ref().is_some_and(|t| t.width > self.text_w + 1.0) || self.artist.as_ref().is_some_and(|t| t.width > self.text_w - self.time_w + 1.0));
        let pace = if self.visible && self.anims().iter().any(|a| a.moving()) { 15 }
            else if self.visible && (sliding || app.m.playing && (app.glass || self.level != Level::Name && (!self.controls || self.level != Level::Full))) { 33 }
            else if self.shown { 500 } else { u32::MAX };
        self.later.iter().map(|l| l.0.saturating_duration_since(now).as_millis() as u32 + 1).fold(pace, u32::min)
    }

    /// O tempo so e redesenhado quando o segundo muda.
    fn write_time(&mut self, app: &App) {
        let now = app.m.times().unwrap_or_default();
        if now == self.times { return }
        self.fit_width(app); // the length can arrive after the title: the name must make room for the time
        self.time = if now.is_empty() { None } else { app.gfx.text(&now, &app.font, 10.0, false, Some(12.0), 200.0, 1.0) };
        self.times = now;
    }

    /// Volta para cima da barra assim que um clique nela a traz para a frente.
    pub fn stay_above(&self) { if self.visible && let Some(b) = self.bar { bars::keep_above(self.hwnd, b) } }

    fn run(&mut self, app: &mut App, l: Later) {
        match l {
            Later::Open(s) if s == self.scene => {
                self.pill.go(self.wide, 650, 0);
                self.info.go(1.0, 350, 300);
                self.after(450, Later::Opened(s));
            }
            Later::Opened(s) if s == self.scene => {
                self.expanded = true;
                self.cover_a.go(if app.m.cover.is_some() { 1.0 } else { 0.0 }, 350, 0);
                self.wave(app);
            }
            Later::Gone(s) if s == self.scene => self.place(app),
            Later::Left(n) if n == self.leave => { self.over = false; app.close_card(self.index); self.fit_width(app); self.wave(app) }
            Later::Card(n) if n == self.leave && self.expanded && !self.dragging && !app.menu_open() && settings::preview() => app.open_card(self.index),
            Later::Toast(n) if n == self.toasts => {
                self.texts.go(if self.level.named() { 1.0 } else { 0.0 }, 200, 0);
                self.right.go(1.0, 200, 0);
                self.toast_a.go(0.0, 200, 0);
            }
            _ => {}
        }
    }

    /// Duas vezes por segundo, so enquanto o widget aparece: lugar, espaco livre e hora de sumir.
    fn tick(&mut self, app: &mut App) {
        if !app.m.playing {
            let mut wait = settings::hide_after();
            if wait == 0 && app.m.id.is_none() { wait = 30 } // "nunca" vale enquanto o player esta aberto
            if wait > 0 && app.m.last_play.is_none_or(|p| p.elapsed().as_secs() > wait) { return self.disappear(app) }
        }
        // barra sem novidade: uma leitura por segundo; algo mudou: confere logo no passo seguinte
        if std::mem::take(&mut self.steady) {} else if self.allowed() && !app.hidden { self.scan(app, false) }
        self.fit_width(app);
        if self.expanded && self.controls != buttons(self.over, app.m.playing) { self.wave(app) }
        self.place(app);
    }

    // ---------- lugar na barra ----------

    /// Mede o espaco livre ate os icones. Vale depois de duas leituras iguais, para um aviso passageiro nao contar.
    fn scan(&mut self, app: &App, now: bool) {
        if self.dragging || app.menu_open() { return }
        let Some(bar) = bars::get(self.index).filter(|b| b.usable && !bars::capturing(b)) else { return };
        let s = bar.scale;
        let right = self.x + self.w;
        let aside = self.aside.is_some();
        let long = (self.pill.now().max(self.small) * s) as i32 + 1;
        let (left, right) = if aside { (self.x - 1, self.x + long) } else { (right - long, right) };
        let (vis, off) = (self.visible, self.offset);
        let anchor = |group: i32| if vis && !aside { right } else { group - off.unwrap_or((6.0 * s) as i32) };
        let Some(mut r) = bars::scan(&bar, if vis { (left, right + 1) } else { (0, 0) }, aside, anchor) else { return };
        // o widget pode estar tapando os ultimos icones: se eles continuam ao lado, vale o fim que ja se conhecia
        if vis && !aside && self.icons_end > left && r.icons_end >= left - (40.0 * s) as i32 { r.icons_end = self.icons_end }
        let same = self.last_scan == Some(r);
        self.last_scan = Some(r);
        self.steady = same;
        if !now && !same { return }
        self.icons_end = r.icons_end;
        if self.index > 0 { self.group = Some(r.group) }
        // 20 px de folga: o proximo icone que abrir aparece ali e o widget encolhe antes de cobri-lo
        self.room = (anchor(r.group) - r.icons_end) as f64 / s - 20.0;
        // o lugar dele e o maior vao livre, antes dos icones; sem vao, junto da bandeja. O usuario arrastou: fica onde ele quis
        let free = r.gap.1 as f64 / s - 28.0;
        let wall = self.index == 0 && Motion::load() != Motion::Off;
        let can = self.offset.is_none() && !settings::compact() && !wall && !bars::oxid(&bar);
        let to = (can && go_aside(aside, free, self.small + 75.0)).then(|| r.gap.0 + (8.0 * s) as i32);
        if to.is_some() { self.room = free }
        if to != self.aside {
            self.aside = to;
            self.fit.clear();
            app.close_card(self.index);
        }
    }

    fn allowed(&self) -> bool {
        match settings::place() {
            settings::Where::Primary => self.index == 0,
            settings::Where::Others => self.index > 0 || bars::others().is_empty(), // sem outra barra, fica na principal
            settings::Where::All => true,
        }
    }

    pub fn place(&mut self, app: &mut App) {
        let bar = if self.shown && self.allowed() && !app.hidden { bars::get(self.index) } else { None };
        let show = if self.shown { bar.is_some_and(|b| b.usable) } else { self.visible && self.root.now() > 0.01 };
        if !show {
            app.close_card(self.index);
            if self.visible { unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); } }
            self.visible = false;
            if !self.shown { self.surface = None; self.cover = None } // escondido, nao guarda imagem
            return;
        }
        if let Some(bar) = bar {
            // a janela tem exatamente a altura da barra: nada consegue aparecer fora dela
            let s = bar.scale;
            if s != self.scale { self.cover = None; self.fit.clear() }
            (self.scale, self.top) = (s, bar.top);
            // No dock Oxid (barra curta e flutuante) o widget nao cabe dentro dela sem tapar icones: flutua por cima.
            let oxid = bars::oxid(&bar) && !bar.top;
            if oxid {
                self.h = (40.0 * s).round() as i32;
            } else {
                self.h = bar.rect.bottom - bar.rect.top;
            }
            (self.w, self.h) = ((WIDE * s) as i32, self.h);
            let small = (self.h as f64 / s - 6.0).clamp(18.0, 56.0); // 3 px livres em cima e embaixo, como os botoes da barra
            if small != self.small {
                self.small = small;
                self.cover = None;
                self.fit_width(app);
                self.pill = Anim::at(if self.expanded { self.wide } else { small });
            }
            if !self.dragging {
                let max = (bar.rect.right - self.w).max(bar.rect.left);
                // a parte vazia da janela, antes da pilula, pode ficar fora: a pilula chega ate a ponta da barra
                let min = bar.rect.left - ((WIDE - self.wide).max(0.0) * s) as i32;
                self.x = if let Some(x) = self.aside.filter(|_| !oxid) { x } else { (self.group.unwrap_or(bar.tray) - self.offset.unwrap_or((6.0 * s) as i32) - self.w).clamp(min, max) };
                if oxid {
                    self.y = bar.rect.top - self.h - (4.0 * s) as i32;
                } else {
                    self.y = bar.rect.top;
                }
            }
        }
        if self.surface.as_ref().is_none_or(|f| (f.w, f.h) != (self.w, self.h)) { self.surface = Surface::new(self.w, self.h).ok() }
        if !self.visible {
            self.visible = true;
            self.draw(app);
            unsafe { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); }
        }
        self.bar = bar.map(|b| b.hwnd).or(self.bar);
        self.stay_above();
    }

    /// Tamanho da pilula conforme o titulo, o modo compacto e o espaco livre na barra.
    pub fn fit_width(&mut self, app: &App) {
        // com o fundo 3D, ele aparece atraves da barra e parece um monte de icones: a medida do espaco nao vale.
        // la o player grande ja esta na tela, entao aqui fica o compacto, nunca so a capa
        let wall = self.index == 0 && Motion::load() != Motion::Off;
        let want_compact = (settings::compact() || wall) && !self.over;
        let key = format!("{}|{}|{}|{}|{}|{want_compact}|{wall}|{:.0}|{}", app.m.track, self.small, app.glass, app.font, self.scale, self.room, app.m.end / 10_000_000);
        if key == self.fit { return }
        self.fit = key;
        let g = &app.gfx;
        let end = if app.glass { 8.0 } else { 2.0 };
        let (rest, compact) = (self.small + 5.0 + 8.0 + 62.0 + end, self.small + 4.0 + 62.0 + end);
        let width = |s: &str, size, bold| g.text(s, &app.font, size, bold, None, 100.0, 1.0).map_or(0.0, |t| t.width);
        let mut want = width(&app.m.title, 11.5, true);
        // a largura do tempo e a do fim da musica, para o artista nao andar a cada segundo
        self.time_w = if self.small >= 28.0 && app.m.end > 0 { let e = media::clock(app.m.end); width(&format!("{e} / {e}"), 10.0, false) + 6.0 } else { 0.0 };
        (self.time, self.times) = (None, String::new()); // the time of the previous player must not stay over the name
        if self.small >= 28.0 { want = want.max(self.time_w + width(&app.m.artist, 10.0, false)) }
        let least = self.time_w.max(50.0);
        let mut text = (want + 1.0).clamp(least, (WIDE - rest).max(least));
        if rest + text > self.room { text = (self.room - rest).max(least) } // primeiro encurta o texto
        // falta lugar para as ondas e os botoes: saem eles, e nao o nome (os botoes continuam no cartao, com o mouse em cima)
        let short = self.small + 5.0 + 4.0 + end;
        self.level = if !want_compact && rest + text <= self.room { Level::Full } else if !want_compact && short + least <= self.room { Level::Name } else if wall || compact <= self.room { Level::Compact } else { Level::Disc };
        if self.level == Level::Name { text = (want + 1.0).clamp(least, (self.room - short).min(WIDE - short)) }
        self.text_w = text;
        self.title = g.text(&app.m.title, &app.font, 11.5, true, Some(13.0), text, 1.0);
        self.artist = g.text(&app.m.artist, &app.font, 10.0, false, Some(12.0), (text - self.time_w).max(1.0), 1.0);
        self.wide = match self.level { Level::Full => rest + text, Level::Name => short + text, Level::Compact => compact, Level::Disc => self.small };
        let full = if self.level.named() { 1.0 } else { 0.0 };
        self.texts.go(full, 200, 0);
        self.line_a.go(full, 200, 0);
        self.slide = Instant::now();
        if self.expanded { self.pill.go(self.wide, 300, 0); self.show_controls(self.controls) }
    }

    pub fn show_volume(&mut self, app: &App, v: Option<f32>) {
        self.toasts += 1;
        let full = self.level.named();
        let s = match v { None if full => t("No audio", "Sem áudio").into(), None => "–".into(), Some(v) => format!("{}{:.0}%", if full { "Volume " } else { "" }, v * 100.0) };
        self.toast = app.gfx.text(&s, &app.font, 11.5, true, None, 200.0, 1.0);
        self.texts.go(0.0, 80, 0);
        if !full { self.right.go(0.0, 80, 0) }
        self.toast_a.go(1.0, 80, 0);
        self.after(1300, Later::Toast(self.toasts));
    }

    pub fn restyle(&mut self, app: &App) { self.cover = None; self.fit.clear(); self.fit_width(app) }

    // ---------- desenho ----------

    fn draw(&mut self, app: &App) {
        let Some(surface) = &self.surface else { return };
        let (h, s, glass, th) = (self.small, self.scale, app.glass, &app.theme);
        let px = |v: f64| (v * s).round() / s;
        let pic = if glass { h - 7.0 } else { h - 6.0 };
        if self.cover.is_none() && let Some(c) = &app.m.cover { self.cover = app.gfx.bitmap(&c.small((pic * s).round() as usize)) }
        let (wide, y) = (px(self.pill.now()), px((self.h as f64 / s - h) / 2.0));
        let x = if self.aside.is_some() { 0.0 } else { WIDE - wide };
        let round = if glass { h / 2.0 } else if th.square { 0.0 } else { 8.0 };
        let info = self.info.now();
        let _ = app.gfx.paint(surface, s, |g| g.clip(rc(x, y, wide, h), || {
            // quase transparente, so para o mouse contar em toda a pilula
            g.rect(rc(x, y, wide, h), 0.0, Rgb(0, 0, 0), 1.01 / 255.0);
            if glass { g.glass(rc(x, y, wide, h), round) } else { g.rect(rc(x, y, wide, h), round, th.hover, self.fill.now()) }

            let bottom = if h >= 28.0 { 3.0 } else { 2.0 } + if glass { 1.0 } else { 0.0 };
            let tx = x + h + 5.0;
            let two = h >= 28.0;
            let ty = px(y + (h - bottom - if two { 25.0 } else { 13.0 }) / 2.0);
            let ta = info * self.texts.now();
            for (text, top, line, color) in [(&self.title, ty, 13.0, th.text), (&self.artist, ty + 13.0, 12.0, th.dim)] {
                if line == 12.0 && !two { continue }
                let left = if line == 12.0 { self.time_w } else { 0.0 }; // o tempo vem antes do artista
                let (tx, tw) = (tx + left, self.text_w - left);
                if tw < 30.0 { continue } // um pedaco do artista nao diz nada
                let extra = text.as_ref().map_or(0.0, |t| t.width - tw);
                let sliding = self.hover && extra > 1.0;
                let dx = if sliding { slide(self.slide.elapsed().as_secs_f64(), extra) } else { 0.0 };
                g.clip(rc(tx, top, tw, line), || g.write(text, tx - dx, top, color, ta, sliding));
            }
            if two { g.write(&self.time, tx, ty + 13.0, app.accent, ta, false) }
            if let Some(t) = &self.toast { g.write(&self.toast, tx, px(y + (h - bottom - t.height()) / 2.0), th.text, info * self.toast_a.now(), false) }

            if matches!(self.level, Level::Full | Level::Compact) {
                let end = if glass { 8.0 } else { 2.0 };
                let (rx, mid) = (x + self.wide - end - 62.0, y + (h - 2.0) / 2.0);
                let ra = info * self.right.now();
                let time = app.started.elapsed().as_secs_f64();
                if self.eq.now() > 0.0 {
                    for i in 0..11 {
                        let f = i as f64;
                        let wave = (time * (4.0 + (i % 4) as f64) + f * 1.7).sin().abs();
                        let bar = if app.m.playing { 2.0 + (h - 14.0) * (1.0 - (f - 5.0).abs() / 7.0) * wave } else { 2.0 };
                        g.rect(rc(rx + 31.0 - 24.2 + f * 4.4 + 1.2, mid - bar / 2.0, 2.0, bar), 0.0, app.accent, ra * self.eq.now() * if i % 3 == 1 { 1.0 } else { 0.7 });
                    }
                }
                for (i, hit) in [Hit::Prev, Hit::Play, Hit::Next].into_iter().enumerate() {
                    app.button(g, hit, self.hot == hit, rx + 1.0 + 20.0 * i as f64 + 10.0, mid, ra * self.controls_a.now());
                }
            }

            let (lh, lw) = (self.line_h.now(), self.wide - (h + 5.0) - if glass { h / 2.0 } else { 6.0 });
            let ly = y + h - if glass { 3.0 } else { 1.0 } - lh;
            let la = info * self.line_a.now();
            if app.m.end > 0 {
                g.rect(rc(tx, ly, lw, lh), 0.0, th.text, la * 0.16);
                g.rect(rc(tx, ly, lw * app.m.part(), lh), 0.0, app.accent, la);
            }

            if glass && let Some(r) = &app.ring {
                let c = pt(x + h / 2.0, y + h / 2.0);
                let turn = if app.m.playing { app.started.elapsed().as_secs_f32() * 60.0 % 360.0 } else { 0.0 };
                g.moved(Matrix3x2::rotation_around(turn, c), || g.picture(r, rc(x + 1.0, y + 1.0, h - 2.0, h - 2.0), 0.0, 1.0));
            }
            let ca = self.cover_a.now();
            app.logo(g, x + h / 2.0, y + h / 2.0, if glass { h * 0.5 } else { h * 0.62 }, 1.0 - ca);
            if let Some(b) = &self.cover {
                let c = px((h - pic) / 2.0);
                g.picture(b, rc(x + c, y + c, pic, pic), if glass { h } else if th.square { 0.0 } else { 4.0 }, ca);
            }
        }));
        surface.show(self.hwnd, self.x, self.y, self.root.now());
    }

    /// Lugar da pilula na tela, em pixels, para o cartao e o menu; true quando a barra fica no topo.
    pub fn pill_rect(&self) -> (RECT, f64, bool) {
        let s = self.scale;
        let (w, h) = ((self.pill.now() * s) as i32, (self.small * s) as i32);
        let top = self.y + (self.h - h) / 2;
        let left = if self.aside.is_some() { self.x } else { self.x + self.w - w };
        (RECT { left, top, right: left + w, bottom: top + h }, s, self.top)
    }

    // ---------- mouse ----------

    /// Onde a pilula comeca na janela: encostada na direita junto da bandeja, na esquerda quando esta no vao antes dos icones.
    fn pill_x(&self) -> f64 { if self.aside.is_some() { 0.0 } else { WIDE - self.pill.now() } }

    fn hit(&self, app: &App, x: i32, y: i32) -> Hit {
        let (x, y) = (x as f64 / self.scale - self.pill_x(), y as f64 / self.scale - (self.h as f64 / self.scale - self.small) / 2.0);
        let h = self.small;
        if x < 0.0 || y < -3.0 || y > h + 3.0 { return Hit::None }
        if self.level.named() && self.expanded {
            if y >= h - if app.glass { 10.0 } else { 8.0 } && x >= h + 5.0 && x <= self.wide - if app.glass { h / 2.0 } else { 6.0 } { return Hit::Seek }
            let rx = self.wide - if app.glass { 8.0 } else { 2.0 } - 61.0;
            if self.level == Level::Full && self.controls && x >= rx && x < rx + 60.0 { return [Hit::Prev, Hit::Play, Hit::Next][((x - rx) / 20.0) as usize] }
        }
        if x < h { Hit::Disc } else { Hit::Body }
    }

    pub fn mouse_move(&mut self, app: &mut App, x: i32, y: i32) {
        if let Some((Hit::Body | Hit::Disc, dx, start)) = self.down {
            let to = self.x + x - dx;
            if !self.dragging && (to - start).abs() < 5 { return }
            self.dragging = true;
            app.close_card(self.index);
            self.x = to;
            if self.aside.take().is_some() {
                // daqui em diante a pilula encosta na direita da janela: a janela recua para ela nao pular
                let back = ((WIDE - self.pill.now()) * self.scale) as i32;
                self.x -= back;
                self.down = Some((Hit::Body, dx + back, start));
            }
            return;
        }
        if !self.hover {
            self.hover = true;
            self.fill.go(1.0, 120, 0);
            self.slide = Instant::now();
            self.set_over(app, true);
        }
        let hit = self.hit(app, x, y);
        if hit != self.hot {
            self.line_h.go(if hit == Hit::Seek { 4.0 } else { 2.0 }, 120, 0);
            self.hot = hit;
        }
        unsafe { SetCursor(LoadCursorW(None, if matches!(hit, Hit::Seek | Hit::Disc) { IDC_HAND } else { IDC_ARROW }).ok()); }
    }

    pub fn mouse_leave(&mut self, app: &mut App) {
        if self.down.is_some() { return }
        self.hover = false;
        self.hot = Hit::None;
        self.fill.go(0.0, 180, 0);
        self.line_h.go(2.0, 150, 0);
        let on = app.card_hover();
        self.set_over(app, on);
    }

    /// Mouse no widget ou no cartao. A saida espera um pouco, para dar tempo de ir de um ao outro.
    pub fn set_over(&mut self, app: &mut App, on: bool) {
        self.leave += 1;
        if on == self.over && (!on || app.card_of(self.index)) { return }
        if !on { return self.after(350, Later::Left(self.leave)) }
        self.over = true;
        if !self.expanded { return }
        self.fit_width(app);
        self.show_controls(true);
        self.after(450, Later::Card(self.leave));
    }

    pub fn mouse_down(&mut self, app: &App, x: i32, y: i32) {
        let hit = self.hit(app, x, y);
        self.down = Some((hit, x, self.x));
        if hit == Hit::Seek {
            let lx = x as f64 / self.scale - self.pill_x() - self.small - 5.0;
            media::send(Do::Seek(lx / (self.wide - self.small - 5.0 - if app.glass { self.small / 2.0 } else { 6.0 })));
        }
    }

    pub fn mouse_up(&mut self, app: &mut App, x: i32, y: i32) {
        let Some((hit, ..)) = self.down.take() else { return };
        if self.dragging {
            self.dragging = false;
            if let Some(b) = bars::get(self.index) { self.set_offset(Some(self.group.unwrap_or(b.tray) - self.x - self.w)) }
            return self.place(app);
        }
        if hit != self.hit(app, x, y) { return }
        match hit { Hit::Body | Hit::Disc => app.open_player(), _ => press(hit) }
    }

    pub fn set_offset(&mut self, v: Option<i32>) { self.offset = v; settings::set_offset(self.index, v) }
}

/// O cartao termina com a pilula; se assim sairia da tela, comeca com ela.
fn card_x(pill: RECT, w: i32, screen: RECT) -> i32 {
    let x = pill.right - w;
    if x >= screen.left { x } else { pill.left.min(screen.right - w).max(screen.left) }
}

/// Os botoes tomam o lugar das ondas?
fn buttons(over: bool, playing: bool) -> bool { over || !playing }

/// Cabem ali o nome, o tempo e as ondas? Quem ja esta la so sai quando falta mesmo, para nao ficar indo e vindo.
fn go_aside(now: bool, free: f64, rest: f64) -> bool { free >= rest + if now { 80.0 } else { 110.0 } }

/// Os textos cortados deslizam ate o fim e voltam, a 30 px por segundo.
fn slide(t: f64, extra: f64) -> f64 {
    let (go, wait) = ((extra / 30.0).max(0.6), 0.9);
    let t = t % (2.0 * wait + 2.0 * go);
    if t < wait { 0.0 } else if t < wait + go { extra * (t - wait) / go } else if t < 2.0 * wait + go { extra } else { extra * (1.0 - (t - 2.0 * wait - go) / go) }
}

pub fn press(hit: Hit) {
    media::send(match hit { Hit::Prev => Do::Prev, Hit::Play => Do::Toggle, Hit::Next => Do::Next, Hit::Shuffle => Do::Shuffle, Hit::Repeat => Do::Repeat, _ => return });
}

/// Cartao com a capa grande, acima da pilula (ou abaixo, com a barra no topo).
pub struct Card { pub hwnd: HWND, pub owner: Option<usize>, surface: Option<Surface>, pos: (i32, i32), scale: f64, a: Anim, pub hover: bool, pub hot: Hit, cover: Option<ID2D1Bitmap>, track: u32, texts: [Option<Text>; 3], down: Hit }
const CARD: (f64, f64) = (280.0, 150.0);

impl Card {
    pub fn new(hwnd: HWND) -> Card { Card { hwnd, owner: None, surface: None, pos: (0, 0), scale: 1.0, a: Anim::at(0.0), hover: false, hot: Hit::None, cover: None, track: u32::MAX, texts: [None, None, None], down: Hit::None } }

    /// Lugar do cartao, acompanhando a pilula; na primeira vez, ele aparece aos poucos.
    pub fn place(&mut self, w: usize, (pill, s, top): (RECT, f64, bool), screen: RECT) {
        let (cw, ch) = ((CARD.0 * s) as i32, (CARD.1 * s) as i32);
        let gap = (6.0 * s) as i32;
        self.pos = (card_x(pill, cw, screen), if top { pill.bottom + gap } else { pill.top - ch - gap });
        if self.surface.as_ref().is_some_and(|f| f.w == cw) { return }
        (self.owner, self.scale, self.track) = (Some(w), s, u32::MAX);
        self.surface = Surface::new(cw, ch).ok();
        self.a = Anim::at(0.0);
        self.a.go(1.0, 150, 0);
    }

    pub fn close(&mut self) {
        if self.owner.take().is_none() { return }
        unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); }
        (self.surface, self.cover, self.hover, self.hot) = (None, None, false, Hit::None);
    }

    pub fn moving(&self) -> bool { self.owner.is_some() && self.a.moving() }

    pub fn draw(&mut self, app: &App) {
        let Some(surface) = &self.surface else { return };
        let (m, th, g) = (&app.m, &app.theme, &app.gfx);
        if self.track != m.track {
            self.track = m.track;
            self.cover = m.cover.as_ref().and_then(|c| g.bitmap(&c.small((96.0 * self.scale).round() as usize)));
            self.texts = [g.text(&m.title, &app.font, 13.0, true, Some(17.0), 150.0, 2.0), g.text(&m.artist, &app.font, 11.5, false, None, 150.0, 1.0), g.text(&m.album, &app.font, 11.0, false, None, 150.0, 1.0)];
        }
        let [now, end] = m.ends();
        let (now, end) = (g.text(&now, &app.font, 10.5, false, None, 80.0, 1.0), g.text(&end, &app.font, 10.5, false, None, 80.0, 1.0));
        let _ = g.paint(surface, self.scale, |g| {
            let (all, r) = (rc(0.0, 0.0, CARD.0, CARD.1), if th.square { 0.0 } else { 10.0 });
            g.rect(all, r, th.bg, 1.0);
            g.border(all, r, th.line, 1.0);
            let big = rc(11.0, 11.0, 96.0, 96.0);
            let br = if th.square { 0.0 } else { 6.0 };
            match &self.cover { Some(b) => g.picture(b, big, br, 1.0), None => { g.rect(big, br, th.hover, 1.0); app.logo(g, 59.0, 59.0, 40.0, 0.6) } }
            let mut y = 11.0;
            g.write(&self.texts[0], 119.0, y, th.text, 1.0, false);
            y += self.texts[0].as_ref().map_or(17.0, |t| t.rows().min(2.0) * 17.0) + 3.0;
            g.write(&self.texts[1], 119.0, y, th.text, 0.85, false);
            y += self.texts[1].as_ref().map_or(0.0, |t| t.height()) + 2.0;
            g.write(&self.texts[2], 119.0, y, th.dim, 1.0, false);
            if let (Some(n), Some(e)) = (&now, &end) {
                let ty = 107.0 - n.height();
                g.write(&now, 119.0, ty, app.accent, 1.0, false);
                g.write(&end, 269.0 - e.width, ty, th.dim, 1.0, false);
            }
            for (i, hit) in BUTTONS.into_iter().enumerate() { app.button(g, hit, self.hot == hit, 11.0 + 51.6 * (i as f64 + 0.5), 128.0, 1.0) }
        });
        surface.show(self.hwnd, self.pos.0, self.pos.1, self.a.now());
        unsafe { if !IsWindowVisible(self.hwnd).as_bool() { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } }
    }

    pub fn hit(&self, x: i32, y: i32) -> Hit {
        let (x, y) = (x as f64 / self.scale - 11.0, y as f64 / self.scale);
        if !(114.0..142.0).contains(&y) || !(0.0..258.0).contains(&x) || (x % 51.6 - 25.8).abs() > 13.0 { return Hit::None }
        BUTTONS[(x / 51.6) as usize]
    }
    pub fn mouse_down(&mut self, x: i32, y: i32) { self.down = self.hit(x, y) }
    pub fn mouse_up(&mut self, x: i32, y: i32) { if self.down == self.hit(x, y) { press(self.down) } self.down = Hit::None }
}
const BUTTONS: [Hit; 5] = [Hit::Shuffle, Hit::Prev, Hit::Play, Hit::Next, Hit::Repeat];

/// Menu do botao direito, nas cores da barra.
#[derive(Clone, Copy, PartialEq)]
pub enum Act { Bar, Glass, Color, Preview, Compact, Others, Keys, Hide(u64), On(settings::Where), Motion(Motion), Scenery(Scenery), Title(TitleFx), Clip(bool), Custom, Reset, Quit, Credits }

pub struct Row { text: String, act: Option<Act>, sub: Vec<(String, Act, bool)>, on: bool, line: bool, dim: bool, off: bool }

pub struct Pane { pub hwnd: HWND, rows: Vec<Row>, surface: Option<Surface>, pos: (i32, i32), size: (f64, f64), hot: Option<usize>, pub parent: Option<usize> }

pub struct Menu { pub root: Pane, pub sub: Pane, pub owner: Option<usize>, scale: f64, armed: bool }

fn row(en: &str, pt: &str, act: Act, on: bool) -> Row { Row { text: t(en, pt).into(), act: Some(act), sub: vec![], on, line: false, dim: false, off: false } }
fn line() -> Row { Row { text: String::new(), act: None, sub: vec![], on: false, line: true, dim: false, off: false } }
fn group(en: &str, pt: &str, sub: Vec<(&str, &str, Act, bool)>) -> Row { Row { text: t(en, pt).into(), act: None, sub: sub.into_iter().map(|(e, p, a, o)| (t(e, p).into(), a, o)).collect(), on: false, line: false, dim: false, off: false } }

pub const SCENERIES: [(&str, &str, Scenery); 4] = [("Scenery", "Paisagem", Scenery::Land), ("Picture…", "Imagem…", Scenery::Image), ("Album art", "Capa", Scenery::Cover), ("Original", "Original", Scenery::Original)];
pub const TITLES: [(&str, &str, TitleFx); 5] = [("Off", "Desligado", TitleFx::Off), ("Neon", "Neon", TitleFx::Neon), ("Flame", "Chama", TitleFx::Flame), ("Glossy", "Cromado", TitleFx::Chrome), ("Change every track", "Trocar a cada música", TitleFx::Every)];

fn rows() -> Vec<Row> {
    use settings as s;
    let (h, p, m) = (s::hide_after(), s::place(), Motion::load());
    let (back, fx, clip, off) = (Scenery::load(), TitleFx::load(), flag("clipe"), m == Motion::Off);
    vec![
        row("Style: match the bar", "Estilo: padrão da barra", Act::Bar, !s::glass()),
        row("Style: Glass", "Estilo: Glass", Act::Glass, s::glass()),
        line(),
        row("Use album color", "Usar a cor da capa", Act::Color, s::cover_color()),
        row("Preview on hover", "Prévia ao passar o mouse", Act::Preview, s::preview()),
        row("Compact mode", "Modo compacto", Act::Compact, s::compact()),
        row("Other players", "Outros players", Act::Others, s::others()),
        row("Keyboard shortcuts", "Atalhos de teclado", Act::Keys, s::hotkeys()),
        group("Hide when idle for", "Sumir sem tocar após", vec![("10 seconds", "10 segundos", Act::Hide(10), h == 10), ("30 seconds", "30 segundos", Act::Hide(30), h == 30), ("1 minute", "1 minuto", Act::Hide(60), h == 60), ("Never", "Nunca", Act::Hide(0), h == 0)]),
        group("Show on", "Mostrar em", vec![("All monitors", "Todos os monitores", Act::On(s::Where::All), p == s::Where::All), ("Primary only", "Só no principal", Act::On(s::Where::Primary), p == s::Where::Primary), ("Others only", "Só nos outros", Act::On(s::Where::Others), p == s::Where::Others)]),
        line(),
        Row { off: backdrop::desktop().is_none(), ..group("3D backdrop", "Fundo 3D", vec![("Off", "Desligado", Act::Motion(Motion::Off), m == Motion::Off), ("Calm", "Calmo", Act::Motion(Motion::Calm), m == Motion::Calm), ("Strong", "Forte", Act::Motion(Motion::Strong), m == Motion::Strong), ("Still", "Parado", Act::Motion(Motion::Still), m == Motion::Still)]) },
        Row { off, ..group("Background", "Papel de parede", SCENERIES.iter().map(|(e, p, v)| (*e, *p, Act::Scenery(*v), *v == back)).collect()) },
        Row { off, ..group("Title effect", "Efeito do título", TITLES.iter().map(|(e, p, v)| (*e, *p, Act::Title(*v), *v == fx)).collect()) },
        Row { off, ..group("Music video", "Clipe da música", vec![("Show", "Mostrar", Act::Clip(true), clip), ("Off", "Desligado", Act::Clip(false), !clip)]) },
        row("Customize…", "Personalizar…", Act::Custom, false),
        line(),
        row("Reset position", "Voltar à posição padrão", Act::Reset, false),
        row("Close widget", "Fechar o widget", Act::Quit, false),
        line(),
        Row { dim: true, ..row("View Bar Spotify · by jefimdev", "View Bar Spotify · por jefimdev", Act::Credits, false) },
    ]
}

impl Pane {
    fn new(hwnd: HWND) -> Pane { Pane { hwnd, rows: vec![], surface: None, pos: (0, 0), size: (0.0, 0.0), hot: None, parent: None } }
    fn fill(&mut self, app: &App, rows: Vec<Row>) {
        let wide = rows.iter().filter(|r| !r.line).filter_map(|r| app.gfx.text(&r.text, &app.font, 12.0, false, None, 500.0, 1.0).map(|t| t.width + if r.sub.is_empty() { 0.0 } else { 16.0 })).fold(0.0, f64::max);
        self.size = (wide + 38.0 + 10.0, rows.iter().map(|r| if r.line { 9.0 } else { 28.0 }).sum::<f64>() + 10.0);
        (self.rows, self.hot) = (rows, None);
    }
    fn show(&mut self, app: &App, s: f64, x: i32, y: i32) {
        self.pos = (x, y);
        self.surface = Surface::new((self.size.0 * s).ceil() as i32, (self.size.1 * s).ceil() as i32).ok();
        self.draw(app, s);
        unsafe { let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW); }
    }
    fn hide(&mut self) { unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); } self.surface = None; self.parent = None }
    fn draw(&self, app: &App, s: f64) {
        let Some(surface) = &self.surface else { return };
        let th = &app.theme;
        let _ = app.gfx.paint(surface, s, |g| {
            let all = rc(0.0, 0.0, self.size.0, self.size.1);
            g.rect(all, 0.0, th.bg, 1.0);
            g.border(all, 0.0, th.line, 1.0);
            let (mut y, w) = (5.0, self.size.0 - 10.0);
            for (i, r) in self.rows.iter().enumerate() {
                if r.line { g.rect(rc(9.0, y + 4.0, w - 8.0, 1.0), 0.0, th.line, 1.0); y += 9.0; continue }
                if self.hot == Some(i) || self.parent == Some(i) { g.rect(rc(5.0, y, w, 28.0), 0.0, th.hover, 1.0) }
                if r.on { g.rect(rc(13.0, y + 11.0, 6.0, 6.0), 3.0, app.accent, 1.0) }
                let text = g.text(&r.text, &app.font, 12.0, false, None, 500.0, 1.0);
                g.write(&text, 27.0, y + 14.0 - text.as_ref().map_or(16.0, |t| t.height()) / 2.0, th.text, if r.off { 0.4 } else if r.dim { 0.7 } else { 1.0 }, false);
                if !r.sub.is_empty() { g.shape(&app.icons.arrow, 5.0 + w - 19.5, y + 10.5, 1.0, th.dim, 1.0, Some(1.2)) }
                y += 28.0;
            }
        });
        surface.show(self.hwnd, self.pos.0, self.pos.1, 1.0);
    }
    fn at(&self, y: f64) -> Option<usize> {
        let mut top = 5.0;
        for (i, r) in self.rows.iter().enumerate() {
            let h = if r.line { 9.0 } else { 28.0 };
            if y >= top && y < top + h { return (!r.line && !r.off).then_some(i) }
            top += h;
        }
        None
    }
    fn top(&self, n: usize) -> f64 { 5.0 + self.rows[..n].iter().map(|r| if r.line { 9.0 } else { 28.0 }).sum::<f64>() }
}

impl Menu {
    pub fn new(a: HWND, b: HWND) -> Menu { Menu { root: Pane::new(a), sub: Pane::new(b), owner: None, scale: 1.0, armed: false } }

    pub fn open(&mut self, app: &App, w: usize, (pill, s, top): (RECT, f64, bool), screen: RECT) {
        (self.owner, self.scale) = (Some(w), s);
        self.root.fill(app, rows());
        let (mw, mh) = ((self.root.size.0 * s) as i32, (self.root.size.1 * s) as i32);
        let y = if top { pill.bottom } else { pill.top - mh };
        self.root.show(app, s, pill.left.min(screen.right - mw).max(screen.left), y.max(screen.top));
        unsafe { let _ = SetForegroundWindow(self.root.hwnd); } // para o menu fechar ao clicar fora
    }
    pub fn close(&mut self) { if self.owner.take().is_some() { self.sub.hide(); self.root.hide() } }

    fn open_sub(&mut self, app: &App, i: usize, screen: RECT) {
        if self.root.parent == Some(i) { return }
        self.sub.hide();
        self.root.parent = None;
        if self.root.rows[i].sub.is_empty() { return }
        self.root.parent = Some(i);
        let list = self.root.rows[i].sub.iter().map(|(n, a, on)| Row { text: n.clone(), act: Some(*a), sub: vec![], on: *on, line: false, dim: false, off: false }).collect();
        self.sub.fill(app, list);
        let s = self.scale;
        let (w, h) = ((self.sub.size.0 * s) as i32, (self.sub.size.1 * s) as i32);
        let mut x = self.root.pos.0 + ((self.root.size.0 - 3.0) * s) as i32;
        if x + w > screen.right { x = self.root.pos.0 - w + (3.0 * s) as i32 }
        let y = (self.root.pos.1 + ((self.root.top(i) - 5.0) * s) as i32).min(screen.bottom - h);
        self.sub.show(app, s, x, y);
    }

    pub fn mouse_move(&mut self, app: &App, sub: bool, y: i32, screen: RECT) {
        let i = (if sub { &self.sub } else { &self.root }).at(y as f64 / self.scale);
        self.set_hot(app, sub, i, screen);
    }
    fn set_hot(&mut self, app: &App, sub: bool, i: Option<usize>, screen: RECT) {
        let s = self.scale;
        let p = if sub { &mut self.sub } else { &mut self.root };
        if p.hot == i { return }
        p.hot = i;
        if let (false, Some(i)) = (sub, i) { self.open_sub(app, i, screen) }
        (if sub { &self.sub } else { &self.root }).draw(app, s);
    }
    pub fn mouse_down(&mut self) { self.armed = true }
    pub fn click(&mut self, sub: bool, y: i32) -> Option<Act> {
        if !std::mem::take(&mut self.armed) { return None }
        let p = if sub { &self.sub } else { &self.root };
        p.rows.get(p.at(y as f64 / self.scale)?)?.act
    }
    /// Setas, Enter e Esc.
    pub fn key(&mut self, app: &App, k: u32, screen: RECT) -> Option<Act> {
        let sub = self.sub.hot.is_some();
        let p = if sub { &self.sub } else { &self.root };
        let n = p.rows.len() as i32;
        match k {
            0x1B => post_close(self.root.hwnd),
            0x26 | 0x28 if n > 0 => {
                let d = if k == 0x28 { 1 } else { -1 };
                let mut i = p.hot.map_or(if d > 0 { -1 } else { n }, |i| i as i32);
                loop { i = (i + d).rem_euclid(n); if !p.rows[i as usize].line && !p.rows[i as usize].off { break } }
                self.set_hot(app, sub, Some(i as usize), screen);
            }
            0x27 if !sub && self.root.parent.is_some() => self.set_hot(app, true, Some(0), screen),
            0x25 if sub => self.set_hot(app, true, None, screen),
            0x0D => return p.hot.and_then(|i| p.rows[i].act),
            _ => {}
        }
        None
    }
}

/// Icones dos botoes: aceso = ligado; apagado = o player nao deixa agora.
impl App {
    pub fn button(&self, g: &Gfx, hit: Hit, hot: bool, x: f64, y: f64, a: f64) {
        if a <= 0.0 { return }
        let (m, i) = (&self.m, &self.icons);
        let (on, can) = match hit { Hit::Shuffle => (m.shuffle, m.can_shuffle), Hit::Repeat => (m.repeat != Repeat::Off, m.can_repeat), Hit::Prev => (false, m.can_prev), Hit::Next => (false, m.can_next), _ => (false, true) };
        let color = if on || hot && can { self.accent } else { self.theme.text };
        let a = a * if !can { 0.3 } else if on || hot { 1.0 } else { 0.75 };
        match hit {
            Hit::Prev => g.shape(&i.prev, x - 4.5, y - 4.5, 1.0, color, a, None),
            Hit::Next => g.shape(&i.next, x - 4.5, y - 4.5, 1.0, color, a, None),
            Hit::Play if m.playing => g.shape(&i.pause, x - 4.5, y - 5.5, 1.0, color, a, None),
            Hit::Play => g.shape(&i.play, x - 4.75, y - 5.5, 1.0, color, a, None),
            _ => {
                let t = if hit == Hit::Shuffle { &i.shuffle } else if m.repeat == Repeat::One { &i.once } else { &i.repeat };
                if let Some(s) = t { g.write(t, x - s.width / 2.0, y - s.height() / 2.0, color, a, true) }
            }
        }
    }

    /// Simbolo do player no lugar da capa, enquanto ela nao chega.
    pub fn logo(&self, g: &Gfx, x: f64, y: f64, size: f64, a: f64) {
        if a <= 0.0 { return }
        let (k, x, y) = (size / 20.0, x - size / 2.0, y - size / 2.0);
        if !self.m.spotify() { return g.shape(&self.icons.note, x, y, k, self.theme.text, a, None) }
        g.rect(rc(x, y, size, size), size, self.theme.text, a);
        for (p, w) in self.icons.logo.iter().zip([2.0, 1.7, 1.4]) { g.shape(p, x, y, k, self.theme.bg, a, Some(w)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_widget_lives_in_the_free_gap() {
        assert!(go_aside(false, 700.0, 117.0), "ha vao: fica nele");
        assert!(!go_aside(false, 210.0, 117.0) && go_aside(true, 210.0, 117.0), "nao fica indo e vindo");
        assert!(!go_aside(true, 190.0, 117.0), "sem vao: junto da bandeja");
    }

    #[test]
    fn the_card_stays_whole_on_the_screen() {
        let screen = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let pill = |left, right| RECT { left, top: 1035, right, bottom: 1077 };
        assert_eq!(card_x(pill(1100, 1310), 280, screen), 1030, "junto da bandeja: termina com a pilula");
        assert_eq!(card_x(pill(40, 242), 280, screen), 40, "na ponta esquerda: comeca com ela");
        let left = RECT { left: -1920, right: 0, ..screen };
        assert_eq!(card_x(pill(-1880, -1678), 280, left), -1880, "monitor a esquerda");
    }

    #[test]
    fn the_waves_stay_while_it_plays() {
        assert!(!buttons(false, true), "tocando: ondas");
        assert!(buttons(true, true) && buttons(false, false), "mouse em cima ou pausa: botoes");
    }
}
