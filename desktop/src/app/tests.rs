//! The desktop layer: settings, on and off, and two processes sharing one storage place.

use super::*;
use std::{cell::RefCell, fs};

thread_local! {
    /// title of the window in front
    static TITLE: RefCell<Option<String>> = const { RefCell::new(None) };
}

fn feed(a: &mut App, keys: &str) -> String {
    let mut out: Vec<char> = vec![];
    for c in keys.chars() {
        match a.press(Key::Char(c)) {
            None => out.push(c),
            Some(e) => e.apply(&mut out),
        }
    }
    out.iter().collect()
}

#[test]
fn types_only_when_on() {
    let mut a = App::at(None);
    assert_eq!(feed(&mut a, "vieetj nam "), "việt nam ");
    a.toggle(Item::On);
    assert_eq!(feed(&mut a, "vieetj nam "), "vieetj nam ");
}

#[test]
fn close_corrects_the_last_word() {
    let mut a = App::at(None);
    a.engine.guess = true;
    assert_eq!(feed(&mut a, "tooi ddi hoc"), "tôi đi hoc");
    assert_eq!(
        a.press(Key::Close),
        Some(Edit {
            delete: 2,
            insert: "ọc".into()
        })
    );
    assert_eq!(a.press(Key::Close), None);
    assert_eq!(a.press(Key::Backspace), None);
}

#[test]
fn remembers_settings_and_words() {
    let d = std::env::temp_dir().join(format!("vilex-{}", std::process::id()));
    let mut a = App::at(Some(d.clone()));
    a.toggle(Item::CtrlSwitch);
    assert_eq!(feed(&mut a, "mix "), "mix ");
    assert!(a.switch().is_some());
    a.press(Key::Close);
    let b = App::at(Some(d.clone()));
    let _ = fs::remove_dir_all(d);
    assert!(b.config.ctrl_switch && b.config.on);
    assert_eq!(b.engine.fixed[0].1, "mĩ");
}

/// A2 as the very first word is À for someone who types VNI, also after a restart. One Telex word changes it back
#[test]
fn remembers_how_marks_are_typed() {
    let d = std::env::temp_dir().join(format!("vilex-thoi-quen-{}", std::process::id()));
    let habit = || fs::read_to_string(d.join("thoi-quen.txt")).unwrap_or_default();
    let mut a = App::at(Some(d.clone()));
    assert_eq!(feed(&mut a, "A2, "), "A2, ");
    assert_eq!(habit(), "");
    feed(&mut a, "vie65t nam ");
    assert_eq!(habit(), "vni\n");
    let mut b = App::at(Some(d.clone()));
    assert_eq!(feed(&mut b, "A2, "), "À, ");
    feed(&mut b, "vieetj nam ddepj ");
    assert_eq!(habit(), "telex\n");
    let mut c = App::at(Some(d.clone()));
    assert_eq!(feed(&mut c, "A2, tooi "), "A2, tôi ");
    let _ = fs::remove_dir_all(d);
}

/// Two processes edit together: the settings window removes a word and turns off guessing, the input method sees it at once and does not overwrite it
#[test]
fn settings_window_and_keyboard_share_files() {
    let d = std::env::temp_dir().join(format!("vilex-hai-{}", std::process::id()));
    let mut a = App::at(Some(d.clone()));
    for w in ["mix ", "sex "] {
        a.typer.forget();
        feed(&mut a, w);
        assert!(a.switch().is_some());
        a.press(Key::Close);
    }
    assert!(!a.sync(), "a file we wrote ourselves is not read again");
    let mut c = Config::at(Some(d.clone()));
    assert_eq!(c.words.len(), 2);
    feed(&mut a, "test ");
    assert!(a.switch().is_some()); // not written yet
    c.words.retain(|w| w.0 != "mix");
    c.save_words();
    c.toggle(Item::Guess);
    c.save();
    a.press(Key::Close);
    let raws = |c: &Config| c.words.iter().map(|w| w.0.clone()).collect::<Vec<_>>();
    assert_eq!(raws(&Config::at(Some(d.clone()))), ["sex", "test"]);
    assert!(a.checked(Item::Guess)); // off by default, turned on just above
    c.toggle(Item::On);
    c.toggle(Item::NewStyle);
    c.save();
    assert!(a.sync());
    assert!(a.mode() == Mode::Off && a.checked(Item::NewStyle));
    let _ = fs::remove_dir_all(d);
}

/// Paused: every key goes straight through, Shift and Ctrl+Shift too. Turning on starts typing again at once
#[test]
fn choosing_a_method() {
    let d = std::env::temp_dir().join(format!("vilex-kieu-{}", std::process::id()));
    let mut a = App::at(Some(d.clone()));
    let marked = |a: &App| {
        Item::ALL
            .iter()
            .copied()
            .filter(|i| a.checked(*i))
            .collect::<Vec<_>>()
    };
    assert_eq!(marked(&a), [Item::Mix]);
    assert_eq!(feed(&mut a, "tooi to6i "), "tôi tôi ");
    for (i, want) in [
        (Item::Telex, "tôi to6i "),
        (Item::Vni, "tooi tôi "),
        (Item::English, "tooi to6i "),
    ] {
        a.toggle(i);
        assert_eq!(marked(&a), [i]);
        assert_eq!(feed(&mut a, "tooi to6i "), want);
        assert_eq!(
            marked(&App::at(Some(d.clone()))),
            [i],
            "still remembered after reopening"
        );
    }
    // Ctrl+Shift switches between English and the method used before it
    a.toggle(Item::On);
    assert_eq!(marked(&a), [Item::Vni]);
    a.toggle(Item::On);
    assert_eq!(marked(&a), [Item::English]);
    a.toggle(Item::Pause);
    assert_eq!(marked(&a), [Item::Pause]);
    a.toggle(Item::Mix);
    assert_eq!(marked(&a), [Item::Mix]);
    let _ = fs::remove_dir_all(d);
}

/// VNI changes marks: another tone digit right after a tone digit changes the tone, also for rare or capital words
#[test]
fn vni_changes_the_tone() {
    for vni in [false, true] {
        let mut a = App::at(None);
        if vni {
            a.toggle(Item::Vni);
        }
        for (k, want) in [
            ("vi21 ", "ví "),
            ("ma23 ", "mả "),
            ("la23 ", "lả "),
            ("VI21 ", "VÍ "),
            ("Vi21 ", "Ví "),
            ("ba2 ba21 ba23 ba24 ba25 ", "bà bá bả bã bạ "),
        ] {
            a.typer.forget();
            assert_eq!(feed(&mut a, k), want, "{k} khi vni={vni}");
        }
    }
}

/// About 3,000 cases at the desktop layer: Ctrl+Shift in a sentence, Pause and resume, Enter or Tab finishing a word, changing the method in a sentence.
/// The answers come from the spelling rules, not from Vilex
#[test]
fn desktop_scenarios() {
    use vilex_core::syl::{compose, plain, tone_pos};
    let keys = |b: &str, t: u8, vni: bool| -> String {
        let v: Vec<char> = b.chars().collect();
        let _ = tone_pos(&v, false);
        let mut o = String::new();
        for (i, &c) in v.iter().enumerate() {
            o.push(plain(c));
            let pair = c == 'ư' && v.get(i + 1) == Some(&'ơ');
            if c == 'o' && i > 0 && v[i - 1] == 'o' && !vni {
                o.push('o');
            }
            o.extend(match c {
                _ if pair => None,
                'â' | 'ê' | 'ô' => Some(if vni { '6' } else { plain(c) }),
                'ă' => Some(if vni { '8' } else { 'w' }),
                'ơ' | 'ư' => Some(if vni { '7' } else { 'w' }),
                'đ' => Some(if vni { '9' } else { 'd' }),
                _ => None,
            });
        }
        if t > 0 {
            o.push(if vni {
                (b'0' + t) as char
            } else {
                [' ', 's', 'f', 'r', 'x', 'j'][t as usize]
            });
        }
        o
    };
    let a0 = App::at(None);
    assert!(a0.mode() == Mode::Viet);
    // common, with marks, keys that do not match an English word
    let mut s: Vec<(f32, String, u8)> = a0
        .engine
        .model
        .ids
        .iter()
        .map(|((b, t), id)| (a0.engine.model.uni(*id), b.clone(), *t))
        .filter(|x| !x.1.contains("oo") && !(x.2 == 0 && x.1.is_ascii()))
        .collect();
    s.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| (&a.1, a.2).cmp(&(&b.1, b.2)))
    });
    let words: Vec<(String, u8)> = s
        .into_iter()
        .map(|x| (x.1, x.2))
        .filter(|(b, t)| !a0.engine.model.en.contains_key(keys(b, *t, false).as_str()))
        .take(1500)
        .collect();
    let en = [
        "meeting", "deadline", "server", "laptop", "email", "online", "update", "feedback",
        "project", "report", "weekend", "coffee", "mobile", "design", "budget",
    ];
    let mut r: u64 = 7;
    let mut next = |n: usize| {
        r = r
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((r >> 33) as usize) % n
    };
    let (mut n, mut bad, mut log) = (0usize, 0usize, vec![]);
    let mut check = |name: &str, got: String, want: String, n: &mut usize| {
        *n += 1;
        if got != want {
            bad += 1;
            if log.len() < 20 {
                log.push(format!("{name}: gives {got:?}, expected {want:?}"));
            }
        }
    };
    let mut a = a0;
    for i in 0..3000 {
        // each case starts fresh: turned on, the right method, no remembered text or habits
        let vni = i % 2 == 1;
        a.toggle(if vni { Item::Vni } else { Item::Mix });
        a.typer.forget();
        a.engine.reset();
        let (b1, t1) = &words[next(words.len())];
        let (b2, t2) = &words[next(words.len())];
        let x = en[next(en.len())];
        let (k1, w1, k2, w2) = (
            keys(b1, *t1, vni),
            compose(b1, *t1, false),
            keys(b2, *t2, vni),
            compose(b2, *t2, false),
        );
        match i % 4 {
            // Ctrl+Shift to English, then back to the method in use
            0 => {
                let mut got = feed(&mut a, &format!("{k1} "));
                a.toggle(Item::On);
                got += &feed(&mut a, &format!("{x} {k2} "));
                a.toggle(Item::On);
                got += &feed(&mut a, &format!("{k2} "));
                check(
                    "Ctrl+Shift in a sentence",
                    got,
                    format!("{w1} {x} {k2} {w2} "),
                    &mut n,
                );
            }
            // Paused: every key goes straight through. After resuming, typing works at once
            1 => {
                a.toggle(Item::Pause);
                let mut got = feed(&mut a, &format!("{k1} "));
                a.toggle(Item::On);
                got += &feed(&mut a, &format!("{k2} "));
                check("Pause, then resume", got, format!("{k1} {w2} "), &mut n);
            }
            // Enter or Tab finishes the current word, then another word is typed
            2 => {
                let mut out: Vec<char> = feed(&mut a, &k1).chars().collect();
                if let Some(e) = a.press(Key::Close) {
                    out.truncate(out.len() - e.delete);
                    out.extend(e.insert.chars());
                }
                let got: String = out.iter().collect::<String>() + &feed(&mut a, &format!("{k2} "));
                check("Enter finishes the word", got, format!("{w1}{w2} "), &mut n);
            }
            // change the method in a sentence: Telex to VNI or back
            _ => {
                let mut got = feed(&mut a, &format!("{k1} "));
                a.toggle(if vni { Item::Telex } else { Item::Vni });
                let k3 = keys(b2, *t2, !vni);
                got += &feed(&mut a, &format!("{k3} "));
                check(
                    "Method changed in a sentence",
                    got,
                    format!("{w1} {w2} "),
                    &mut n,
                );
            }
        }
    }
    println!("desktop layer: {bad} of {n} wrong\n{}", log.join("\n"));
    assert!(n >= 3000 && bad == 0, "desktop layer: {bad} of {n} wrong");
}

#[test]
fn pause_steps_aside() {
    let mut a = App::at(None);
    for by_system in [false, true] {
        if by_system {
            assert!(a.yield_to_system(true));
            assert!(!a.yield_to_system(true));
        } else {
            a.toggle(Item::Pause);
        }
        assert_eq!(
            (a.mode(), feed(&mut a, "nihao vieetj ")),
            (Mode::Paused, "nihao vieetj ".into())
        );
        a.mod_key(Mod::Ctrl, true);
        a.mod_key(Mod::Shift, true);
        assert_eq!(
            (a.mod_key(Mod::Shift, false), a.mod_key(Mod::Ctrl, false)),
            (None, None)
        );
        if by_system {
            a.yield_to_system(false);
        } else {
            a.toggle(Item::On);
        }
        assert_eq!(
            (a.mode(), feed(&mut a, "vieetj ")),
            (Mode::Viet, "việt ".into())
        );
    }
}

/// A sentence reported with và left as vaf. Only a tap on Shift alone brings the raw keys back,
/// and a second tap undoes it. Cmd+Shift and Alt+Shift must not
#[test]
fn only_a_shift_tap_turns_va_back_into_vaf() {
    let mut a = App::at(None);
    let mut out: Vec<char> = feed(&mut a, "kieerm tra trong dev vaf ").chars().collect();
    let text = |out: &[char]| out.iter().collect::<String>();
    assert_eq!(text(&out), "kiểm tra trong dev và ");

    a.mod_key_in_shortcut(Mod::Shift, true);
    a.mod_key_in_shortcut(Mod::Shift, false);
    // Cmd or Alt let go first, so Shift comes up on its own
    a.mod_key_in_shortcut(Mod::Shift, true);
    assert_eq!(a.mod_key(Mod::Shift, false), None);

    a.waited += 1000;
    for want in ["kiểm tra trong dev vaf ", "kiểm tra trong dev và "] {
        a.mod_key(Mod::Shift, true);
        assert_eq!(a.mod_key(Mod::Shift, false), Some(Tap::Switch));
        a.switch().expect("another reading").apply(&mut out);
        assert_eq!(text(&out), want);
    }
}

/// Enter in the scripts below, sent to the app after the last word is finished
const ENTER: char = '\n';
/// A mouse click, an arrow key or a shortcut such as Ctrl+Backspace: the app may have moved the cursor
const CLICK: char = '\u{1}';

/// Types a script the way the system hooks do and returns the text the app ends up with
fn replay(a: &mut App, script: &str) -> String {
    let mut app: Vec<char> = vec![];
    for c in script.chars() {
        let (key, own) = match c {
            '<' => (Key::Backspace, None),
            ENTER => (Key::Close, Some(ENTER)),
            CLICK => (Key::Other, None),
            c => (Key::Char(c), None),
        };
        match (a.press(key), c) {
            (Some(edit), _) => edit.apply(&mut app),
            (None, '<') => {
                app.pop();
            }
            (None, ENTER | CLICK) => {}
            (None, c) => app.push(c),
        }
        app.extend(own);
    }
    app.iter().collect()
}

/// Bugs of other input methods that come from Enter, clicks and lost focus rather than from spelling.
/// The apps themselves cannot run here, only what Vilex asks them to do
#[test]
fn reports_about_enter_and_clicks() {
    for (report, script, want) in [
        // the last word came back after Enter in chat boxes
        (
            "ibus-bamboo#574",
            "xin chaof\nbanj ",
            "xin chào\nbạn ".to_string(),
        ),
        ("ibus-bamboo#447", "chaof\n\n", "chào\n\n".into()),
        ("ibus-bamboo#589", "nguwowif mays\n", "người máy\n".into()),
        // a click carried the last word away, or the next mark went into the old word
        ("ibus-bamboo#385", "chaof\u{1}banj ", "chàobạn ".into()),
        ("fcitx5-lotus#759", "tieengs \u{1}s ", "tiếng s ".into()),
        ("goxkey#75", "toan\u{1}f", "toanf".into()),
        // the first word after a focus change was not turned back into English
        ("xkey#335", "\u{1}window ", "window ".into()),
        // Ctrl+Backspace removed the word, then marks stopped working
        (
            "VKey#57",
            "vieetj \u{1}<<<<<tieengs vieetj ",
            "tiếng việt ".into(),
        ),
        // Backspace stopped at the first letter
        ("fcitx5-unikey#9", "gox<<", "".into()),
        // a key held down
        (
            "fcitx5-lotus#472",
            "kkkkkkkkkk hahaha ",
            "kkkkkkkkkk hahaha ".into(),
        ),
    ] {
        assert_eq!(replay(&mut App::at(None), script), want, "{report}");
    }
}

/// Shift held for capitals or with Space is not a tap, and English mode leaves every key alone
#[test]
fn reports_about_shift_and_english_mode() {
    for (report, keys, want) in [
        ("ibus-bamboo#42", " ", " "),
        ("ibus-unikey#21", "VIEETJ", "VIỆT"),
        ("fcitx5-lotus#691", "CHUWX", "CHỮ"),
    ] {
        let mut a = App::at(None);
        a.mod_key(Mod::Shift, true);
        assert_eq!(feed(&mut a, keys), want, "{report}");
        assert_eq!(a.mod_key(Mod::Shift, false), None, "{report}");
    }
    let mut a = App::at(None);
    a.toggle(Item::On);
    assert_eq!(feed(&mut a, "tinhs "), "tinhs ", "xkey#206");
}

/// The diagnostic log: only when its file exists, only reasons, never what was typed
#[test]
fn diagnostics_hold_reasons_but_no_text() {
    let d = std::env::temp_dir().join(format!("vilex-chan-doan-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    let log = d.join("chan-doan.txt");
    let mut a = App::at(Some(d.clone()));
    // forgetting between va and f is what leaves vaf on screen
    let forget_inside_va = |a: &mut App| {
        let before = feed(a, "dev va");
        a.forgetting("mouse click");
        a.press(Key::Other);
        before + &feed(a, "f ")
    };
    assert_eq!(forget_inside_va(&mut a), "dev vaf ");
    assert!(!log.exists(), "off until the user creates the file");

    fs::write(&log, "").unwrap();
    forget_inside_va(&mut a);
    a.forgetting("mouse click"); // between words: nothing is lost, nothing is written
    feed(&mut a, "vaf ");
    assert!(a.switch().is_some());
    a.yield_to_system(true);
    a.yield_to_system(false);
    // back in an old word: pha is on screen, but Vilex does not know it
    a.press(Key::Backspace);
    a.waited += 300;
    assert_eq!(feed(&mut a, "an "), "an ");
    let text = fs::read_to_string(&log).unwrap();
    let _ = fs::remove_dir_all(d);
    let lines: Vec<&str> = text
        .lines()
        .map(|line| line.split_once(" UTC ").unwrap().1)
        .map(|line| line.split_once(" ms ").map_or(line, |(_, what)| what))
        .collect();
    assert_eq!(
        lines,
        [
            "forgot in the middle of a word: mouse click",
            "after forgetting",
            "word changed with the switch key",
            "input source: another input method",
            "input source: plain keyboard",
            "after deleting text it did not see",
        ]
    );
}

/// Types a sentence, with a short tap on Shift that starts `pause` ms after the key at `at`
fn with_a_shift_tap(keys: &str, at: usize, pause: u128) -> String {
    let mut a = App::at(None);
    let mut out: Vec<char> = vec![];
    for (i, c) in keys.chars().enumerate() {
        a.waited += 120;
        match a.press(Key::Char(c)) {
            None => out.push(c),
            Some(edit) => edit.apply(&mut out),
        }
        if i == at {
            a.waited += pause;
            a.mod_key(Mod::Shift, true);
            a.waited += 60;
            if a.mod_key(Mod::Shift, false) == Some(Tap::Switch) {
                a.switch().into_iter().for_each(|e| e.apply(&mut out));
            }
        }
    }
    out.iter().collect()
}

/// Reported on macOS: và came out as vaf and mà as maf, once each in sentences that were otherwise right.
/// The little finger types a and rests above the left Shift. A brush on Shift while typing on must not
/// count as the tap that changes a word, wherever in the sentence it happens
#[test]
fn a_brush_on_shift_while_typing_changes_nothing() {
    for (keys, want) in [
        (
            "ddaay laf vaasn ddeef maf tooi . Chuwx maf trong ddoanj vawn ",
            "đây là vấn đề mà tôi . Chữ mà trong đoạn văn ",
        ),
        (
            "kieerm tra laji trong dev vaf cho bieets ",
            "kiểm tra lại trong dev và cho biết ",
        ),
        ("booj gox vaf dieenx ddafn ", "bộ gõ và diễn đàn "),
        (
            "chirnh chu vaf phaan tichs chuyeen saau ",
            "chỉnh chu và phân tích chuyên sâu ",
        ),
        ("thieetj laf phuwcs tapj quas ", "thiệt là phức tạp quá "),
        (
            "xem thuwr cho tooi taij sao cacs banr caif ddawtj ",
            "xem thử cho tôi tại sao các bản cài đặt ",
        ),
    ] {
        for at in 0..keys.len() {
            for pause in [0, 40, 100, 150] {
                let got = with_a_shift_tap(keys, at, pause);
                assert_eq!(got, want, "Shift {pause} ms after key {at}");
            }
        }
    }
}

/// Someone who looks at the word and then taps Shift still gets the next reading
#[test]
fn a_shift_tap_after_a_pause_still_changes_the_word() {
    for pause in [250, 500, 3000] {
        assert_eq!(with_a_shift_tap("maf", 2, pause), "maf", "{pause} ms");
        assert_eq!(with_a_shift_tap("mix ", 3, pause), "mĩ ", "{pause} ms");
    }
}

/// The keys go to another computer, which adds the marks: off there from the start, unless the user turns it on
#[test]
fn stays_off_in_apps_for_another_computer() {
    let d = std::env::temp_dir().join(format!("vilex-tu-xa-{}", std::process::id()));
    let id = if cfg!(target_os = "macos") {
        "com.microsoft.rdc.macos"
    } else {
        "mstsc.exe"
    };
    let app = |id: &str| {
        Some(FrontApp {
            id: id.into(),
            name: id.into(),
        })
    };
    let mut a = App::at(Some(d.clone()));
    assert!(a.enter_app(app(id)));
    assert!(a.checked(Item::SkipApp) && a.is_skipping());
    assert_eq!(feed(&mut a, "vieetj "), "vieetj ");
    assert!(a.enter_app(app("word.exe")));
    assert_eq!(feed(&mut a, "vieetj "), "việt ");

    // turned on by hand, and still on after reopening
    a.enter_app(app(id));
    a.toggle(Item::SkipApp);
    assert!(!a.checked(Item::SkipApp));
    assert_eq!(feed(&mut a, "vieetj "), "việt ");
    let mut again = App::at(Some(d.clone()));
    assert!(!again.enter_app(app(id)));

    // back to the default, which needs no line in the file
    again.toggle(Item::SkipApp);
    assert!(again.is_skipping());
    assert!(again.config.skipped.is_empty() && again.config.kept.is_empty());
    let _ = std::fs::remove_dir_all(d);
}

/// Turned off in one app: keys and taps go straight through there, everywhere else Vilex keeps working
#[test]
fn stays_off_in_chosen_apps() {
    let d = std::env::temp_dir().join(format!("vilex-ung-dung-{}", std::process::id()));
    let app = |id: &str| {
        Some(FrontApp {
            id: id.into(),
            name: id.to_uppercase(),
        })
    };
    let mut a = App::at(Some(d.clone()));
    a.toggle(Item::SkipApp); // no app yet: nothing to turn off
    assert!(a.config.skipped.is_empty() && !a.checked(Item::SkipApp));
    assert_eq!(a.label(Item::SkipApp), "Tắt trong ứng dụng này");

    assert!(!a.enter_app(app("game.exe")));
    assert_eq!(a.label(Item::SkipApp), "Tắt trong GAME.EXE");
    assert_eq!(feed(&mut a, "vieetj "), "việt ");
    a.toggle(Item::SkipApp);
    assert!(a.checked(Item::SkipApp) && a.checked(Item::Mix) && a.is_skipping());
    assert_eq!(feed(&mut a, "vieetj "), "vieetj ");
    a.mod_key(Mod::Ctrl, true);
    a.mod_key(Mod::Shift, true);
    assert_eq!(a.mod_key(Mod::Shift, false), None);

    // the settings window of Vilex itself: typing works, the menu still names the last app
    assert!(a.enter_app(None));
    assert!(a.checked(Item::SkipApp) && !a.is_skipping());
    assert_eq!(feed(&mut a, "vieetj "), "việt ");
    assert!(a.enter_app(app("game.exe")));
    assert!(a.enter_app(app("word.exe")));
    assert!(!a.checked(Item::SkipApp));
    assert_eq!(feed(&mut a, "vieetj "), "việt ");
    a.toggle(Item::SkipApp);

    // still remembered after reopening, and the settings window does not lose the list
    let mut window = Config::at(Some(d.clone()));
    assert_eq!(window.skipped, ["game.exe", "word.exe"]);
    // telex is longer than mix: two writes of the same size in one clock tick look the same on Windows
    window.toggle(Item::Telex);
    window.save();
    assert!(a.sync() && a.is_skipping());
    a.toggle(Item::SkipApp);
    assert_eq!(Config::at(Some(d.clone())).skipped, ["game.exe"]);
    let _ = fs::remove_dir_all(d);
}

/// Types into a web page that drops CLEAR at one fix, the way the macOS keyboard layer sends each fix
#[cfg(not(target_os = "macos"))]
fn in_a_page_dropping_clear(keys: &str, at: usize, in_page: Option<bool>) -> String {
    let mut a = App::at(None);
    let mut out: Vec<char> = vec![];
    let mut fixes = 0;
    for c in keys.chars() {
        let Some(edit) = a.press(Key::Char(c)) else {
            out.push(c);
            continue;
        };
        if edit.delete > 0 {
            // CLEAR is gone, but the backspace meant for it still arrives
            if browser::needs_clear("chrome.exe", || in_page) && fixes == at {
                out.pop();
            }
            fixes += 1;
        }
        edit.apply(&mut out);
    }
    out.iter().collect()
}

/// Reported on macOS: sửa came out as ửa, phẩm as pẩm and quá as qá, in sentences that were otherwise right
#[test]
#[cfg(not(target_os = "macos"))]
fn a_page_that_drops_the_narrow_space_loses_no_letter() {
    for (keys, want, word, reported) in [
        (
            "markup laf suwar looxi hay laf report aj ",
            "markup là sửa lỗi hay là report ạ ",
            "sửa",
            "ửa",
        ),
        ("sarn phaamr ", "sản phẩm ", "phẩm", "pẩm"),
        ("phuwcs tapj quas ", "phức tạp quá ", "quá", "qá"),
        (
            "xem thuwr cho tooi taij sao cacs banr caif ddawtj ",
            "xem thử cho tôi tại sao các bản cài đặt ",
            "bản",
            "ản",
        ),
        // in claude.ai on Firefox
        (
            "ddax suwar looxi chuwx vaf roofi ddos nha ",
            "đã sửa lỗi chữ và rồi đó nha ",
            "sửa",
            "ửa",
        ),
        (
            "ddax suwar looxi chuwx vaf roofi ddos nha ",
            "đã sửa lỗi chữ và rồi đó nha ",
            "và",
            "à",
        ),
        (
            "tooi ddax giups cacs sarn phaamr product ",
            "tôi đã giúp các sản phẩm product ",
            "phẩm",
            "pẩm",
        ),
    ] {
        let type_all = |in_page| {
            (0..keys.len())
                .map(|at| in_a_page_dropping_clear(keys, at, in_page))
                .collect::<Vec<_>>()
        };
        // None: Firefox often does not say where the cursor is
        for in_page in [Some(true), None] {
            assert!(type_all(in_page).iter().all(|got| got == want), "{want}");
        }
        // typing CLEAR in a page makes exactly the reported mistake
        let wrong = want.replace(word, reported);
        assert!(type_all(Some(false)).contains(&wrong), "{wrong}");
    }
}

/// Types keys into a box. < is a backspace, | is a click that leaves the cursor where it is.
/// The app tells what is before the cursor if `tells`, as focus::text_around does on macOS
fn with_clicks(on_screen: &str, keys: &str, tells: bool) -> String {
    let mut a = App::at(None);
    let mut out: Vec<char> = on_screen.chars().collect();
    for c in keys.chars() {
        let key = match c {
            '<' => Key::Backspace,
            '|' => Key::Other,
            c => Key::Char(c),
        };
        if key == Key::Other {
            a.forgetting("mouse click");
        }
        if a.needs_word(key) {
            let before: String = out[out.len().saturating_sub(64)..].iter().collect();
            a.take_up(tells.then_some((before.as_str(), "")));
        }
        match (a.press(key), key) {
            (Some(edit), _) => edit.apply(&mut out),
            (None, Key::Char(c)) => out.push(c),
            (None, Key::Backspace) => {
                out.pop();
            }
            (None, _) => {}
        }
    }
    out.iter().collect()
}

/// Reported on macOS: và came out as vaf, mà as maf and phân as phaan. Vilex had lost the first letters of the word,
/// from a click while typing or from deleting back into text it did not see. Now it reads them from the screen
#[test]
fn a_word_lost_halfway_is_taken_up_again() {
    for (on_screen, keys, want, blind) in [
        (
            "",
            "booj gox va|f dieenx ",
            "bộ gõ và diễn ",
            "bộ gõ vaf diễn ",
        ),
        ("", "ddeef ma|f tooi ", "đề mà tôi ", "đề maf tôi "),
        ("", "vaf pha|an tichs ", "và phân tích ", "và phaan tích "),
        ("", "tuwf cu|r ", "từ củ ", "từ cur "),
        ("chỉnh chu vai", "<f ", "chỉnh chu và ", "chỉnh chu vaf "),
        (
            "chỉnh chu phai",
            "<an ",
            "chỉnh chu phân ",
            "chỉnh chu phaan ",
        ),
        // marks already on screen can change
        ("viết tiến", "<<ens ", "viết tiến ", "viết tién "),
        // a new word after a space has nothing to take up
        ("mình đi x", "<vaf ", "mình đi và ", "mình đi và "),
    ] {
        assert_eq!(with_clicks(on_screen, keys, true), want);
        assert_eq!(with_clicks(on_screen, keys, false), blind, "{want}");
    }
}

/// A click before the last key of vieetj: việt was read from the screen with its tone, and the tone key only says it
/// again. It is no second press that takes the tone away
#[test]
fn a_tone_after_a_click_is_not_doubled() {
    for (keys, want) in [
        ("vieet|j ", "việt "),
        ("Tuyeet|j voiwf ", "Tuyệt vời "),
        ("cacs|s ", "các "),
        ("hocj|j ", "học "),
    ] {
        assert_eq!(with_clicks("", keys, true), want, "{keys}");
    }
}

/// Types keys at the place of | in a text that Vilex never saw, after a click there, then Enter. < is a backspace
fn click_into(on_screen: &str, keys: &str, tells: bool) -> String {
    let (before, after) = on_screen.split_once('|').unwrap();
    let mut a = App::at(None);
    let mut out: Vec<char> = before.chars().collect();
    a.forgetting("mouse click");
    a.press(Key::Other);
    for c in keys.chars() {
        let key = if c == '<' {
            Key::Backspace
        } else {
            Key::Char(c)
        };
        if a.needs_word(key) {
            let before: String = out.iter().collect();
            a.take_up(tells.then_some((before.as_str(), after)));
        }
        match (a.press(key), key) {
            (Some(edit), _) => edit.apply(&mut out),
            (None, Key::Char(c)) => out.push(c),
            (None, _) => {
                out.pop();
            }
        }
    }
    // Enter sends the message with the cursor still in the word
    if let Some(edit) = a.press(Key::Close) {
        edit.apply(&mut out);
    }
    out.iter().collect::<String>() + after
}

/// Reported by a user: a wrong word is hard to correct. A click into a finished word was no loss, so Vilex did not read
/// the word from the screen, and the letters typed there began a word of their own: ru, click, awr gave ruawr
#[test]
fn a_finished_word_can_be_corrected_after_a_click() {
    for (on_screen, keys, want) in [
        ("rất khó rua|", "wr", "rất khó rửa"),
        ("rất khó sưa|", "r", "rất khó sửa"),
        ("rất khó sữa|", "r", "rất khó sửa"),
        ("rất khó r|ửa", "<s", "rất khó sửa"),
        ("rất khó sũ|a", "<uwr", "rất khó sửa"),
        ("viêt| bị sai", "j", "việt bị sai"),
        ("tôi th|n thánh", "aaf", "tôi thần thánh"),
        ("ch|ng ta", "us", "chúng ta"),
        ("người n|y", "af", "người này"),
        ("va| nha", "f", "và nha"),
        // a new word right before another one
        ("tôi |đi học", "muoons ", "tôi muốn đi học"),
        ("tôi |mai", "ddi ", "tôi đi mai"),
        ("cho |anh", "vowj ", "cho vợ anh"),
        ("|anh", "vowj ", "vợ anh"),
        // English and code around the cursor stay
        ("the w|d", "or", "the word"),
        ("git com|t", "mi", "git commit"),
        // a new word inside or before others, as letters come one by one
        ("tôi |anh", "ddi ", "tôi đi anh"),
        ("|n", "aaf", "ần"),
        ("cla|Name", "ss", "className"),
        ("ten|Hang", "s", "tensHang"),
    ] {
        assert_eq!(click_into(on_screen, keys, true), want, "{on_screen}");
    }
    // the app does not tell: only the letters typed after the click are known
    assert_eq!(click_into("rất khó ru|", "awr", false), "rất khó ruawr");
    assert_eq!(click_into("rất khó ru|", "awr", true), "rất khó rửa");
}

/// Measured in Chrome and Firefox: in xin <b>cha</b> anh the space before the cursor becomes one that does not break with
/// the first letter. That looked like a hint that went away, and cacs stayed as typed
#[test]
fn a_space_that_does_not_break_is_still_a_space() {
    let mut a = App::at(None);
    let mut out: Vec<char> = "xin cha ".chars().collect();
    a.forgetting("mouse click");
    a.press(Key::Other);
    for c in "cacs ".chars() {
        let key = Key::Char(c);
        if a.needs_word(key) {
            let mut before: String = out.iter().collect();
            if out.len() > 8 {
                before.replace_range(7..8, "\u{a0}");
            }
            a.take_up(Some((&before, "anh")));
        }
        match a.press(key) {
            Some(edit) => edit.apply(&mut out),
            None => out.push(c),
        }
    }
    assert_eq!(out.iter().collect::<String>(), "xin cha các ");
}

/// Word drops the space at the end of pasted text, and then the next word came right after it: cà and phee gave capheef,
/// with the word that was there already turned back into keys
#[test]
fn a_word_on_screen_stays_when_the_next_one_joins_it() {
    for (on_screen, keys, want) in [
        ("cà|", "phee ", "càphê "),
        ("giao tận|", "noiw ", "giao tậnnơi "),
        ("nhà|", "cuar ", "nhàcủa "),
        ("đi|", "sang ", "đisang "),
        ("đặt|", "ddoof ", "đặtđồ "),
        ("cà|", "p", "càp"),
        ("cà|", "phe<e ", "càphe "),
        ("nhàn|", "<cuar ", "nhàcủa "),
        // letters and marks that do go on with the word
        ("hoà|", "ng ", "hoàng "),
        ("đi|", "eenj ", "điện "),
        ("đươ|", "ngf ", "đường "),
        ("mà|", "ts ", "mát "),
        ("sữa|", "r ", "sửa "),
    ] {
        assert_eq!(click_into(on_screen, keys, true), want, "{on_screen}{keys}");
    }
}

/// Types into an empty box after a click. The app tells its hint as text around the cursor until a letter comes, and
/// shows a letter only `late` keys after it was typed
fn type_over_hint(hint: (&str, &str), keys: &str, late: usize) -> String {
    let mut a = App::at(None);
    let mut out = vec![];
    let mut told = vec![(hint.0.to_string(), hint.1.to_string())];
    a.forgetting("mouse click");
    a.press(Key::Other);
    for c in keys.chars() {
        let key = Key::Char(c);
        if a.needs_word(key) {
            let (before, after) = &told[told.len().saturating_sub(1 + late)];
            a.take_up(Some((before, after)));
        }
        match a.press(key) {
            Some(edit) => edit.apply(&mut out),
            None => out.push(c),
        }
        told.push((out.iter().collect(), String::new()));
    }
    out.iter().collect()
}

/// Chrome and Firefox tell the hint of an empty chat box as text, before or after the cursor. The first word went on
/// with it and kept its keys: max nguồn
#[test]
fn the_hint_of_an_empty_box_is_no_text() {
    for hint in [
        ("Write a message", ""),
        ("Write a message", "\n"),
        ("", "Write a message"),
        ("", "How can I help you today?\n"),
        ("", "Nhập tin nhắn"),
    ] {
        for (keys, want) in [
            ("max nguoonf ", "mã nguồn "),
            ("quas ddi ", "quá đi "),
            ("vaanx gox ", "vẫn gõ "),
            ("nhaan ", "nhân "),
            ("toi ddi ", "toi đi "),
        ] {
            for late in 0..=1 {
                assert_eq!(type_over_hint(hint, keys, late), want, "{hint:?} {late}");
            }
        }
    }
}

/// VS Code tells of an empty box wherever its cursor is, and another app may leave out what follows it. That must not make Vilex forget what it typed there
#[test]
fn an_empty_answer_does_not_hide_known_text() {
    for told in ["", "$ tôi th"] {
        let mut a = App::at(None);
        let mut out: Vec<char> = feed(&mut a, "tooi thn").chars().collect();
        a.press(Key::Left);
        let last = out.pop();
        for c in "aaf".chars() {
            if a.needs_word(Key::Char(c)) {
                a.take_up(Some((told, "")));
            }
            match a.press(Key::Char(c)) {
                Some(edit) => edit.apply(&mut out),
                None => out.push(c),
            }
        }
        out.extend(last);
        assert_eq!(out.iter().collect::<String>(), "tôi thần");
    }
}

/// A click while typing, wherever it comes in the reported sentences, changes nothing
#[test]
fn a_click_that_moves_nothing_changes_nothing() {
    for (keys, want) in [
        (
            "ddaay laf vaasn ddeef maf tooi . Chuwx maf trong ddoanj vawn ",
            "đây là vấn đề mà tôi . Chữ mà trong đoạn văn ",
        ),
        (
            "chirnh chu vaf phaan tichs chuyeen saau ",
            "chỉnh chu và phân tích chuyên sâu ",
        ),
    ] {
        for at in 0..=keys.len() {
            let clicked = format!("{}|{}", &keys[..at], &keys[at..]);
            assert_eq!(
                with_clicks("", &clicked, true),
                want,
                "click before key {at}"
            );
        }
    }
}

/// Vim waits a moment after Esc, so the o that opens a line may come before Vim has told that keys are commands. It must
/// not join the next word: odd
#[test]
fn a_late_vim_starts_a_new_word() {
    let dir = std::env::temp_dir().join(format!("vilex-vim-app-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |text: &str| {
        std::thread::sleep(std::time::Duration::from_millis(30));
        std::fs::write(dir.join("vim.txt"), text).unwrap();
    };
    let mut a = App::at(Some(dir.clone()));
    write("text 0");
    assert_eq!(feed(&mut a, "hocj o"), "học o");
    write("commands 0");
    write("text 0");
    assert_eq!(feed(&mut a, "dd"), "đ");
    write("commands 0");
    assert_eq!(feed(&mut a, "dd"), "dd");
    // ZZ after Esc does not go on with bài on screen
    write("text 0");
    feed(&mut a, "baif");
    a.forgetting("arrow or other key");
    assert!(a.needs_word(Key::Char('Z')));
    a.escape();
    assert!(!a.needs_word(Key::Char('Z')));
    let _ = std::fs::remove_dir_all(dir);
}

/// Types keys into a box with a cursor. ← and → are arrow keys, < is a backspace, | is a pause of a second
/// and ^ is a short tap on Shift. The app in front does not tell what is before the cursor
fn with_arrows(app: &str, keys: &str) -> String {
    fn apply(edit: &Edit, out: &mut Vec<char>, at: &mut usize) {
        let start = *at - edit.delete;
        out.splice(start..*at, edit.insert.chars());
        *at = start + edit.insert.chars().count();
    }
    let mut a = App::at(None);
    a.enter_app(Some(FrontApp {
        id: app.into(),
        name: app.into(),
    }));
    let (mut out, mut at) = (vec![], 0);
    // when a tap on Shift takes effect if no second one follows
    let mut due = None;
    for c in keys.chars() {
        a.waited += if c == '|' { 1000 } else { 120 };
        if due.is_some_and(|due| a.waited >= due) {
            due = None;
            if let Some(edit) = a.switch_after_wait() {
                apply(&edit, &mut out, &mut at);
            }
        }
        let key = match c {
            '|' => continue,
            '^' => {
                a.mod_key(Mod::Shift, true);
                a.waited += 50;
                match a.mod_key(Mod::Shift, false) {
                    Some(Tap::Switch) => {
                        if let Some(edit) = a.switch() {
                            apply(&edit, &mut out, &mut at);
                        }
                    }
                    Some(Tap::Wait) => due = Some(a.waited + DOUBLE_MS as u128),
                    _ => {}
                }
                continue;
            }
            '←' => Key::Left,
            '→' => Key::Right,
            '<' => Key::Backspace,
            c => Key::Char(c),
        };
        match (a.press(key), key) {
            (Some(edit), _) => apply(&edit, &mut out, &mut at),
            (None, Key::Char(c)) => {
                out.insert(at, c);
                at += 1;
            }
            (None, Key::Backspace) if at > 0 => {
                at -= 1;
                out.remove(at);
            }
            (None, Key::Left) => at = at.saturating_sub(1),
            (None, Key::Right) => at = (at + 1).min(out.len()),
            _ => {}
        }
    }
    out.iter().collect()
}

/// Going back with the arrow keys and returning keeps the word: và came out as vaf
#[test]
fn arrow_keys_keep_the_word() {
    for (keys, want) in [
        ("va←→f ", "và "),
        ("tooi va←←→→f ddi ", "tôi và đi "),
        ("ddi hocj←←←→→→ baif ", "đi học bài "),
        ("tooi ddi←→< ", "tôi đ "),
        // typing in the middle changes only what was typed there
        ("banj ←←←tr", "btrạn "),
        ("nam←vieetj ", "navieetj m"),
        // a wrong letter or mark in a finished word, with the rest of the word after the cursor
        ("tooi thaanf ←←<aaf", "tôi thần "),
        ("vieejc ←←<eej", "việc "),
        ("vaaxn raats khos rwar ←←←<s", "vẫn rất khó sửa "),
        ("nguwowfi ←←<<uwowf", "người "),
        // going past either end loses the word, and the letters that follow stay as typed
        ("va→f ", "vaf "),
        ("va←←←→→f ", "vaf "),
    ] {
        assert_eq!(with_arrows("notepad.exe", keys), want, "{keys}");
    }
}

/// JetBrains apps open Search Everywhere on Shift twice, and the word before the cursor must stay as it is.
/// One tap still changes it, a moment later or together with the next key
#[test]
fn shift_twice_belongs_to_jetbrains_apps() {
    for app in [
        "pycharm64.exe",
        "com.jetbrains.intellij.ce",
        "jetbrains-idea",
        "com.google.android.studio",
    ] {
        for (keys, want) in [
            ("vaf|^^|", "và"),
            ("vaf|^^| ddi ", "và đi "),
            ("vaf|^^|^|", "vaf"),
            ("vaf|^|", "vaf"),
            ("vaf|^ ddi ", "vaf đi "),
            ("vaf|^<", "va"),
        ] {
            assert_eq!(with_arrows(app, keys), want, "{app} {keys}");
        }
    }
    // elsewhere the word changes at once
    assert_eq!(with_arrows("notepad.exe", "vaf|^"), "vaf");
    assert_eq!(with_arrows("notepad.exe", "vaf|^^"), "và");
}

/// Someone who types fast is quicker than Vim: the d after Esc and o comes before Vim says that it takes text
#[test]
fn waits_for_a_late_vim() {
    use std::{fs::write, thread, time::Duration};
    let dir = std::env::temp_dir().join(format!("vilex-vim-late-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("vim.txt");
    let mut a = App::at(Some(dir.clone()));
    write(&file, "insert 0").unwrap();
    assert_eq!(feed(&mut a, "hocj "), "học ");
    a.escape();
    // Vim keeps Esc until the next key, then tells both modes at once
    assert_eq!(feed(&mut a, "o"), "o");
    let vim = thread::spawn(move || {
        thread::sleep(Duration::from_millis(40));
        write(&file, "commands 0").unwrap();
        write(&file, "insert 0").unwrap();
    });
    assert_eq!(feed(&mut a, "dd"), "đ");
    vim.join().unwrap();
    // Vim holds Esc and o until the first d
    a.escape();
    assert_eq!(feed(&mut a, "od"), "od");
    std::fs::write(dir.join("vim.txt"), "commands 0").unwrap();
    std::fs::write(dir.join("vim.txt"), "insert 0").unwrap();
    let edit = a.press(Key::Char('d')).unwrap();
    assert_eq!((edit.delete, edit.insert.as_str()), (1, "đ"));
    // Esc only closed a list and Vim stayed in Insert mode: i passes as it is, and typing goes on after a short wait
    a.escape();
    assert_eq!(feed(&mut a, "i"), "i");
    assert_eq!(feed(&mut a, "dd"), "đ");
    let _ = std::fs::remove_dir_all(dir);
}

/// A Vim over SSH tells its mode in the title of the terminal, and on a slow connection it does so late
#[test]
fn vim_on_another_computer() {
    let says = |title: &str| TITLE.set(Some(title.into()));
    let app = |id: &str| {
        Some(FrontApp {
            id: id.into(),
            name: id.into(),
        })
    };
    let mut a = App::at(None);
    a.vim.title = || TITLE.with_borrow(Clone::clone);
    a.enter_app(app("mintty.exe"));
    says("a.txt (~/work) - VIM vim:commands");
    assert_eq!(feed(&mut a, "dd"), "dd");
    // no answer at all: hocj is text after a short wait
    assert_eq!(feed(&mut a, "o"), "o");
    assert_eq!(feed(&mut a, "hocj"), "học");
    // the answer comes in the middle of a word
    says("a.txt (~/work) - VIM vim:insert");
    assert_eq!(feed(&mut a, " bai"), " bai");
    let edit = a.press(Key::Char('f')).unwrap();
    assert_eq!((edit.delete, edit.insert.as_str()), (2, "ài"));
    // after Esc the title is late as well
    a.escape();
    assert_eq!(feed(&mut a, "dd"), "dd");
    says("a.txt (~/work) - VIM vim:commands");
    assert_eq!(feed(&mut a, "dd"), "dd");
    // Vim ended
    says("user@server: ~");
    assert_eq!(feed(&mut a, "dd"), "đ");
    // a web page may say anything
    says("vim:commands");
    a.enter_app(app("chrome.exe"));
    assert_eq!(feed(&mut a, "dd"), "đ");
}

/// Esc, then o and text, all before the title follows
#[test]
fn slow_titles_do_not_split_a_word() {
    let says = |title: &str| TITLE.set(Some(title.into()));
    let mut a = App::at(None);
    a.vim.title = || TITLE.with_borrow(Clone::clone);
    a.enter_app(Some(FrontApp {
        id: "mintty.exe".into(),
        name: "mintty".into(),
    }));
    says("vim:insert");
    assert_eq!(feed(&mut a, "tooi"), "tôi");
    a.escape();
    assert_eq!(feed(&mut a, "o"), "o");
    assert_eq!(feed(&mut a, "ho"), "ho");
    says("vim:commands");
    assert_eq!(feed(&mut a, "c"), "c");
    says("vim:insert");
    let edit = a.press(Key::Char('j')).unwrap();
    assert_eq!((edit.delete, edit.insert.as_str()), (2, "ọc"));
}

/// The settings window adds shorthand, and the input method uses it from the next key on
#[test]
fn shorthand_from_the_settings_window() {
    let d = std::env::temp_dir().join(format!("vilex-go-tat-{}", std::process::id()));
    let mut a = App::at(Some(d.clone()));
    assert_eq!(feed(&mut a, "vn "), "vn ");
    let mut c = Config::at(Some(d.clone()));
    assert!(c.add_shorthand(" vn ", "Việt\tNam\n"));
    assert!(c.add_shorthand("ko", "không"));
    let long = "a".repeat(301);
    for (short, text) in [
        ("", "x"),
        ("x", ""),
        ("x y", "z"),
        ("x@", "z"),
        ("x", " \t"),
        ("aaaaaaaaaaaaaaaaaaaaa", "x"),
        ("x", &long),
    ] {
        assert!(!c.add_shorthand(short, text), "{short}");
    }
    c.save_shorthand();
    assert!(a.sync() && !a.sync());
    assert_eq!(feed(&mut a, "ko owr vn "), "không ở Việt Nam ");
    // a changed word is saved without touching the list
    feed(&mut a, "mix ");
    assert!(a.switch().is_some());
    a.press(Key::Close);
    assert_eq!(Config::at(Some(d.clone())).shorthand.len(), 2);

    // typed in the window of Vilex, vn is already Việt Nam when it gets here
    assert!(c.add_shorthand("Việt Nam", "Việt Nam!"));
    let list = |c: &Config| c.shorthand.clone();
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    let want = [pair("ko", "không"), pair("vn", "Việt Nam!")];
    assert_eq!(list(&c), want);

    // English typing leaves the keys alone
    a.toggle(Item::On);
    assert_eq!(feed(&mut a, "ko "), "ko ");
    let _ = fs::remove_dir_all(d);
}

#[test]
fn a_shortcut_of_your_own() {
    let d = std::env::temp_dir().join(format!("vilex-phim-{}", std::process::id()));
    let mut a = App::at(Some(d.clone()));
    let alt = Held {
        alt: true,
        ..Held::default()
    };
    let z = if cfg!(target_os = "macos") { 6 } else { 44 };
    let ctrl_shift = |a: &mut App| {
        a.waited += 1000;
        a.mod_key(Mod::Ctrl, true);
        a.mod_key(Mod::Shift, true);
        let tap = a.mod_key(Mod::Shift, false);
        a.mod_key(Mod::Ctrl, false);
        tap
    };
    assert_eq!(ctrl_shift(&mut a), Some(Tap::Toggle));
    assert_eq!(a.press_shortcut(alt, z), None);
    assert_eq!(
        a.label(Item::English),
        "English, không thêm dấu (Ctrl+Shift)"
    );

    let mut c = Config::at(Some(d.clone()));
    c.shortcut = Shortcut::parse("alt+z").unwrap();
    c.save();
    assert!(a.sync());
    assert_eq!(ctrl_shift(&mut a), None);
    assert_eq!(a.press_shortcut(alt, z), Some(Press::Toggle));
    assert!(a.label(Item::English).ends_with("+Z)"));
    a.release_key();
    // paused: the app gets the key
    a.toggle(Item::Pause);
    a.waited += 1000;
    assert_eq!(a.press_shortcut(alt, z), None);
    a.toggle(Item::Pause);

    c.shortcut = Shortcut::Off;
    c.save();
    assert!(a.sync());
    assert_eq!(ctrl_shift(&mut a), None);
    assert_eq!(a.press_shortcut(alt, z), None);
    assert_eq!(a.label(Item::English), "English, không thêm dấu");
    let _ = fs::remove_dir_all(d);
}

/// Ctrl changes words, and Ctrl+Space is the shortcut: releasing Ctrl after it changes no word
#[test]
fn a_shortcut_with_the_switch_key() {
    let mut a = App::at(None);
    a.config.ctrl_switch = true;
    a.config.shortcut = Shortcut::parse("ctrl+space").unwrap();
    let ctrl = Held {
        ctrl: true,
        ..Held::default()
    };
    let space = if cfg!(target_os = "macos") { 49 } else { 57 };
    feed(&mut a, "mix ");
    a.waited += 1000;
    a.mod_key(Mod::Ctrl, true);
    assert_eq!(a.press_shortcut(ctrl, space), Some(Press::Toggle));
    assert_eq!(a.mod_key(Mod::Ctrl, false), None);
}

/// Types keys in an app on macOS, where * repeats the key before it. An app that lists accents shows no more letters
fn with_repeats(keys: &str, lists_accents: bool) -> String {
    let mut a = App::at(None);
    let mut out: Vec<char> = vec![];
    let mut last = ' ';
    for c in keys.chars() {
        if c == '*' {
            let blocked = a.repeat(Key::Char(last)) == Some(true);
            if !blocked && !lists_accents {
                out.push(last);
            }
            continue;
        }
        last = c;
        if a.needs_word(Key::Char(c)) {
            let before: String = out.iter().collect();
            a.take_up(Some((&before, "")));
        }
        match a.press(Key::Char(c)) {
            Some(edit) => edit.apply(&mut out),
            None => out.push(c),
        }
    }
    out.iter().collect()
}

/// On macOS và came out as vaf when a was held until it repeated, because the app dropped letters that Vilex counted
#[test]
fn a_held_letter_does_not_spoil_the_word() {
    for (keys, want) in [
        ("va***f ", "và "),
        ("qua**s vaf ", "quá và "),
        ("pha*amr cha**ats ", "phẩm chất "),
        // the mark itself is held
        ("vaf*** ", "và "),
        ("phaamr** chaats* ", "phẩm chất "),
        ("dd**i ", "đi "),
    ] {
        assert_eq!(with_repeats(keys, true), want, "{keys}");
    }
    // where a held letter really repeats, all of them stay
    assert_eq!(with_repeats("ha*** ", false), "haaaa ");
    assert_eq!(with_repeats("vaf*** ", false), "và ");
}

#[test]
fn a_repeat_is_an_ordinary_key_when_vilex_is_off() {
    let mut a = App::at(None);
    assert_eq!(a.repeat(Key::Backspace), None);
    assert_eq!(a.repeat(Key::Char(' ')), None);
    a.toggle(Item::On);
    assert_eq!(a.repeat(Key::Char('a')), None);
}
