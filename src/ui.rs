//! Окно LASH: что нарисовать и куда можно нажать.
use crate::{base, gfx::*};
use tiny_skia::Pixmap;

pub const W: f32 = 444.0;
const M: f32 = 18.0;
/// Ник автора.
pub const VIOLET: Rgb = [170, 112, 255];
pub const VER: &str = env!("CARGO_PKG_VERSION");

pub struct Item {
    pub group: usize,
    w: u8,
    h: u8,
    rar: char,
    pic: Pixmap,
}
pub fn items() -> Vec<Item> {
    base::RAW
        .iter()
        .map(|&(group, w, h, rar, b)| {
            let im = image::load_from_memory(b).unwrap().to_rgba8();
            let mut pic = Pixmap::new(im.width(), im.height()).unwrap();
            for (d, s) in pic.data_mut().chunks_exact_mut(4).zip(im.chunks_exact(4)) {
                let a = s[3] as u32;
                (0..3).for_each(|k| d[k] = (s[k] as u32 * a / 255) as u8);
                d[3] = s[3];
            }
            Item { group, w, h, rar, pic }
        })
        .collect()
}
#[derive(Clone, Debug, PartialEq)]
pub struct Cfg {
    pub en: bool,
    /// пусто — устройство Windows по умолчанию
    pub dev: String,
    pub min: f32,
    pub key: u32,
    pub clear: f32,
    pub hide: bool,
    pub compact: bool,
    pub gear: bool,
    pub pos: (i32, i32),
}
impl Default for Cfg {
    fn default() -> Self {
        Cfg { en: false, dev: String::new(), min: 0.33, key: 0x77, clear: 0.0, hide: false, compact: false, gear: false, pos: (i32::MIN, 0) }
    }
}
impl Cfg {
    pub fn save(&self) -> String {
        format!(
            "v=2\nen={}\ndev={}\nmin={}\nkey={}\nclear={}\nhide={}\ncompact={}\ngear={}\nx={}\ny={}\n",
            self.en, self.dev, self.min, self.key, self.clear, self.hide, self.compact, self.gear, self.pos.0, self.pos.1
        )
    }
    pub fn load(&mut self, s: &str) {
        for (k, v) in s.lines().filter_map(|l| l.split_once('=')) {
            let f = |a: f32, b: f32, d: f32| v.parse::<f32>().ok().filter(|v| v.is_finite()).map_or(d, |v| v.clamp(a, b));
            match k {
                "en" => self.en = v == "true",
                "dev" => self.dev = v.into(),
                "min" => self.min = f(0.3, 0.9, self.min),
                "key" => self.key = v.parse().unwrap_or(self.key),
                "clear" => self.clear = f(0.0, 0.7, self.clear),
                "hide" => self.hide = v == "true",
                "compact" => self.compact = v == "true",
                "gear" => self.gear = v == "true",
                "x" => self.pos.0 = v.parse().unwrap_or(i32::MIN),
                "y" => self.pos.1 = v.parse().unwrap_or(0),
                _ => {}
            }
        }
        // до 1.2 порог по умолчанию был 40%
        if !s.contains("v=2") && self.min == 0.4 {
            self.min = 0.33;
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Toggle,
    Gear,
    Compact,
    Min,
    Close,
    Devs,
    Dev(usize),
    Thr,
    Clear,
    Lang(bool),
    Bind,
    NoKey,
    Hide,
    Admin,
    Link(u8),
    Help,
    /// проверить обновления или поставить найденное
    Update,
}
/// Что с обновлением.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Upd {
    #[default]
    Idle,
    Look,
    Last,
    New(String),
    Load(u8),
    /// 0 — нет связи, 1 — файл битый, 2 — нельзя записать
    Fail(u8),
}
pub struct Seen {
    /// какие звуки совпали: 1 — взял, 2 — положил
    pub parts: u8,
    pub group: usize,
    pub score: f32,
    at: std::time::Instant,
}
#[derive(Default)]
pub struct Ui {
    pub cfg: Cfg,
    pub items: Vec<Item>,
    pub on: bool,
    /// последние звуки, новый первым
    pub seen: Vec<Seen>,
    /// вспышка рамки при новом звуке: 1 → 0
    pub flash: f32,
    pub level: f32,
    pub devs: Vec<(String, String)>,
    pub list: bool,
    pub bind: bool,
    pub msg: String,
    pub admin: bool,
    pub upd: Upd,
    pub hover: Option<Act>,
    pub hits: Vec<(R, Act)>,
}

fn rarity(c: char) -> Rgb {
    match c {
        'r' => [226, 52, 46],
        'g' => [232, 170, 44],
        'p' => [150, 92, 220],
        _ => FOG,
    }
}
pub fn key_name(k: u32) -> String {
    if k == 0 {
        return "—".into();
    }
    let mut s = String::new();
    for (b, n) in [(2, "Ctrl+"), (1, "Alt+"), (4, "Shift+")] {
        if k >> 16 & b != 0 {
            s += n
        }
    }
    let v = k & 0xFFFF;
    s + &match v {
        0x70..=0x87 => format!("F{}", v - 0x6F),
        0x30..=0x39 | 0x41..=0x5A => (v as u8 as char).to_string(),
        0x60..=0x69 => format!("Num {}", v - 0x60),
        0x20 => "Space".into(),
        0x21 => "PgUp".into(),
        0x22 => "PgDn".into(),
        0x23 => "End".into(),
        0x24 => "Home".into(),
        0x2D => "Insert".into(),
        0x13 => "Pause".into(),
        0xC0 => "`".into(),
        _ => format!("#{v}"),
    }
}

impl Ui {
    fn t(&self, ru: &'static str, en: &'static str) -> &'static str {
        if self.cfg.en { en } else { ru }
    }
    fn hot(&self, a: Act) -> bool {
        self.hover == Some(a)
    }
    pub fn hear(&mut self, group: usize, part: u8, score: f32) {
        // «взял» и «положил» — один и тот же предмет, карточку не дублируем
        if let Some(s) = self.seen.first_mut().filter(|s| s.group == group) {
            // обрезанный или заглушённый повтор не портит уже чистое совпадение
            if s.at.elapsed().as_secs_f32() < 5.0 {
                s.score = s.score.max(score);
                s.parts |= part;
            } else {
                (s.score, s.parts) = (score, part);
            }
            s.at = std::time::Instant::now();
        } else {
            self.seen.insert(0, Seen { group, parts: part, score, at: std::time::Instant::now() });
            self.seen.truncate(4);
        }
        self.flash = 1.0;
    }
    fn of(&self, g: usize) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(move |i| i.group == g)
    }
    fn grid(n: usize) -> (usize, f32) {
        let c = if n > 10 { 6 } else { 5 };
        (c, (W - 2.0 * M - 20.0 - 7.0 * (c - 1) as f32) / c as f32)
    }
    /// Высота рамки с картинками группы.
    fn block(&self, g: usize) -> f32 {
        let n = self.of(g).count();
        let (c, z) = Self::grid(n);
        let rows = n.div_ceil(c) as f32;
        20.0 + rows * z + (rows - 1.0) * 7.0
    }
    fn cards(&self) -> f32 {
        match self.seen.first() {
            None => 118.0,
            Some(s) => 24.0 + self.block(s.group) + base::NEAR[s.group].map_or(0.0, |g| 34.0 + self.block(g)),
        }
    }
    fn head(&self) -> f32 {
        if self.cfg.compact { 54.0 } else { 74.0 }
    }
    pub fn height(&self) -> f32 {
        let mut h = self.head() + self.cards() + 16.0;
        if !self.cfg.compact {
            h += 52.0 + 22.0;
            if self.banner().is_some() {
                h += 48.0
            }
            if self.seen.len() > 1 {
                h += 84.0
            }
            if self.cfg.gear {
                h += 8.0 + 8.0 * 42.0 + 32.0
            }
            h += 56.0;
        }
        h
    }
    /// Полоса, за которую окно таскают.
    pub fn drag(&self, p: (f32, f32)) -> bool {
        p.1 < self.head() && !self.hits.iter().any(|h| h.0.has(p))
    }
    pub fn slider(&self) -> (f32, f32) {
        (M + 140.0, W - M - 58.0)
    }
    fn but(&mut self, c: &mut Canvas, q: R, a: Act, icon: &str, lit: bool) {
        let h = self.hot(a);
        c.cut(q, 7.0, if lit { BONE } else if h { SEAM } else { LIFT }, 1.0);
        c.icon(icon, q.x + (q.w - 17.0) / 2.0, q.y + (q.h - 17.0) / 2.0, 17.0, if lit { DEEP } else if h { BONE } else { FOG }, 1.0);
        self.hits.push((q, a));
    }
    pub fn draw(&mut self, c: &mut Canvas) {
        self.hits.clear();
        let h = self.height();
        let all = r(0.0, 0.0, W, h);
        c.cut(all, 18.0, DEEP, 1.0);
        c.cut_line(all, 18.0, SEAM, 1.0);
        let cmp = self.cfg.compact;
        let hd = self.head();
        // шапка
        let z = if cmp { 32.0 } else { 46.0 };
        c.beast(M, (hd - z) / 2.0 + 1.0, z, if cmp { 0 } else { 22 }, if self.on { 1.0 } else { 0.0 });
        let tx = M + z + 12.0;
        if cmp {
            c.text(tx, 35.0, F::Head, 23.0, BONE, "LASH");
        } else {
            c.text(tx, 36.0, F::Head, 19.5, BONE, "LEVIATHAN ABI SOUND HELPER");
            let w = c.text(tx, 56.0, F::Bold, 14.5, BONE, "LASH");
            let w = w + 5.0 + c.text(tx + w + 5.0, 56.0, F::Text, 14.5, FOG, "by ");
            c.text(tx + w, 56.0, F::Bold, 14.5, VIOLET, "KASSIDY");
        }
        let (b, y) = (27.0, if cmp { 14.0 } else { 14.0 });
        let mut x = W - M + 4.0 - b;
        for (a, i) in [(Act::Close, "x"), (Act::Min, "min"), (Act::Compact, if cmp { "big" } else { "small" }), (Act::Help, "help")] {
            self.but(c, r(x, y, b, b), a, i, false);
            x -= b + 5.0;
        }
        if cmp {
            let q = r(x - 58.0, y, 85.0, b);
            self.start(c, q, 14.0, false);
        }
        let mut y = hd;
        if !cmp {
            let q = r(M, y, W - 2.0 * M - 52.0, 44.0);
            self.start(c, q, 20.0, true);
            let g = self.cfg.gear;
            self.but(c, r(W - M - 44.0, y, 44.0, 44.0), Act::Gear, "gear", g);
            y += 54.0;
            // уровень звука: видно, что программа слышит игру
            let q = r(M, y, W - 2.0 * M, 5.0);
            c.fill(&skew(q, 3.0), LIFT, 1.0);
            if self.on && self.level > 0.01 {
                c.fill(&skew(r(q.x, q.y, (q.w * self.level.min(1.0)).max(6.0), q.h), 3.0), OK, 1.0);
            }
            y += 20.0;
        }
        if let Some(t) = self.banner().filter(|_| !cmp) {
            let q = r(M, y, W - 2.0 * M, 38.0);
            let h = self.hot(Act::Update);
            c.cut(q, 10.0, if h { [120, 240, 178] } else { OK }, 1.0);
            let w = c.tw(F::Bold, 16.5, &t);
            let x = q.x + (q.w - w - 25.0) / 2.0;
            c.icon("down", x, y + 10.0, 18.0, DEEP, 1.0);
            c.text(x + 25.0, y + 25.0, F::Bold, 16.5, DEEP, &t);
            self.hits.push((q, Act::Update));
            y += 48.0;
        }
        self.panel(c, y);
        y += self.cards();
        if cmp {
            return;
        }
        if self.seen.len() > 1 {
            y += 24.0;
            c.text(M, y, F::Text, 14.0, DIM, self.t("Раньше", "Earlier"));
            y += 10.0;
            let w = (W - 2.0 * M - 16.0) / 3.0;
            for (k, s) in self.seen.iter().enumerate().skip(1) {
                let q = r(M + (k - 1) as f32 * (w + 8.0), y, w, 50.0);
                c.cut(q, 9.0, HULL, 1.0);
                let l: Vec<&Item> = self.of(s.group).collect();
                let more = l.len() > 3;
                for (j, i) in l.iter().take(if more { 2 } else { 3 }).enumerate() {
                    put(c, r(q.x + 6.0 + j as f32 * 40.0, q.y + 6.0, 38.0, 38.0), &i.pic);
                }
                if more {
                    c.text_c(q.x + 105.0, q.y + 31.0, F::Bold, 16.0, FOG, &format!("+{}", l.len() - 2));
                }
            }
            y += 50.0;
        }
        y += 16.0;
        if self.cfg.gear {
            y = self.gear(c, y);
        }
        // ссылки
        let (w0, w1) = (114.0, (W - 2.0 * M - 24.0 - 114.0) / 3.0);
        for (k, n) in [self.t("Поддержка", "Support"), "Telegram", "Twitch", "Discord"].into_iter().enumerate() {
            let (x, w) = if k == 0 { (M, w0) } else { (M + w0 + 8.0 + (k - 1) as f32 * (w1 + 8.0), w1) };
            let (q, a) = (r(x, y, w, 38.0), Act::Link(k as u8));
            let h = self.hot(a);
            if k == 0 {
                c.cut(q, 9.0, if h { [255, 255, 255] } else { BONE }, 1.0);
                let tw = c.tw(F::Bold, 16.0, n);
                let x = q.x + (w - tw - 18.0) / 2.0;
                c.icon("heart", x, q.y + 12.0, 14.0, RED, 1.0);
                c.text(x + 18.0, q.y + 25.0, F::Bold, 16.0, DEEP, n);
            } else {
                c.cut(q, 9.0, if h { LIFT } else { HULL }, 1.0);
                c.cut_line(q, 9.0, SEAM, 1.0);
                c.text_c(q.x + w / 2.0, q.y + 25.0, F::Bold, 16.0, if h { BONE } else { FOG }, n);
            }
            self.hits.push((q, a));
        }
        self.popup(c);
    }
    fn start(&mut self, c: &mut Canvas, q: R, px: f32, key: bool) {
        let h = self.hot(Act::Toggle);
        let (bg, fg) = if self.on { (if h { [255, 112, 102] } else { RED }, DEEP) } else { (if h { [255, 255, 255] } else { BONE }, DEEP) };
        c.cut(q, q.h * 0.27, bg, 1.0);
        let s = if self.on { self.t("СТОП", "STOP") } else { self.t("СТАРТ", "START") };
        let w = c.tw(F::Head, px, s);
        let k = px * 0.62;
        let x = q.x + (q.w - w - k - 9.0) / 2.0;
        let (my, by) = (q.y + q.h / 2.0, q.y + q.h / 2.0 + px * 0.36);
        if self.on {
            c.rect(r(x, my - k / 2.0, k, k), fg, 1.0);
        } else {
            c.fill(&poly(&[(x, my - k * 0.6), (x + k, my), (x, my + k * 0.6)], true), fg, 1.0);
        }
        c.text(x + k + 9.0, by, F::Head, px, fg, s);
        if key && self.cfg.key != 0 {
            c.text_r(q.right() - 16.0, q.y + q.h / 2.0 + 5.5, F::Bold, 15.0, mix(fg, bg, 0.35), &key_name(self.cfg.key));
        }
        self.hits.push((q, Act::Toggle));
    }
    fn panel(&self, c: &mut Canvas, y: f32) {
        let Some(s) = self.seen.first() else {
            let q = r(M, y, W - 2.0 * M, self.cards());
            c.cut(q, 14.0, HULL, 1.0);
            c.cut_line(q, 14.0, SEAM, 1.0);
            let (a, b) = if self.on {
                (self.t("Слушаю", "Listening"), self.t("Перетащи предмет, покажу похожие по звуку", "Drag an item to see what sounds like it"))
            } else {
                (self.t("Пауза", "Paused"), self.t("Нажми «Старт» у торговца", "Press Start at the merchant"))
            };
            let m = q.y + q.h / 2.0;
            c.text_c(W / 2.0, m - 1.0, F::Head, 22.0, if self.on { BONE } else { FOG }, a);
            c.text_c(W / 2.0, m + 21.0, F::Text, 15.0, DIM, b);
            return;
        };
        c.text(M + 2.0, y + 15.0, F::Bold, 17.0, BONE, self.t("Этот звук", "This sound"));
        self.group(c, y + 24.0, s.group, true);
        if let Some(g) = base::NEAR[s.group] {
            let y = y + 24.0 + self.block(s.group);
            c.text(M + 2.0, y + 25.0, F::Bold, 17.0, FOG, self.t("Похожий звук", "Similar sound"));
            self.group(c, y + 34.0, g, false);
        }
    }
    fn group(&self, c: &mut Canvas, y: f32, g: usize, main: bool) {
        let mut l: Vec<&Item> = self.of(g).collect();
        // красные первыми, крупные раньше мелких
        l.sort_by_key(|i| ("rgpb".find(i.rar), std::cmp::Reverse(i.w * i.h), i.w));
        let q = r(M, y, W - 2.0 * M, self.block(g));
        c.cut(q, 12.0, HULL, 1.0);
        let col = l.first().map_or(SEAM, |i| rarity(i.rar));
        c.cut_line(q, 12.0, if main { mix(col, [255, 255, 255], self.flash) } else { SEAM }, 1.0);
        let (cols, z) = Self::grid(l.len());
        for (k, i) in l.iter().enumerate() {
            tile(c, r(q.x + 10.0 + (k % cols) as f32 * (z + 7.0), q.y + 10.0 + (k / cols) as f32 * (z + 7.0), z, z), i);
        }
    }
    fn row(&self, c: &mut Canvas, y: f32, s: &str) {
        c.text(M, y + 23.0, F::Text, 16.0, FOG, s);
    }
    fn opt(&mut self, c: &mut Canvas, q: R, a: Act, s: &str, lit: bool) {
        let h = self.hot(a);
        c.cut(q, 8.0, if lit { BONE } else if h { SEAM } else { LIFT }, 1.0);
        let s = c.fit(F::Bold, 15.5, s, q.w - 14.0);
        c.text_c(q.x + q.w / 2.0, q.y + 21.5, F::Bold, 15.5, if lit { DEEP } else { BONE }, &s);
        self.hits.push((q, a));
    }
    fn slide(&mut self, c: &mut Canvas, y: f32, a: Act, k: f32, s: &str) {
        let (x0, x1) = self.slider();
        let q = r(x0, y + 13.0, x1 - x0, 7.0);
        c.fill(&skew(q, 4.0), LIFT, 1.0);
        c.fill(&skew(r(q.x, q.y, (q.w * k).max(6.0), q.h), 4.0), BONE, 1.0);
        c.fill(&skew(r(q.x + (q.w - 10.0) * k, q.y - 6.0, 10.0, 19.0), 4.0), BONE, 1.0);
        c.text_r(W - M, y + 22.0, F::Bold, 15.5, BONE, s);
        self.hits.push((r(x0 - 8.0, y, x1 - x0 + 16.0, 34.0), a));
    }
    fn gear(&mut self, c: &mut Canvas, y0: f32) -> f32 {
        let (x, w) = (M + 140.0, W - 2.0 * M - 140.0);
        let hw = (w - 8.0) / 2.0;
        c.line(M, y0, W - M, y0, SEAM, 1.0, 1.0);
        let mut y = y0 + 12.0;
        let st = 42.0;
        self.row(c, y, self.t("Устройство", "Device"));
        let q = r(x, y, w, 33.0);
        c.cut(q, 8.0, if self.hot(Act::Devs) { SEAM } else { LIFT }, 1.0);
        let n = c.fit(F::Bold, 15.5, &self.dev_name(), w - 44.0);
        c.text(x + 12.0, y + 21.5, F::Bold, 15.5, BONE, &n);
        c.icon("chev", q.right() - 27.0, y + 8.0, 17.0, FOG, 1.0);
        self.hits.push((q, Act::Devs));
        y += st;
        self.row(c, y, self.t("Порог", "Threshold"));
        self.slide(c, y, Act::Thr, (self.cfg.min - 0.3) / 0.6, &format!("{:.0}%", self.cfg.min * 100.0));
        y += st;
        self.row(c, y, self.t("Прозрачность", "Transparency"));
        self.slide(c, y, Act::Clear, self.cfg.clear / 0.7, &format!("{:.0}%", self.cfg.clear * 100.0));
        y += st;
        self.row(c, y, self.t("Клавиша", "Hotkey"));
        let s = if self.bind { self.t("Нажми клавишу", "Press a key").to_string() } else { key_name(self.cfg.key) };
        let has = self.cfg.key != 0;
        self.opt(c, r(x, y, hw, 33.0), Act::Bind, &if has || self.bind { s } else { self.t("Задать", "Set").into() }, self.bind);
        self.opt(c, r(x + hw + 8.0, y, hw, 33.0), Act::NoKey, self.t("Нет", "None"), !has && !self.bind);
        y += st;
        self.row(c, y, self.t("При «Стоп»", "On stop"));
        let hide = self.cfg.hide;
        let s = self.t("Не сворачивать", "Keep open");
        self.opt(c, r(x, y, hw, 33.0), if hide { Act::Hide } else { Act::Bind }, s, !hide);
        if !hide {
            self.hits.pop();
        }
        self.opt(c, r(x + hw + 8.0, y, hw, 33.0), Act::Hide, self.t("Сворачивать", "Minimize"), hide);
        if hide {
            self.hits.pop();
        }
        y += st;
        self.row(c, y, "Язык / Language");
        let en = self.cfg.en;
        self.opt(c, r(x, y, hw, 33.0), Act::Lang(false), "Русский", !en);
        self.opt(c, r(x + hw + 8.0, y, hw, 33.0), Act::Lang(true), "English", en);
        y += st;
        self.row(c, y, self.t("Права админа", "Admin rights"));
        if self.admin {
            c.text(x, y + 22.0, F::Bold, 15.5, OK, self.t("Включены", "On"));
        } else {
            self.opt(c, r(x, y, w, 33.0), Act::Admin, self.t("Перезапустить с правами", "Restart as admin"), false);
        }
        y += st;
        self.row(c, y, self.t("Обновления", "Updates"));
        let t = match &self.upd {
            Upd::Idle => self.t("Проверить", "Check now").to_string(),
            Upd::Look => self.t("Проверяю…", "Checking…").into(),
            Upd::Last => self.t("Последняя версия", "Up to date").into(),
            Upd::New(v) => format!("{} {v}", self.t("Обновить до", "Update to")),
            Upd::Load(p) => format!("{} {p}%", self.t("Скачиваю", "Downloading")),
            Upd::Fail(0) => self.t("Нет связи, повторить", "No connection, retry").into(),
            Upd::Fail(1) => self.t("Файл не прошёл проверку, повторить", "File check failed, retry").into(),
            Upd::Fail(_) => self.t("Папка закрыта, открыть GitHub", "Folder is read-only, open GitHub").into(),
        };
        self.opt(c, r(x, y, w, 33.0), Act::Update, &t, false);
        y += st;
        let (s, k) = if self.msg.is_empty() {
            (self.t("Права нужны, только если клавиша не срабатывает в игре", "Only needed if the hotkey does not work in game").to_string(), DIM)
        } else {
            (self.msg.clone(), GOLD)
        };
        c.text(M, y + 12.0, F::Text, 14.0, k, &s);
        c.text_r(W - M, y + 12.0, F::Text, 14.0, DIM, VER);
        y0 + 8.0 + 8.0 * st + 32.0
    }
    /// Зелёная полоса, когда есть что поставить.
    fn banner(&self) -> Option<String> {
        match &self.upd {
            Upd::New(v) => Some(format!("{} {v}", self.t("Обновить до", "Update to"))),
            Upd::Load(p) => Some(format!("{} {p}%", self.t("Скачиваю", "Downloading"))),
            _ => None,
        }
    }
    fn dev_name(&self) -> String {
        if self.cfg.dev.is_empty() {
            return self.t("Как в Windows", "Windows default").into();
        }
        self.devs.iter().find(|d| d.0 == self.cfg.dev).map_or(self.t("Не подключено", "Not connected").into(), |d| d.1.clone())
    }
    fn popup(&mut self, c: &mut Canvas) {
        let Some(q) = self.hits.iter().find(|h| h.1 == Act::Devs).map(|h| h.0).filter(|_| self.list) else { return };
        let n = self.devs.len().min(7) + 1;
        let p = r(q.x, q.b() + 4.0, q.w, n as f32 * 32.0 + 8.0);
        c.cut(p, 10.0, [36, 37, 41], 1.0);
        c.cut_line(p, 10.0, DIM, 1.0);
        self.hits.retain(|h| !(h.0.x < p.right() && h.0.right() > p.x && h.0.y < p.b() && h.0.b() > p.y));
        for k in 0..n {
            let (o, a) = (r(p.x + 4.0, p.y + 4.0 + k as f32 * 32.0, p.w - 8.0, 32.0), Act::Dev(k));
            let (id, nm) = if k == 0 { (String::new(), self.t("Как в Windows", "Windows default").to_string()) } else { self.devs[k - 1].clone() };
            if self.hot(a) {
                c.cut(o, 7.0, SEAM, 1.0);
            }
            let s = c.fit(F::Bold, 15.5, &nm, o.w - 20.0);
            c.text(o.x + 9.0, o.y + 21.0, F::Bold, 15.5, if id == self.cfg.dev { OK } else { BONE }, &s);
            self.hits.push((o, a));
        }
    }
}
/// Картинка целиком внутри прямоугольника.
fn put(c: &mut Canvas, q: R, im: &Pixmap) {
    let k = (q.w / im.width() as f32).min(q.h / im.height() as f32);
    let (w, h) = (im.width() as f32 * k, im.height() as f32 * k);
    c.image(r(q.x + (q.w - w) / 2.0, q.y + (q.h - h) / 2.0, w, h), im, 0.0);
}
fn tile(c: &mut Canvas, q: R, i: &Item) {
    let col = rarity(i.rar);
    let p = cut_path(q, 9.0);
    c.grad(&p, (q.x, q.y), (q.x, q.b()), (mix(DEEP, col, 0.13), 1.0), (mix(DEEP, col, 0.36), 1.0));
    let e = q.w * 0.09;
    put(c, r(q.x + e, q.y + e, q.w - 2.0 * e, q.h - 2.0 * e - 3.0), &i.pic);
    c.rect(r(q.x, q.b() - 3.0, q.w - 9.0, 3.0), col, 1.0);
    // сколько клеток занимает
    let (s, g) = (5.0, 1.5);
    let (w, h) = (i.w as f32 * (s + g) - g, i.h as f32 * (s + g) - g);
    let o = r(q.right() - w - 6.0, q.y + 6.0, w, h);
    c.rect(o.inset(-2.5), DEEP, 0.72);
    for a in 0..i.w {
        for b in 0..i.h {
            c.rect(r(o.x + a as f32 * (s + g), o.y + b as f32 * (s + g), s, s), BONE, 1.0);
        }
    }
}

pub const HW: f32 = 620.0;
/// Справка: заголовок и абзацы. Возвращает высоту и место крестика.
pub fn help(c: &mut Canvas, en: bool, hot: bool, h: Option<f32>) -> (f32, R) {
    let x0 = 26.0;
    if let Some(h) = h {
        let q = r(0.0, 0.0, HW, h);
        c.cut(q, 18.0, DEEP, 1.0);
        c.cut_line(q, 18.0, SEAM, 1.0);
    }
    c.beast(x0, 17.0, 40.0, 0, 1.0);
    c.text(x0 + 52.0, 36.0, F::Head, 21.0, BONE, if en { "HELP" } else { "СПРАВКА" });
    let w = c.text(x0 + 52.0, 54.0, F::Text, 14.5, FOG, &format!("LEVIATHAN ABI SOUND HELPER (LASH) {VER} by "));
    c.text(x0 + 52.0 + w, 54.0, F::Bold, 14.5, VIOLET, "KASSIDY");
    let x = r(HW - 45.0, 14.0, 27.0, 27.0);
    c.cut(x, 7.0, if hot { SEAM } else { LIFT }, 1.0);
    c.icon("x", x.x + 5.0, x.y + 5.0, 17.0, if hot { BONE } else { FOG }, 1.0);
    let mut y = 78.0;
    for l in (if en { HELP_EN } else { HELP_RU }).lines() {
        if let Some(t) = l.strip_prefix("# ") {
            y += 17.0;
            c.rect(r(x0, y - 11.0, 4.0, 13.0), RED, 1.0);
            c.text(x0 + 12.0, y + 1.0, F::Bold, 17.5, BONE, t);
            y += 21.0;
        } else {
            for (_, s) in c.wrap(F::Text, 15.5, l, HW - 2.0 * x0) {
                c.text(x0, y, F::Text, 15.5, [196, 197, 202], s.trim_end());
                y += 18.5;
            }
        }
    }
    (y + 8.0, x)
}
const HELP_RU: &str = "# Важно
Это неофициальная программа, с разработчиками Arena Breakout: Infinite она не связана. Она только слушает звук компьютера: не читает память и файлы игры и ничего не нажимает. Но сторонний софт может нарушать правила игры, поэтому риск блокировки ты берёшь на себя.
# Как пользоваться
1. Подойди к торговцу и нажми «Старт» или F8.
2. Перетащи предмет. Программа покажет все предметы из своей базы с таким же звуком.
3. Закончишь — нажми «Стоп» или снова F8.
# Что в окне
«Этот звук» — все вещи из базы, которые звучат так же. Сначала красные, потом золотые и фиолетовые. Если их несколько, сверь размер: квадратики в углу картинки показывают, сколько клеток занимает вещь. Полоска снизу — редкость.
«Похожий звук» — группа, которую легко спутать на слух. Появляется, только если такая есть. В строке «Раньше» до трёх прошлых звуков.
В базе нет вещей 1×3 и 3×1, фиолетовых 1×1, а также синих и ниже. Если окно не изменилось, такого звука в базе нет или его заглушил шум.
# Порог
Насколько звук должен совпасть, чтобы его показать. В тишине свои предметы дают 95–100%, чужие звуки обычно ниже 30%. Обычно хватает 33%. Если показывает лишнее, подними до 50%.
# Звук
Полоска под кнопкой «Старт» двигается, когда программа слышит звук. Стоит на месте — выбери в настройках наушники или колонки, куда идёт игра. Громкость игры на распознавание не влияет, но громкую музыку и Discord лучше убавить.
# Клавиша и окно
Клавишу можно поменять или отключить в настройках. Буквы и цифры работают только вместе с Ctrl или Alt, чтобы не мешать игре. Если клавиша молчит, пока открыта игра, нажми «Перезапустить с правами».
Кнопка с уголками в шапке включает компактный вид. Окно можно таскать за шапку, его место запоминается.
# Обновления
При запуске программа проверяет на GitHub, вышла ли новая версия. Если вышла, появится зелёная кнопка «Обновить». Файл ставится только после сверки отпечатка SHA-256. Больше программа в интернет ничего не отправляет.
# Не узнаёт предмет?
Напиши в Discord, кнопка внизу окна.";
const HELP_EN: &str = "# Important
This is an unofficial program, not affiliated with the developers of Arena Breakout: Infinite. It only listens to your computer's sound: it does not read the game's memory or files and presses nothing. Third-party software may still break the game's rules, so any ban risk is yours.
# How to use
1. Go to the merchant and press Start or F8.
2. Drag an item. The program shows every item in its library with the same sound.
3. When done, press Stop or F8 again.
# What you see
This sound lists every library item that sounds the same: red first, then gold and purple. If there are several, check the size: the squares in the corner show how many cells an item takes. The bottom line is its rarity.
Similar sound is a group that is easy to confuse by ear. It appears only when there is one. Earlier lists up to three previous sounds.
The library has no 1×3 or 3×1 items, no purple 1×1 items and nothing blue or below. If nothing changes, the sound is not in the library or noise covered it.
# Threshold
How close a match must be to show. In silence known items score 95–100%, other sounds are usually below 30%. 33% suits most cases. If it shows too much, raise it to 50%.
# Sound
The bar under Start moves when the program hears sound. If it stays still, pick the headphones or speakers the game plays to. Game volume does not affect recognition, but turn down loud music and Discord.
# Hotkey and window
Change or disable the hotkey in settings. Letters and digits work only with Ctrl or Alt so they don't get in the way of the game. If the hotkey is silent while the game is open, press Restart as admin.
The corners button in the header switches to compact view. Drag the window by its header, its place is remembered.
# Updates
At start the program checks GitHub for a new version. If there is one, a green Update button appears. The file is installed only after its SHA-256 fingerprint is verified. The program sends nothing else online.
# Item not recognised?
Tell us on Discord, the button is at the bottom of the window.";
