#![cfg_attr(windows, windows_subsystem = "windows")]
#![allow(dead_code)]
mod base;
mod ear;
mod gfx;
mod ui;
#[cfg(windows)]
mod net;
#[cfg(windows)]
mod win;

pub fn ear() -> ear::Ear {
    ear::Ear::new(include_str!("../assets/sounds.txt"), include_bytes!("../assets/sounds.raw"))
}
#[cfg(windows)]
fn main() {
    win::main()
}
/// Проверка без Windows: `LASH звук.f32 порог` или `LASH --shots папка`.
#[cfg(not(windows))]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "--shots" {
        return shots(&a[2]);
    }
    let mut e = ear();
    if let Some(m) = a.get(2) {
        e.min = m.parse().unwrap()
    }
    let b = std::fs::read(&a[1]).unwrap();
    let x: Vec<f32> = b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    let (t, mut lat) = (std::time::Instant::now(), 0.0f32);
    for (i, c) in x.chunks(480).enumerate() {
        for h in e.push(c) {
            let s = h.at as f32 / ear::RATE as f32;
            lat = lat.max(i as f32 / 100.0 - s);
            println!("{s:.2} {} {:.3}", h.group, h.score);
        }
    }
    eprintln!("cpu {:.2}% maxlat {lat:.2}", t.elapsed().as_secs_f32() / (x.len() as f32 / 48000.0) * 100.0);
}
#[cfg(not(windows))]
fn shots(dir: &str) {
    let mut f = gfx::Fonts::new();
    let mut go = |n: &str, set: &dyn Fn(&mut ui::Ui)| {
        let mut u = ui::Ui { items: ui::items(), devs: vec![("a".into(), "Słuchawki (HyperX Cloud Alpha Wireless)".into()), ("b".into(), "Sound BlasterX G6".into())], ..Default::default() };
        set(&mut u);
        let s = 1.5;
        let mut c = gfx::Canvas::new((ui::W * s) as u32, (u.height() * s) as u32, s, &mut f);
        u.draw(&mut c);
        c.pm.save_png(format!("{dir}/{n}.png")).unwrap();
    };
    go("1", &|_| {});
    go("u", &|u| { u.on = true; u.upd = ui::Upd::New("1.6.0".into()); u.cfg.gear = true; u.hear(1, 1, 0.9) });
    go("2", &|u| { u.on = true; u.level = 0.4; u.hear(0, 1, 0.99) });
    go("3", &|u| { u.on = true; u.level = 0.2; for g in [2, 7, 0, 1] { u.hear(g, 1, 0.97) } u.cfg.gear = true; u.flash = 0.0 });
    go("4", &|u| { u.on = true; u.cfg.compact = true; u.hear(2, 1, 0.64) });
    go("5", &|u| { u.cfg.en = true; u.cfg.gear = true; u.list = true; u.cfg.dev = "a".into() });
    for en in [false, true] {
        let mut f = gfx::Fonts::new();
        let h = ui::help(&mut gfx::Canvas::new(1, 1, 1.5, &mut f), en, false, None).0;
        let mut c = gfx::Canvas::new((ui::HW * 1.5) as u32, (h * 1.5) as u32, 1.5, &mut f);
        ui::help(&mut c, en, false, Some(h));
        c.pm.save_png(format!("{dir}/h{}.png", en as u8)).unwrap();
        println!("справка {h}");
    }
    for g in 0..base::NEAR.len() {
        go(&format!("z{g}"), &|u| { u.on = true; u.cfg.compact = true; u.hear(g, 3, 0.99); u.flash = 0.0 });
    }
    go("6", &|u| { u.on = true; u.cfg.compact = true; u.hear(9, 1, 0.99) });
}
