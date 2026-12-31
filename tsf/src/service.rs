//! The word being typed in VS Code: which part of it the app holds as unfinished, and what each key does to it.

use crate::{settings::Settings, talk::Window};
use std::cell::{Cell, RefCell};
use std::mem::ManuallyDrop;
use std::time::Instant;
use vilex_core::typer::is_word;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::TextServices::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::*;

/// Same amounts as in the desktop app
const MAX_BEFORE: i32 = 64;
const MAX_AFTER: i32 = 16;
/// Milliseconds without a key. By then the app shows all that was typed
const REST: u32 = 100;
/// Milliseconds after a key that the app got itself, in which it may not have done it yet
const SETTLE: u128 = 100;
/// VS Code closes these by itself, and only does so while nobody changes them again
const PAIRS: &str = "()[]{}<>\"'`";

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
    settings: Settings,
    /// what the app shows as unfinished
    shown: Vec<char>,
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

    /// The parts of the word being typed that are certain and that may still change
    fn parts(&mut self) -> (Vec<char>, Vec<char>) {
        let typer = &mut self.settings.typer;
        let (certain, open) = if typer.is_at_end() {
            typer.split()
        } else {
            (String::new(), typer.still_open())
        };
        self.shown = open.chars().collect();
        if let Some((start, _)) = &mut self.line {
            start.extend(certain.chars());
        }
        (certain.chars().collect(), self.shown.clone())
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
    /// when the last shortcut or other key for the app itself was pressed
    shortcut: Cell<Option<Instant>>,
    /// The cursor may stand in front of text: it was moved, not left behind by typing
    moved: Cell<bool>,
    /// The app got the last key itself, and the next word starts right behind it
    follows: Cell<bool>,
    /// time and code of the last key that went to the app
    passed: Cell<(i32, usize)>,
    window: RefCell<Option<Window>>,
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
        if let Some(service) = service {
            service.leave();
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

/// Somebody else types from now on
pub fn leave() {
    if let Some(service) = SERVICE.with_borrow(|s| s.clone()) {
        service.leave();
    }
}

/// The desktop app started again, and so do the settings and what was learned from typing
pub fn start_anew() {
    if let Some(service) = SERVICE.with_borrow(|s| s.clone()) {
        service.leave();
        service.mind.replace(None);
    }
}

/// The switch key was tapped
pub fn next_reading() {
    if let Some(service) = SERVICE.with_borrow(|s| s.clone()) {
        service.next_reading();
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

/// VS Code and what is made from it. The service does nothing anywhere else
fn is_vs_code() -> bool {
    const APPS: [&str; 5] = ["code", "code - insiders", "vscodium", "cursor", "windsurf"];
    let path = std::env::current_exe().unwrap_or_default();
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    APPS.contains(&&*name.to_lowercase())
}

impl Service_Impl {
    fn is_composing(&self) -> bool {
        self.composition.borrow().is_some() || self.going.get()
    }

    /// VS Code has something of its own to do for this key. It never does for letters, and rarely for the rest
    fn goes_to_app(&self, c: char) -> bool {
        let starts = || {
            !self.is_composing() || self.with(|m| m.shown.is_empty() || m.shown.ends_with(&[' ']))
        };
        match c {
            '\'' => starts(),
            _ => !is_word(c) && !" ,;!?".contains(c),
        }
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
        if self.composition.borrow().is_some() {
            self.timer.set(SetTimer(None, 0, REST, Some(on_rest)));
        }
    }

    /// Opens the word of the last key again. Says whether it still stands before the cursor
    unsafe fn open_again(&self, context: &ITfContext, cookie: u32, word: &[char]) -> Result<bool> {
        let place = selection(context, cookie)?;
        let mut moved = 0;
        if !place.IsEmpty(cookie)?.as_bool() {
            return Ok(false);
        }
        place.ShiftStart(cookie, -units(word), &mut moved, std::ptr::null())?;
        if read(&place, cookie) != word {
            return Ok(false);
        }
        self.start(context, cookie, &place)?;
        Ok(true)
    }

    /// Goes on with the word of the last key, if there is one
    unsafe fn go_on(&self, context: &ITfContext, cookie: u32) -> Result<bool> {
        let shown = self.with(|m| m.shown.clone());
        if self.going.take() && self.open_again(context, cookie, &shown)? {
            self.follows.set(false);
            return Ok(true);
        }
        if !self.follows.take() || self.is_settled() {
            return Ok(false);
        }
        // the app may not show the last key yet, but what stands there is known
        self.with(|m| {
            m.settings.typer.start_at_cursor();
            m.shown.clear();
        });
        self.start(context, cookie, &selection(context, cookie)?)?;
        Ok(true)
    }

    fn is_settled(&self) -> bool {
        (self.shortcut.get()).is_none_or(|t| t.elapsed().as_millis() > SETTLE)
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
            settings: Settings::load(),
            shown: vec![],
            line: None,
        }))
    }

    /// The desktop app is there and wants this service to type. It does not in the terminal, with English on and so on
    fn is_on(&self) -> bool {
        self.window.borrow().as_ref().is_some_and(Window::is_on)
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
        context
            .RequestEditSession(self.client.get(), &session, flags)?
            .ok()
    }

    /// Takes the word at the cursor back into the composition, so that a click is enough to correct it
    unsafe fn open(&self, context: &ITfContext, cookie: u32) -> Result<()> {
        self.with(|m| m.settings.sync());
        let place = selection(context, cookie)?;
        let mut moved = 0;
        let (mut before, mut after) = (vec![], vec![]);
        if self.is_settled() && place.IsEmpty(cookie)?.as_bool() {
            let near = place.Clone()?;
            near.ShiftStart(cookie, -MAX_BEFORE, &mut moved, std::ptr::null())?;
            before = read(&near, cookie);
            let near = place.Clone()?;
            near.ShiftEnd(cookie, MAX_AFTER, &mut moved, std::ptr::null())?;
            after = read(&near, cookie);
        }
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
            m.settings.typer.forget();
            m.settings.typer.set(before, cursor);
            m.settings.typer.start_at_word();
            m.shown = m.settings.typer.still_open().chars().collect();
            let start = m.settings.typer.before_cursor();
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
            let Settings { typer, engine, .. } = &mut m.settings;
            match key {
                Key::Char(c) => drop(typer.edit_key(engine, c)),
                _ => drop(typer.edit_backspace()),
            }
            m.parts()
        });
        self.show(context, cookie, &certain, &open)?;
        self.wait_for_rest();
        Ok(())
    }

    /// Shows the next reading of the last word
    unsafe fn switch(&self, context: &ITfContext, cookie: u32) -> Result<()> {
        if self.composition.borrow().is_none() {
            let shown = self.with(|m| m.shown.clone());
            if !self.going.take() || !self.open_again(context, cookie, &shown)? {
                return Ok(());
            }
        }
        let parts = self.with(|m| m.settings.switch().then(|| m.parts()));
        if let Some((certain, open)) = parts {
            self.show(context, cookie, &certain, &open)?;
        }
        self.wait_for_rest();
        Ok(())
    }

    /// The app gets this key itself, so that VS Code closes the bracket or lists what may follow the period.
    /// It ends the word first
    unsafe fn pass(&self, context: &ITfContext, cookie: u32, c: char) -> Result<()> {
        if !self.is_composing() {
            if self.follows.get() {
                self.with(|m| m.settings.typer.edit_key(&mut m.settings.engine, c));
            }
            return Ok(());
        }
        let (old, word) = self.with(|m| {
            let Settings { typer, engine, .. } = &mut m.settings;
            let old = m.shown.clone();
            let mut word = old.clone();
            typer.edit_key(engine, c).apply(&mut word);
            word.pop();
            let (_, open) = m.parts();
            // hàm.map may turn out to be code, and then hàm gets its keys back
            let marked = !open.iter().all(char::is_ascii) && !PAIRS.contains(c);
            self.going.set(marked);
            m.line = None;
            (old, word)
        });
        self.follows.set(true);
        match self.composition.borrow().is_some() {
            true if old == word => self.end(cookie),
            false if old == word || !self.open_again(context, cookie, &old)? => Ok(()),
            _ => self.show(context, cookie, &word, &[]),
        }
    }

    unsafe fn end(&self, cookie: u32) -> Result<()> {
        let composition = self.composition.take();
        composition.map_or(Ok(()), |c| c.EndComposition(cookie))
    }

    /// Hands the unfinished word to the app
    unsafe fn finish(&self, context: &ITfContext, cookie: u32, key: Key) -> Result<()> {
        let was_open = !self.going.take();
        let (old, word) = self.with(|m| {
            let Settings { typer, engine, .. } = &mut m.settings;
            let old = std::mem::take(&mut m.shown);
            let mut word = old.clone();
            if key == Key::Close {
                typer.edit_close(engine).apply(&mut word);
            }
            typer.forget();
            if let Some((start, _)) = &mut m.line {
                start.extend(&word);
            }
            (old, word)
        });
        // opening a word again closes the list of VS Code that Enter chooses from, so only do it for a change
        if old != word && (was_open || self.open_again(context, cookie, &old)?) {
            return self.show(context, cookie, &word, &[]);
        }
        self.end(cookie)
    }

    /// The cursor goes elsewhere, or somebody else types from now on
    pub fn leave(&self) {
        self.follows.set(false);
        let place = self.place.borrow().clone();
        unsafe { self.finish_before(place.as_ref(), Key::Other) };
    }

    /// The switch key was tapped
    pub fn next_reading(&self) {
        let place = self.place.borrow().clone();
        if let Some(place) = place.filter(|_| self.is_composing()) {
            let _ = unsafe { self.change(&place, |s, c, cookie| s.switch(c, cookie)) };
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
        self.window.replace(None);
        let _ = unsafe { KillTimer(None, self.timer.take()) };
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
        if !is_vs_code() {
            return Ok(());
        }
        let threads = threads.ok()?;
        self.client.set(client);
        let keys: ITfKeystrokeMgr = threads.cast()?;
        let sink: ITfKeyEventSink = self.to_interface();
        unsafe { keys.AdviseKeyEventSink(client, &sink, true)? };
        self.threads.replace(Some(threads.clone()));
        SERVICE.set(Some(self.to_object()));
        self.window.replace(Window::open());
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
        if !self.is_on() {
            self.leave();
            return Ok(false.into());
        }
        let place = (unsafe { GetMessageTime() }, key.0);
        let moves = MOVES.contains(&VIRTUAL_KEY(key.0 as u16));
        let key = meaning(key, scan);
        if let Key::Char(c) = key {
            if self.goes_to_app(c) {
                // Windows may ask twice about the same key
                if let Some(context) = context.as_ref().filter(|_| self.passed.get() != place) {
                    self.passed.set(place);
                    let _ =
                        unsafe { self.change(context, move |s, x, cookie| s.pass(x, cookie, c)) };
                    self.shortcut.set(Some(Instant::now()));
                }
                return Ok(false.into());
            }
        }
        if matches!(key, Key::Other | Key::Close | Key::Backspace) {
            self.follows.set(false);
        }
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
        if !self.is_on() || matches!(key, Key::Char(c) if self.goes_to_app(c)) {
            return Ok(false.into());
        }
        unsafe { self.finish_before(context.as_ref(), key) };
        let takes = matches!(key, Key::Char(_)) || key == Key::Backspace && self.is_composing();
        let Some(context) = context.as_ref().filter(|_| takes) else {
            return Ok(false.into());
        };
        let done = unsafe { self.change(context, move |s, c, cookie| s.press(c, cookie, key)) };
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
        self.composition.replace(None);
        self.going.set(false);
        Ok(())
    }
}
