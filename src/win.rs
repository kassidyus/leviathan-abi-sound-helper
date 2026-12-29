//! Окно, звук и клавиша в Windows. К игре программа не прикасается: слушает только звук колонок.
use crate::{ear, gfx::*, net, ui::*};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{w as wide, PCWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::*;
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{IsUserAnAdmin, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS: PCWSTR = wide!("LeviathanLash");
const HCLASS: PCWSTR = wide!("LeviathanLashHelp");
/// Wine не умеет слушать колонки, поэтому при проверке звук приходит со входа записи.
const FLOW: EDataFlow = if cfg!(feature = "wine") { eCapture } else { eRender };
const LOOP: u32 = if cfg!(feature = "wine") { 0 } else { AUDCLNT_STREAMFLAGS_LOOPBACK };
const WM_EAR: u32 = WM_APP + 1;
const WM_SHOW: u32 = WM_APP + 2;
const WM_UPD: u32 = WM_APP + 3;
const LINKS: [&str; 4] = ["https://dalink.to/kassidytv", "https://t.me/kassidytv", "https://twitch.tv/kassidyTV", "https://discord.com/invite/X4NBcDF3Mr"];

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn dir() -> std::path::PathBuf {
    let d = std::path::PathBuf::from(std::env::var("APPDATA").unwrap_or(".".into())).join("LEVIATHAN LASH");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Общее между окном и потоком, который слушает.
#[derive(Default)]
struct Air {
    on: AtomicBool,
    quit: AtomicBool,
    want: Mutex<(String, f32)>,
    out: Mutex<(Vec<ear::Hit>, f32, Option<bool>)>,
}
unsafe fn dev_id(d: &IMMDevice) -> String {
    d.GetId().map_or(String::new(), |p| {
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as _));
        s
    })
}
fn devices() -> Vec<(String, String)> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        (|| {
            let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let c = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            let mut o = vec![];
            for i in 0..c.GetCount()? {
                let d = c.Item(i)?;
                let v = d.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?;
                let s = PropVariantToStringAlloc(&v)?;
                o.push((dev_id(&d), s.to_string().unwrap_or_default()));
                CoTaskMemFree(Some(s.0 as _));
            }
            windows::core::Result::Ok(o)
        })()
        .unwrap_or_default()
    }
}
fn listen(air: Arc<Air>, h: isize) {
    let mut e = crate::ear();
    let note = move || unsafe {
        let _ = PostMessageW(Some(HWND(h as _)), WM_EAR, WPARAM(0), LPARAM(0));
    };
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let say = |v: bool| {
        let mut o = air.out.lock().unwrap();
        if o.2 != Some(v) {
            o.2 = Some(v);
            drop(o);
            note();
        }
    };
    while !air.quit.load(Ordering::SeqCst) {
        if !air.on.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(40));
            continue;
        }
        e.reset();
        if let Err(err) = unsafe { capture(&air, &mut e, &note, &say) } {
            let _ = std::fs::write(dir().join("error.txt"), format!("{err:?}"));
            // устройство отключили или его ещё нет: пробуем снова
            say(false);
            std::thread::sleep(Duration::from_millis(700));
        }
    }
}
unsafe fn capture(air: &Air, e: &mut ear::Ear, note: &dyn Fn(), say: &dyn Fn(bool)) -> windows::core::Result<()> {
    let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let want = air.want.lock().unwrap().0.clone();
    let d = if want.is_empty() { en.GetDefaultAudioEndpoint(FLOW, eConsole)? } else { en.GetDevice(PCWSTR(w(&want).as_ptr()))? };
    let now = dev_id(&d);
    let c: IAudioClient = d.Activate(CLSCTX_ALL, None)?;
    let f = WAVEFORMATEX { wFormatTag: 3, nChannels: 2, nSamplesPerSec: 48000, nAvgBytesPerSec: 48000 * 8, nBlockAlign: 8, wBitsPerSample: 32, cbSize: 0 };
    c.Initialize(AUDCLNT_SHAREMODE_SHARED, LOOP | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, 3_000_000, 0, &f, None)?;
    let r: IAudioCaptureClient = c.GetService()?;
    c.Start()?;
    say(true);
    let (mut last, mut check, mut shown) = (Instant::now(), Instant::now(), 0.0f32);
    while air.on.load(Ordering::SeqCst) && !air.quit.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(15));
        let mut x = vec![];
        while r.GetNextPacketSize()? > 0 {
            let (mut p, mut n, mut fl) = (std::ptr::null_mut(), 0u32, 0u32);
            r.GetBuffer(&mut p, &mut n, &mut fl, None, None)?;
            if fl & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 {
                x.resize(x.len() + n as usize, 0.0);
            } else {
                x.extend(std::slice::from_raw_parts(p as *const f32, n as usize * 2).chunks(2).map(|v| (v[0] + v[1]) / 2.0));
            }
            r.ReleaseBuffer(n)?;
        }
        if !x.is_empty() {
            last = Instant::now();
        } else if last.elapsed() > Duration::from_millis(60) {
            // в полной тишине Windows ничего не присылает, а хвост звука надо дослушать
            let n = last.elapsed().as_millis() as usize * 48;
            x.resize(n.min(48000), 0.0);
            last = Instant::now();
        }
        {
            let g = air.want.lock().unwrap();
            e.min = g.1;
            if g.0 != want {
                break;
            }
        }
        let hits = e.push(&x);
        // −70…−20 дБ
        let lv = ((20.0 * e.level.max(1e-6).log10() + 70.0) / 50.0).clamp(0.0, 1.0);
        if !hits.is_empty() || (lv - shown).abs() > 0.03 {
            shown = lv;
            let mut o = air.out.lock().unwrap();
            o.0.extend(hits);
            o.1 = lv;
            drop(o);
            note();
        }
        if check.elapsed() > Duration::from_secs(2) {
            check = Instant::now();
            if want.is_empty() && dev_id(&en.GetDefaultAudioEndpoint(FLOW, eConsole)?) != now {
                break;
            }
        }
    }
    let _ = c.Stop();
    Ok(())
}

fn blit(h: HWND, pm: &tiny_skia::Pixmap, clear: f32) {
    let (sw, sh) = (pm.width() as i32, pm.height() as i32);
    unsafe {
        let scr = GetDC(None);
        let dc = CreateCompatibleDC(Some(scr));
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: sw, biHeight: -sh, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut p = std::ptr::null_mut();
        if let Ok(b) = CreateDIBSection(Some(scr), &bi, DIB_RGB_COLORS, &mut p, None, 0) {
            let o = SelectObject(dc, b.into());
            let dst = std::slice::from_raw_parts_mut(p as *mut u8, (sw * sh * 4) as usize);
            for (d, s) in dst.chunks_exact_mut(4).zip(pm.data().chunks_exact(4)) {
                d.copy_from_slice(&[s[2], s[1], s[0], s[3]]);
            }
            let bf = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: ((1.0 - clear) * 255.0) as u8, AlphaFormat: 1 };
            let _ = UpdateLayeredWindow(h, None, None, Some(&SIZE { cx: sw, cy: sh }), Some(dc), Some(&POINT::default()), COLORREF(0), Some(&bf), ULW_ALPHA);
            SelectObject(dc, o);
            let _ = DeleteObject(b.into());
        }
        let _ = DeleteDC(dc);
        ReleaseDC(None, scr);
    }
}

/// Общее с потоком обновления: что показать и что поставить.
#[derive(Default)]
struct Post {
    st: Mutex<Upd>,
    rel: Mutex<Option<net::Rel>>,
}
fn upd_say(p: &Post, h: isize, u: Upd) {
    *p.st.lock().unwrap() = u;
    unsafe {
        let _ = PostMessageW(Some(HWND(h as _)), WM_UPD, WPARAM(0), LPARAM(0));
    }
}
fn upd_fail(e: net::Fail) -> Upd {
    Upd::Fail(match e {
        net::Fail::Net => 0,
        net::Fail::Sum => 1,
        net::Fail::Disk => 2,
    })
}
/// quiet — проверка при запуске: без связи молчим.
fn upd_check(p: Arc<Post>, h: isize, quiet: bool) {
    std::thread::spawn(move || match net::check() {
        Ok(Some(r)) => {
            let v = r.ver.clone();
            *p.rel.lock().unwrap() = Some(r);
            upd_say(&p, h, Upd::New(v));
        }
        Ok(None) => upd_say(&p, h, Upd::Last),
        Err(_) if quiet => {}
        Err(e) => upd_say(&p, h, upd_fail(e)),
    });
}
struct App {
    post: Arc<Post>,
    h: HWND,
    ui: Ui,
    fonts: Fonts,
    air: Arc<Air>,
    down: Option<Act>,
    drag: Option<(POINT, RECT)>,
    s: f32,
    dead: bool,
}
/// Окно справки. Живёт отдельно, основное при этом работает дальше.
struct Help {
    h: HWND,
    s: f32,
    en: bool,
    x: R,
    hot: bool,
    down: bool,
    fonts: Fonts,
}
impl Help {
    fn draw(&mut self) {
        let mut t = Canvas::new(1, 1, self.s, &mut self.fonts);
        let (h, _) = help(&mut t, self.en, false, None);
        let mut c = Canvas::new((HW * self.s) as u32, (h * self.s) as u32, self.s, &mut self.fonts);
        self.x = help(&mut c, self.en, self.hot, Some(h)).1;
        blit(self.h, &c.pm, 0.0);
    }
    fn close(&self) {
        unsafe {
            let _ = ShowWindow(self.h, SW_HIDE);
        }
    }
    /// Показать по центру того монитора, где стоит основное окно.
    fn show(&mut self, near: HWND, en: bool) {
        self.en = en;
        self.hot = false;
        unsafe {
            let mut m = MONITORINFO { cbSize: 40, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromWindow(near, MONITOR_DEFAULTTONEAREST), &mut m);
            let a = m.rcWork;
            let mut t = Canvas::new(1, 1, 1.0, &mut self.fonts);
            let h = help(&mut t, en, false, None).0;
            // на маленьком экране справка сжимается, но помещается целиком
            self.s = (GetDpiForWindow(near).max(96) as f32 / 96.0).min((a.bottom - a.top - 20) as f32 / h).min((a.right - a.left - 20) as f32 / HW);
            let (w, h) = ((HW * self.s) as i32, (h * self.s) as i32);
            let _ = SetWindowPos(self.h, Some(HWND_TOPMOST), (a.left + a.right - w) / 2, (a.top + a.bottom - h) / 2, w, h, SWP_NOACTIVATE);
            self.draw();
            let _ = ShowWindow(self.h, SW_SHOWNORMAL);
            let _ = SetForegroundWindow(self.h);
        }
    }
    fn msg(&mut self, m: u32, wp: WPARAM, lp: LPARAM) -> Option<isize> {
        let p = ((lp.0 & 0xFFFF) as i16 as f32 / self.s, (lp.0 >> 16 & 0xFFFF) as i16 as f32 / self.s);
        match m {
            // всё, кроме крестика, тащит окно
            WM_NCHITTEST => {
                let mut q = RECT::default();
                unsafe {
                    let _ = GetWindowRect(self.h, &mut q);
                }
                let p = (((lp.0 & 0xFFFF) as i16 as i32 - q.left) as f32 / self.s, ((lp.0 >> 16 & 0xFFFF) as i16 as i32 - q.top) as f32 / self.s);
                let hot = self.x.has(p);
                if hot != self.hot {
                    self.hot = hot;
                    self.draw();
                }
                return Some(if hot { HTCLIENT } else { HTCAPTION } as isize);
            }
            WM_LBUTTONDOWN => self.down = self.x.has(p),
            WM_LBUTTONUP => {
                if std::mem::take(&mut self.down) && self.x.has(p) {
                    self.close()
                }
            }
            WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => self.close(),
            WM_CLOSE => self.close(),
            _ => return None,
        }
        Some(0)
    }
}
thread_local!(static HELP: RefCell<Option<Help>> = const { RefCell::new(None) });
unsafe extern "system" fn hproc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let r = HELP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().and_then(|a| a.msg(m, wp, lp))));
    r.map_or_else(|| DefWindowProcW(h, m, wp, lp), LRESULT)
}
fn open_help(near: HWND, en: bool, only_if_open: bool) {
    HELP.with(|x| {
        let mut x = x.borrow_mut();
        if x.is_none() && !only_if_open {
            unsafe {
                let hi = GetModuleHandleW(None).unwrap();
                let ico = LoadIconW(Some(hi.into()), PCWSTR(1 as _)).unwrap_or_default();
                RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(hproc), hInstance: hi.into(), lpszClassName: HCLASS, hIcon: ico, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() });
                if let Ok(h) = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_APPWINDOW, HCLASS, wide!("LASH"), WS_POPUP | WS_SYSMENU, 0, 0, 10, 10, None, None, Some(hi.into()), None) {
                    *x = Some(Help { h, s: 1.0, en, x: R::default(), hot: false, down: false, fonts: Fonts::new() });
                }
            }
        }
        if let Some(p) = x.as_mut() {
            let vis = unsafe { IsWindowVisible(p.h).as_bool() };
            if only_if_open && !vis {
                return;
            }
            if vis && !only_if_open {
                return p.close();
            }
            p.show(near, en);
        }
    })
}
thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

impl App {
    fn t(&self, ru: &str, en: &str) -> String {
        if self.ui.cfg.en { en } else { ru }.into()
    }
    fn save(&self) {
        let p = dir().join("settings.txt");
        let t = dir().join("settings.tmp");
        if std::fs::write(&t, self.ui.cfg.save()).is_ok() {
            let _ = std::fs::rename(t, p);
        }
    }
    fn draw(&mut self) {
        let (sw, sh) = ((W * self.s).round() as i32, (self.ui.height() * self.s).round() as i32);
        let mut c = Canvas::new(sw as u32, sh as u32, self.s, &mut self.fonts);
        self.ui.draw(&mut c);
        blit(self.h, &c.pm, self.ui.cfg.clear);
    }
    /// Окно целиком на экране, даже когда выросло.
    fn fit(&mut self) {
        unsafe {
            if IsIconic(self.h).as_bool() {
                return;
            }
            let mut q = RECT::default();
            let _ = GetWindowRect(self.h, &mut q);
            let mut m = MONITORINFO { cbSize: 40, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromWindow(self.h, MONITOR_DEFAULTTONEAREST), &mut m);
            let a = m.rcWork;
            let (cw, ch) = ((W * self.s) as i32, (self.ui.height() * self.s) as i32);
            let x = q.left.min(a.right - cw).max(a.left);
            let y = q.top.min(a.bottom - ch).max(a.top);
            if (x, y) != (q.left, q.top) {
                let _ = SetWindowPos(self.h, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
            self.ui.cfg.pos = (x, y);
        }
    }
    fn reg(&mut self) {
        unsafe {
            let _ = UnregisterHotKey(Some(self.h), 1);
            let k = self.ui.cfg.key;
            self.ui.msg.clear();
            if k != 0 && RegisterHotKey(Some(self.h), 1, HOT_KEY_MODIFIERS(k >> 16) | MOD_NOREPEAT, k & 0xFFFF).is_err() {
                self.ui.msg = format!("{} {}", key_name(k), self.t("занята другой программой", "is used by another program"));
            }
        }
    }
    fn toggle(&mut self) {
        self.ui.on = !self.ui.on;
        self.air.on.store(self.ui.on, Ordering::SeqCst);
        self.ui.level = 0.0;
        self.air.out.lock().unwrap().2 = None;
        unsafe {
            if self.ui.on {
                self.ui.seen.clear();
                if IsIconic(self.h).as_bool() {
                    let _ = ShowWindow(self.h, SW_SHOWNOACTIVATE);
                }
                let _ = SetWindowPos(self.h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            } else if self.ui.cfg.hide {
                let _ = ShowWindow(self.h, SW_SHOWMINNOACTIVE);
            }
        }
    }
    /// Пока ждём клавишу, окну нужен фокус; в остальное время оно его у игры не забирает.
    fn focus(&mut self, on: bool) {
        self.ui.bind = on;
        unsafe {
            let n = WS_EX_NOACTIVATE.0 as isize;
            let e = GetWindowLongPtrW(self.h, GWL_EXSTYLE);
            SetWindowLongPtrW(self.h, GWL_EXSTYLE, if on { e & !n } else { e | n });
            if on {
                let _ = UnregisterHotKey(Some(self.h), 1);
                let _ = SetForegroundWindow(self.h);
                let _ = SetFocus(Some(self.h));
            } else {
                self.reg();
            }
        }
    }
    fn key(&mut self, v: VIRTUAL_KEY) {
        if !self.ui.bind || matches!(v, VK_CONTROL | VK_SHIFT | VK_MENU | VK_LWIN | VK_RWIN) {
            return;
        }
        let dn = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) < 0 };
        let md = dn(VK_MENU) as u32 | (dn(VK_CONTROL) as u32) << 1 | (dn(VK_SHIFT) as u32) << 2;
        if matches!(v.0, 0x20 | 0x30..=0x39 | 0x41..=0x5A) && md & 3 == 0 {
            // голая буква перестала бы работать в игре
            self.ui.msg = self.t("Буквы и цифры только вместе с Ctrl или Alt", "Letters and digits need Ctrl or Alt");
            self.draw();
            return;
        }
        if v != VK_ESCAPE {
            self.ui.cfg.key = md << 16 | v.0 as u32;
        }
        self.focus(false);
        self.save();
    }
    fn act(&mut self, a: Act) {
        if self.ui.bind && a != Act::Bind {
            self.focus(false);
        }
        let list = std::mem::take(&mut self.ui.list);
        match a {
            Act::Toggle => self.toggle(),
            Act::Gear => self.ui.cfg.gear = !self.ui.cfg.gear,
            Act::Compact => self.ui.cfg.compact = !self.ui.cfg.compact,
            Act::Min => unsafe {
                let _ = ShowWindow(self.h, SW_SHOWMINNOACTIVE);
            },
            Act::Close => {
                self.dead = true;
            }
            Act::Devs => {
                if !list {
                    self.ui.devs = devices();
                    self.ui.list = true;
                }
            }
            Act::Dev(k) => {
                self.ui.cfg.dev = if k == 0 { String::new() } else { self.ui.devs[k - 1].0.clone() };
                self.want();
            }
            Act::Update => match self.ui.upd.clone() {
                Upd::Look | Upd::Load(_) => {}
                Upd::New(_) => {
                    let (p, h) = (self.post.clone(), self.h.0 as isize);
                    let Some(r) = p.rel.lock().unwrap().clone() else { return };
                    self.ui.upd = Upd::Load(0);
                    std::thread::spawn(move || {
                        let mut last = 0;
                        let e = net::install(&r, |n| {
                            // точный размер не важен, полоса идёт до 99
                            let k = (n / 50_000).min(99) as u8;
                            if k != last {
                                last = k;
                                upd_say(&p, h, Upd::Load(k));
                            }
                        });
                        upd_say(&p, h, e.map_or_else(upd_fail, |_| Upd::Load(100)));
                    });
                }
                Upd::Fail(2) => unsafe {
                    ShellExecuteW(None, wide!("open"), wide!("https://github.com/kassidyus/leviathan-abi-sound-helper/releases/latest"), None, None, SW_SHOWNORMAL);
                },
                _ => {
                    self.ui.upd = Upd::Look;
                    upd_check(self.post.clone(), self.h.0 as isize, false);
                }
            },
            Act::Help => open_help(self.h, self.ui.cfg.en, false),
            Act::Lang(e) => {
                self.ui.cfg.en = e;
                open_help(self.h, e, true);
                self.reg();
            }
            Act::Bind => self.focus(!self.ui.bind),
            Act::NoKey => {
                self.ui.cfg.key = 0;
                self.reg();
            }
            Act::Hide => self.ui.cfg.hide = !self.ui.cfg.hide,
            Act::Admin => {
                self.save();
                let exe = std::env::current_exe().unwrap_or_default();
                let r = unsafe { ShellExecuteW(None, wide!("runas"), PCWSTR(w(&exe.to_string_lossy()).as_ptr()), wide!("--again"), None, SW_SHOWNORMAL) };
                if r.0 as isize > 32 {
                    self.dead = true;
                }
            }
            Act::Link(k) => unsafe {
                ShellExecuteW(None, wide!("open"), PCWSTR(w(LINKS[k as usize]).as_ptr()), None, None, SW_SHOWNORMAL);
            },
            Act::Thr | Act::Clear => {}
        }
        self.save();
    }
    fn want(&self) {
        *self.air.want.lock().unwrap() = (self.ui.cfg.dev.clone(), self.ui.cfg.min);
    }
    fn slide(&mut self, a: Act, x: f32) {
        let (x0, x1) = self.ui.slider();
        let k = ((x - x0 - 5.0) / (x1 - x0 - 10.0)).clamp(0.0, 1.0);
        let pc = |v: f32| (v * 100.0).round() / 100.0;
        if a == Act::Thr {
            self.ui.cfg.min = pc(0.3 + k * 0.6);
            self.want();
        } else {
            self.ui.cfg.clear = pc(k * 0.7);
        }
    }
    fn msg(&mut self, m: u32, wp: WPARAM, lp: LPARAM) -> Option<isize> {
        let p = ((lp.0 & 0xFFFF) as i16 as f32 / self.s, (lp.0 >> 16 & 0xFFFF) as i16 as f32 / self.s);
        let at = |u: &Ui| u.hits.iter().rev().find(|h| h.0.has(p)).map(|h| h.1);
        match m {
            WM_EAR => {
                let (hits, lv, ok) = {
                    let mut o = self.air.out.lock().unwrap();
                    (std::mem::take(&mut o.0), o.1, o.2)
                };
                if !self.ui.on {
                    return Some(0);
                }
                self.ui.level = lv;
                self.ui.msg = if ok == Some(false) { self.t("Нет звука с этого устройства, выбери другое", "No sound from this device, pick another") } else { String::new() };
                for h in hits {
                    self.ui.hear(h.group, h.part, h.score);
                    unsafe { SetTimer(Some(self.h), 1, 33, None) };
                }
            }
            WM_UPD => {
                self.ui.upd = self.post.st.lock().unwrap().clone();
                if self.ui.upd == Upd::Load(100) {
                    // новый файл уже на месте: запускаем его и уступаем
                    self.save();
                    let ok = std::env::current_exe().is_ok_and(|e| std::process::Command::new(e).arg("--again").spawn().is_ok());
                    if ok {
                        self.dead = true
                    } else {
                        self.ui.upd = Upd::Fail(2)
                    }
                }
            }
            WM_TIMER => {
                self.ui.flash = (self.ui.flash - 0.06).max(0.0);
                if self.ui.flash == 0.0 {
                    unsafe {
                        let _ = KillTimer(Some(self.h), 1);
                    }
                }
            }
            WM_HOTKEY => self.toggle(),
            WM_KEYDOWN | WM_SYSKEYDOWN => self.key(VIRTUAL_KEY(wp.0 as u16)),
            WM_KILLFOCUS if self.ui.bind => self.focus(false),
            WM_LBUTTONDOWN => {
                self.down = at(&self.ui);
                unsafe { SetCapture(self.h) };
                match self.down {
                    Some(a @ (Act::Thr | Act::Clear)) => self.slide(a, p.0),
                    None if self.ui.list => self.ui.list = false,
                    None if self.ui.drag(p) => unsafe {
                        let (mut c, mut q) = (POINT::default(), RECT::default());
                        let _ = GetCursorPos(&mut c);
                        let _ = GetWindowRect(self.h, &mut q);
                        self.drag = Some((c, q));
                    },
                    _ => {}
                }
            }
            WM_MOUSEMOVE => {
                if let Some((c, q)) = self.drag {
                    unsafe {
                        let mut n = POINT::default();
                        let _ = GetCursorPos(&mut n);
                        let _ = SetWindowPos(self.h, None, q.left + n.x - c.x, q.top + n.y - c.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
                    }
                    return Some(0);
                }
                if let Some(a @ (Act::Thr | Act::Clear)) = self.down {
                    self.slide(a, p.0);
                } else {
                    let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.h, dwHoverTime: 0 };
                    unsafe {
                        let _ = TrackMouseEvent(&mut t);
                    }
                    let n = at(&self.ui);
                    if n == self.ui.hover {
                        return Some(0);
                    }
                    self.ui.hover = n;
                }
            }
            0x02A3 => self.ui.hover = None, // WM_MOUSELEAVE
            WM_LBUTTONUP => {
                unsafe {
                    let _ = ReleaseCapture();
                }
                let (d, a) = (self.down.take(), at(&self.ui));
                if self.drag.take().is_some() {
                    self.fit();
                    self.save();
                } else if let Some(a) = a.filter(|a| d == Some(*a)) {
                    self.act(a);
                } else if d.is_some() {
                    self.save();
                }
            }
            WM_CAPTURECHANGED => {
                self.drag = None;
                return None;
            }
            WM_DPICHANGED => {
                self.s = (wp.0 & 0xFFFF) as f32 / 96.0;
            }
            WM_SHOW => unsafe {
                let _ = ShowWindow(self.h, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(self.h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            },
            WM_CLOSE => self.dead = true,
            _ => return None,
        }
        if self.dead {
            self.air.quit.store(true, Ordering::SeqCst);
            self.save();
            unsafe { PostQuitMessage(0) };
            return Some(0);
        }
        if self.drag.is_none() {
            self.fit();
        }
        self.draw();
        Some(0)
    }
}
unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if m == WM_MOUSEACTIVATE {
        return LRESULT(MA_NOACTIVATE as isize);
    }
    // вложенные сообщения (пока само окно что-то вызывает) обрабатывает Windows
    let r = APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().and_then(|a| a.msg(m, wp, lp))));
    r.map_or_else(|| DefWindowProcW(h, m, wp, lp), LRESULT)
}
pub fn main() {
    let again = std::env::args().any(|a| a == "--again");
    // проба обновления: скачать, сверить, подменить себя
    #[cfg(feature = "wine")]
    if std::env::args().any(|a| a == "--upd") {
        let r = net::check().and_then(|r| r.map_or(Err(net::Fail::Net), |r| net::install(&r, |_| {})));
        std::process::exit(match r { Ok(()) => 0, Err(net::Fail::Net) => 10, Err(net::Fail::Sum) => 11, Err(net::Fail::Disk) => 12 });
    }
    unsafe {
        // при перезапуске с правами старое окно успевает закрыться
        for k in 0.. {
            let m = CreateMutexW(None, true, wide!("LeviathanLashOne"));
            if m.is_ok() && GetLastError() != ERROR_ALREADY_EXISTS {
                std::mem::forget(m);
                break;
            }
            drop(m.map(|m| CloseHandle(m)));
            if !again || k > 30 {
                if let Ok(h) = FindWindowW(CLASS, None) {
                    let _ = PostMessageW(Some(h), WM_SHOW, WPARAM(0), LPARAM(0));
                }
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let mut cfg = Cfg { en: GetUserDefaultUILanguage() & 0x3FF != 0x19 && GetUserDefaultUILanguage() & 0x3FF != 0x23 && GetUserDefaultUILanguage() & 0x3FF != 0x22, ..Default::default() };
        if let Ok(s) = std::fs::read_to_string(dir().join("settings.txt")) {
            cfg.load(&s);
        }
        let hi = GetModuleHandleW(None).unwrap();
        let ico = LoadIconW(Some(hi.into()), PCWSTR(1 as _)).unwrap_or_default();
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi.into(), lpszClassName: CLASS, hIcon: ico, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() };
        RegisterClassW(&wc);
        let first = cfg.pos.0 == i32::MIN;
        let (x, y) = if first { (GetSystemMetrics(SM_CXSCREEN) / 2 - 220, 90) } else { cfg.pos };
        let h = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_APPWINDOW | WS_EX_NOACTIVATE, CLASS, wide!("LEVIATHAN ABI SOUND HELPER (LASH)"), WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU, x, y, 10, 10, None, None, Some(hi.into()), None).unwrap();
        let air = Arc::new(Air::default());
        let post = Arc::new(Post::default());
        let mut a = App { h, post: post.clone(), ui: Ui { cfg, items: items(), devs: devices(), admin: IsUserAnAdmin().as_bool(), ..Default::default() }, fonts: Fonts::new(), air: air.clone(), down: None, drag: None, s: GetDpiForWindow(h).max(96) as f32 / 96.0, dead: false };
        a.want();
        a.reg();
        a.fit();
        a.draw();
        APP.with(|x| *x.borrow_mut() = Some(a));
        let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        let hh = h.0 as isize;
        net::tidy();
        upd_check(post, hh, true);
        let th = std::thread::spawn(move || listen(air, hh));
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        let _ = th.join();
    }
}
