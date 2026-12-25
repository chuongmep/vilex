//! Các hàm, cấu trúc và hằng số của Windows mà Vilex dùng. Khai báo tay để khỏi cần thư viện ngoài.
//! Tên hàm và hằng số giữ đúng như tài liệu của Microsoft.

use std::ffi::c_void;

pub type Ptr = *mut c_void;
pub type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;
pub type WndProc = unsafe extern "system" fn(Ptr, u32, usize, isize) -> isize;
pub type EventProc = unsafe extern "system" fn(Ptr, u32, Ptr, i32, i32, u32, u32);

// ---- tin nhắn của Windows

pub const WM_DESTROY: u32 = 0x02;
pub const WM_MOVE: u32 = 0x03;
pub const WM_SIZE: u32 = 0x05;
pub const WM_SETFOCUS: u32 = 0x07;
pub const WM_CLOSE: u32 = 0x10;
pub const WM_QUIT: u32 = 0x12;
/// máy sắp tắt hoặc người dùng đăng xuất
pub const WM_ENDSESSION: u32 = 0x16;
pub const WM_SETICON: u32 = 0x80;
pub const WM_KEYDOWN: u32 = 0x100;
pub const WM_SYSKEYDOWN: u32 = 0x104;
pub const WM_SYSCOMMAND: u32 = 0x112;
pub const WM_TIMER: u32 = 0x113;
pub const WM_LBUTTONDOWN: u32 = 0x201;
pub const WM_LBUTTONUP: u32 = 0x202;
pub const WM_LBUTTONDBLCLK: u32 = 0x203;
pub const WM_RBUTTONDOWN: u32 = 0x204;
pub const WM_RBUTTONUP: u32 = 0x205;
pub const WM_MBUTTONDOWN: u32 = 0x207;
pub const WM_XBUTTONDOWN: u32 = 0x20B;
pub const WM_IME_CONTROL: u32 = 0x283;
/// cửa sổ sang màn hình có tỷ lệ khác
pub const WM_DPICHANGED: u32 = 0x2E0;

/// Gốc HKEY_CURRENT_USER và HKEY_LOCAL_MACHINE của registry
pub const HKCU: usize = 0x8000_0001u32 as i32 as usize;
pub const HKLM: usize = 0x8000_0002u32 as i32 as usize;

// ---- mã phím

pub const VK_BACK: u16 = 0x08;
pub const VK_TAB: u16 = 0x09;
pub const VK_RETURN: u16 = 0x0D;
pub const VK_SHIFT: u16 = 0x10;
pub const VK_CONTROL: u16 = 0x11;
/// phím Alt
pub const VK_MENU: u16 = 0x12;
pub const VK_CAPITAL: u16 = 0x14;
pub const VK_LWIN: u16 = 0x5B;
pub const VK_RWIN: u16 = 0x5C;
pub const VK_NUMLOCK: u16 = 0x90;
pub const VK_SCROLL: u16 = 0x91;
pub const VK_LSHIFT: u16 = 0xA0;
pub const VK_RSHIFT: u16 = 0xA1;
pub const VK_LCONTROL: u16 = 0xA2;
pub const VK_RCONTROL: u16 = 0xA3;

// ---- cấu trúc

/// KBDLLHOOKSTRUCT
#[repr(C)]
pub struct KeyEvent {
    pub vk: u32,
    pub scan: u32,
    pub flags: u32,
    pub time: u32,
    pub extra: usize,
}

/// KEYBDINPUT
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyInput {
    pub vk: u16,
    pub scan: u16,
    pub flags: u32,
    pub time: u32,
    pub extra: usize,
}

/// INPUT của Windows. Phần đuôi cho đủ cỡ của nhánh chuột
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Input {
    pub kind: u32,
    pub key: KeyInput,
    pub pad: [u8; 8],
}

#[repr(C)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// LASTINPUTINFO
#[repr(C)]
pub struct LastInput {
    pub size: u32,
    pub time: u32,
}

/// VARIANT của COM, cỡ 24 byte trên máy 64 bit
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variant {
    pub kind: u16,
    pub reserved: [u16; 3],
    pub value: [usize; 2],
}

#[repr(C)]
pub struct Msg {
    pub hwnd: Ptr,
    pub msg: u32,
    pub wparam: usize,
    pub lparam: isize,
    pub time: u32,
    pub point: Point,
    pub private: u32,
}

/// WNDCLASSW
#[repr(C)]
pub struct WndClass {
    pub style: u32,
    pub proc: WndProc,
    pub cls_extra: i32,
    pub wnd_extra: i32,
    pub instance: Ptr,
    pub icon: Ptr,
    pub cursor: Ptr,
    pub brush: Ptr,
    pub menu: *const u16,
    pub name: *const u16,
}

/// NOTIFYICONDATAW
#[repr(C)]
pub struct NotifyIcon {
    pub size: u32,
    pub hwnd: Ptr,
    pub id: u32,
    pub flags: u32,
    pub callback: u32,
    pub icon: Ptr,
    pub tip: [u16; 128],
    pub state: u32,
    pub state_mask: u32,
    pub info: [u16; 256],
    pub version: u32,
    pub title: [u16; 64],
    pub info_flags: u32,
    pub guid: [u32; 4],
    pub balloon: Ptr,
}

#[repr(C)]
pub struct Guid(pub u32, pub u16, pub u16, pub [u8; 8]);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// MONITORINFO
#[repr(C)]
pub struct Monitor {
    pub size: u32,
    pub all: Rect,
    pub work: Rect,
    pub flags: u32,
}

// ---- hàm

#[link(name = "user32")]
extern "system" {
    pub fn AppendMenuW(m: Ptr, flags: u32, id: usize, s: *const u16) -> i32;
    pub fn CallNextHookEx(h: Ptr, code: i32, w: usize, l: isize) -> isize;
    pub fn CreateIcon(
        inst: Ptr,
        w: i32,
        h: i32,
        planes: u8,
        bpp: u8,
        and: *const u8,
        xor: *const u8,
    ) -> Ptr;
    pub fn CreatePopupMenu() -> Ptr;
    pub fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Ptr,
        menu: Ptr,
        inst: Ptr,
        p: Ptr,
    ) -> Ptr;
    pub fn DefWindowProcW(h: Ptr, m: u32, w: usize, l: isize) -> isize;
    pub fn DestroyIcon(i: Ptr) -> i32;
    pub fn DestroyMenu(m: Ptr) -> i32;
    pub fn DestroyWindow(h: Ptr) -> i32;
    pub fn DispatchMessageW(m: *const Msg) -> isize;
    pub fn FindWindowW(class: *const u16, name: *const u16) -> Ptr;
    pub fn GetAncestor(h: Ptr, how: u32) -> Ptr;
    pub fn GetAsyncKeyState(vk: i32) -> i16;
    pub fn GetClientRect(h: Ptr, r: *mut Rect) -> i32;
    pub fn GetCursorPos(p: *mut Point) -> i32;
    pub fn GetDC(h: Ptr) -> Ptr;
    pub fn GetDpiForWindow(h: Ptr) -> u32;
    pub fn GetForegroundWindow() -> Ptr;
    pub fn GetKeyState(vk: i32) -> i16;
    pub fn GetKeyboardLayout(thread: u32) -> Ptr;
    pub fn GetLastInputInfo(i: *mut LastInput) -> i32;
    pub fn GetMessageW(m: *mut Msg, h: Ptr, a: u32, b: u32) -> i32;
    pub fn GetMonitorInfoW(m: Ptr, i: *mut Monitor) -> i32;
    pub fn GetWindowRect(h: Ptr, r: *mut Rect) -> i32;
    pub fn GetWindowThreadProcessId(h: Ptr, pid: *mut u32) -> u32;
    pub fn IsIconic(h: Ptr) -> i32;
    pub fn KillTimer(h: Ptr, id: usize) -> i32;
    pub fn LoadCursorW(inst: Ptr, name: *const u16) -> Ptr;
    pub fn MessageBoxW(h: Ptr, text: *const u16, title: *const u16, flags: u32) -> i32;
    pub fn MonitorFromWindow(h: Ptr, flags: u32) -> Ptr;
    pub fn MsgWaitForMultipleObjects(n: u32, handles: Ptr, all: i32, ms: u32, wake: u32) -> u32;
    pub fn PeekMessageW(m: *mut Msg, h: Ptr, a: u32, b: u32, remove: u32) -> i32;
    pub fn PostMessageW(h: Ptr, m: u32, w: usize, l: isize) -> i32;
    pub fn PostQuitMessage(code: i32);
    pub fn PostThreadMessageW(thread: u32, m: u32, w: usize, l: isize) -> i32;
    pub fn RegisterClassW(c: *const WndClass) -> u16;
    pub fn RegisterWindowMessageW(s: *const u16) -> u32;
    pub fn ReleaseDC(h: Ptr, dc: Ptr) -> i32;
    pub fn SendInput(n: u32, p: *const Input, size: i32) -> u32;
    pub fn SendMessageTimeoutW(
        h: Ptr,
        m: u32,
        w: usize,
        l: isize,
        flags: u32,
        ms: u32,
        out: *mut usize,
    ) -> isize;
    pub fn SendMessageW(h: Ptr, m: u32, w: usize, l: isize) -> isize;
    pub fn SetForegroundWindow(h: Ptr) -> i32;
    pub fn SetProcessDpiAwarenessContext(c: isize) -> i32;
    pub fn SetTimer(h: Ptr, id: usize, ms: u32, f: Ptr) -> usize;
    pub fn SetWinEventHook(
        min: u32,
        max: u32,
        module: Ptr,
        f: EventProc,
        pid: u32,
        thread: u32,
        flags: u32,
    ) -> Ptr;
    pub fn SetWindowPos(h: Ptr, after: Ptr, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    pub fn SetWindowsHookExW(id: i32, f: HookProc, inst: Ptr, thread: u32) -> Ptr;
    pub fn ShowWindow(h: Ptr, cmd: i32) -> i32;
    pub fn ToUnicodeEx(
        vk: u32,
        scan: u32,
        state: *const u8,
        buf: *mut u16,
        n: i32,
        flags: u32,
        layout: Ptr,
    ) -> i32;
    pub fn TrackPopupMenu(m: Ptr, flags: u32, x: i32, y: i32, r: i32, h: Ptr, rect: Ptr) -> i32;
    pub fn TranslateMessage(m: *const Msg) -> i32;
    pub fn UnhookWindowsHookEx(h: Ptr) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateSolidBrush(c: u32) -> Ptr;
    pub fn GetPixel(dc: Ptr, x: i32, y: i32) -> u32;
}

#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmSetWindowAttribute(h: Ptr, k: u32, v: *const i32, n: u32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(op: u32, d: *const NotifyIcon) -> i32;
}

#[link(name = "imm32")]
extern "system" {
    pub fn ImmGetDefaultIMEWnd(h: Ptr) -> Ptr;
}

#[link(name = "ole32")]
extern "system" {
    pub fn CoCreateInstance(
        class: *const Guid,
        outer: Ptr,
        context: u32,
        iid: *const Guid,
        out: *mut Ptr,
    ) -> i32;
    pub fn CoInitializeEx(r: Ptr, flags: u32) -> i32;
}

#[link(name = "oleaut32")]
extern "system" {
    pub fn VariantClear(v: *mut Variant) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegDeleteKeyValueW(k: usize, sub: *const u16, name: *const u16) -> i32;
    pub fn RegGetValueW(
        k: usize,
        sub: *const u16,
        name: *const u16,
        flags: u32,
        kind: *mut u32,
        data: Ptr,
        n: *mut u32,
    ) -> i32;
    pub fn RegSetKeyValueW(
        k: usize,
        sub: *const u16,
        name: *const u16,
        kind: u32,
        data: *const u16,
        n: u32,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn CloseHandle(h: Ptr) -> i32;
    pub fn CreateMutexW(a: Ptr, own: i32, n: *const u16) -> Ptr;
    pub fn GetLastError() -> u32;
    pub fn GetModuleHandleW(n: *const u16) -> Ptr;
    pub fn GetProcAddress(m: Ptr, n: *const u8) -> Ptr;
    pub fn GetTickCount() -> u32;
    pub fn LoadLibraryW(n: *const u16) -> Ptr;
    pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Ptr;
    pub fn QueryFullProcessImageNameW(p: Ptr, flags: u32, buf: *mut u16, n: *mut u32) -> i32;
    pub fn WaitForSingleObject(h: Ptr, ms: u32) -> u32;
}

// ---- tiện ích

/// Hàm thứ slot trong bảng hàm của một đối tượng COM. F phải đúng kiểu của hàm đó
pub unsafe fn com_method<F: Copy>(object: Ptr, slot: usize) -> F {
    let table = *(object as *const *const usize);
    std::mem::transmute_copy(&*table.add(slot))
}

/// Chữ UTF-16 có số 0 ở cuối, dạng mà các hàm của Windows nhận
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
