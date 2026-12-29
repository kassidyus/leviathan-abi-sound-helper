//! Обновление с GitHub. Больше программа в интернет ни за чем не ходит.
use serde_json::Value;
use windows::core::PCWSTR;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Security::Cryptography::*;

const REPO: &str = "kassidyus/leviathan-abi-sound-helper";
const API: &str = if cfg!(feature = "wine") { "https://api.github.com/repos/kassidyus/leviathan-island/releases/latest" } else { "" };

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fail {
    /// нет связи или GitHub ответил ошибкой
    Net,
    /// отпечаток не сошёлся
    Sum,
    /// папка закрыта для записи
    Disk,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Rel {
    pub ver: String,
    url: String,
    sha: String,
}
fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
struct H(*mut core::ffi::c_void);
impl Drop for H {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}
fn fetch(url: &str, max: usize, mut progress: impl FnMut(usize)) -> Result<(u32, Vec<u8>), Fail> {
    let (host, path) = url.strip_prefix("https://").and_then(|r| r.split_once('/')).ok_or(Fail::Net)?;
    let e = |_: windows::core::Error| Fail::Net;
    unsafe {
        let ua = w(concat!("LASH/", env!("CARGO_PKG_VERSION")));
        let s = H(WinHttpOpen(PCWSTR(ua.as_ptr()), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0));
        if s.0.is_null() {
            return Err(Fail::Net);
        }
        let _ = WinHttpSetTimeouts(s.0, 8000, 8000, 15000, 30000);
        let c = H(WinHttpConnect(s.0, PCWSTR(w(host).as_ptr()), 443, 0));
        let q = H(WinHttpOpenRequest(c.0, windows::core::w!("GET"), PCWSTR(w(&format!("/{path}")).as_ptr()), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE));
        if q.0.is_null() {
            return Err(Fail::Net);
        }
        WinHttpSendRequest(q.0, None, None, 0, 0, 0).map_err(e)?;
        WinHttpReceiveResponse(q.0, std::ptr::null_mut()).map_err(e)?;
        let (mut code, mut len) = (0u32, 4u32);
        WinHttpQueryHeaders(q.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut code as *mut u32 as _), &mut len, std::ptr::null_mut()).map_err(e)?;
        let (mut out, mut buf) = (vec![], vec![0u8; 65536]);
        loop {
            let mut n = 0;
            WinHttpReadData(q.0, buf.as_mut_ptr() as _, buf.len() as u32, &mut n).map_err(e)?;
            if n == 0 {
                return Ok((code, out));
            }
            out.extend_from_slice(&buf[..n as usize]);
            if out.len() > max {
                return Err(Fail::Net);
            }
            progress(out.len());
        }
    }
}
fn newer(a: &str, b: &str) -> bool {
    let p = |s: &str| s.split('.').map(|x| x.parse().unwrap_or(0)).collect::<Vec<u32>>();
    p(a) > p(b)
}
/// Новая версия, если она вышла и файл с отпечатком уже на месте.
pub fn check() -> Result<Option<Rel>, Fail> {
    let url = if API.is_empty() { format!("https://api.github.com/repos/{REPO}/releases/latest") } else { API.into() };
    let (c, b) = fetch(&url, 4 << 20, |_| {})?;
    if c == 404 {
        return Ok(None);
    }
    if c != 200 {
        return Err(Fail::Net);
    }
    let v: Value = serde_json::from_slice(&b).map_err(|_| Fail::Net)?;
    Ok(pick(&v, env!("CARGO_PKG_VERSION")))
}
fn pick(v: &Value, mine: &str) -> Option<Rel> {
    let ver = v["tag_name"].as_str()?.trim_start_matches('v').to_string();
    if !newer(&ver, mine) {
        return None;
    }
    let a = v["assets"].as_array()?.iter().find(|a| a["name"].as_str().is_some_and(|n| n == "LASH.exe" || cfg!(feature = "wine")))?;
    let sha = a["digest"].as_str()?.strip_prefix("sha256:")?.to_lowercase();
    Some(Rel { ver, url: a["browser_download_url"].as_str()?.into(), sha })
}
/// Скачать, сверить отпечаток и положить на место запущенного файла. Старый остаётся рядом до перезапуска.
pub fn install(r: &Rel, mut progress: impl FnMut(usize)) -> Result<(), Fail> {
    let (c, b) = fetch(&r.url, 64 << 20, &mut progress)?;
    if c != 200 {
        return Err(Fail::Net);
    }
    let mut h = [0u8; 32];
    let ok = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, &b, &mut h) }.is_ok();
    if !ok || h.iter().map(|x| format!("{x:02x}")).collect::<String>() != r.sha {
        return Err(Fail::Sum);
    }
    let me = std::env::current_exe().map_err(|_| Fail::Disk)?;
    let (new, old) = (me.with_extension("new"), me.with_extension("old"));
    std::fs::write(&new, &b).map_err(|_| Fail::Disk)?;
    let _ = std::fs::remove_file(&old);
    if std::fs::rename(&me, &old).is_err() {
        let _ = std::fs::remove_file(&new);
        return Err(Fail::Disk);
    }
    if std::fs::rename(&new, &me).is_err() {
        let _ = std::fs::rename(&old, &me);
        return Err(Fail::Disk);
    }
    Ok(())
}
/// Убрать прошлую версию после обновления.
pub fn tidy() {
    if let Ok(me) = std::env::current_exe() {
        let _ = std::fs::remove_file(me.with_extension("old"));
    }
}
