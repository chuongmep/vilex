//! The input method inside IBus: takes keys, hands text to the app and fixes it there, or shows temporary text in apps
//! where a fix is not safe.

use super::{
    ffi::*,
    target::{Target, Trail, Way},
    x11::{self, window_class},
    IBUS_NAME,
};
use crate::{
    app::{with, App, Held, Item, Key, Mod, Mode, Press, Tap, DOUBLE_MS},
    ui,
};
use std::{
    cell::{Cell, RefCell},
    ffi::{c_char, c_int, c_uint, c_void, CStr, CString},
    ptr::null_mut,
    time::{Duration, Instant},
};
use vilex_core::typer::{is_word, Edit};

/// Input boxes for passwords and PINs, from IBusInputPurpose
const PASSWORD: c_uint = 8;
const PIN: c_uint = 9;
/// IBUS_ENGINE_PREEDIT_COMMIT: on leaving the box the app takes the remaining temporary text itself
const COMMIT_ON_LEAVE: c_uint = 1;
/// IBUS_ATTR_TYPE_UNDERLINE and IBUS_ATTR_UNDERLINE_SINGLE
const UNDERLINE: c_uint = 1;
const SINGLE_LINE: c_uint = 1;
/// PROP_TYPE_NORMAL is a button, PROP_TYPE_TOGGLE is an on or off switch
const BUTTON: c_uint = 0;
const TOGGLE: c_uint = 1;

const SHIFT: c_uint = 1;
/// The key was just released
const RELEASE: c_uint = 1 << 30;
/// The five mouse buttons being held
const MOUSE: c_uint = 0x1f << 8;
/// Ctrl, Alt, Super (written two ways), Hyper, Meta
const SHORTCUT: c_uint = 1 << 2 | 1 << 3 | 1 << 6 | 1 << 26 | 1 << 27 | 1 << 28;
/// Like SHORTCUT without Ctrl and with AltGr: while these are held, Shift and Ctrl are not taps
const NOT_A_TAP: c_uint = SHORTCUT & !(1 << 2) | 1 << 7;
/// Chrome, Electron, Firefox and XIM apps handle a Backspace from Vilex a little later than text from Vilex.
/// So the text waits this long after it
const AFTER_BACKSPACE_MS: c_uint = 40;
/// XIM apps change the order of keys that come together, so there each Backspace waits for the one before
const BETWEEN_BACKSPACES_MS: c_uint = 20;
const AFTER_BACKSPACE_XIM_MS: c_uint = 80;
/// Enough for the rest of a word
const MAX_AFTER: usize = 16;
const JUST_SENT: Duration = Duration::from_millis(200);
const BLINK: Duration = Duration::from_millis(50);
const ALONE_MS: c_uint = 300;
const ANSWER: Duration = Duration::from_millis(1500);
const ECHO: Duration = Duration::from_millis(10);

/// X11 key codes
mod keys {
    use super::c_uint;

    pub const BACKSPACE: c_uint = 0xff08;
    /// its place on the keyboard, as Linux counts
    pub const BACKSPACE_CODE: c_uint = 14;
    pub const LEFT: c_uint = 0xff51;
    pub const RIGHT: c_uint = 0xff53;
    pub const TAB: c_uint = 0xff09;
    pub const ENTER: c_uint = 0xff0d;
    pub const KEYPAD_ENTER: c_uint = 0xff8d;
    pub const ESCAPE: c_uint = 0xff1b;
    pub const SHIFT_LEFT: c_uint = 0xffe1;
    pub const SHIFT_RIGHT: c_uint = 0xffe2;
    pub const CTRL_LEFT: c_uint = 0xffe3;
    pub const CTRL_RIGHT: c_uint = 0xffe4;
    /// from CapsLock through Alt and Super to Hyper
    pub const CAPS_LOCK: c_uint = 0xffe5;
    pub const HYPER_RIGHT: c_uint = 0xffee;
    pub const ALT_GR: c_uint = 0xfe03;
}

const ITEMS: [Item; 10] = [
    Item::Settings,
    Item::Mix,
    Item::Telex,
    Item::Vni,
    Item::English,
    Item::Pause,
    Item::Vim,
    Item::Guess,
    Item::NewStyle,
    Item::CtrlSwitch,
];

/// A change to a word that put_down left in the app
struct Later {
    /// Backspace keys not sent yet
    deletes: usize,
    /// text for after them
    text: Vec<char>,
    /// the number of the timer that goes on with this. Older timers do nothing
    timer: usize,
}

/// A wait for Vim that is long enough for the next key to come
const LONG_WAIT: Duration = Duration::from_millis(10);
/// After such a wait the keys that piled up come all at once. Xlib gives an app two texts that come together in the wrong
/// order, so a word goes to xterm in one piece for this long
const CATCH_UP: Duration = Duration::from_millis(500);

thread_local! {
    static CONNECTION: Cell<Ptr> = const { Cell::new(null_mut()) };
    /// number of engines created, so that each has its own path
    static COUNT: Cell<u32> = const { Cell::new(0) };
    /// the cursor is in a password box
    static SECRET: Cell<bool> = const { Cell::new(false) };
    /// the temporary text being shown
    static SHOWN: RefCell<String> = const { RefCell::new(String::new()) };
    /// an arrow key put the word in the app, although this app gets temporary text. The typer still knows the word
    static PUT_DOWN: Cell<bool> = const { Cell::new(false) };
    /// when a key last had to wait for Vim, so that others piled up behind it
    static WAITED: Cell<Option<Instant>> = const { Cell::new(None) };
    static LATER: RefCell<Later> = const { RefCell::new(Later { deletes: 0, text: Vec::new(), timer: 0 }) };
    /// what IBus tells about the box with the cursor
    static TARGET: RefCell<Target> = const { RefCell::new(Target::new()) };
    /// the engine with the cursor
    static ENGINE: Cell<Ptr> = const { Cell::new(null_mut()) };
    /// the text before the cursor, if the app tells
    static BEFORE: RefCell<Option<String>> = const { RefCell::new(None) };
    /// the text after the cursor, if the app tells
    static AFTER: RefCell<String> = const { RefCell::new(String::new()) };
    /// what Vilex just typed, to recognize it when the app tells
    static TRAIL: RefCell<Trail> = const { RefCell::new(Trail::new()) };
    /// when Vilex sent text after a Backspace
    static SENT: Cell<Option<Instant>> = const { Cell::new(None) };
    /// when Vilex pressed Backspace in an XIM app
    static PRESSED: Cell<Option<Instant>> = const { Cell::new(None) };
    /// when an arrow key or Backspace went to the app after put_down
    static MOVED: Cell<Option<Instant>> = const { Cell::new(None) };
    /// number of letters typed alone so far, so that the timer of an older one does nothing
    static ALONE: Cell<usize> = const { Cell::new(0) };
    /// when such a letter went to the app
    static ANSWERED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Connects to IBus and runs until IBus stops
pub fn serve() {
    unsafe {
        ibus_init();
        let bus = ibus_bus_new();
        if ibus_bus_is_connected(bus) == 0 {
            eprintln!("Không nối được với IBus. Hãy chạy ibus-daemon trước.");
            std::process::exit(1);
        }
        with(|_| ()); // load the model before the first key
        connect(bus, c"disconnected", on_disconnected as *const c_void);
        let connection = ibus_bus_get_connection(bus);
        CONNECTION.set(connection);
        let factory = ibus_factory_new(connection);
        connect(factory, c"create-engine", on_create as *const c_void);
        ibus_bus_request_name(bus, IBUS_NAME.as_ptr(), 0);
        ibus_main();
    }
    with(App::save_words);
}

unsafe extern "C" fn on_disconnected(_: Ptr, _: Ptr) {
    ibus_quit();
}

unsafe extern "C" fn on_create(_: Ptr, name: *const c_char, _: Ptr) -> Ptr {
    let id = COUNT.get() + 1;
    COUNT.set(id);
    let path = CString::new(format!("/org/freedesktop/IBus/Engine/Vilex/{id}")).unwrap();
    let engine = new_engine(name, path.as_ptr());
    if tells_app() {
        connect(engine, c"focus-in-id", on_focus_in_id as *const c_void);
        connect(engine, c"focus-out-id", on_focus_out_id as *const c_void);
    }
    for (signal, callback) in [
        (c"process-key-event", on_key as *const c_void),
        (c"focus-in", on_focus_in as *const c_void),
        (c"enable", on_focus_in as *const c_void),
        (c"focus-out", on_focus_out as *const c_void),
        (c"disable", on_focus_out as *const c_void),
        (c"reset", on_leave as *const c_void),
        (c"set-content-type", on_content_type as *const c_void),
        (c"set-capabilities", on_capabilities as *const c_void),
        (c"set-surrounding-text", on_text as *const c_void),
        (c"property-activate", on_property as *const c_void),
    ] {
        connect(engine, signal, callback);
    }
    engine
}

/// IBus 1.5.27 and later tells which kind of app has the cursor. Without that every app gets temporary text
unsafe fn tells_app() -> bool {
    let class = g_type_class_ref(ibus_engine_get_type());
    !g_object_class_find_property(class, c"has-focus-id".as_ptr()).is_null()
}

unsafe fn new_engine(name: *const c_char, path: *const c_char) -> Ptr {
    let (kind, connection, yes) = (ibus_engine_get_type(), CONNECTION.get(), 1 as c_int);
    let end: *const c_char = null_mut();
    let [name_key, path_key, connection_key] = [
        c"engine-name".as_ptr(),
        c"object-path".as_ptr(),
        c"connection".as_ptr(),
    ];
    if !tells_app() {
        return g_object_new(
            kind,
            name_key,
            name,
            path_key,
            path,
            connection_key,
            connection,
            end,
        );
    }
    let id_key = c"has-focus-id".as_ptr();
    g_object_new(
        kind,
        name_key,
        name,
        path_key,
        path,
        connection_key,
        connection,
        id_key,
        yes,
        end,
    )
}

/// Title of the window with the keys, if it may be a terminal. Wayland tells no program about the windows of others, and
/// asking there would start XWayland
pub fn window_title() -> Option<String> {
    let asks = TARGET.with_borrow(|t| t.may_hold_vim() && (t.is_xim() || !is_wayland()));
    asks.then(x11::window_title).flatten()
}

fn is_wayland() -> bool {
    let is_set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    is_set("WAYLAND_DISPLAY")
        || std::env::var_os("XDG_SESSION_TYPE").is_some_and(|kind| kind == "wayland")
}

/// client: gtk3-im:code, QIBusInputContext, xim and the like
unsafe extern "C" fn on_focus_in_id(engine: Ptr, _: *const c_char, client: *const c_char, _: Ptr) {
    let client = CStr::from_ptr(client).to_string_lossy().into_owned();
    // IBus calls every XIM app xim
    let window = (client == "xim")
        .then(window_class)
        .flatten()
        .unwrap_or_default();
    with(|a| a.expect_double_taps(&window));
    TARGET.with_borrow_mut(|t| t.enter(client, window));
    on_focus_in(engine, null_mut());
    // asks IBus to pass on the text around the cursor from now on
    ibus_engine_get_surrounding_text(engine, &mut null_mut(), &mut 0, &mut 0);
}

unsafe extern "C" fn on_focus_out_id(engine: Ptr, _: *const c_char, data: Ptr) {
    on_focus_out(engine, data);
}

unsafe extern "C" fn on_capabilities(_: Ptr, capabilities: c_uint, _: Ptr) {
    TARGET.with_borrow_mut(|t| t.capabilities = capabilities);
}

/// The app tells the text around its cursor, after a click for example. Each letter from Vilex brings such a message too,
/// sometimes a few letters late, so only text that Vilex did not just make means that the cursor went elsewhere.
/// The next letter replaces selected text, so then there is no word to go on with. Kate selects all without a word to
/// Vilex about Ctrl+A
unsafe extern "C" fn on_text(_: Ptr, text: Ptr, cursor: c_uint, anchor: c_uint, _: Ptr) {
    let is_selected = cursor != anchor;
    let text = CStr::from_ptr(ibus_text_get_text(text)).to_string_lossy();
    let cursor = if is_selected { 0 } else { cursor as usize };
    let before: String = text.chars().take(cursor).collect();
    let after = text.chars().skip(cursor).take(MAX_AFTER);
    AFTER.set(if is_selected {
        String::new()
    } else {
        after.collect()
    });
    if TARGET.with_borrow(Target::way) != Way::Preedit {
        with(|a| {
            let known = a.typer.before_cursor();
            let is_known = |trail: &Trail| trail.leads_to(known, &before);
            if is_selected || known.is_empty() || !TRAIL.with_borrow(is_known) {
                a.forgetting("the cursor moved");
                a.typer.forget();
            }
        });
    }
    BEFORE.set(Some(before));
}

unsafe extern "C" fn on_focus_in(engine: Ptr, _: Ptr) {
    ENGINE.set(engine);
    BEFORE.take();
    AFTER.take();
    if blinks() {
        return;
    }
    SHOWN.take();
    drop_put_down();
    with(|a| {
        a.forgetting("another box");
        a.typer.forget();
        a.sync();
    });
    show_menu(engine);
}

unsafe extern "C" fn on_focus_out(engine: Ptr, _: Ptr) {
    if blinks() {
        return;
    }
    leave(engine);
    with(App::leave_box);
}

/// The address bar of Edge and Chrome loses the cursor for a moment at each arrow key and Backspace. Vilex still knows the word then
fn blinks() -> bool {
    PUT_DOWN.get() && MOVED.get().is_some_and(|at| at.elapsed() < BLINK)
}

/// The app takes the remaining temporary text itself (COMMIT_ON_LEAVE), here we only need to forget it.
/// IBus does not report the mouse, but this signal arrives when the user clicks in the box or elsewhere
unsafe extern "C" fn on_leave(engine: Ptr, _: Ptr) {
    // Firefox sends this signal after every key too. It also tells the text before the cursor, so change_put_down can check
    if blinks() || PUT_DOWN.get() && BEFORE.with_borrow(Option::is_some) {
        with(App::not_a_tap);
        return;
    }
    leave(engine);
}

unsafe extern "C" fn on_content_type(_: Ptr, purpose: c_uint, _: c_uint, _: Ptr) {
    TARGET.with_borrow_mut(|t| t.purpose = purpose);
    SECRET.set(matches!(purpose, PASSWORD | PIN));
}

unsafe fn leave(_: Ptr) {
    SHOWN.take();
    drop_put_down();
    with(|a| {
        a.not_a_tap();
        a.forgetting("the app reset the input method");
        a.typer.forget();
        a.save_words();
    });
}

/// The user clicked an item in the IBus menu
unsafe extern "C" fn on_property(engine: Ptr, name: *const c_char, _: c_uint, _: Ptr) {
    let id = CStr::from_ptr(name)
        .to_str()
        .ok()
        .and_then(|s| s.parse().ok());
    match id.and_then(Item::from_id) {
        None => {}
        Some(Item::Settings) => ui::open(),
        Some(item) => toggle(engine, item),
    }
}

unsafe extern "C" fn on_key(
    engine: Ptr,
    keyval: c_uint,
    code: c_uint,
    state: c_uint,
    _: Ptr,
) -> c_int {
    handle_key(engine, keyval, code, state) as c_int
}

// ---- keyboard

/// true: the key was taken, the app no longer sees it
/// code: the place of the key on the keyboard
unsafe fn handle_key(engine: Ptr, keyval: c_uint, code: c_uint, state: c_uint) -> bool {
    let down = state & RELEASE == 0;
    // Alacritty now and then gives a Backspace of Vilex back to it within 3 ms, quicker than anyone types
    if keyval == keys::BACKSPACE && PRESSED.get().is_some_and(|at| at.elapsed() < ECHO) {
        return false;
    }
    // the settings window just changed something
    if down && with(App::sync) {
        flush(engine);
        show_menu(engine);
    }
    if state & MOUSE != 0 {
        with(App::not_a_tap);
    }
    match keyval {
        keys::SHIFT_LEFT | keys::SHIFT_RIGHT => {
            handle_modifier(engine, Mod::Shift, down, state);
            return false;
        }
        keys::CTRL_LEFT | keys::CTRL_RIGHT => {
            handle_modifier(engine, Mod::Ctrl, down, state);
            return false;
        }
        _ if !down => {
            with(App::release_key);
            return false;
        }
        _ => {}
    }
    if let Some(press) = with(|a| a.press_shortcut(held(state), code)) {
        if press == Press::Toggle {
            toggle(engine, Item::On);
        }
        return true;
    }
    let other_modifier =
        (keys::CAPS_LOCK..=keys::HYPER_RIGHT).contains(&keyval) || keyval == keys::ALT_GR;
    if other_modifier || SECRET.get() || with(|a| a.mode()) != Mode::Viet {
        with(App::not_a_tap);
        return false;
    }
    // the letters go to Vim itself, not to the temporary text area
    let key = meaning(keyval, state);
    if keyval == keys::ESCAPE && state & SHORTCUT == 0 {
        with(App::escape);
    }
    let start = Instant::now();
    let is_command = with(|a| a.is_vim_command(key));
    if start.elapsed() > LONG_WAIT {
        WAITED.set(Some(Instant::now()));
    }
    if is_command {
        with(App::not_a_tap);
        if is_writing() || PUT_DOWN.get() {
            flush(engine);
        }
        return false;
    }
    let way = TARGET.with_borrow(Target::way);
    if way != Way::Preedit {
        // the app just changed from temporary text to this
        if is_writing() {
            flush(engine);
        }
        let taken = handle_key_directly(engine, key, way);
        // Vim: the next key is a command and does not go on with the word on screen
        if keyval == keys::ESCAPE {
            with(App::ends_word);
        }
        return taken;
    }
    if PUT_DOWN.get() {
        if let Some(taken) = change_put_down(engine, key) {
            return taken;
        }
    }
    match key {
        Key::Left | Key::Right
            if is_writing() && TARGET.with_borrow(Target::changes_after_arrows) =>
        {
            put_down(engine, key);
            false
        }
        Key::Other | Key::Left | Key::Right => {
            with(|a| a.press(Key::Other));
            flush(engine);
            false
        }
        Key::Close => {
            close_word(engine);
            false
        }
        Key::Backspace => {
            let writing = is_writing();
            with(|a| a.press(Key::Backspace));
            refresh(engine);
            writing
        }
        Key::Char(c) => {
            let writing = is_writing();
            with(|a| a.press(Key::Char(c)));
            // a space or punctuation with no temporary text: let the key go straight to the app
            if !writing && !is_word(c) {
                ready_and_rest();
                return false;
            }
            if is_closing(c) && AFTER.with_borrow(|after| after.starts_with(c)) {
                step_over(engine, c);
                return false;
            }
            refresh(engine);
            if TARGET.with_borrow(Target::is_xim_terminal) && with(|a| a.typer.text.len() == 1) {
                let count = ALONE.get() + 1;
                ALONE.set(count);
                g_timeout_add(ALONE_MS, on_alone, count as Ptr);
            }
            true
        }
    }
}

fn held(state: c_uint) -> Held {
    Held {
        ctrl: state & 1 << 2 != 0,
        alt: state & 1 << 3 != 0,
        shift: state & SHIFT != 0,
        cmd: state & (1 << 6 | 1 << 26) != 0,
    }
}

unsafe fn handle_modifier(engine: Ptr, modifier: Mod, down: bool, state: c_uint) {
    if state & NOT_A_TAP != 0 {
        with(|a| a.mod_key_in_shortcut(modifier, down));
        return;
    }
    match with(|a| a.mod_key(modifier, down)) {
        Some(Tap::Switch) if !SECRET.get() => {
            let edit = with(App::switch);
            show_switched(engine, edit);
        }
        Some(Tap::Wait) if !SECRET.get() => {
            g_timeout_add(DOUBLE_MS, on_wait_over, null_mut());
        }
        Some(Tap::Toggle) => toggle(engine, Item::On),
        _ => {}
    }
}

/// No second tap came after Tap::Wait
unsafe extern "C" fn on_wait_over(_: Ptr) -> c_int {
    let engine = ENGINE.get();
    if !engine.is_null() {
        let edit = with(App::switch_after_wait);
        show_switched(engine, edit);
    }
    0
}

unsafe fn show_switched(engine: Ptr, edit: Option<Edit>) {
    let Some(edit) = edit else { return };
    match TARGET.with_borrow(Target::way) {
        Way::Preedit if PUT_DOWN.get() => replace(engine, &edit),
        Way::Preedit => refresh(engine),
        way => fix(engine, &edit, way),
    }
}

/// The word is already in the app, and each key changes it there. true: the key was taken
unsafe fn handle_key_directly(engine: Ptr, key: Key, way: Way) -> bool {
    if key == Key::Other {
        with(|a| {
            a.forgetting("arrow, shortcut or other key");
            a.press(key)
        });
        return false;
    }
    if with(|a| a.needs_word(key)) {
        let before = BEFORE.take();
        let after = AFTER.take();
        with(|a| a.take_up(before.as_deref().map(|before| (before, after.as_str()))));
    }
    let in_word = with(|a| a.typer.cur.is_some());
    let after = with(|a| a.typer.before_cursor().last().copied());
    let known = with(|a| a.typer.before_cursor().to_vec());
    TRAIL.with_borrow_mut(|trail| trail.leave(&known));
    let edit = with(|a| a.press(key));
    // Letters that Vilex leaves alone also go through it, because a key handed back can reach the app after the next fix
    let edit = edit.or_else(|| match key {
        Key::Char(c) if in_word || is_word(c) || c == ' ' && after.is_some() => Some(Edit {
            delete: 0,
            insert: c.into(),
        }),
        Key::Backspace if in_word || after == Some(' ') => Some(Edit {
            delete: 1,
            insert: String::new(),
        }),
        _ => None,
    });
    let Some(edit) = edit else {
        // The key changes the text. TeXstudio does not tell the new text, and the old one would come back as a word
        BEFORE.take();
        return false;
    };
    // Kate tells the text after each Backspace, before the new letters are there
    for left in (known.len().saturating_sub(edit.delete)..known.len()).rev() {
        TRAIL.with_borrow_mut(|trail| trail.leave(&known[..left]));
    }
    // Kate puts the second bracket there itself, and only steps over it when the key arrives as a key
    let mut edit = edit;
    let own_key = way == Way::Backspace && without_key(&mut edit, key);
    fix(engine, &edit, way);
    // the corrected text goes first, then Enter or Tab as usual
    key != Key::Close && !own_key
}

unsafe fn meaning(keyval: c_uint, state: c_uint) -> Key {
    if state & SHORTCUT != 0 {
        return Key::Other;
    }
    match keyval {
        // with Shift they select
        keys::LEFT if state & SHIFT == 0 => Key::Left,
        keys::RIGHT if state & SHIFT == 0 => Key::Right,
        keys::BACKSPACE => Key::Backspace,
        keys::ENTER | keys::KEYPAD_ENTER | keys::TAB => Key::Close,
        _ => char::from_u32(ibus_keyval_to_unicode(keyval))
            .filter(|c| !c.is_control())
            .map_or(Key::Other, Key::Char),
    }
}

/// Enter, Tab: finish the current word, then let the key go on to the app
unsafe fn close_word(engine: Ptr) {
    let mut word: Vec<char> = SHOWN.with_borrow(|s| s.chars().collect());
    if let Some(edit) = with(|a| a.press(Key::Close)) {
        edit.apply(&mut word);
    }
    hand_over(engine, &word.iter().collect::<String>());
}

unsafe fn toggle(engine: Ptr, item: Item) {
    flush(engine);
    with(|a| a.toggle(item));
    show_menu(engine);
}

// ---- text on screen

/// The current word is still in the temporary text area
fn is_writing() -> bool {
    SHOWN.with_borrow(|s| !s.is_empty())
}

/// What goes to the app now, and what stays in the temporary text area
fn ready_and_rest() -> (String, String) {
    let waited = WAITED.get().is_some_and(|at| at.elapsed() < CATCH_UP);
    let early = !waited && TARGET.with_borrow(Target::takes_letters_early);
    with(|a| {
        if early {
            a.typer.hand_over()
        } else {
            a.typer.split()
        }
    })
}

/// Hands the certain part to the app, the rest stays in the temporary text area
unsafe fn refresh(engine: Ptr) {
    let (ready, rest) = ready_and_rest();
    commit(engine, &ready);
    show(engine, rest);
}

/// Takes the pressed punctuation key off the end of the edit. true: it was there, and the app gets the key itself.
/// Not for a space, because a key handed back can reach the app after the next fix
fn without_key(edit: &mut Edit, key: Key) -> bool {
    let Key::Char(c) = key else { return false };
    let is_last = c != ' ' && !is_word(c) && edit.insert.ends_with(c);
    if is_last {
        edit.insert.pop();
    }
    is_last
}

/// Deletes, then types, in the text of the app
unsafe fn fix(engine: Ptr, edit: &Edit, way: Way) {
    // what the app told is old now
    BEFORE.take();
    let count = edit.delete;
    match way {
        _ if count == 0 => commit(engine, &edit.insert),
        Way::Surrounding => {
            ibus_engine_delete_surrounding_text(engine, -(count as c_int), count as c_uint);
            commit(engine, &edit.insert);
        }
        Way::DeleteChar => {
            let deletes = "\u{7f}".repeat(count);
            commit(engine, &(deletes + &edit.insert));
        }
        Way::Backspace | Way::Preedit => {
            press_backspace(engine, count);
            commit(engine, &edit.insert);
        }
    }
}

unsafe fn press_backspace(engine: Ptr, count: usize) {
    for state in [0, RELEASE].repeat(count) {
        let (key, code) = (keys::BACKSPACE, keys::BACKSPACE_CODE);
        ibus_engine_forward_key_event(engine, key, code, state);
    }
}

/// Hands all temporary text to the app because of an arrow key, but remembers it: va, left, right, f gives và
unsafe fn put_down(engine: Ptr, arrow: Key) {
    let word = SHOWN.with_borrow(String::clone);
    hand_over(engine, &word);
    with(|a| a.press(arrow));
    MOVED.set(Some(Instant::now()));
    PUT_DOWN.set(with(|a| !a.typer.text.is_empty()));
}

/// Text waits for the app to handle Backspace
fn is_waiting() -> bool {
    LATER.with_borrow(|later| later.deletes > 0 || !later.text.is_empty())
}

/// The cursor is at the end of the word that put_down left in the app. Only some apps tell the text before the cursor
fn is_still_there() -> bool {
    with(|a| {
        let known = |told: &String| TRAIL.with_borrow(|trail| trail.leads_to(&a.typer.text, told));
        let must_tell = TARGET.with_borrow(Target::deletes_after_arrows);
        let is_known = |told: &Option<String>| told.as_ref().map_or(!must_tell, known);
        a.typer.is_at_end() && (is_waiting() || BEFORE.with_borrow(is_known))
    })
}

/// A key after put_down. true: the key was taken. None: the word is done, handle the key as usual
unsafe fn change_put_down(engine: Ptr, key: Key) -> Option<bool> {
    // the letter was an answer to a program, and this key starts something new
    if ANSWERED.take().is_some_and(|at| at.elapsed() > ANSWER) {
        flush(engine);
        return None;
    }
    let goes_on = match key {
        Key::Left | Key::Right => true,
        Key::Backspace => is_still_there(),
        // a space waits as well, or it would bring the text before the app has handled Backspace
        Key::Char(c) => (is_word(c) || is_waiting()) && is_still_there(),
        _ => false,
    };
    if !goes_on {
        flush(engine);
        return sends_as_text(key).then_some(true);
    }
    if matches!(key, Key::Left | Key::Right) {
        MOVED.set(Some(Instant::now()));
        if TARGET.with_borrow(Target::deletes_after_arrows) {
            // the terminal of VS Code tells about a hidden box where the cursor stays. So the app has to tell again
            BEFORE.take();
        }
    }
    let edit = with(|a| a.press(key));
    if with(|a| a.typer.text.is_empty()) {
        // past the text Vilex knows, or all of it deleted
        flush(engine);
        return Some(false);
    }
    match (edit, key) {
        (Some(edit), _) => replace(engine, &edit),
        (None, Key::Char(c)) if is_waiting() => LATER.with_borrow_mut(|later| later.text.push(c)),
        _ => {
            bring_later(engine);
            return Some(sends_as_text(key));
        }
    }
    Some(true)
}

/// The first letter after Enter, and no key since: the program may be waiting for just this one, as in read -n1.
/// The word can still change like after an arrow key
unsafe extern "C" fn on_alone(count: Ptr) -> c_int {
    let same = ALONE.get() == count as usize && with(|a| a.typer.text.len() == 1);
    if same && is_writing() && TARGET.with_borrow(Target::is_xim_terminal) {
        let letter = SHOWN.with_borrow(String::clone);
        hand_over(ENGINE.get(), &letter);
        PUT_DOWN.set(true);
        ANSWERED.set(Some(Instant::now()));
    }
    0
}

fn is_closing(c: char) -> bool {
    matches!(c, ')' | ']' | '}' | '"' | '\'' | '`')
}

/// The app put the closing bracket there itself, and steps over it only when it gets the key. So the word goes first
unsafe fn step_over(engine: Ptr, bracket: char) {
    let (ready, rest) = with(|a| a.typer.split());
    let word = ready + &rest;
    hand_over(engine, word.strip_suffix(bracket).unwrap_or(&word));
    with(|a| a.typer.forget());
}

/// A key handed back to an XIM app can overtake the text sent just before, so for a moment letters and spaces go as text
unsafe fn sends_as_text(key: Key) -> bool {
    let just_sent = SENT.get().is_some_and(|at| at.elapsed() < JUST_SENT);
    let Key::Char(c) = key else { return false };
    let yes = just_sent && TARGET.with_borrow(Target::is_xim);
    if yes {
        // a little later, because xterm can swap two texts that come at the same moment
        LATER.with_borrow_mut(|later| later.text.push(c));
        go_on_in(BETWEEN_BACKSPACES_MS);
    }
    yes
}

/// Deletes with Backspace, and types once the app has done that
unsafe fn replace(engine: Ptr, edit: &Edit) {
    if TARGET.with_borrow(Target::deletes_after_arrows) {
        return fix(engine, edit, Way::Surrounding);
    }
    let one_by_one = TARGET.with_borrow(Target::is_xim);
    let was_waiting = is_waiting();
    LATER.with_borrow_mut(|later| {
        later.deletes += edit.delete.saturating_sub(later.text.len());
        edit.apply(&mut later.text);
    });
    if one_by_one && !was_waiting {
        next_step();
    } else if one_by_one {
        go_on_in(BETWEEN_BACKSPACES_MS);
    } else {
        press_backspace(
            engine,
            LATER.with_borrow_mut(|l| std::mem::take(&mut l.deletes)),
        );
        MOVED.set(Some(Instant::now()));
        go_on_in(AFTER_BACKSPACE_MS);
    }
}

unsafe fn go_on_in(ms: c_uint) {
    let timer = LATER.with_borrow_mut(|later| {
        later.timer += 1;
        later.timer
    });
    g_timeout_add(ms, on_later, timer as Ptr);
}

unsafe extern "C" fn on_later(timer: Ptr) -> c_int {
    if LATER.with_borrow(|later| later.timer == timer as usize) {
        next_step();
    }
    0
}

/// Sends one Backspace, or the text if there is none left
unsafe fn next_step() {
    let engine = ENGINE.get();
    let left = LATER.with_borrow(|later| later.deletes);
    if left == 0 {
        return bring_later(engine);
    }
    press_backspace(engine, 1);
    PRESSED.set(Some(Instant::now()));
    if TARGET.with_borrow(Target::keeps_latest_key) {
        g_timeout_add(BETWEEN_BACKSPACES_MS / 2, on_nudge, null_mut());
    }
    LATER.with_borrow_mut(|later| later.deletes -= 1);
    go_on_in(if left > 1 {
        BETWEEN_BACKSPACES_MS
    } else {
        AFTER_BACKSPACE_XIM_MS
    });
}

/// Alacritty leaves the latest key in its queue until another one comes, and then the text would overtake a Backspace
unsafe extern "C" fn on_nudge(_: Ptr) -> c_int {
    // letting go of a key once more changes nothing
    let (key, code) = (keys::BACKSPACE, keys::BACKSPACE_CODE);
    ibus_engine_forward_key_event(ENGINE.get(), key, code, RELEASE);
    0
}

/// Sends what still waits, at once
unsafe fn bring_later(engine: Ptr) {
    let (deletes, text) = take_later();
    press_backspace(engine, deletes);
    commit(engine, &text);
    if !text.is_empty() {
        SENT.set(Some(Instant::now()));
    }
}

fn take_later() -> (usize, String) {
    LATER.with_borrow_mut(|later| {
        later.timer += 1;
        (
            std::mem::take(&mut later.deletes),
            later.text.drain(..).collect(),
        )
    })
}

/// The cursor left the box, and what still waits has nowhere to go
fn drop_put_down() {
    PUT_DOWN.set(false);
    take_later();
}

/// Hands all temporary text to the app, then forgets it
unsafe fn flush(engine: Ptr) {
    bring_later(engine);
    PUT_DOWN.set(false);
    let word = SHOWN.with_borrow(String::clone);
    hand_over(engine, &word);
    with(|a| a.typer.forget());
}

/// Puts the whole word in the app and empties the temporary text area. In this order: on Wayland, an Enter pressed now
/// sometimes got to foot before the word when the area was emptied first
unsafe fn hand_over(engine: Ptr, word: &str) {
    commit(engine, word);
    show(engine, String::new());
}

unsafe fn show(engine: Ptr, word: String) {
    let old = SHOWN.replace(word.clone());
    if word.is_empty() && old.is_empty() {
        return;
    }
    let (label, len) = (text(&word), word.chars().count() as u32);
    ibus_text_append_attribute(label, UNDERLINE, SINGLE_LINE, 0, len as c_int);
    let visible = !word.is_empty() as c_int;
    ibus_engine_update_preedit_text_with_mode(engine, label, len, visible, COMMIT_ON_LEAVE);
}

unsafe fn commit(engine: Ptr, word: &str) {
    if !word.is_empty() {
        ibus_engine_commit_text(engine, text(word));
    }
}

unsafe fn text(s: &str) -> Ptr {
    ibus_text_new_from_string(CString::new(s).unwrap_or_default().as_ptr())
}

/// The Vilex menu inside the system keyboard icon
unsafe fn show_menu(engine: Ptr) {
    let list = ibus_prop_list_new();
    for item in ITEMS {
        let key = CString::new((item as usize).to_string()).unwrap();
        let kind = if item == Item::Settings {
            BUTTON
        } else {
            TOGGLE
        };
        let (sensitive, visible) = (1, 1);
        ibus_prop_list_append(
            list,
            ibus_property_new(
                key.as_ptr(),
                kind,
                text(&with(|a| a.label(item))),
                c"".as_ptr(),
                text(""),
                sensitive,
                visible,
                with(|a| a.checked(item)) as c_uint,
                null_mut(),
            ),
        );
    }
    ibus_engine_register_properties(engine, list);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Presses these keys with the held modifiers, then releases the last one. Shift and Ctrl do not reach the engine
    fn tap(presses: &[(c_uint, c_uint)], last: Mod) -> Option<Tap> {
        for &(keyval, state) in presses {
            assert!(!unsafe { handle_key(null_mut(), keyval, 0, state) });
        }
        let tap = with(|a| a.mod_key(last, false));
        with(|a| (a.mod_key(Mod::Shift, false), a.mod_key(Mod::Ctrl, false)));
        tap
    }

    #[test]
    fn the_app_gets_a_bracket_as_a_key() {
        let after = |insert: &str, key| {
            let insert = insert.into();
            let mut edit = Edit { delete: 2, insert };
            (without_key(&mut edit, key), edit.insert)
        };
        assert_eq!(after("ơi)", Key::Char(')')), (true, "ơi".into()));
        assert_eq!(after("ơi ", Key::Char(' ')), (false, "ơi ".into()));
        assert_eq!(after("ơi", Key::Char('w')), (false, "ơi".into()));
        assert_eq!(after("ơi", Key::Close), (false, "ơi".into()));
    }

    #[test]
    fn no_tap_while_alt_or_super_is_held() {
        const CTRL: c_uint = 1 << 2;
        const ALT: c_uint = 1 << 3;
        const SUPER: c_uint = 1 << 6;
        const ALT_GR: c_uint = 1 << 7;
        const NUM_LOCK: c_uint = 1 << 4;
        const ALT_LEFT: c_uint = 0xffe9;
        let (shift, ctrl) = (keys::SHIFT_LEFT, keys::CTRL_LEFT);

        assert_eq!(tap(&[(shift, NUM_LOCK)], Mod::Shift), Some(Tap::Switch));
        assert_eq!(
            tap(&[(ctrl, 0), (shift, CTRL)], Mod::Shift),
            Some(Tap::Toggle)
        );
        for held in [ALT, SUPER, ALT_GR] {
            assert_eq!(tap(&[(shift, held)], Mod::Shift), None);
            assert_eq!(tap(&[(ctrl, held), (shift, held | CTRL)], Mod::Ctrl), None);
        }
        // Alt pressed after Shift
        assert_eq!(tap(&[(shift, 0), (ALT_LEFT, 1)], Mod::Shift), None);
    }

    /// Holds Ctrl+Shift, the mouse does something, then Shift is released
    fn ctrl_shift(mouse: impl FnOnce()) -> Option<Tap> {
        unsafe {
            handle_key(null_mut(), keys::CTRL_LEFT, 0, 0);
            handle_key(null_mut(), keys::SHIFT_LEFT, 0, 1 << 2);
        }
        mouse();
        let tap = with(|a| a.mod_key(Mod::Shift, false));
        with(|a| a.mod_key(Mod::Ctrl, false));
        tap
    }

    #[test]
    fn mouse_click_is_not_a_toggle() {
        const LEFT_BUTTON: c_uint = 1 << 8;
        const ALT_LEFT: c_uint = 0xffe9;
        assert_eq!(ctrl_shift(|| ()), Some(Tap::Toggle));
        // a click in the input box makes the app send reset
        let click = || unsafe { on_leave(null_mut(), null_mut()) };
        assert_eq!(ctrl_shift(click), None);
        // a mouse button was still held when a key was released
        let drag = || unsafe {
            handle_key(null_mut(), ALT_LEFT, 0, RELEASE | LEFT_BUTTON);
        };
        assert_eq!(ctrl_shift(drag), None);
    }
}
