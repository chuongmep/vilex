# Developing Vilex

For anyone who wants to change the code, build it or repeat the measurements. How to install and use Vilex is in the [README](../README.md).

## In this repo

| Folder | Contents |
| --- | --- |
| core | The Rust core, with no external libraries. src/typer is the typing layer shared by the web page and the three systems, src/engine guesses words, syl.rs holds the syllable rules, model.rs reads the model, api.rs is the wasm entry point, sim.rs and bin/bench.rs are for measuring, bin/train.rs is for training |
| desktop | The installable input method for Windows, macOS and Linux. src/app is the shared part, src/windows, src/macos and src/linux connect to each system, src/ui and ui/settings.html are the window |
| tsf | The text service that types in VS Code on Windows, a DLL inside vilex.exe. It uses the windows crate |
| cai.sh, cai.ps1 | The one-command installers, also embedded in the app for the Update button in desktop/src/update.rs |
| model | ship.bin (the 4 MB model), vilex_core.wasm (the built core), nhat-loi-cu.wasm (the Japanese core and older typing methods for comparison) |
| docs | Comparison, model, 30 problems and images |
| paper | The paper (vilex.tex, vilex.pdf) and the experiment code |
| page | The demo page. The code is in page/js, with no build step. The .txt files are base64 copies of the model and the wasm |
| tests | Checks for the web page and the layout of the settings window, run with Bun. Shared code is in tests/helpers. Tests for the typing layer are in core/tests |
| results | Measurements on held-out text |

## Which file to open

| To change | Open |
| --- | --- |
| Word guessing parameters | core/src/engine/params.rs |
| English words that share keys with Vietnamese ones, special word lists | core/src/engine/lexicon.rs |
| Rules for reading the Telex and VNI keys of a word | core/src/engine/readings.rs |
| Choosing words by the whole sentence | core/src/engine/decode.rs |
| Cursor, backspace, undo, end of word | core/src/typer/mod.rs |
| Names in program code, such as var, char and param | CODE_NAMES and NAMES_BESIDE_CODE in core/src/engine/lexicon.rs, core/src/typer/code.rs |
| Names of developer tools, such as jira and json | TOOL_NAMES in core/src/engine/lexicon.rs |
| Tapping Shift to change a word | core/src/typer/choices.rs |
| Shorthand: when a short word becomes its text | core/src/typer/shorthand.rs |
| The shortcut that turns Vietnamese on or off | desktop/src/app/shortcut.rs, and taps.rs for Ctrl+Shift |
| Keys the desktop app receives and text it sends | desktop/src/app/mod.rs |
| Vim and Neovim: the plugin, and reading the mode it writes to a file or to the window title | desktop/src/app/vilex.vim, desktop/src/app/vim.rs |
| Settings file and remembered words | desktop/src/app/config.rs |
| Keyboard hook on Windows, event tap on macOS | desktop/src/windows/keyboard.rs, desktop/src/macos/keyboard.rs |
| Which box has the cursor on Windows, apps run as administrator | desktop/src/windows/password.rs, desktop/src/windows/admin.rs |
| VS Code on Windows: when the text service types, adding and removing it | desktop/src/windows/service.rs |
| VS Code on Windows: what each key does to the word | tsf/src/service.rs |
| Settings window | desktop/ui/settings.html, settings.css, settings.js and settings-text.js (text in both languages) |
| Typing box on the web page | page/js/typing-box.js |
| Text, figures and tables on the web page | page/index.html, page/js/content.js, then add the English version to page/js/english.js |
| On-screen keyboard and self-test on the web page | page/js/keyboard.js, page/js/self-test.js |

## Formatting

Rust uses rustfmt, configured in rustfmt.toml. JavaScript, HTML, CSS and JSON use Prettier, configured in .prettierrc.json. Run these before committing:

```
(cd core && cargo fmt)
(cd desktop && cargo fmt)
(cd tsf && cargo fmt)
(cd paper/experiments && cargo fmt)
bun install                # first time only, for Prettier and jsdom. Get Bun at https://bun.sh
bun run format
```

## Building the desktop app

```
cd desktop
cargo build --release      # Windows, Linux. Linux needs the libibus-1.0-dev package
./linux/setup.sh           # Linux: build and install
./macos/package-app.sh     # macOS: creates target/Vilex.app
./macos/package-dmg.sh     # macOS: creates vilex-macos.dmg, drag Vilex into Applications to install
./linux/package-deb.sh     # Linux: creates vilex-linux-x64.deb, double-click to install. Needs dpkg-deb
```

Why it is built this way: a keyboard hook on Windows and an event tap on macOS need only one process, and nobody has to install anything as administrator. TSF, the way Windows has for input methods, loads a DLL into every app. In a test on the same cases it was better than the hook only in VS Code, about the same in Firefox and Word, and worse in Edge, Windows Terminal, Notepad and Notepad++. So Vilex uses it only in VS Code, and only when the user asks for it.

To put the service for VS Code into vilex.exe on Windows, build it first. Without VILEX_TSF, vilex.exe builds as before and the menu item is missing:

```
cd tsf
cargo build --release
set VILEX_TSF=%CD%\target\release\vilex_tsf.dll
cd ..\desktop
cargo build --release
```

## The text service for VS Code

VS Code tells the keyboard hook nothing about its text, so a click into an old word could not correct it. It does tell a text service.

- The menu item runs vilex.exe as administrator with --them-vscode or --go-vscode. That puts the DLL and the model into a folder of their own under C:\Program Files\Vilex, where only administrators may write, and registers it. A new version of Vilex goes on with the old DLL until the user chooses the item again, which then says update.
- Windows loads the DLL into every app once Vilex starts, but it does nothing outside VS Code, VS Code Insiders, VSCodium, Cursor and Windsurf.
- The hook sees each key first and tells the service, by a message to its hidden window, whether to type (follow in desktop/src/windows/service.rs, on_message in tsf/src/talk.rs). It does so only while Vietnamese is on and the cursor is in an editor. In the terminal inside VS Code, in other boxes and when the service is missing, the hook types as before. When Vilex quits, the service stops.
- The service reads the same settings, changed words and shorthand as the desktop app (tsf/src/settings.rs).
- The word being typed is a composition, shown with an underline. VS Code ignores a click while there is one, so it ends after 100 ms without a key and opens again when the word goes on.
- Brackets, quotes, periods and the like go to VS Code as normal keys, so that it closes brackets and lists suggestions. The letters after them wait until VS Code shows that key, usually a few milliseconds and 150 ms at most.
- VS Code hands no shortcuts to the service, so the hook announces them. After a shortcut that adds a cursor, and until a click, Esc twice, Ctrl+A, Ctrl+Home or Ctrl+End, the service does not read old words: a fix would change the text at the other cursors too.
- A service takes the place of a keyboard layout, so it works only with English (United States), layout US. With another layout the menu item says so.

## Building the core and the web page

Run the demo page locally, then open http://localhost:8000:

```
python3 -m http.server 8000 --directory page
```

Deploy the demo page to Cloudflare, configured in wrangler.jsonc:

```
bunx wrangler deploy
```

The commands that build the wasm and update the web page are in [docs/model.md](model.md#vilex_corewasm).

## Testing

```
(cd core && cargo test)
(cd desktop && cargo test)
echo 'hoom nay trowif muwa ' | desktop/target/release/vilex --thu
bun install                     # first time only, for jsdom
bun tests/web-bridge.mjs       # the bridge between the web page and the core
bun tests/web-page.mjs         # runs the whole demo page in jsdom
bun tests/ui-layout.mjs        # layout of the settings window, needs Edge or Chrome
bun run test                    # all three tests above
GO_TEST=/path/to/test-text/ bun tests/typing.mjs
```

tests/ui-layout.mjs opens Edge or Chrome headless and renders ui/settings.html with fake data at the two fixed sizes, 300x430 and 480x500. It covers two languages, three systems, four input methods, every update step, and empty, short and long word lists. Each state runs twice, the second time with the text stretched by 4%, because fonts on a real computer may render wider. The test fails when text overlaps, text spills out of its box, something lies outside the window, scrolling is needed to see everything, a box is missing text, or a button is smaller than 24x24. There are 920 states and none fail. Add CHI_TIET=1 to print every failing state, and BROWSER=... to choose the browser.

core/tests/many.rs generates more than 93,000 cases with a certain answer and 12,000 random key sequences. Together with the sets below it takes about 30 to 45 seconds. 28 cases still fail, all of them words with two readings, and this number may only go down. Another 13,297 ambiguous cases, such as xa, which can be xa, xã or xá, are counted separately. Results before and after the fixes are in [results/nhieu_ca.txt](../results/nhieu_ca.txt).

The same file also has these sets of sentences. The source text is in core/tests/anh_viet.txt, cap_do.txt and thuan.txt, and each added line gives hundreds of new cases:

- 18,058 sentences that mix English and Vietnamese, 85 still wrong. With guessing on, 114 are wrong. It was 78 and 107 before theme could be read as thêm: a few sentences here do mean a theme.
- 59,801 cases in seven levels, from two-syllable phrases to paragraphs in both languages with typos that are then fixed. This set includes the 18,058 sentences above. 99.989% of words are right, and the test fails if this drops below 99.9%.
- 50,000 cases in a single language: 25,000 all Vietnamese and 25,000 all English, each in five levels from two-word phrases to paragraphs with typos that are then deleted. The first run got 99.803% and 99.921% of words right, and after the fixes it is 99.993% and 99.978%. The remaining failures are mostly cow, car and hair at the start of a sentence or on their own, and mã read as max.
- 68,441 cases for the Telex and VNI methods when chosen on their own: typing in the chosen method must give all marks, while marks of the other method and English sentences must stay as typed. VNI has no failures. Telex still fails 30 cases, all of them keys with two readings such as queen, max and cow.

These sets run in the default mode, which means guessing off and the Mix method, except for the last one.

core/tests/vni.rs has 70,536 cases for the VNI method and runs in about two seconds. It checks every syllable typed with all marks, and above all changing marks. Typing vi2 then 1 must give ví, ma2 then 3 gives mả, and ma2 then 0 gives ma. The cases cover changing once or twice, before the space is typed, inside a word, inside a sentence, in capitals, after deleting and retyping, in the Mix method and through the system input layer. Before the fix this set had 27,448 failures. Now it has none, and it must stay that way. In the Mix method, text with a single vowel such as u23 or a12 is still read as a code. Words followed by a number from 10 to 50, such as win10, top10 and ba10, are real numbers, with 2,460 cases of their own. In the VNI method, the digit 0 only removes a tone when the word with that tone is a real syllable, so ba10 gives ba while win10 stays win10.

core/tests/phu.rs has 47,046 cases for areas the sets above do not cover: backspace and then ending the word, changing tones in Telex and removing them with z, the hoà and thuý style, moving the cursor back to an earlier word, tapping Shift through the full cycle and undoing, capitals and punctuation while changing tones, names with capitals inside the word, long words, and extra letters that are then deleted. The first run had 1,468 failures. All of them have been fixed and no failures are allowed now:

- Backspace and then ending the word. After typing đầu, deleting the u and pressing space, the result used to be ddaaf instead of đầ, because the raw keys worked out from the remaining letters do not form any syllable. The pair ươ also lost the horn of its ư, so trướ became truớ. Now, if you delete and type nothing more, the marked text you see is kept. Text without marks such as nghin is still decoded as usual, so it gives nghìn.
- Names with capitals inside the word. A VNI word with a single digit next to a name such as MacBook or ChatGPT used to fall back to its raw keys: bang2 MacBook gave bang2. Now names like these do not change the language of the sentence, so it gives bàng MacBook.

desktop/src/app/tests.rs adds 3,000 cases at the desktop layer: Ctrl+Shift in the middle of a sentence, Pause and resume, Enter finishing a word, and changing the input method in the middle of a sentence. tests/web-bridge.mjs has 6,000 cases for the web page bridge, with emoji, Chinese characters and characters outside the BMP between Vietnamese words, and also checks the cursor position in UTF-16. Neither set has any failures. Vietnamese attached directly to letters of another language, such as ban5日本, is counted separately because it has two readings.

core/tests/random.rs types 400 rounds of random keys, with Backspace, arrow keys and Shift taps, in every method. After each step the text that Vilex remembers must be the text in the app.

core/tests/community.rs replays 543 cases taken from bug reports of 35 other projects and from threads on voz.vn, listed with their reports in core/tests/community.txt. Each case runs in an input box and through the system layer. Of the 521 cases with one right answer, 501 are right and 20 are marked as failing. The other 22 have two sensible answers and are only printed. The test fails when another case breaks, and also when a marked case starts working, so the marks stay true. To see the table: cargo test --test community -- --nocapture

core/tests/spoken.rs types 84,540 cases of everyday conversation in about a minute. Every word gets one of the many key orders people really use: each mark key right after its letter, after the vowels or at the end of the word, đ early or late, and a wrong key now and then that is deleted at once. The text is 11,818 lines of [Everyday English Conversations by Lin Says](https://linsays.com) (CC BY 4.0, only the Vietnamese lines, in core/tests/conversations.txt), 242 hand-written spoken sentences and 42 lines of chat spelling. Telex and VNI are typed in the Mix method and in their own method. Of 1,043,412 words, 2,349 with one certain answer were wrong on the first run. Now 248 are, and this number may only go down:

- A single vowel typed with VNI, nearly always a capital (2,051 before, 198 now): U72 and O62 stayed as typed instead of Ừ and Ồ. They are words now, and at the start of a sentence so are U27, and A2, E6, O6, O7 and Y1 once the typist is known to use VNI. The rest are A2 and the like as the very first word in Mix, where nothing shows the style yet. A1, A4, U17, U23 and codes after a comma stay as typed.
- đ in chat spelling (now fixed): dc9 and dcd give đc, ddag and dag9 give đag, qtqdd gives qtqđ. The lists are LATE_BAR_FORMS, LATE_BAR_VNI and SHORT_FORMS.
- Marks nobody meant (93 before, 5 now): nghen gave nghẽn, Nora gave Nỏa, boong and xoong gave bông and xông. boong and xoong need a word such as tàu or nồi next to them, because bông and xông have the same keys.
- A period right before a closing single quote (now fixed): 'dduwowcj.' stayed as typed.
- One letter too many, then Backspace (now fixed): khoasm gave khoá, tranhh gave tảnh, contactlessv gave contactles. Deleting a letter that is no mark key now brings back the exact keys before it.
- Other words (41), such as ua3 alo and a single af after an English word. aj there is ạ now.

Another 230 words are Telex keys that are also an English word, such as max (mã) and queen (quên). It was 556 before these, there and theme were read as thế, thể and thêm next to Vietnamese words. They are counted apart. To see every wrong word: VILEX_LOI=loi.txt cargo test --test spoken -- --nocapture. To try your own sentences: VILEX_CAU=file.txt.

desktop/src/app/tests.rs replays 14 more reports about Enter, mouse clicks, Backspace, Shift and English mode. All of them pass. Bugs inside other apps and operating systems cannot be tested here.

Random typing on 1 January 2027 found these, all fixed and with tests in core/tests/typing.rs and desktop/src/app/tests.rs:

- A letter typed right after a period and then deleted: ddi.t and Backspace left ddi. on screen, because the letter had turned it into an address. Opened in word.rs now keeps what was there, and deleting all letters after the period brings đi. back.
- A wrong consonant that is then deleted: khoot shows khốt, and after Backspace, ng gave khống. The letters on screen stay, but the keys are khoo again, so it gives không.
- A punctuation mark after an arrow key had moved past the space: it went before the space.
- A tone typed before its vowel in Linux apps that get letters early (hand_over): bfa lost its à. Now only letters that start a word go early, and the r of tr.
- A click or a deletion inside a word that ends in c, ch, p or t, then its tone key: việt was read from the screen with its tone, and j took the tone away again. Word::repeats_tone ignores that key.
- A marked word on screen followed by another word without a space, as Word drops the space at the end of pasted text: cà and phee gave capheef, because a word read from the screen is worked on as keys. When the new letters make no syllable with it, Typer::stand_alone leaves the word as it is and reads them as a word of their own.
- A new word typed after a click in a rich text box: browsers turn the space before the cursor into one that does not break as soon as a letter comes, which looked like a hint that went away, and cacs stayed as typed. take_up in desktop/src/app/mod.rs reads both as the same space.
- Words in Markdown bold: \*\*Cos\*\* stayed as typed, because of pointers such as char \*\*var. See is_bold in code.rs.

With guessing off, a word typed without any mark stays as typed: chuong is chuong, not chương. It used to get marks whenever the keys on their own were no word, or when the word before suggested one: 378 syllables, such as nguoi, truoc and giup. The marked readings are still in the switch key list, and once one is chosen there it is used from then on. See Slot::offered in decode.rs and three tests in core/tests/typing.rs, one of which tries every syllable of the model.

Names in program code stay as typed. Those that are no Vietnamese word people type (param, props, argc, stderr) are in CODE_NAMES and stay everywhere. Those that are also a word (char is chả, var is vả, buf is bù) are in NAMES_BESIDE_CODE. They stay only when the line shows code: a bracket, an equals sign, a star or a slash next to the name, or a line with no Vietnamese that has code in it. Comments and strings count as text. core/src/typer/code.rs has these rules. Typed key by key on lines of open source code that were not used to write them, the share of lines that Vilex changed fell from 2.21% to 0.24% in C, from 5.76% to 0.80% in JavaScript, from 2.04% to 0.39% in Python and from 3.18% to 0.38% in shell scripts. Most of what is left are names such as max and car, and comments.

Names of developer tools whose keys give no Vietnamese word, such as jira (jỉa), jest and json, are in TOOL_NAMES. They stay as typed everywhere, in any capitals. Tools whose keys are a word people type, such as rust (rút), nest (nét), mongo (mông) and hono (hôn), are not in it.

Deleting a wrong letter after a very common English word gives that word back: Thisk and Backspace gives This, not Thí. Each Backspace still removes one letter on screen, and the word is decided when it ends. After a common Vietnamese word the text shown is kept, so nowi and Backspace is still nơ.

Acronyms such as GIF, URI and UPS stay as typed next to a word in small letters, see ACRONYMS_BESIDE_SMALL in lexicon.rs. On their own or in a line of capitals they are still GÌ, ỦI and ÚP. HUST, VIX, VAR and the others in ACRONYMS_NOT_IN_CAPITALS also stay on their own, because HÚT, VĨ and VẢ never stand alone. In a line of capitals they are still words. ASAP is always an acronym.

Short forms with đ from that round now work: ddc, ddt, sddt, d9c, D9T, HDDLDD and amounts of money such as 10.000d9. English next to them (the ddc file, install ddt, dd if=) and dates keep their letters. The word lists are SHORT_FORMS, ENGLISH_SHORT_FORMS and BEFORE_ENGLISH_NOUN in core/src/engine/lexicon.rs.

Foreign names whose keys give a syllable, such as Musk and Pari, are in FOREIGN_NAMES in lexicon.rs. A syllable the model has never seen, typed with a capital and with its marks late or changed, is read as a name too: Hamas, Trojan.

The single reports of that round work too: looongf, hijc, khphas, qcaos, horoo, nheree, a0 followed by Backspace, and codes such as e3e and e2e. Acronyms with the keys of a rare syllable, such as IMS and POS, are in ENGLISH_ACRONYMS. GIF, UPS and AIS are not, because gì, úp and ái are words people write in capitals. They are in ACRONYMS_BESIDE_SMALL.

Chat spelling: qas gives qá (quá without u), and so do qaf and qar. An English sentence keeps qas, and QAs and qa1 always stay as typed.

These 12 failing cases came from the second round of reports:

- ww typed for w (7): wwork, wwhat, qww and similar words keep both letters, for the same reason as ww below.
- Undoing a mark on a bare vowel (4): aaa, AAA, aww and E2200 keep every key.
- Deleting, then typing again (1): after thaaa and three Backspaces, aa shows thaa, not thâ, because thâ is an unfinished word. One more letter fixes it: thaan gives thân.

The 8 failing cases from the first round are left as they are, because a fix would cost more than it gives:

- torr and sess: dropping the last letter would also break names such as Kerr and Voss. Press Shift to get tor and ses.
- ww and cd ~/ww/: other input methods need ww to type w. In Vilex a single w already stays w.
- duowo and duowow: these are unfinished words. Full words such as luồng and lường are right.
- nhuwgx: nhữg is a slip for những and not a syllable, so the keys stay as typed.
- d9ot87: đot is not a syllable. Words that are, such as phôi87 and tôi2024, are right.

core/tests/typing.rs has 81 hard cases, 77 of them right today. The four that still fail are listed by name in the test, not hidden. Use plain cargo test, because cargo test --release fails to link when LTO is combined with cdylib.

English words inside a Vietnamese sentence that share keys with a Vietnamese word, such as docs and dóc, are handled in core/src/engine in three ways:

- The bound group in the HINTS table in lexicon.rs, which holds air, best, bots, docs, last, low, mix, ops, own, row, see, six and trust. The Vietnamese words that share their keys almost always go with a few familiar words, like ơn in cảm ơn. Next to a familiar word the Vietnamese word is chosen, next to any other word the English one is kept. Familiar words come from the model's pair table and from a hand-written list. To add a word, add one line to this table.
- Very rare syllables, such as pút from puts, are also chosen only next to a familiar word.
- English words that need a tone typed over another to become Vietnamese, such as cars giving cá, lean towards English.

Vietnamese words that can stand freely, such as mã, cả, tô, cát and hải, still take priority. That is why max, car, too, cats and hair inside a Vietnamese sentence still need a tap on Shift.

The text used for measuring and training is not in the repo because each source has its own license.

## Running the paper's experiments again

```
cd paper/experiments
cargo run --release --bin vilex-experiments -- ../../model/ship.bin /path/to/text.txt
cargo run --release --bin english -- ../../model/ship.bin /path/to/english.txt
python3 information.py /path/to/vi_full.txt ../../core/src/syl.rs
cd .. && latexmk -pdf vilex.tex
```

text.txt has one sentence per line, without punctuation. vi_full.txt comes from FrequencyWords, the 2018 version. Existing results are in results/ablation_test.txt, ablation_dev.txt and information.txt.

## Where settings are stored

The window is a separate process of the same executable and only lives while it is open. The settings (cai-dat.txt) and the words you changed yourself (tu-da-doi.txt) are in the vilex folder under %APPDATA%, ~/Library/Application Support or ~/.config.

go-tat.txt in the same folder is the shorthand list: one short word, a tab and its text on each line. A word becomes its text when a space, Enter, Tab or sentence punctuation ends it, and only when it stands alone, so code and addresses keep their letters. The keys or the text on screen may match. Another case works too, but not for text with symbols such as an email address. The text and the short word are the choices of the switch key, and neither goes to tu-da-doi.txt. Backspace after the text deletes its letters one by one. On Linux, letters that may still become shorthand are not handed to the app early (may_be_shorthand), or they could no longer be replaced. core/tests/shorthand.rs has the cases. Nothing is replaced while typing English.

The line phim-bat-tat in cai-dat.txt is the shortcut that turns Vietnamese on or off: ctrl+shift, a combination such as alt+z, or tat for none. Keys are named by their place on a US keyboard. A letter with only Ctrl or Cmd is refused, because apps need those, and so is Alt+F4. The key does not reach the app. On Windows Vilex then presses a key without a meaning (VK_NOTHING), because an app that sees Alt go down and up alone opens its menu. While Vilex is paused the app gets the shortcut.

thoi-quen.txt in the same folder holds one word, telex or vni: how you type marks. It lets A2 give À as the very first word after a restart for someone who types VNI. It is written only when that changes and never holds keys or text.

A tap on Shift counts only when Shift goes down at least 200 ms after the last key (MIN_PAUSE_MS in desktop/src/app/taps.rs and page/js/key-capture.js). The little finger that types a rests above the left Shift, and a brush while typing on turned mà back into maf.

JetBrains apps and Android Studio open Search Everywhere on Shift twice and Run Anything on Ctrl twice, when both presses come within 300 ms. In those apps (JETBRAINS_APPS in desktop/src/app/taps.rs) Vilex waits 330 ms after a tap before it changes the word, and leaves the word alone when a second press comes. If a key comes first, the word changes together with that key. macOS tells the app identifier, Windows the executable name. On Linux Vilex reads the window class through X11, and only for XIM apps, which these are.

On Windows these apps also throw away keys that arrive while they look up what a backspace does (EventStealer.java in the IntelliJ source). The letters after it, or the next backspace, then get lost: đi became i, and with a pause only before the letters, học became hoọc. It also happens with no input method running. So there Vilex waits 20 ms after every backspace (AFTER_BACKSPACE in desktop/src/windows/keyboard.rs). Other apps still get everything in one go.

The left and right arrow keys keep the word: Vilex follows the cursor inside the text it typed, so va, left, right, f gives và. A letter typed anywhere but the end starts a new word, and going past either end forgets the text. In the address bar of a browser, and in Spotlight on macOS, an arrow key forgets the word at once, because a selected suggestion makes the cursor jump by another amount.

On Linux, Vilex used to keep the last words as underlined temporary text inside the app. Kate lost them when the window changed, and programs that wait for one key, such as less, got it late. Now it hands letters over at once and fixes them in place where that is safe. Target::way in desktop/src/linux/target.rs chooses, from the client name that IBus 1.5.27 or later gives and from what the app reports:

| App | How a word is fixed |
| --- | --- |
| GTK 3 and GTK 4 apps that report the text around the cursor, such as Mousepad, Geany and Text Editor | ibus_engine_delete_surrounding_text, then the new text |
| Qt apps, such as Kate, FeatherPad, TeXstudio and Konsole | forwarded backspaces, then the new text |
| GTK terminals such as Xfce Terminal, Kitty, and foot on GNOME with Wayland | DEL characters in front of the new text |
| Alacritty on GNOME with Wayland | forwarded backspaces, then the new text |
| XIM apps (xterm, Alacritty, Java), Electron, Chrome, Edge, Firefox, LibreOffice without GTK, other apps on Wayland, and everything on an older IBus | temporary text as before |

Kate and TeXstudio add the closing bracket themselves and step over it only when the key arrives as a key. So when a bracket or quote also changes the word before it, Vilex sends only the word and lets the app have the key (without_key in desktop/src/linux/engine.rs). In apps with temporary text, Vilex does the same when the app tells that this bracket already follows the cursor (step_over).

On GNOME with Wayland, IBus calls every app gnome-shell, and says only that a box belongs to a terminal. The terminals need different ways: Alacritty pastes text of more than one letter, so its shell shows DEL characters instead of deleting, and VTE handles a forwarded backspace after the text that came later. Two texts sent at once do not help, as GNOME keeps only the last one. So way_in_terminal looks at which terminals are running and keeps the temporary text unless one way is right for all of them. To support another terminal, try it and add its name there.

The last group stays because a forwarded backspace there can arrive after the next key: in xterm it lost letters even at normal speed. In XIM apps and in code editors made with Electron, first consonants that no later key can change (all but d and w) are handed over at once, so less gets its q and the suggestion list of VS Code opens while typing. Firefox, and Quill in every browser, reset the input method after each letter they get, which made giaf come out as gìa, so browsers and all other apps in this group get only finished words, as before. Target::takes_letters_early holds the list. Typer::hand_over in core/src/typer/system.rs decides this, and core/tests/spoken.rs checks that the result is the same as without it.

In XIM apps, Electron code editors, browsers and most apps on GNOME with Wayland, a left or right arrow key puts the temporary text in the app, but Vilex remembers the word. When a mark key comes at the end of the word:

- On GNOME with Wayland, the app deletes when told so, in order with the text. Vilex does this only if the app told the text before the cursor after the last arrow key. The terminal of VS Code does not, so there the word stays as it was.
- In browsers and Electron editors on X11, Vilex presses Backspace, waits 40 ms (AFTER_BACKSPACE_MS in desktop/src/linux/engine.rs) and then sends the new letters, because these apps handle the Backspace later than the text. Keys typed during the wait join the waiting text.
- XIM apps change the order of keys that come together, so there the Backspace keys go one by one, 20 ms apart, and the wait is 80 ms. Alacritty also leaves the latest key in its queue until another one comes, so Vilex sends one more release of Backspace (on_nudge), and it now and then gives the Backspace back to Vilex (ECHO).

Firefox resets the input method after every key, so there Vilex compares the text before the cursor with the word instead of forgetting it. The address bar of Edge and Chrome loses the cursor for a moment at each arrow key (blinks). Target::changes_after_arrows holds the list: elsewhere the word stays as it was, because an app that ignores the Backspace would show the word twice.

A program in xterm or Alacritty may wait for one key, as in read -n1. When a vowel or y is the first letter after Enter and no key comes for 300 ms, Vilex hands it over, and it can still change for 1.5 seconds (on_alone).

To find out why a word was left with its raw keys on macOS, such as vaf for và, create an empty chan-doan.txt in that folder. Vilex then adds the UTC time and the reason each time it forgets a word that is being typed (mouse click, shortcut, other key, settings change), when the system pauses the event tap, when the input source changes and when the switch key changes a word or is ignored. It also notes how long after such a loss, or after deleting text it did not see, the next letter came: pha, a click, then an leaves phaan, because Vilex no longer knows the pha on screen. It never writes keys or text, stops at 64 KB, and writes nothing once the file is deleted.

When a letter goes on with such a word, Vilex on macOS first reads the last 64 characters before the cursor and 16 after it from the screen (text_around in desktop/src/macos/focus.rs) and takes the word up again (take_up in desktop/src/app/mod.rs), so a click between va and f still gives và. It does this only right after a loss or for the first letters after a click, a shortcut or an arrow key, never while typing normally, and keeps the text in memory only, like the text it typed itself. An empty chat box in Chrome or Firefox may tell its hint, such as Write a message, as if it were text. So when that first letter joins other letters, Vilex looks again at the next letters: if the text went away as soon as a letter came, it was a hint and the word stands alone (Doubt in desktop/src/app/mod.rs). Chrome and apps built with Electron, such as Claude, answer only after a program asks for the role of the app (AXRole), and then need about 50 ms. Vilex asks at the first such letter after the app starts and waits for the answer once, at most 200 ms, before that key goes on. It never sets AXEnhancedUserInterface, which tells apps that a screen reader is running. Firefox reads out a page only if the page was opened, focused or changed after such a question, so Vilex asks each time Firefox comes to the front while Vietnamese typing is on, every 0.1 seconds for about ten seconds, because a Firefox that is still starting may answer before it reads out pages (wake_firefox in desktop/src/macos/focus.rs). When Firefox was open before Vilex started, its page answers after you switch to another app and back.

So a click into a finished word is enough to correct it. In the middle of a word Vilex can only change what is before the cursor, so it looks for a Vietnamese syllable that ends with the letters after it (fit_after in core/src/typer/mod.rs): th, then aaf before the n gives thần. Letters that make no such syllable stay as typed, because they may be code or English. A space or Enter there leaves both as they are. Linux gets both sides of the cursor from IBus in apps where Vilex fixes letters in place. Windows reads both sides of the cursor through UI Automation (desktop/src/windows/text.rs). The thread that looks for password boxes asks the app, and the keyboard hook waits for the answer once, at most 100 ms, because Windows removes a hook that takes over 300 ms. Edit and RichEdit boxes of older programs and Notepad++ tell nothing there, so the same thread asks them by window messages (windows/classic.rs). Without an answer in time, the letters stay as typed. Hints in empty boxes must not count as text: browsers report a hint that a page draws with CSS, as many chat boxes do, as text before the cursor, so the last letter must touch the cursor on the screen (touches_letter). VS Code and boxes with a label report the hint after the cursor, so Vilex takes up nothing when no text comes before it. In standard dialogs such as Save, a folder right before the cursor does not count (starts_file_name in windows/keyboard.rs): after pasting C:\work\, the letters cos start a file name and give có, while elsewhere letters after a path stay as typed. The editor of VS Code tells its text to neither UI Automation nor the Accessibility of macOS, so there it works after the arrow keys within text that Vilex typed, not after a click. On Windows the text service described above takes care of that.

The window has no system title bar on Windows and macOS: the minimize button, the close button and the drag area are in ui/settings.html.

| System | Window | File |
| --- | --- | --- |
| Windows | WebView2, built into Windows 10 and 11. If it is missing or too old, Vilex opens Edge or Chrome instead, with the browser's own frame | windows/window.rs |
| macOS | WKWebView | macos/window.rs |
| Linux | Chrome or the default browser, with the browser's own frame | ui/browser.rs |

When it borrows a browser, Vilex uses its own profile and turns extensions off, so that extension icons do not get into the window. This profile is in %LOCALAPPDATA%\Vilex, ~/.cache/vilex, or Chromium's snap folder.

On Windows, after opening the page Vilex watches the screen for ten seconds. If the page does not appear, it closes that window and opens a browser instead. Each step is logged to %LOCALAPPDATA%\Vilex\cua-so.txt, without any text you type.

The window frame on Windows was tested in Wine with a fake WebView2 and on one real Windows 11 computer. The first version on the real computer showed only red, and the fixed version displays correctly. The layout at both window sizes is checked by tests/ui-layout.mjs.

Turn off in this app adds a line bo-qua=name to cai-dat.txt: the executable name in small letters on Windows, such as photoshop.exe, and the bundle identifier on macOS. App::enter_app in desktop/src/app/mod.rs is told whenever another app comes to the front. The taskbar and the Vilex menu do not count, so the menu acts on the app before them, and typing always works in Vilex's own window. IBus does not tell which app is in front, so Linux does not have this item.

Apps that show another computer, listed in desktop/src/app/remote.rs, are off from the start. They pass on keys, not text, and a second Vilex on the other computer reads the backspaces and letters of each fix as typing. Replaying the keys and fixes of a first Vilex, with each inserted text as the key a, into a real Remote Desktop session with Vilex running in Word turned tôi đang gõ tiếng việt into ta âng ga ta via. Turning Vilex on in such an app adds a line van-go=name. A new remote app needs its name in that list.

Windows App on a Mac can send characters instead of keys (Connections, Keyboard Mode, Unicode). Windows then reports the key code VK_PACKET with the character in the scan code. Vilex takes these as typing, unless they are marked as injected: a password manager or a script sends finished text that way. See remote_char in desktop/src/windows/keyboard.rs.

The input method is stored under the key kieu-go (mix, telex, vni) in cai-dat.txt. English is not a method of its own but bat=0, so Ctrl+Shift always returns to the method you last used.

On macOS, the Accessibility permission belongs to the exact build it was granted to. On every launch Vilex compares its executable with the previous one (ban-da-mo.txt). If it is a new build without the permission, Vilex removes its own old permission with tccutil and asks again, so you only need to turn on Vilex under Accessibility.

Since macOS 27.3 this permission is called System & App Protection Override, and AXIsProcessTrustedWithOptions no longer shows a dialog. People have to add Vilex by hand, after every new build too. needs_override in desktop/src/macos/mod.rs reads the version from sw_vers, and the settings window then shows the steps instead of the switch (guide in desktop/ui/settings.html). When Vilex opens at login without the permission, it opens this window too. The names in the steps come from macOS 27.3.1 in English. Apple does not document the address that opens this page for 27.3, so the first step also names the item to choose.

macOS stops passing on keys and clicks for the whole computer when an app loses this permission while it holds an event tap. So Vilex checks every second and drops its event tap when the permission is gone (check in desktop/src/macos/keyboard.rs), and cai.sh waits until every running copy has stopped before it touches the permission. The Update button up to beta.5 did not stop the running copy, because pkill on macOS skips its own parent processes. The macOS download is now called vilex-macos-arm64.tar.gz so that the old button fails before it changes anything. Never publish a release with the old name vilex-macos.tar.gz again.

desktop/src/macos/warnings.rs looks every two seconds for two things that Vilex cannot fix by itself. The first is secure input: while an app has it on, macOS gives no keys to any input method. Password boxes turn it on all the time, so the notice only appears after about ten seconds, with the word blocked next to the icon. The second is automatic spelling correction, which changed đi to dì on a real Mac.

## Full list of limits

- All figures are simulated. No real people have tested Vilex yet.
- The Windows version was tested on Wine and on one real Windows 11 computer, not on Windows 10. The Linux version was only tested with IBus on X11, in GTK, Qt, Electron and terminal apps, and the .deb package was installed as a test in Ubuntu 22.04. The macOS version has an ad hoc signature and has only run on one MacBook, from a local build. Stepping aside for Chinese, Japanese and Korean input methods has not been tested with real ones.
- Windows and macOS fix text by deleting and retyping. In the browsers listed in is_browser in desktop/src/app/browser.rs, Vilex first types a narrow space so that the autofilled part disappears, and only then deletes, so cos no longer gives coó. On macOS it does so only in the address bar, because a page may drop that space, and the extra backspace then takes a letter: phẩm became pẩm. desktop/src/macos/focus.rs asks the browser through Accessibility where the cursor is, and keeps the answer for a second, or until a click, a shortcut, Enter or Tab. Until something turns its Accessibility support on, Firefox answers with its window or a plain group even when the cursor is in a page. That once passed for the address bar, and sửa became ửa on beta.8. Now only a text box outside the page counts as the address bar, and Vilex does not type the space when it cannot tell. On Windows, password.rs asks through UI Automation and follows the same rule: only a text box that is known to be outside the page gets the space, and Enter, Tab or a click makes it unknown until the browser answers again. Chrome may take seconds to answer in a page that just opened. An open Firefox that has just updated itself runs from a file named tobedeleted\moz and random letters, which keyboard.rs takes back to firefox.exe. Spotlight keeps its suggestion after such a space, so there Vilex presses forward delete instead (desktop/src/macos/spotlight.rs). In one-line edit boxes of other Windows apps, such as the Run box, it presses forward delete too, but only when the cursor is at the end of the text. Fields with autofill that are drawn by the app itself, such as Excel, and terminals may still show garbled text. If that happens, press Ctrl+Shift to turn Vilex off for a while.
- macOS sends text to an app as the press of a key. On macOS 27 that press was lost while the typist still held the same key. Vilex used the key a, so vaf gave v when f came before a was up. Now it takes a key that is not held (desktop/src/app/carrier.rs). Synthetic keys on macOS 15 did not show this, so check it with a real keyboard.
- A letter held until macOS repeats it: many apps list accents instead of adding letters, so Vilex forgets the word and reads it from the screen at the next letter. A repeated key that already changed the text, such as the f of và, is kept from the app. Where the app does not tell its text, such as VS Code, vaf stays when a repeats.
- In Safari, macOS may finish an English word while you type (inline predictive text): the quá in tooi became the quá in tôilet. Turn off Show inline predictive text in the Keyboard settings.
- On Windows, an input method receives no keys in apps that run as administrator, unless it runs as administrator too. Vilex shows a notice the first time such an app comes to the front, and its menu can open Vilex as administrator. That lasts until you quit Vilex. It does not do so by itself at login, because the file is in a folder that any program may change.
- Vim and Neovim need the plugin that the menu item adds. Without it, dd becomes đ, as with any input method that changes text. With it, Vilex passes command keys through and types Vietnamese only in Insert, Replace, Select and Terminal mode and after / and ?. A Vim over SSH or inside WSL cannot write the file that Vilex reads. There the user copies the plugin by hand (see the README), and it adds vim:commands or vim:insert to the title of the terminal, which Vilex asks the system for at each key. This does not work where the title stays hidden: in the terminal inside VS Code, on Linux with Wayland, in tmux without set-titles, and in Konsole until its remote tab title format is %w. On a slow connection the title is late, so after the 150 ms Vilex takes the keys as text for up to a second. The single letter after r and f stays as typed. Someone who types fast is quicker than Vim, so after a key that starts text, such as o, cw or i, the next key waits until Vim has said so, 150 ms at most. After Esc in Insert mode the keys count as commands at once, because Vim may hold Esc back until the next key. A Vim that just started may write its mode while its window is still behind another one, so that first word goes with the next terminal or Vim window that comes to the front. See wait, enter and Command in desktop/src/app/vim.rs.
- On Windows, Vilex finds password boxes through UI Automation, which Windows edit boxes, Edge, Chrome, Firefox and WinUI apps answer. In other places, such as a terminal, turn it off when you type a password. Linux recognizes password fields when the app reports them.
- On Linux, apps in the last group of the table above still show temporary text. A mark typed after an arrow key does not change the word on KDE with Wayland, where KWin does not pass on the wish to delete and can swap a Backspace with the text after it. With QT_IM_MODULE=ibus it works in Qt apps. It does not change the word either in the terminal of VS Code on Wayland, on an older IBus and in apps outside the lists in target.rs. In Alacritty on X11 the word comes out wrong if an arrow key follows a mark within 80 ms. In PyCharm 1 of 40 such words came out with letters swapped, but only with a key every 12 ms. In xterm and Alacritty on X11, a single vowel after Enter goes to the program after 300 ms, for read -n1, and a mark typed more than 1.5 seconds later does not change it.
- On Linux, IBus does not report mouse clicks. In apps that do not tell IBus about them either, such as xterm, a quick click while holding Ctrl+Shift also turns Vietnamese typing on or off.
- There is no Fcitx5 version and no iPhone version. The desktop app does not include Japanese.
- The page has not been viewed on a real iPhone. It has only been checked in a simulated browser, without images.
- Without any marks, only about 77% of words in chat messages are right.
- The Telex and VNI on the demo page and in the paper are rewritten from the classic rules, not UniKey or Gõ Nhanh. The [comparison](comparison.md) also measures the real engines of five other input methods.
