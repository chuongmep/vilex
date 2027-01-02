//! The menu bar icon and its menu items.

use super::{ffi::*, focus, keyboard, login, set_login, warnings};
use crate::{
    app::{icon_at, is_firefox, with, App, Item, Mode},
    ui,
};
use std::{cell::Cell, ffi::c_void, ptr::null_mut};

// tags of the notices at the top of the menu, far from the numbers of Item
const BLOCKED_TAG: isize = 101;
const SPELLING_TAG: isize = 102;
const NOTICE_END_TAG: isize = 103;

thread_local! {
    static BUTTON: Cell<Ptr> = const { Cell::new(null_mut()) };
    static MENU: Cell<Ptr> = const { Cell::new(null_mut()) };
    /// what the icon shows now
    static DRAWN: Cell<Option<Mode>> = const { Cell::new(None) };
}

/// Creates the icon and the menu. refresh sets the labels and check marks
pub unsafe fn build() {
    const VARIABLE_LENGTH: f64 = -1.0;
    let target = new_object(
        c"VilexMenu",
        &[
            (c"chon:", on_choose as *const c_void, c"v@:@"),
            (c"spelling:", on_spelling as *const c_void, c"v@:@"),
            (
                c"applicationShouldHandleReopen:hasVisibleWindows:",
                on_reopen as *const c_void,
                c"c@:@c",
            ),
        ],
    );
    msg!(application(), c"setDelegate:", target => Ptr);
    let menu = msg!(class(c"NSMenu"), c"new");
    add_notices(menu, target);
    for &item in Item::ALL {
        if item.starts_group() {
            let separator = msg!(class(c"NSMenuItem"), c"separatorItem");
            msg!(menu, c"addItem:", separator => Ptr);
        }
        let row = msg!(
            menu, c"addItemWithTitle:action:keyEquivalent:",
            string(item.label(false)) => Ptr,
            sel_registerName(c"chon:".as_ptr()) => Ptr,
            string("") => Ptr,
        );
        msg!(row, c"setTarget:", target => Ptr);
        msg!(row, c"setTag:", item as isize => isize);
    }
    let bar = msg!(class(c"NSStatusBar"), c"systemStatusBar");
    let status = msg!(bar, c"statusItemWithLength:", VARIABLE_LENGTH => f64);
    msg!(status, c"retain");
    msg!(status, c"setMenu:", menu => Ptr);
    MENU.set(menu);
    BUTTON.set(msg!(status, c"button"));
}

/// Rows about problems on this Mac. refresh shows them only when needed
unsafe fn add_notices(menu: Ptr, target: Ptr) {
    // macOS grays out a row that does nothing
    let nothing = null_mut();
    let fix_spelling = sel_registerName(c"spelling:".as_ptr());
    for (tag, action) in [(BLOCKED_TAG, nothing), (SPELLING_TAG, fix_spelling)] {
        let row = msg!(
            menu, c"addItemWithTitle:action:keyEquivalent:",
            string("") => Ptr,
            action => Ptr,
            string("") => Ptr,
        );
        msg!(row, c"setTarget:", target => Ptr);
        msg!(row, c"setTag:", tag => isize);
    }
    let separator = msg!(class(c"NSMenuItem"), c"separatorItem");
    msg!(separator, c"setTag:", NOTICE_END_TAG => isize);
    msg!(menu, c"addItem:", separator => Ptr);
}

unsafe extern "C" fn on_spelling(_: Ptr, _: Ptr, _: Ptr) {
    warnings::open_keyboard_settings();
}

unsafe extern "C" fn on_choose(_: Ptr, _: Ptr, sender: Ptr) {
    let Some(item) = Item::from_id(msg!(sender, c"tag") as usize) else {
        return;
    };
    match item {
        Item::Quit => {
            with(App::save_words);
            std::process::exit(0)
        }
        Item::Settings => return ui::open(),
        Item::Login => set_login(login() == Some(false)),
        _ => with(|a| a.toggle(item)),
    }
    refresh();
}

/// Follows the app in front, so that Vilex can stay off in some of them
pub unsafe fn watch_front_app() {
    let observer = new_object(
        c"VilexFrontApp",
        &[(c"changed:", on_front_app as *const c_void, c"v@:@")],
    );
    let workspace = msg!(class(c"NSWorkspace"), c"sharedWorkspace");
    let center = msg!(workspace, c"notificationCenter");
    msg!(
        center,
        c"addObserver:selector:name:object:",
        observer => Ptr,
        sel_registerName(c"changed:".as_ptr()) => Ptr,
        string("NSWorkspaceDidActivateApplicationNotification") => Ptr,
        null_mut() => Ptr,
    );
    on_front_app(null_mut(), null_mut(), null_mut());
}

unsafe extern "C" fn on_front_app(_: Ptr, _: Ptr, _: Ptr) {
    let app = keyboard::front_app();
    focus::moved();
    let in_firefox = app.as_ref().is_some_and(|app| is_firefox(&app.id));
    let mode = with(|a| {
        a.enter_app(app);
        a.mode()
    });
    if in_firefox && mode == Mode::Viet {
        focus::wake_firefox();
    }
    // the menu shows the name of the app
    refresh();
}

/// Vilex.app was double-clicked while running
unsafe extern "C" fn on_reopen(_: Ptr, _: Ptr, _: Ptr, _: i8) -> i8 {
    ui::open();
    1
}

/// The icon shows another state than the one Vilex types in
pub fn is_outdated() -> bool {
    DRAWN.get() != Some(with(|a| a.mode()))
}

/// Redraws the icon, labels and check marks from the current state
pub unsafe fn refresh() {
    const IMAGE_ONLY: usize = 1;
    const IMAGE_LEFT: usize = 2;
    let (mode, english, skipping) = with(|a| (a.mode(), a.english(), a.is_skipping()));
    DRAWN.set(Some(mode));
    let wait = !keyboard::is_ready();
    let warnings = warnings::now();
    let blocked = warnings.blocked_by.map(|app| blocked_text(&app, english));
    let tip = match (wait, mode, english) {
        (true, _, false) => "Vilex: chờ bạn cấp quyền",
        (true, _, true) => "Vilex is waiting for your permission",
        (_, Mode::Viet, false) => "Vilex: đang bật",
        (_, Mode::Viet, true) => "Vilex is on",
        (_, Mode::Off, false) => "Vilex: đang gõ tiếng Anh",
        (_, Mode::Off, true) => "Vilex is typing English",
        (_, Mode::Paused, false) if skipping => "Vilex: đang tắt trong ứng dụng này",
        (_, Mode::Paused, true) if skipping => "Vilex is off in this app",
        (_, Mode::Paused, false) => "Vilex: tạm dừng",
        (_, Mode::Paused, true) => "Vilex is paused",
    };
    let tip = blocked.as_deref().filter(|_| !wait).unwrap_or(tip);
    let title = match (wait, blocked.is_some(), english) {
        (true, _, true) => "allow",
        (true, _, false) => "chờ quyền",
        (_, true, true) => "blocked",
        (_, true, false) => "bị chặn",
        _ => "",
    };
    let position = if title.is_empty() {
        IMAGE_ONLY
    } else {
        IMAGE_LEFT
    };
    let button = BUTTON.get();
    let icon = image(if wait { Mode::Viet } else { mode });
    msg!(icon, c"setAccessibilityDescription:", string(tip) => Ptr);
    msg!(button, c"setImage:", icon => Ptr);
    CFRelease(icon);
    msg!(button, c"setImagePosition:", position => usize);
    msg!(button, c"setTitle:", string(title) => Ptr);
    msg!(button, c"setToolTip:", string(tip) => Ptr);
    let spelling = if english {
        "macOS corrects spelling and may change your words. Click to turn it off"
    } else {
        "macOS đang tự sửa chính tả, có thể đổi chữ vừa gõ. Bấm để tắt"
    };
    let spelling = warnings.spelling.then(|| spelling.to_string());
    let any = blocked.is_some() || spelling.is_some();
    for (tag, notice) in [(BLOCKED_TAG, blocked), (SPELLING_TAG, spelling)] {
        let row = msg!(MENU.get(), c"itemWithTag:", tag => isize);
        msg!(row, c"setHidden:", notice.is_none() as i8 => i8);
        msg!(row, c"setTitle:", string(&notice.unwrap_or_default()) => Ptr);
    }
    let end = msg!(MENU.get(), c"itemWithTag:", NOTICE_END_TAG => isize);
    msg!(end, c"setHidden:", !any as i8 => i8);
    for &item in Item::ALL {
        let checked = if item == Item::Login {
            login() == Some(true)
        } else {
            with(|a| a.checked(item))
        };
        let row = msg!(MENU.get(), c"itemWithTag:", item as isize => isize);
        msg!(row, c"setTitle:", string(&with(|a| a.label(item))) => Ptr);
        msg!(row, c"setState:", checked as isize => isize);
    }
}

/// app: empty if unknown. macOS sometimes names the app in front instead of the one that turned it on, so only say maybe
fn blocked_text(app: &str, english: bool) -> String {
    match (app, english) {
        ("", true) => "Secure input is on, so Vilex gets no keys".into(),
        ("", false) => "Nhập bảo mật đang bật nên Vilex không nhận được phím".into(),
        (_, true) => format!("Secure input is on, maybe because of {app}. Vilex gets no keys"),
        (_, false) => {
            format!("Nhập bảo mật đang bật, có thể do {app}. Vilex không nhận được phím")
        }
    }
}

/// Pixels per side: an 18 point icon, drawn at double size for Retina screens
const SIDE: usize = 36;

unsafe fn image(mode: Mode) -> Ptr {
    let size = Size {
        w: SIDE as f64 / 2.0,
        h: SIDE as f64 / 2.0,
    };
    let bitmap = msg!(
        msg!(class(c"NSBitmapImageRep"), c"alloc"),
        c"initWithBitmapDataPlanes:pixelsWide:pixelsHigh:bitsPerSample:samplesPerPixel:hasAlpha:isPlanar:colorSpaceName:bytesPerRow:bitsPerPixel:",
        null_mut() => Ptr,
        SIDE as isize => isize,
        SIDE as isize => isize,
        8 => isize,
        4 => isize,
        1 => i8,
        0 => i8,
        string("NSDeviceRGBColorSpace") => Ptr,
        SIDE as isize * 4 => isize,
        32 => isize,
    );
    let data = msg!(bitmap, c"bitmapData") as *mut u8;
    if !data.is_null() {
        let pixels = icon_pixels(mode);
        data.copy_from_nonoverlapping(pixels.as_ptr(), pixels.len());
    }
    msg!(bitmap, c"setSize:", size => Size);
    let image = msg!(msg!(class(c"NSImage"), c"alloc"), c"initWithSize:", size => Size);
    msg!(image, c"addRepresentation:", bitmap => Ptr);
    CFRelease(bitmap);
    image
}

/// White letter on red when on, gray background when off or paused, as in the Windows tray.
/// Four bytes per pixel: red, green, blue, alpha. Colors are premultiplied by alpha
fn icon_pixels(mode: Mode) -> Vec<u8> {
    // 4 x 4 samples per pixel, for smooth diagonals and rounded corners
    const SPLIT: usize = 4;
    let at = |pixel: usize, part: usize| {
        pixel as f32 + (part as f32 + 0.5) / SPLIT as f32 - SIDE as f32 / 2.0
    };
    let mut pixels = Vec::with_capacity(SIDE * SIDE * 4);
    for i in 0..SIDE * SIDE {
        let mut sum = [0u32; 4];
        for part in 0..SPLIT * SPLIT {
            let (x, y) = (at(i % SIDE, part % SPLIT), at(i / SIDE, part / SPLIT));
            let color = match icon_at(mode, x, y) {
                Some(true) => [255; 4],
                None => [0; 4],
                _ if mode == Mode::Viet => [0xb8, 0x28, 0x1e, 255],
                _ => [0x70, 0x70, 0x70, 255],
            };
            for (total, value) in sum.iter_mut().zip(color) {
                *total += value;
            }
        }
        pixels.extend(sum.map(|total| (total / (SPLIT * SPLIT) as u32) as u8));
    }
    pixels
}
