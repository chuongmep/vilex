# Where Telex and VNI break: 30 problems

Of the 30 problems, 14 come from the typing method, 7 from the software and 9 from the operating system and apps. Vilex has solved 9, reduced 12 and left 9 open. We have not found any experiment that compares Telex with VNI on real people.

Figures from other projects were measured by their own authors, so they cannot be compared directly with each other. "Reports" are bug reports counted from 1,293 GitHub issues in an earlier analysis by this project, which is not in the repo yet.

## Caused by the typing method

Telex uses letters as marks and VNI uses digits as marks, so one key has two meanings.

| No. | Problem | Evidence | Vilex |
| --- | --- | --- | --- |
| 1 | English turns into nonsense: server becomes sẻver | Plain Telex breaks 9.8% of 390,186 words in mixed sentences ([vietype](https://github.com/tuanopoly/vietype)) | Solved. 0.05% changed by mistake, against 12.4% for Telex with syllable check |
| 2 | English words that match Vietnamese syllables: mix becomes mĩ | About 7.8% of words in English subtitles. [Gõ Nhanh](https://github.com/khaphanspace/gonhanh.org) notes that they cannot be detected | Reduced. mix, box, test, docs, best, last and own are right when the sentence helps. too, car and own on their own are still wrong |
| 3 | Doubling a key to cancel a mark loses a letter: pass becomes pas | Some people want [torr to give tor](https://github.com/khaphanspace/gonhanh.org/issues/430), others want to [keep pass](https://github.com/LotusInputMethod/fcitx5-lotus/issues/774) | Solved. Doubling is not needed |
| 4 | A single w becomes ư | [OpenKey 29](https://github.com/tuyenvm/OpenKey/issues/29) asks to remove it, others ask to add it | Solved. tw gives tư, web stays as typed |
| 5 | Free mark placement joins letters that are far apart: queue becomes quêu | [XKey 339](https://github.com/xmannv/xkey/issues/339) | Reduced. queue and queues stay as typed, some words outside the word list are still joined |
| 6 | Too many keys | Telex 4.68, VNI 4.72 keys per syllable ([Phan Anh Dũng, 2009](https://aptech.fpt.edu.vn/phan-tich-ky-thuat-cac-kieu-go-tieng-viet.html)) | Reduced. Leaving out vowel marks saves 12% of keys, and 2 to 5% of words need fixing |
| 7 | VNI puts keys on the number row | 27.7% of keys (same article). 31% of pinyin users can type on the number row without looking ([Wang, 2001](https://scispace.com/pdf/chinese-input-with-keyboard-and-eye-tracking-an-anatomical-3j0i3tqxk4.pdf)) | Solved. Letters and digits both work |
| 8 | Digit keys clash with real numbers: a71 becomes aá | [OpenKey 344](https://github.com/tuyenvm/OpenKey/issues/344) | Reduced. A4, mp3, covid19 and o2o stay as typed, to6i2024 gives tôi2024 |
| 9 | VIQR takes over punctuation | The period, the question mark and the apostrophe are all commands | Solved |
| 10 | The rules are hard to guess | Nobody has measured the learning time | Open. No real people have tested it yet |
| 11 | Switching between English and Vietnamese | Three papers mention it, none measures it ([example](https://arxiv.org/pdf/2405.02573)) | Solved. If a word is wrong, change just that word |
| 12 | A slip gives another real word | 68.3% of spelling mistakes are real words ([2010 survey](https://hanoimoi.vn/loi-chinh-ta-tieng-viet-dang-o-muc-bao-dong-246564.html)) | Open. Vilex does not correct it, because a wrong correction is too likely |
| 13 | Forgetting one mark key | 3.5 to 4.2% can be fixed safely by machine ([Tim Sen](https://github.com/ngosen/timsen), simulated) | Reduced. With Guess missing marks on, vowel marks are filled in. Off by default |
| 14 | Wrong guesses when typing without marks | 97 to 99% right on news, 81 to 83% on online comments (Tim Sen) | Open. Only 77% right on chat messages |

## Caused by the software

| No. | Problem | Evidence | Vilex |
| --- | --- | --- | --- |
| 15 | Tone mark on the wrong letter, hoà or hòa | [OpenKey 62](https://github.com/tuyenvm/OpenKey/issues/62): VNI gives hứơng | Solved. You can choose either style |
| 16 | Rules that are too strict block proper names | [Bắc Kạn, Hồng Kông](https://github.com/khaphanspace/gonhanh.org/issues/393) | Solved. Đắk Lắk and Krông Búk can be typed |
| 17 | Vietnamese words read as English: sẽ becomes sex | One fix lowered the share of English words kept right [from 92.8% to 87.5%](https://github.com/bamboo-vi/bamboo-core/issues/31) | Reduced. About 0.13% of words are wrong when all marks are typed |
| 18 | Deleting one letter makes the software forget only one key | chuws, delete, ajk gives chuwajk | Solved. Deletes the letter you see |
| 19 | Shortcuts and slang get changed | [qc becomes quảng cáo](https://github.com/khaphanspace/gonhanh.org/issues/360) | Reduced. ko and dc stay as typed, the desktop app has a list for your own short words |
| 20 | Marks added to code and paths | useEffect | Reduced. All 18 test cases are right |
| 21 | Words like Suárez cannot be typed | About 0.2% of words on Wikipedia (Tim Sen) | Open |

## Caused by the operating system and apps

Most of these happen because the input method deletes the old text and retypes it, and the app does not know about it.

| No. | Problem | Evidence | Vilex |
| --- | --- | --- | --- |
| 22 | Browser address bars double letters | 147 reports in 12 months, the most of all | Reduced. Fixed for the common browsers on Windows and macOS. Hardly tested on a real Mac |
| 23 | Garbled text in terminals and AI tools | 69 reports | Reduced. Linux sends only finished text, Windows and macOS still retype |
| 24 | The new Windows 11 Notepad drops letters | [EVKey 85](https://github.com/lamquangminh/EVKey/issues/85): the Telex built into Windows is not affected | Open. Needs TSF |
| 25 | Going back to add a mark after a space fails | [viettelex 40](https://github.com/ptrinh/viettelex/issues/40) | Reduced. Works on the web page, not on desktop yet |
| 26 | Wayland does not reveal the text around the cursor | [text-input-v3](https://coral.googlesource.com/wayland-protocols-imx/+/refs/heads/4.14.98/unstable/text-input/text-input-unstable-v3.xml) makes it optional | Reduced. Works on GNOME, tested in eight apps. On KDE a mark after an arrow key does not change the word |
| 27 | The input method stops when macOS drops its permission | 35 reports | Open. Needs the Accessibility permission, which macOS can still take away |
| 28 | iPhone reports the wrong current text | [dictus 530](https://github.com/getdictus/dictus-ios/issues/530) | Open. There is no iPhone version yet |
| 29 | Remote desktops and virtual machines | 13 reports | Reduced. Vilex stays off in the app that shows the other computer, so only one side adds the marks. Not in remote desktops inside a browser |
| 30 | Enter finishes the word and also sends the message | [Chrome guide](https://developer.chrome.com/docs/modern-web-guidance/guides/forms/ime-safe-enter-submit) | Reduced. The desktop app finishes the word first, not tested with chat apps |

## Why Vilex works this way

| Finding | Figures | Decision in Vilex |
| --- | --- | --- |
| Changing familiar keys slows people down | From 32 to 27 words per minute, 10 people ([Jokinen 2017](https://userinterfaces.aalto.fi/wp-content/uploads/pn1601-jokinenA-1.pdf)) | Keep Telex and VNI typing as they are |
| Fixing a word that the machine wrongly corrected takes very long | 5.5 seconds, 150 people ([Alharbi 2020](https://vvise.iat.sfu.ca/user/data/papers/autocorrectfrustration.pdf)) | When unsure, leave it alone |
| An error rate of 1 to 2% has no clear effect, 5% does | Performance drops by about 26%, 12 people ([Arif 2010](https://vvise.iat.sfu.ca/user/data/papers/errorcostmodel.pdf)) | Aim for less than 1% wrong changes |
| One key that flips a wrong word is enough | 94 to 96% fewer language switches, calculated on paper ([TypeAny 2008](https://aclanthology.org/www.mt-archive.info/IJCNLP-2008-Ehara.pdf)) | Tap Shift to change |
| A candidate list makes typing twice as slow | From 40.3 to 85.1 seconds, 12 people (Wang 2001) | No candidate list |
| Fast typists overlap keys | 25% of keys, 168,960 people ([Dhakal 2018](https://www.pokristensson.com/pubs/DhakalEtAlCHI2018.pdf)) | Accept mark keys in any order |
| Corrections too far back are annoying | Should be limited to 2 to 3 words ([PhraseFlow 2021](https://drustz.com/assets/pdfs/phraseflow.pdf)) | Only revise the most recent word |

Tone marks carry almost all of the information, while vowel marks can be guessed. Our own calculation on 25.3 million subtitle syllables, without looking at the surrounding words:

| Keys typed | Keys per syllable | Machine picks the right word |
| --- | --- | --- |
| Plain letters | 3.18 | 78.8% |
| Letters and vowel marks | 3.76 | 86.2% |
| Letters and tone marks | 3.87 | 96.1% |
| All marks | 4.45 | 100% |

## Not studied by anyone yet

- Speed, error rate and learning time of Telex against VNI on real people.
- How many people use each method, and how much English appears in everyday messages.
- How typists notice and fix marks that the machine guessed wrong.

A possible starting point is the set of [real keystrokes from 45 Telex typists](https://github.com/dongphuthanh/Vietnamese_keystrokes). This project has not been able to download that file yet.

How closely the sources were read: about 130 sources, most of them read with a tool that extracts from the full text. The figures from Alharbi 2020, Arif 2010 and Phan Anh Dũng 2009 were checked against the original text.
