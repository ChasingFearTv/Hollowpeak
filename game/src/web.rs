//! What the start window asks of GitHub: one page at a time over HTTPS, and the sum of what came. Windows does both.
use std::ffi::c_void;
use std::io::{Error, Read, Result};

type Handle = *mut c_void;
#[link(name = "winhttp")]
unsafe extern "system" {
    fn WinHttpOpen(agent: *const u16, access: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> Handle;
    fn WinHttpSetTimeouts(h: Handle, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
    fn WinHttpConnect(h: Handle, host: *const u16, port: u16, _0: u32) -> Handle;
    fn WinHttpOpenRequest(h: Handle, verb: *const u16, path: *const u16, version: *const u16, referrer: *const u16, accept: *const *const u16, flags: u32) -> Handle;
    fn WinHttpSetOption(h: Handle, option: u32, value: *const c_void, n: u32) -> i32;
    fn WinHttpSendRequest(h: Handle, head: *const u16, n: u32, body: *const c_void, m: u32, all: u32, context: usize) -> i32;
    fn WinHttpReceiveResponse(h: Handle, _0: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(h: Handle, what: u32, name: *const u16, to: *mut c_void, n: *mut u32, index: *mut u32) -> i32;
    fn WinHttpReadData(h: Handle, to: *mut c_void, n: u32, read: *mut u32) -> i32;
    fn WinHttpCloseHandle(h: Handle) -> i32;
}
#[link(name = "bcrypt")]
unsafe extern "system" {
    fn BCryptCreateHash(kind: usize, h: *mut Handle, object: *mut u8, n: u32, secret: *const u8, m: u32, flags: u32) -> i32;
    fn BCryptHashData(h: Handle, data: *const u8, n: u32, flags: u32) -> i32;
    fn BCryptFinishHash(h: Handle, to: *mut u8, n: u32, flags: u32) -> i32;
    fn BCryptDestroyHash(h: Handle) -> i32;
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// An address that begins with https and names no user and no unusual port.
#[derive(Clone, Debug, PartialEq)]
pub struct Address {
    pub host: String,
    pub path: String,
}
impl Address {
    pub fn of(s: &str) -> Option<Address> {
        let rest = s.strip_prefix("https://")?;
        let (host, path) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
        let host = host.strip_suffix(":443").unwrap_or(host);
        let fine = !host.is_empty() && host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
        let path = path.split('#').next().unwrap();
        (fine && path.bytes().all(|b| b.is_ascii_graphic())).then(|| Address { host: host.to_ascii_lowercase(), path: if path.starts_with('/') { path.into() } else { format!("/{path}") } })
    }
    /// Where an answer of this page sends one on to.
    pub fn on(&self, to: &str) -> Option<Address> {
        if to.starts_with('/') && !to.starts_with("//") { Address::of(&format!("https://{}{to}", self.host)) } else { Address::of(to) }
    }
}

struct Open(Handle);
impl Drop for Open {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}
fn open(h: Handle) -> Result<Open> {
    if h.is_null() { Err(Error::last_os_error()) } else { Ok(Open(h)) }
}
fn done(r: i32) -> Result<()> {
    if r == 0 { Err(Error::last_os_error()) } else { Ok(()) }
}
/// What a server answered; reading gives the content. Closes in this order.
pub struct Answer {
    pub status: u32,
    pub location: Option<String>,
    request: Open,
    _connection: Open,
    _session: Open,
}
/// Asks for a page. Follows no redirection and keeps no cookies. Times in milliseconds.
pub fn get(at: &Address, accept: &str, connect: i32, receive: i32) -> Result<Answer> {
    const AUTOMATIC_PROXY: u32 = 4;
    const SECURE: u32 = 0x0080_0000;
    const DISABLE_FEATURE: u32 = 63;
    const STATUS_AS_NUMBER: u32 = 19 | 0x2000_0000;
    const LOCATION: u32 = 33;
    unsafe {
        let session = open(WinHttpOpen(wide("Hollowpeak-Launcher").as_ptr(), AUTOMATIC_PROXY, std::ptr::null(), std::ptr::null(), 0))?;
        done(WinHttpSetTimeouts(session.0, connect, connect, receive, receive))?;
        let connection = open(WinHttpConnect(session.0, wide(&at.host).as_ptr(), 443, 0))?;
        let request = open(WinHttpOpenRequest(connection.0, wide("GET").as_ptr(), wide(&at.path).as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), SECURE))?;
        let off: u32 = 1 | 2 | 4; // cookies, redirections, signing in
        done(WinHttpSetOption(request.0, DISABLE_FEATURE, &off as *const u32 as _, 4))?;
        let head = wide(&format!("Accept: {accept}"));
        done(WinHttpSendRequest(request.0, head.as_ptr(), head.len() as u32 - 1, std::ptr::null(), 0, 0, 0))?;
        done(WinHttpReceiveResponse(request.0, std::ptr::null_mut()))?;
        let (mut status, mut n) = (0u32, 4u32);
        done(WinHttpQueryHeaders(request.0, STATUS_AS_NUMBER, std::ptr::null(), &mut status as *mut u32 as _, &mut n, std::ptr::null_mut()))?;
        let mut text = vec![0u16; 8192];
        let mut n = text.len() as u32 * 2;
        let some = WinHttpQueryHeaders(request.0, LOCATION, std::ptr::null(), text.as_mut_ptr() as _, &mut n, std::ptr::null_mut()) != 0;
        let location = some.then(|| String::from_utf16_lossy(&text[..n as usize / 2]));
        Ok(Answer { status, location, request, _connection: connection, _session: session })
    }
}
impl Read for Answer {
    fn read(&mut self, to: &mut [u8]) -> Result<usize> {
        let mut n = 0;
        done(unsafe { WinHttpReadData(self.request.0, to.as_mut_ptr() as _, to.len().min(1 << 20) as u32, &mut n) })?;
        Ok(n as usize)
    }
}

/// Adds up SHA-256.
pub struct Sum(Handle);
impl Sum {
    pub fn new() -> Result<Sum> {
        const SHA256: usize = 0x41;
        let mut h = std::ptr::null_mut();
        let r = unsafe { BCryptCreateHash(SHA256, &mut h, std::ptr::null_mut(), 0, std::ptr::null(), 0, 0) };
        if r == 0 { Ok(Sum(h)) } else { Err(Error::other("SHA-256 is not there")) }
    }
    pub fn add(&mut self, b: &[u8]) -> Result<()> {
        for b in b.chunks(1 << 30) {
            if unsafe { BCryptHashData(self.0, b.as_ptr(), b.len() as u32, 0) } != 0 {
                return Err(Error::other("SHA-256 failed"));
            }
        }
        Ok(())
    }
    pub fn end(self) -> Result<String> {
        let mut o = [0u8; 32];
        if unsafe { BCryptFinishHash(self.0, o.as_mut_ptr(), 32, 0) } != 0 {
            return Err(Error::other("SHA-256 failed"));
        }
        Ok(o.iter().map(|b| format!("{b:02x}")).collect())
    }
}
impl Drop for Sum {
    fn drop(&mut self) {
        unsafe { BCryptDestroyHash(self.0) };
    }
}
