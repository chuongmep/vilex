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

## Accuracy

Share of words that come out right before tapping Shift, measured by simulation. No real people have tested it yet:

| Real text | Telex with syllable check | VNI | Vilex |
| --- | --- | --- | --- |
| English on the web, 171,530 words | 87.56% | 100% | 99.95% |
| Vietnamese chat messages, 13,035 words | 99.82% | 99.99% | 99.82% with Telex keys, 99.88% with VNI keys |

Every code change also runs almost 400,000 generated cases, from a single word to whole paragraphs. The method and the cases that still fail are described in the [paper](paper/vilex.pdf).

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
| Windows | Nothing | Turn off Open at login, quit Vilex, delete vilex.exe (if you installed with the command or the Update button, it is in %LOCALAPPDATA%\Programs\Vilex, with a Vilex shortcut in Start), then delete %APPDATA%\vilex and %LOCALAPPDATA%\Vilex |
| macOS 11 or later, Apple M1 chip or later | Turn on Vilex under Accessibility. If the build is not notarized by Apple, macOS blocks the first launch: go to System Settings, Privacy & Security, and click Open Anyway | Quit Vilex from the menu bar icon first, then turn it off under Accessibility and delete Vilex.app and ~/Library/Application Support/vilex |
| Linux with IBus | GNOME: Vilex adds itself to the keyboard list on first launch, press Super+Space to select it. Others: add Vietnamese (Vilex) in your keyboard settings | Remove the vilex package in your software manager, or run setup.sh --go if you installed with the command |

## Use

| Action | Result |
| --- | --- |
| Tap Shift | Changes the last word to its next reading |
| Ctrl+Shift | Switches between English and your current Vietnamese input method |
| Drag the red area | Moves the window, on Windows and macOS |
| Close the window | Vilex keeps running in the tray or the menu bar |
| Pause | Leaves every key to the system's other input methods |
| Turn off in this app, in the tray or menu bar menu | Vilex stays off in the app you were using, such as a game or Photoshop, and works everywhere else. Choose it again to turn Vilex back on there. Windows and macOS only |
| A notice at the top of the menu, on macOS | Another app has secure input on, which stops every input method, or macOS is correcting spelling and may change words you just typed. Click the second one to open Keyboard settings |

## Please note

This is a beta. The macOS version has only run on one MacBook, from a local build. The Windows version was tested on Wine and on one real Windows 11 computer, the Linux version with IBus on X11. On Windows, Vilex steps aside in password boxes that the app reports as such. Turn it off when you type a password anywhere else, such as in a terminal. See the [full list of limits](docs/development.md#full-list-of-limits).

## Documentation

- [Paper](paper/vilex.pdf)
- [Comparison with Telex and VNI](docs/comparison.md)
- [Where the model comes from and how it is trained](docs/model.md)
- [30 problems with Telex and VNI](docs/30-problems.md)
- [Building, testing and code structure](docs/development.md)

## License

The source code is under [MIT](LICENSE), so anyone may copy and use it for free. The model is under CC BY-SA 4.0, see [data sources](docs/model.md#data-sources). The Japanese dictionary on the demo page is under the [BSD license of Mozc and IPAdic](LICENSE-MOZC-IPADIC.txt), the font is under the [SIL OFL](desktop/ui/OFL.txt), and the test sentences in core/tests/conversations.txt are from [Everyday English Conversations by Lin Says](https://linsays.com), under CC BY 4.0.

Copyright 2026 [@chuongmep](https://github.com/chuongmep). Contact: chuongpqvn@gmail.com
