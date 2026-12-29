//! Слух: ищет в звуке игры записанные звуки предметов.
//! Игра проигрывает их всегда одинаково, поэтому хватает прямого сравнения формы волны:
//! громкость роли не играет, а посторонний шум и музыка почти не мешают.
use rustfft::{num_complex::Complex32 as C, Fft, FftPlanner};
use std::sync::Arc;

pub const RATE: usize = 24000;
const N: usize = 16384;
const HOP: usize = RATE / 10;
/// Самый длинный звук: столько ждём, прежде чем решить, какой из похожих подошёл лучше.
const WAIT: i64 = (RATE * 46 / 100) as i64;

/// Сколько отсчётов перед звуком считать фоном (100 мс).
const BACK: usize = RATE / 10;

struct Tpl {
    group: usize,
    part: u8,
    len: usize,
    f: Vec<C>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub group: usize,
    /// 1 — взял, 2 — положил
    pub part: u8,
    pub score: f32,
    /// начало звука, в отсчётах RATE
    pub at: i64,
}
pub struct Ear {
    tpl: Vec<Tpl>,
    fwd: Arc<dyn Fft<f32>>,
    inv: Arc<dyn Fft<f32>>,
    buf: Vec<f32>,
    /// номер отсчёта, следующего за концом buf
    end: i64,
    fresh: usize,
    dec: Dec,
    pend: Vec<Hit>,
    said: Vec<Hit>,
    pub level: f32,
    pub min: f32,
}
/// Сужение 48 → 24 кГц: срез около 8,5 кГц, затем каждый второй отсчёт и подъём верхов.
struct Dec {
    h: Vec<f32>,
    z: Vec<f32>,
    odd: bool,
    last: f32,
}
impl Dec {
    fn new() -> Self {
        let (n, fc) = (47i32, 8500.0 / 48000.0);
        let mut h: Vec<f32> = (0..n)
            .map(|i| {
                let t = (i - n / 2) as f32;
                let s = if t == 0.0 { 2.0 * fc } else { (std::f32::consts::TAU * fc * t).sin() / (std::f32::consts::PI * t) };
                s * (0.54 - 0.46 * (std::f32::consts::TAU * i as f32 / (n - 1) as f32).cos())
            })
            .collect();
        let s: f32 = h.iter().sum();
        h.iter_mut().for_each(|v| *v /= s);
        Dec { z: vec![0.0; h.len()], h, odd: false, last: 0.0 }
    }
    fn run(&mut self, x: &[f32], out: &mut Vec<f32>) {
        self.z.extend_from_slice(x);
        let n = self.h.len();
        for i in n..self.z.len() {
            self.odd = !self.odd;
            if self.odd {
                let v: f32 = self.z[i + 1 - n..=i].iter().zip(&self.h).map(|(a, b)| a * b).sum();
                out.push(v - 0.85 * self.last);
                self.last = v;
            }
        }
        let k = self.z.len() - n;
        self.z.drain(..k);
    }
}
impl Ear {
    /// Список: «группа начало длина», по строке на звук; raw — 48 кГц, моно, 16 бит.
    pub fn new(list: &str, raw: &[u8]) -> Self {
        let mut p = FftPlanner::new();
        let (fwd, inv) = (p.plan_fft_forward(N), p.plan_fft_inverse(N));
        let mut tpl = vec![];
        for l in list.lines().filter(|l| !l.is_empty()) {
            let v: Vec<&str> = l.split_whitespace().collect();
            let (o, n): (usize, usize) = (v[1].parse().unwrap(), v[2].parse().unwrap());
            let mut x: Vec<f32> = raw[o * 2..(o + n) * 2].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect();
            x.extend([0.0; 46]);
            let mut t = vec![];
            Dec::new().run(&x, &mut t);
            t.truncate(N / 2);
            let e = t.iter().map(|v| v * v).sum::<f32>().sqrt();
            let mut f = vec![C::default(); N];
            t.iter().enumerate().for_each(|(i, v)| f[i].re = v / e);
            fwd.process(&mut f);
            let part = 1 + (tpl.len() % 2) as u8;
            tpl.push(Tpl { part, group: v[0].parse().unwrap(), len: t.len(), f });
        }
        Ear { tpl, fwd, inv, buf: vec![0.0; N], end: 0, fresh: 0, dec: Dec::new(), pend: vec![], said: vec![], level: 0.0, min: 0.33 }
    }
    pub fn reset(&mut self) {
        self.buf.iter_mut().for_each(|v| *v = 0.0);
        self.dec = Dec::new();
        self.pend.clear();
        self.said.clear();
        self.fresh = 0;
    }
    /// Кусок звука 48 кГц, моно. Возвращает узнанные звуки.
    pub fn push(&mut self, x: &[f32]) -> Vec<Hit> {
        let mut y = vec![];
        self.dec.run(x, &mut y);
        let mut out = vec![];
        for c in y.chunks(HOP / 2) {
            self.buf.extend_from_slice(c);
            self.end += c.len() as i64;
            self.fresh += c.len();
            if self.fresh >= HOP {
                let k = self.buf.len() - N;
                self.buf.drain(..k);
                self.look(&mut out);
                self.fresh = 0;
            }
        }
        out
    }
    fn look(&mut self, out: &mut Vec<Hit>) {
        let new = &self.buf[N - self.fresh..];
        self.level = new.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        let loud = self.buf.iter().any(|v| v.abs() > 2e-5);
        if loud {
            // нарастающая энергия: по ней громкость любого отрезка считается сразу
            let mut cum = Vec::with_capacity(N + 1);
            let mut s = 0f64;
            cum.push(0f64);
            for v in &self.buf {
                s += (*v as f64).powi(2);
                cum.push(s);
            }
            let mut f: Vec<C> = self.buf.iter().map(|v| C::new(*v, 0.0)).collect();
            self.fwd.process(&mut f);
            let mut got = vec![];
            for two in self.tpl.chunks(2) {
                // два звука за одно преобразование: один в действительной части, другой в мнимой
                let mut g: Vec<C> = (0..N)
                    .map(|i| {
                        let a = f[i] * two[0].f[i].conj();
                        two.get(1).map_or(a, |t| a + f[i] * t.f[i].conj() * C::i())
                    })
                    .collect();
                self.inv.process(&mut g);
                for (j, t) in two.iter().enumerate() {
                    // начала, при которых звук поместился целиком именно сейчас
                    let hi = N - t.len;
                    let lo = hi.saturating_sub(self.fresh);
                    let mut best = (0.0f32, 0);
                    for i in lo..=hi {
                        let v = if j == 0 { g[i].re } else { g[i].im } / N as f32;
                        let e = (cum[i + t.len] - cum[i]).max(2e-9) as f32;
                        let q = v / e.sqrt();
                        if q > best.0 {
                            best = (q, i);
                        }
                    }
                    // Слабое совпадение бывает у своего звука только в шуме. Если перед звуком было
                    // тихо, а совпало еле-еле, это другой звук.
                    let i = best.1;
                    let back = (cum[i] - cum[i.saturating_sub(BACK)]) / BACK as f64;
                    let here = ((cum[i + t.len] - cum[i]) / t.len as f64).max(1e-14);
                    let clean = (1.0 - back / here).max(0.0).sqrt() as f32;
                    if best.0 >= self.min && (best.0 >= 0.5 || best.0 >= 0.6 * clean) {
                        got.push(Hit { group: t.group, part: t.part, score: best.0.min(1.0), at: self.end - (N - best.1) as i64 });
                    }
                }
            }
            got.into_iter().for_each(|h| self.offer(h));
        }
        let end = self.end;
        self.pend.retain(|h| {
            let done = h.score > 0.5 || end - h.at >= WAIT;
            if done {
                out.push(*h);
            }
            // уже показанный держим, чтобы его хвост не сошёл за новый звук
            !done
        });
        for h in out.iter() {
            if !self.said.contains(h) {
                self.said.push(*h);
            }
        }
        self.said.retain(|h| end - h.at < 2 * WAIT);
    }
    fn offer(&mut self, h: Hit) {
        // при быстрых рывках звуки идут почти вплотную
        let near = RATE as i64 * 6 / 100;
        if self.said.iter().any(|p| (p.at - h.at).abs() < near) {
            return;
        }
        // отзвук внутри того же звука, например у чайника
        let far = RATE as i64 * 16 / 100;
        if h.score < 0.5 && self.said.iter().chain(&self.pend).any(|p| p.group == h.group && p.score > 0.7 && (p.at - h.at).abs() < far) {
            return;
        }
        // слабая похожесть в хвосте только что узнанного звука
        let tail = RATE as i64 * 42 / 100;
        if h.score < 0.42 && self.said.iter().chain(&self.pend).any(|p| p.score > 0.7 && h.at > p.at && h.at - p.at < tail) {
            return;
        }
        match self.pend.iter_mut().find(|p| (p.at - h.at).abs() < near) {
            Some(p) => {
                if h.score > p.score {
                    *p = h
                }
            }
            None => self.pend.push(h),
        }
    }
}
