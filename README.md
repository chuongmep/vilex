<div align="center">

<img src="desktop/ui/vilex.svg" width="88" alt="Vilex icon">

# Vilex

**Type Vietnamese with Telex, VNI or a mix of both, with English in between and no mode switching**

[![Demo](docs/images/badge/demo.svg)](https://vilex.chuongpqvn.workers.dev/)
[![License: MIT](docs/images/badge/license.svg)](LICENSE)
[![Paper: PDF](docs/images/badge/paper.svg)](paper/vilex.pdf)
[![Version 0.1.0 beta](docs/images/badge/version.svg)](desktop/Cargo.toml)
[![Model: 4 MB](docs/images/badge/model.svg)](docs/model.md)
[![Platforms](docs/images/badge/platform.svg)](#install)

**[Try it on the web](https://vilex.chuongpqvn.workers.dev/)**, nothing to install

<img src="docs/images/window.png" width="900" alt="The Vilex window, collapsed and expanded">

</div>

Type all the marks and you get Vietnamese, while English sentences stay as typed. If Vilex guesses a word wrong, tap Shift to change it. Everything runs on your computer and nothing is sent out.

| You type | Vilex gives |
| --- | --- |
| `tooi vuwaf push code leen server` | tôi vừa push code lên server |
| `to6i ye6u tie6ng1 vie6t5` | tôi yêu tiếng việt |
| `These cats are better than those` | These cats are better than those |

If you often leave marks out, turn on Guess missing marks in the Vilex window: `toi dang hocj cachs gox nhanh` gives tôi đang học cách gõ nhanh. It is off by default, because English is more likely to come out wrong when it is on.

The Vilex window has an Input method setting:

| Method | How marks are typed |
| --- | --- |
| Mix, the default | Letters as in Telex or digits as in VNI, mixed freely. English stays as typed |
| Telex | Letters only. Digits stay digits |
| VNI | Digits only. Letters stay letters |
| English | No marks are added |

The window can be shown in Vietnamese or English. Press VI or EN at the top to switch. This page uses the English labels.

## Compared with other input methods

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/comparison-dark.svg">
  <img src="docs/images/comparison-light.svg" width="900" alt="Wrong words per 1,000. English with Telex on: Vilex 0.5, Gõ Nhanh 111.5, Bamboo 120.6, UniKey 128.7, OpenKey 134.3, Gõ Key 192.5. Vietnamese with Telex: Vilex 2.0, Gõ Nhanh 2.2, Bamboo 3.5, UniKey 3.5, OpenKey 3.8, Gõ Key 5.7. Vietnamese with VNI: Vilex 1.1 in Mix and 0.5 in VNI, Gõ Nhanh 0.3, Bamboo 0.4, UniKey, OpenKey and Gõ Key 0.5.">
</picture>

Measured on 26 December 2026 with Vilex 0.1.0-beta.6, on 164,331 Vietnamese and 48,176 English words that were not used to tune Vilex.

- **English while Telex is on:** Vilex is far ahead. The others turn common words such as of, is and this into ò, í and thí, so their users switch to English mode first.
- **Vietnamese with Telex:** Vilex and Gõ Nhanh are nearly level, ahead of the rest.
- **Vietnamese with VNI:** Vilex in Mix is the weakest of the group. Choosing the VNI method in the Vilex window halves its errors. All of them get more than 99.8% of words right.

This is a simulation of the typing engines only. It does not cover trouble inside particular apps, where the older tools have had years of fixes.

### Where each tool stands

Checked on 26 December 2026. The first six were measured. For the others the table repeats what their makers or the linked pages say, and we have no accuracy figures.

| Tool | Runs on | Latest release | Good at | Not so good at |
| --- | --- | --- | --- | --- |
| **Vilex** | Windows, macOS (Apple chip), Linux (IBus) | 0.1.0-beta.6, Dec 2026 | English and Vietnamese together with no switching, Telex and VNI mixed, one key to change a wrong word | Still a beta with little testing on real computers. No older encodings such as TCVN3 |
| **[Gõ Nhanh](https://github.com/khaphanspace/gonhanh.org)** | macOS, Linux (beta) | 1.0.165, Oct 2026 | Fewest errors with VNI and in technical text with Telex. Text shortcuts, remembers on or off per app, Esc brings back the typed keys | With Telex, deleting a mistyped letter can lose the mark: 18.1 wrong words per 1,000 when typing with slips. Windows version not released yet |
| **[Bamboo](https://github.com/BambooEngine/ibus-bamboo)** | Linux (IBus) | 0.8.5, May 2026 | Very accurate with VNI, many typing styles and encodings, text shortcuts, can skip chosen apps | Its own README warns that it may not be maintained and suggests fcitx5-unikey |
| **[UniKey for Fcitx5](https://github.com/fcitx/fcitx5-unikey)** | Linux (Fcitx5) | 5.1.13, Nov 2026 | Familiar UniKey behavior, actively maintained, text shortcuts | Breaks more English words in Vietnamese text with Telex, such as array and useState |
| **[OpenKey](https://github.com/tuyenvm/OpenKey)** | macOS, Windows | 2.0.5, Mar 2022 | Many options, text shortcuts, remembers the language per app, converts old encodings | No new release since 2022, though the code still changes. Restoring English words is off by default on macOS |
| **[Gõ Key](https://github.com/huytd/goxkey)** | macOS | 0.3.1, Apr 2026 | Small and simple, text shortcuts, on or off per app | Most errors with Telex, in both languages |
| **[UniKey](https://www.unikey.org/en)**, not measured | Windows | 4.6 RC2, Sep 2023. ARM64 build, Jun 2025 | Tiny, no installation, many encodings, text shortcuts, on or off per app | No newer release for ordinary PCs since 2023 |
| **[EVKey](https://evkeyvn.com)**, not measured | Windows, macOS | [6.2.1 for Windows, Dec 2026](https://github.com/lamquangminh/EVKey) | Settings per app, fixes for browsers and games, text shortcuts | [Reported as closed source](https://phongvu.vn/cong-nghe/bo-go-tieng-viet-evkey-ngung-phat-trien/). That article also reported it discontinued in 2025, but updates have resumed |
| **[PHTV](https://github.com/PhamHungTien/PHTV)**, not measured | macOS 14 or later | 3.7.21, Dec 2026 | Restores English words, text shortcuts, clipboard history, per-app settings | macOS only |
| **[GoTiengViet](https://sourceforge.net/app/gotiengviet/mac/)**, not measured | macOS, [Windows](https://fptshop.com.vn/tin-tuc/thu-thuat/huong-dan-tai-va-cai-dat-gotiengviet-188549) | 2.4 for macOS, listed Sep 2025 | Word suggestions, custom typing styles, text shortcuts | Little public information on recent changes |
| **[Laban Key](https://apps.apple.com/us/app/-/id929865547)**, not measured | iPhone, iPad, Android | 26.09.01 for iPhone, Sep 2026 | Made for phones: next-word suggestions, themes, emoji | No desktop version, so it does not replace the others |
| **[Windows built-in](https://learn.microsoft.com/en-us/globalization/input/vietnamese-ime)**, not measured | Windows | Part of Windows | Nothing to install, Telex and number keys | Microsoft's page describes no text shortcuts or handling of English words |

The [full comparison](docs/comparison.md) has every figure, how it was measured, and where Vilex loses. Something out of date? Please [open an issue](https://github.com/chuongmep/vilex/issues).

Every code change to Vilex also runs almost 400,000 generated cases, from a single word to whole paragraphs. The method and the cases that still fail are described in the [paper](paper/vilex.pdf). No real people have tested its accuracy yet.

## Install

Download the file for your computer from the [releases page](https://github.com/chuongmep/vilex/releases/latest), or click Download on the [demo page](https://vilex.chuongpqvn.workers.dev/#ban-cai). No commands needed:

| System | File | How to install |
| --- | --- | --- |
| macOS 11 or later, Apple M1 chip or later | vilex-macos.dmg | Open the file, drag Vilex into Applications, then open Vilex |
| Ubuntu, Debian, Mint | vilex-linux-x64.deb | Double-click the file, click Install, then open Vilex from the app list |
| Windows 10 or later | vilex-windows-x64.exe | Run the file. If Windows says it protected your PC, click More info, then Run anyway |

Or install with one command. macOS and Linux:

```
curl -fsSL https://raw.githubusercontent.com/chuongmep/vilex/main/cai.sh | sh
```

Windows:

```
curl.exe -fsSL https://raw.githubusercontent.com/chuongmep/vilex/main/cai.ps1 | powershell -NoProfile -Command -
```

To get a new version, click Update in the Vilex window or run the command again. Vilex only goes online when you click this button. The downloads and the commands work for everyone only while the repo is public.

| System | Do once after installing | Uninstall |
| --- | --- | --- |
| Windows | Nothing | Turn off Correct old words in VS Code if you turned it on, and Open at login, quit Vilex, delete vilex.exe (if you installed with the command or the Update button, it is in %LOCALAPPDATA%\Programs\Vilex, with a Vilex shortcut in Start), then delete %APPDATA%\vilex and %LOCALAPPDATA%\Vilex |
| macOS 11 or later, Apple M1 chip or later | Turn on Vilex under Accessibility. On macOS 27.3 or later, [add it by hand](#give-the-permission-on-macos-273-or-later). If the build is not notarized by Apple, macOS blocks the first launch: go to System Settings, Privacy & Security, and click Open Anyway | Quit Vilex from the menu bar icon first, then turn it off under Accessibility, or remove it from System & App Protection Override on macOS 27.3 or later, and delete Vilex.app and ~/Library/Application Support/vilex |
| Linux with IBus | GNOME: Vilex adds itself to the keyboard list on first launch, press Super+Space to select it. Others: add Vietnamese (Vilex) in your keyboard settings | Remove the vilex package in your software manager, or run setup.sh --go if you installed with the command |

### Give the permission on macOS 27.3 or later

macOS 27.3 renamed Accessibility to System & App Protection Override and no longer shows a dialog when an app asks for it. The Vilex window shows these steps until Vilex can type:

<img src="docs/images/permission.png" width="300" alt="The Vilex window with the four steps to give the permission">

1. In the Vilex window, click Open the permission page. Or open System Settings, Privacy & Security. Then choose System & App Protection Override.
2. Click +, choose Vilex in Applications, then click Override System Protections. Choose Apps is not enough, because Vilex types in every app.
3. Click OK beside every item. Scroll to see them all. The last button stays gray until every item is accepted.
4. Click Allow System & App Protection Override, enter your Mac password and click Modify Settings.

If Vilex still does not type after that, quit it from the menu bar and open it again. You need to do this again after every update, because macOS ties the permission to one exact build.

Why such a broad permission? macOS lists everything an app with this permission could do, such as seeing hidden photos and web history. It has no smaller permission that covers what Vilex does: receive keys in every app, replace the letters you typed with Vietnamese ones, and read the text around the cursor and the window title to fix the right word. Vilex does not open your photos or web history, and only goes online when you click Update. The source code is open, so anyone can check. If you are not comfortable with this, click Cancel. Vilex then cannot type on that Mac. To take the permission away later, quit Vilex first, then select it in the same list and click the minus button.

## Use

| Action | Result |
| --- | --- |
| Tap Shift | Changes the last word to its next reading |
| Ctrl+Shift | Switches between English and your current Vietnamese input method. To use another combination such as Alt+Z, or none, click it next to Vietnamese on or off in the Typing tab |
| Shorthand tab | Your own short words: with vn for Việt Nam, vn and a space give Việt Nam. Tap Shift to get vn back. Vn and VN give Việt Nam and VIỆT NAM. x.vn, /vn and "vn" stay as typed |
| Drag the red area | Moves the window, on Windows and macOS |
| Close the window | Vilex keeps running in the tray or the menu bar |
| Pause | Leaves every key to the system's other input methods |
| Turn off in this app, in the tray or menu bar menu | Vilex stays off in the app you were using, such as a game or Photoshop, and works everywhere else. Choose it again to turn Vilex back on there. Windows and macOS only |
| Work on another computer through Windows App, RustDesk, AnyDesk, TeamViewer or a virtual machine | Vilex stays off in that app, so that only the Vilex on the other computer adds the marks. If the other computer has no Vietnamese input method, choose Turn off in this app in the menu to take the check mark away. Windows and macOS only |
| Understand Vim and Neovim commands, in the menu | Adds a small plugin to Vim and Neovim, so that dd deletes a line and Vietnamese works in Insert mode. Choose it again to remove the plugin. Restart Vim afterwards |
| Correct old words in VS Code, in the menu on Windows | Click into a finished word in VS Code, Cursor or Windsurf and type the mark. Windows asks for administrator rights once, because this part is loaded by Windows itself. Needs the keyboard English (United States). Choose it again to remove that part |
| Type in administrator apps too, in the menu on Windows | Opens Vilex again as administrator, until you quit it. Windows gives no keys of such apps to other programs |
| A notice at the top of the menu, on macOS | Another app has secure input on, which stops every input method, or macOS is correcting spelling and may change words you just typed. Click the second one to open Keyboard settings |

| Shorthand | Your own shortcut |
| --- | --- |
| <img src="docs/images/shorthand.png" width="360" alt="The Shorthand tab with a list of short words"> | <img src="docs/images/shortcut.png" width="360" alt="The Typing tab with Alt+Z as the shortcut"> |

### Vim over SSH or in WSL

The menu item only reaches Vim on this computer. On a server or inside WSL, run this once there, then restart Vim:

```
for dir in ~/.vim/plugin ~/.local/share/nvim/site/plugin; do
  curl -fsSL --create-dirs -o $dir/vilex.vim https://raw.githubusercontent.com/chuongmep/vilex/main/desktop/src/app/vilex.vim
done
```

There Vim tells its mode at the end of the window title, as vim:commands or vim:insert, so the terminal has to show the title that Vim sets. Inside tmux, add `set -g set-titles on` to ~/.tmux.conf. In Konsole, set the remote tab title format of your profile to %w. To remove the plugin, delete the two files.

## Please note

This is a beta. The macOS version has only run on one MacBook, from a local build. The Windows version was tested on Wine and on one real Windows 11 computer, the Linux version with IBus on X11. On Windows, Vilex steps aside in password boxes that the app reports as such. Turn it off when you type a password anywhere else, such as in a terminal. See the [full list of limits](docs/development.md#full-list-of-limits).

## Documentation

- [Paper](paper/vilex.pdf)
- [Comparison with other input methods](docs/comparison.md)
- [Where the model comes from and how it is trained](docs/model.md)
- [30 problems with Telex and VNI](docs/30-problems.md)
- [Building, testing and code structure](docs/development.md)

## License

The source code is under [MIT](LICENSE), so anyone may copy and use it for free. The model is under CC BY-SA 4.0, see [data sources](docs/model.md#data-sources). The Japanese dictionary on the demo page is under the [BSD license of Mozc and IPAdic](LICENSE-MOZC-IPADIC.txt), the font is under the [SIL OFL](desktop/ui/OFL.txt), and the test sentences in core/tests/conversations.txt are from [Everyday English Conversations by Lin Says](https://linsays.com), under CC BY 4.0.

Copyright 2026 [@chuongmep](https://github.com/chuongmep). Contact: chuongpqvn@gmail.com
