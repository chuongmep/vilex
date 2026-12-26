//! The menu bar icon and its menu items.

use super::{ffi::*, keyboard, login, set_login};
use crate::{
    app::{icon_at, with, App, Item, Mode},
    ui,
};
use std::{cell::Cell, ffi::c_void, ptr::null_mut};

thread_local! {
    static BUTTON: Cell<Ptr> = const { Cell::new(null_mut()) };
    static MENU: Cell<Ptr> = const { Cell::new(null_mut()) };
}

/// Creates the icon and the menu. refresh sets the labels and check marks
pub unsafe fn build() {
    const VARIABLE_LENGTH: f64 = -1.0;
    let target = new_object(
        c"VilexMenu",
        &[
            (c"chon:", on_choose as *const c_void, c"v@:@"),
            (
                c"applicationShouldHandleReopen:hasVisibleWindows:",
                on_reopen as *const c_void,
                c"c@:@c",
            ),
        ],
    );
    msg!(application(), c"setDelegate:", target => Ptr);
    let menu = msg!(class(c"NSMenu"), c"new");
    for item in Item::ALL {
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
    with(|a| a.enter_app(app));
    // the menu shows the name of the app
    refresh();
}

/// Vilex.app was double-clicked while running
unsafe extern "C" fn on_reopen(_: Ptr, _: Ptr, _: Ptr, _: i8) -> i8 {
    ui::open();
    1
}

/// Redraws the icon, labels and check marks from the current state
pub unsafe fn refresh() {
    const IMAGE_ONLY: usize = 1;
    const IMAGE_LEFT: usize = 2;
    let (mode, english, skipping) = with(|a| (a.mode(), a.english(), a.is_skipping()));
    let wait = !keyboard::is_ready();
    let tip = match (wait, mode, english) {
        (true, _, false) => "Vilex: chờ quyền Trợ năng",
        (true, _, true) => "Vilex is waiting for Accessibility permission",
        (_, Mode::Viet, false) => "Vilex: đang bật",
        (_, Mode::Viet, true) => "Vilex is on",
        (_, Mode::Off, false) => "Vilex: đang gõ tiếng Anh",
        (_, Mode::Off, true) => "Vilex is typing English",
        (_, Mode::Paused, false) if skipping => "Vilex: đang tắt trong ứng dụng này",
        (_, Mode::Paused, true) if skipping => "Vilex is off in this app",
        (_, Mode::Paused, false) => "Vilex: tạm dừng",
        (_, Mode::Paused, true) => "Vilex is paused",
    };
    let title = match (wait, english) {
        (false, _) => "",
        (true, true) => "allow",
        (true, false) => "chờ quyền",
    };
    let position = if wait { IMAGE_LEFT } else { IMAGE_ONLY };
    let button = BUTTON.get();
    let icon = image(if wait { Mode::Viet } else { mode });
    msg!(icon, c"setAccessibilityDescription:", string(tip) => Ptr);
    msg!(button, c"setImage:", icon => Ptr);
    CFRelease(icon);
    msg!(button, c"setImagePosition:", position => usize);
    msg!(button, c"setTitle:", string(title) => Ptr);
    msg!(button, c"setToolTip:", string(tip) => Ptr);
    for item in Item::ALL {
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
