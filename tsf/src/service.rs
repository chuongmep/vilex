use std::cell::{Cell, RefCell};
use std::io::Write;
use std::mem::ManuallyDrop;
use std::time::{Instant, SystemTime};
use vilex_core::{
    engine::Engine,
    model::Model,
    typer::{is_word, Typer},
};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::TextServices::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::*;

static MODEL: &[u8] = include_bytes!("../../model/ship.bin");
/// Same amounts as in the desktop app
const MAX_BEFORE: i32 = 64;
const MAX_AFTER: i32 = 16;
const TS_SS_TRANSITORY: u32 = 4;
/// Milliseconds without a key. By then the app shows all that was typed
const REST: u32 = 100;
/// Milliseconds after a shortcut, such as Ctrl+A, in which the app may not have done it yet
const SETTLE: u128 = 100;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Key {
    Char(char),
    Backspace,
    /// Enter, Tab: they end the word, then go on to the app
    Close,
    /// Arrows and shortcuts: the cursor may go anywhere
    Other,
    /// Shift and the like change nothing
    Modifier,
}

struct Mind {
    engine: Engine,
    typer: Typer,
    /// what the app shows as unfinished
    shown: Vec<char>,
    fresh: Option<SystemTime>,
    /// The text around the word being typed, as far as the keys tell. None: something else may have changed it
    line: Option<(Vec<char>, Vec<char>)>,
}

impl Mind {
    /// What follows the cursor. VS Code gives the right text before the cursor, but what comes after it is often old
    fn after(&self, before: &[char], given: Vec<char>) -> Vec<char> {
        let Some((start, end)) = &self.line else {
            return given;
        };
        let line = [start, &self.shown, end].map(|t| &t[..]).concat();
        match line.strip_prefix(before) {
            Some(_) if before.is_empty() && (given.is_empty() || !line.starts_with(&given)) => {
                vec![]
            }
            Some(rest) => rest.to_vec(),
            None => given,
        }
    }
}

#[implement(
    ITfTextInputProcessorEx,
    ITfTextInputProcessor,
    ITfKeyEventSink,
    ITfCompositionSink,
    Agile = false
)]
#[derive(Default)]
pub struct Service {
    threads: RefCell<Option<ITfThreadMgr>>,
    client: Cell<u32>,
    mind: RefCell<Option<Mind>>,
    composition: RefCell<Option<ITfComposition>>,
    /// where the composition is
    place: RefCell<Option<ITfContext>>,
    mouse: Cell<HHOOK>,
    /// the composition ended after the last key, but the next one may go on with the word
    going: Cell<bool>,
    timer: Cell<usize>,
    /// when the last shortcut was pressed
    shortcut: Cell<Option<Instant>>,
    /// The cursor may stand in front of text: it was moved, not left behind by typing
    moved: Cell<bool>,
    /// Text goes to the app only when a composition ends, and cannot be read. Terminals and old edit boxes
    one_way: Cell<bool>,
    /// The certain part went to the app, the open part is still to be shown
    pending: Cell<bool>,
}

// SAFETY: registered as an apartment service, so Windows calls and releases it only on the thread that made it
unsafe impl Send for Service {}
unsafe impl Sync for Service {}
// SAFETY: always a synchronous session, which runs on the thread that asks for it
unsafe impl Send for Session {}
unsafe impl Sync for Session {}

thread_local! {
    static SERVICE: RefCell<Option<ComObject<Service>>> = const { RefCell::new(None) };
}

/// Some apps leave the cursor where it is when a click comes in the middle of a composition, so end it first
unsafe extern "system" fn on_mouse(code: i32, message: WPARAM, about: LPARAM) -> LRESULT {
    const PRESSES: [u32; 6] = [
        WM_LBUTTONDOWN,
        WM_RBUTTONDOWN,
        WM_MBUTTONDOWN,
        WM_NCLBUTTONDOWN,
        WM_NCRBUTTONDOWN,
        WM_NCMBUTTONDOWN,
    ];
    if code == HC_ACTION as i32 && PRESSES.contains(&(message.0 as u32)) {
        let service = SERVICE.with_borrow(|s| s.clone());
        if let Some(service) = &service {
            service.moved.set(true);
        }
        note(format_args!(
            "mouse, composing {:?}",
            service.as_ref().map(|s| s.is_composing())
        ));
        if let Some(service) = service {
            let place = service.place.borrow().clone();
            service.finish_before(place.as_ref(), Key::Other);
        }
    }
    CallNextHookEx(None, code, message, about)
}

unsafe extern "system" fn on_rest(_: HWND, _: u32, timer: usize, _: u32) {
    let _ = KillTimer(None, timer);
    if let Some(service) = SERVICE.with_borrow(|s| s.clone()) {
        if service.timer.get() == timer {
            service.timer.set(0);
            service.rest();
        }
    }
}

type Work = Box<dyn FnOnce(u32) -> Result<()>>;

#[implement(ITfEditSession, Agile = false)]
struct Session(Cell<Option<Work>>);

impl ITfEditSession_Impl for Session_Impl {
    fn DoEditSession(&self, cookie: u32) -> Result<()> {
        self.0.take().map_or(Ok(()), |work| work(cookie))
    }
}

/// Only writes when the file is there already
fn note(what: std::fmt::Arguments) {
    let path = std::env::temp_dir().join("vilex-tsf.log");
    if let Ok(mut file) = std::fs::OpenOptions::new().append(true).open(path) {
        let _ = writeln!(file, "{} {what}", std::process::id());
    }
}

fn is_down(key: VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(key.0.into()) < 0 }
}

fn meaning(key: WPARAM, scan: LPARAM) -> Key {
    let key = VIRTUAL_KEY(key.0 as u16);
    match key {
        VK_SHIFT | VK_LSHIFT | VK_RSHIFT | VK_CAPITAL | VK_CONTROL | VK_LCONTROL | VK_RCONTROL
        | VK_MENU | VK_LMENU | VK_RMENU | VK_LWIN | VK_RWIN | VK_NUMLOCK => return Key::Modifier,
        VK_BACK if !is_down(VK_CONTROL) => return Key::Backspace,
        VK_RETURN | VK_TAB => return Key::Close,
        _ => {}
    }
    if is_down(VK_CONTROL) || is_down(VK_MENU) || is_down(VK_LWIN) || is_down(VK_RWIN) {
        return Key::Other;
    }
    let mut state = [0; 256];
    let mut out = [0; 4];
    // leaves dead keys alone
    const KEEP_STATE: u32 = 4;
    let count = unsafe {
        let _ = GetKeyboardState(&mut state);
        let scan = (scan.0 >> 16 & 0xff) as u32;
        ToUnicode(key.0.into(), scan, Some(&state), &mut out, KEEP_STATE)
    };
    match (count, char::from_u32(out[0].into())) {
        (1, Some(c)) if !c.is_control() => Key::Char(c),
        _ => Key::Other,
    }
}

fn units(text: &[char]) -> i32 {
    text.iter().map(|c| c.len_utf16() as i32).sum()
}

unsafe fn read(range: &ITfRange, cookie: u32) -> Vec<char> {
    let mut buffer = [0; 128];
    let mut len = 0;
    if range.GetText(cookie, 0, &mut buffer, &mut len).is_err() {
        return vec![];
    }
    String::from_utf16_lossy(&buffer[..len as usize])
        .chars()
        .collect()
}

unsafe fn selection(context: &ITfContext, cookie: u32) -> Result<ITfRange> {
    let mut found = [TF_SELECTION::default()];
    let mut count = 0;
    context.GetSelection(cookie, TF_DEFAULT_SELECTION, &mut found, &mut count)?;
    let [found] = found;
    ManuallyDrop::into_inner(found.range).ok_or_else(|| E_FAIL.into())
}

unsafe fn put_cursor_behind(context: &ITfContext, cookie: u32, range: &ITfRange) -> Result<()> {
    let end = range.Clone()?;
    end.Collapse(cookie, TF_ANCHOR_END)?;
    let mut place = TF_SELECTION {
        range: ManuallyDrop::new(Some(end)),
        style: TF_SELECTIONSTYLE {
            ase: TF_AE_NONE,
            fInterimChar: false.into(),
        },
    };
    let result = context.SetSelection(cookie, std::slice::from_ref(&place));
    ManuallyDrop::drop(&mut place.range);
    result
}

/// Chromium calls its boxes transitory as well, but it gives their text and takes changes like any other
unsafe fn class_name(context: &ITfContext) -> Result<String> {
    let mut name = [0; 64];
    let len = GetClassNameW(context.GetActiveView()?.GetWnd()?, &mut name);
    Ok(String::from_utf16_lossy(&name[..len as usize]))
}

/// VS Code and what is made from it ignore a click as long as a word is open
fn ignores_clicks() -> bool {
    const APPS: [&str; 5] = ["code", "code - insiders", "vscodium", "cursor", "windsurf"];
    let path = std::env::current_exe().unwrap_or_default();
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    APPS.contains(&&*name.to_lowercase())
}

impl Service_Impl {
    fn is_composing(&self) -> bool {
        self.composition.borrow().is_some() || self.going.get()
    }

    /// Ends the composition while nobody types. VS Code ignores a click as long as there is one
    unsafe fn rest(&self) {
        let Some(place) = self.place.borrow().clone() else {
            return;
        };
        let _ = self.change(&place, |s, _, cookie| {
            if let Some(composition) = s.composition.take() {
                composition.EndComposition(cookie)?;
                s.going.set(true);
            }
            Ok(())
        });
    }

    unsafe fn wait_for_rest(&self) {
        let _ = KillTimer(None, self.timer.take());
        if self.composition.borrow().is_some() && ignores_clicks() {
            self.timer.set(SetTimer(None, 0, REST, Some(on_rest)));
        }
    }

    /// Goes on with the word of the last key. Says whether it still stands before the cursor
    unsafe fn go_on(&self, context: &ITfContext, cookie: u32) -> Result<bool> {
        if !self.going.take() {
            return Ok(false);
        }
        let shown = self.with(|m| m.shown.clone());
        let place = selection(context, cookie)?;
        let mut moved = 0;
        if !place.IsEmpty(cookie)?.as_bool() {
            return Ok(false);
        }
        place.ShiftStart(cookie, -units(&shown), &mut moved, std::ptr::null())?;
        let there = read(&place, cookie);
        if there != shown {
            note(format_args!("{shown:?} is not there but {there:?}"));
            return Ok(false);
        }
        self.start(context, cookie, &place)?;
        Ok(true)
    }

    unsafe fn start(&self, context: &ITfContext, cookie: u32, place: &ITfRange) -> Result<()> {
        let sink: ITfCompositionSink = self.to_interface();
        let start: ITfContextComposition = context.cast()?;
        let composition = start.StartComposition(cookie, place, &sink)?;
        self.composition.replace(Some(composition));
        self.place.replace(Some(context.clone()));
        Ok(())
    }

    fn with<R>(&self, f: impl FnOnce(&mut Mind) -> R) -> R {
        let mut mind = self.mind.borrow_mut();
        f(mind.get_or_insert_with(|| Mind {
            engine: Engine::new(Model::load_static(MODEL).expect("the model is part of this file")),
            typer: Typer::tail(),
            shown: vec![],
            fresh: None,
            line: None,
        }))
    }

    /// A test starts anew by writing this file
    fn start_anew_if_asked(&self) {
        let path = std::env::temp_dir().join("vilex-tsf.new");
        let asked = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        self.with(|m| {
            if m.fresh != asked {
                m.fresh = asked;
                m.engine.reset();
                m.typer = Typer::tail();
                m.line = None;
            }
        });
    }

    /// Runs work while the app lets the text be changed
    unsafe fn change(
        &self,
        context: &ITfContext,
        work: impl FnOnce(&Service_Impl, &ITfContext, u32) -> Result<()> + 'static,
    ) -> Result<()> {
        let (service, inside) = (self.to_object(), context.clone());
        let work: Work = Box::new(move |cookie| work(&service, &inside, cookie));
        let session: ITfEditSession = Session(Cell::new(Some(work))).into();
        let flags = TF_ES_SYNC | TF_ES_READWRITE;
        let result = context
            .RequestEditSession(self.client.get(), &session, flags)?
            .ok();
        if let Err(e) = &result {
            note(format_args!("the change failed: {e}"));
        }
        result
    }

    /// Takes the word at the cursor back into the composition, so that a click is enough to correct it
    unsafe fn open(&self, context: &ITfContext, cookie: u32) -> Result<()> {
        self.start_anew_if_asked();
        let place = selection(context, cookie)?;
        let mut moved = 0;
        let (mut before, mut after) = (vec![], vec![]);
        let settled = (self.shortcut.get()).is_none_or(|t| t.elapsed().as_millis() > SETTLE);
        let one_way = context.GetStatus()?.dwStaticFlags & TS_SS_TRANSITORY != 0
            && !class_name(context)?.starts_with("Chrome_");
        self.one_way.set(one_way);
        if !one_way && settled && place.IsEmpty(cookie)?.as_bool() {
            let near = place.Clone()?;
            near.ShiftStart(cookie, -MAX_BEFORE, &mut moved, std::ptr::null())?;
            before = read(&near, cookie);
            let near = place.Clone()?;
            near.ShiftEnd(cookie, MAX_AFTER, &mut moved, std::ptr::null())?;
            after = read(&near, cookie);
        }
        let mut from = (0, 0);
        if let Ok(place) = place.cast::<ITfRangeACP>() {
            place.GetExtent(&mut from.0, &mut from.1)?;
        }
        note(format_args!(
            "around the cursor at {from:?} one way {one_way} moved {} {before:?} {after:?}",
            self.moved.get()
        ));
        let word = self.with(|m| {
            // the text may start inside a word, which is no word to go on with
            if units(&before) >= MAX_BEFORE {
                let whole = before.iter().position(|c| !is_word(*c));
                before.drain(..whole.unwrap_or(0));
            }
            let cursor = before.len();
            let after = if self.moved.get() {
                m.after(&before, after)
            } else {
                vec![]
            };
            let all = after.clone();
            before.extend(after.into_iter().take_while(|c| is_word(*c)));
            m.typer.forget();
            m.typer.set(before, cursor);
            m.typer.start_at_word();
            m.shown = m.typer.still_open().chars().collect();
            let start = m.typer.before_cursor();
            let start = start[..start.len() - m.shown.len()].to_vec();
            m.line = Some((start, all));
            units(&m.shown)
        });
        if word > 0 {
            place.ShiftStart(cookie, -word, &mut moved, std::ptr::null())?;
        }
        self.start(context, cookie, &place)
    }

    /// Puts text in the place of the composition. The first letters of it are certain and leave the composition
    unsafe fn show(
        &self,
        context: &ITfContext,
        cookie: u32,
        certain: &[char],
        open: &[char],
    ) -> Result<()> {
        let Some(composition) = self.composition.borrow().clone() else {
            return Err(E_FAIL.into());
        };
        let range = composition.GetRange()?;
        if self.one_way.get() && !certain.is_empty() && !open.is_empty() {
            // an old box takes only what stands in it when the edit session is over, so the rest needs a session of its own
            self.pending.set(true);
            return self.show(context, cookie, certain, &[]);
        }
        let text: String = certain.iter().chain(open).collect();
        let text: Vec<u16> = text.encode_utf16().collect();
        range.SetText(cookie, 0, &text)?;
        put_cursor_behind(context, cookie, &range)?;
        if !certain.is_empty() && !open.is_empty() {
            let mut moved = 0;
            range.ShiftStart(cookie, units(certain), &mut moved, std::ptr::null())?;
            composition.ShiftStart(cookie, &range)?;
        }
        if open.is_empty() {
            self.composition.replace(None);
            composition.EndComposition(cookie)?;
        }
        Ok(())
    }

    unsafe fn press(&self, context: &ITfContext, cookie: u32, key: Key) -> Result<()> {
        if self.composition.borrow().is_none() && !self.go_on(context, cookie)? {
            self.open(context, cookie)?;
        }
        let (certain, open) = self.with(|m| {
            match key {
                Key::Char(c) => drop(m.typer.edit_key(&mut m.engine, c)),
                _ => drop(m.typer.edit_backspace()),
            }
            let (certain, open) = if m.typer.is_at_end() {
                m.typer.split()
            } else {
                (String::new(), m.typer.still_open())
            };
            m.shown = open.chars().collect();
            if let Some((start, _)) = &mut m.line {
                start.extend(certain.chars());
            }
            (certain.chars().collect::<Vec<_>>(), m.shown.clone())
        });
        note(format_args!("{key:?} {certain:?} {open:?}"));
        self.show(context, cookie, &certain, &open)?;
        self.wait_for_rest();
        Ok(())
    }

    /// Hands the unfinished word to the app
    unsafe fn finish(&self, context: &ITfContext, cookie: u32, key: Key) -> Result<()> {
        if self.going.get() && (key == Key::Other || !self.go_on(context, cookie)?) {
            self.going.set(false);
            self.with(|m| {
                m.typer.forget();
                let shown = std::mem::take(&mut m.shown);
                if let Some((start, _)) = &mut m.line {
                    start.extend(shown);
                }
            });
            return Ok(());
        }
        let (old, word) = self.with(|m| {
            let old = std::mem::take(&mut m.shown);
            let mut word = old.clone();
            if key == Key::Close {
                m.typer.edit_close(&mut m.engine).apply(&mut word);
            }
            m.typer.forget();
            if let Some((start, _)) = &mut m.line {
                start.extend(&word);
            }
            (old, word)
        });
        if old != word {
            return self.show(context, cookie, &word, &[]);
        }
        match self.composition.take() {
            Some(composition) => composition.EndComposition(cookie),
            None => Ok(()),
        }
    }

    unsafe fn finish_before(&self, context: Option<&ITfContext>, key: Key) {
        if matches!(key, Key::Close | Key::Other) && self.is_composing() {
            if let Some(context) = context {
                let _ = self.change(context, move |s, c, cookie| s.finish(c, cookie, key));
            }
        }
    }
}

impl ITfTextInputProcessor_Impl for Service_Impl {
    fn Activate(&self, threads: Ref<ITfThreadMgr>, client: u32) -> Result<()> {
        self.ActivateEx(threads, client, 0)
    }

    fn Deactivate(&self) -> Result<()> {
        self.composition.replace(None);
        self.place.replace(None);
        SERVICE.set(None);
        let _ = unsafe { UnhookWindowsHookEx(self.mouse.take()) };
        if let Some(threads) = self.threads.take() {
            let keys: ITfKeystrokeMgr = threads.cast()?;
            unsafe { keys.UnadviseKeyEventSink(self.client.get())? };
        }
        Ok(())
    }
}

impl ITfTextInputProcessorEx_Impl for Service_Impl {
    fn ActivateEx(&self, threads: Ref<ITfThreadMgr>, client: u32, _: u32) -> Result<()> {
        note(format_args!("on in {:?}", std::env::current_exe()));
        let threads = threads.ok()?;
        self.client.set(client);
        let keys: ITfKeystrokeMgr = threads.cast()?;
        let sink: ITfKeyEventSink = self.to_interface();
        unsafe { keys.AdviseKeyEventSink(client, &sink, true)? };
        self.threads.replace(Some(threads.clone()));
        SERVICE.set(Some(self.to_object()));
        let hook =
            unsafe { SetWindowsHookExW(WH_MOUSE, Some(on_mouse), None, GetCurrentThreadId()) };
        self.mouse.set(hook.unwrap_or_default());
        Ok(())
    }
}

impl ITfKeyEventSink_Impl for Service_Impl {
    fn OnSetFocus(&self, _: BOOL) -> Result<()> {
        self.moved.set(true);
        self.with(|m| m.line = None);
        Ok(())
    }

    fn OnTestKeyDown(&self, context: Ref<ITfContext>, key: WPARAM, scan: LPARAM) -> Result<BOOL> {
        const MOVES: [VIRTUAL_KEY; 8] = [
            VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN, VK_HOME, VK_END, VK_PRIOR, VK_NEXT,
        ];
        let moves = MOVES.contains(&VIRTUAL_KEY(key.0 as u16));
        let key = meaning(key, scan);
        if moves {
            self.moved.set(true);
        } else if matches!(key, Key::Other | Key::Close) {
            self.moved.set(false);
        }
        if key == Key::Other && is_down(VK_CONTROL) {
            self.shortcut.set(Some(Instant::now()));
        }
        unsafe { self.finish_before(context.as_ref(), key) };
        let changes = match key {
            Key::Other => !moves,
            Key::Close => true,
            Key::Backspace => !self.is_composing(),
            _ => false,
        };
        if changes {
            self.with(|m| m.line = None);
        }
        let takes = match key {
            Key::Char(_) => !context.is_none(),
            Key::Backspace => self.is_composing(),
            _ => false,
        };
        Ok(takes.into())
    }

    fn OnTestKeyUp(&self, _: Ref<ITfContext>, _: WPARAM, _: LPARAM) -> Result<BOOL> {
        Ok(false.into())
    }

    fn OnKeyDown(&self, context: Ref<ITfContext>, key: WPARAM, scan: LPARAM) -> Result<BOOL> {
        let key = meaning(key, scan);
        unsafe { self.finish_before(context.as_ref(), key) };
        let takes = matches!(key, Key::Char(_)) || key == Key::Backspace && self.is_composing();
        let Some(context) = context.as_ref().filter(|_| takes) else {
            return Ok(false.into());
        };
        let done = unsafe {
            let done = self.change(context, move |s, c, cookie| s.press(c, cookie, key));
            if self.pending.take() {
                let _ = self.change(context, |s, c, cookie| {
                    s.start(c, cookie, &selection(c, cookie)?)?;
                    s.show(c, cookie, &[], &s.with(|m| m.shown.clone()))
                });
            }
            done
        };
        Ok(done.is_ok().into())
    }

    fn OnKeyUp(&self, _: Ref<ITfContext>, _: WPARAM, _: LPARAM) -> Result<BOOL> {
        Ok(false.into())
    }

    fn OnPreservedKey(&self, _: Ref<ITfContext>, _: *const GUID) -> Result<BOOL> {
        Ok(false.into())
    }
}

impl ITfCompositionSink_Impl for Service_Impl {
    /// The app ended the word, after a click for example. The next key looks at the text again
    fn OnCompositionTerminated(&self, _: u32, _: Ref<ITfComposition>) -> Result<()> {
        note(format_args!("the app ended the word"));
        self.composition.replace(None);
        self.going.set(false);
        Ok(())
    }
}
