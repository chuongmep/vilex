# Comparing Vilex with other input methods

- **English while Telex is on:** Vilex gets 0.5 words per 1,000 wrong, the five other engines 111 to 193.
- **Vietnamese with Telex:** Vilex and Gõ Nhanh are nearly level at 2.0 and 2.2. The others get 3.5 to 5.7 wrong.
- **Vietnamese with VNI:** Vilex in Mix, the default, is the weakest at 1.1. Choosing VNI in the Vilex window brings it to 0.5, level with most of the others. Gõ Nhanh is best at 0.3.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/comparison-dark.svg">
  <img src="images/comparison-light.svg" width="900" alt="Wrong words per 1,000 for Vilex and five other input methods. The figures are in the tables below.">
</picture>

These figures were measured on 26 December 2026 with the real engine of each tool and with Vilex 0.1.0-beta.6. No real people took part. What each tool offers and when it was last released is in the [README](../README.md#where-each-tool-stands). An older comparison, with Telex and VNI rewritten from the classic rules, is [further down](#classic-telex-and-vni-rules).

## Vietnamese

Wrong words per 1,000, lower is better. The three texts have 164,331 words together.

| Input method | Telex, news | Telex, medical news | Telex, technical text with English | Telex, all three | Telex, with slips | VNI, all three |
| --- | --- | --- | --- | --- | --- | --- |
| Vilex, Mix (default) | 1.4 | 1.7 | 3.2 | **2.0** | **2.0** | 1.1 |
| Vilex, Telex or VNI only | 1.4 | 1.7 | 3.2 | **2.0** | **2.0** | 0.5 |
| Gõ Nhanh | 1.4 | 3.0 | **1.8** | 2.2 | 18.1 | **0.3** |
| Bamboo | 1.6 | 3.0 | 7.4 | 3.5 | 3.5 | 0.4 |
| UniKey for Fcitx5 | 1.5 | 3.1 | 7.3 | 3.5 | 3.5 | 0.5 |
| OpenKey | 1.6 | 3.3 | 7.9 | 3.8 | 3.8 | 0.5 |
| Gõ Key | 2.2 | 3.9 | 14.2 | 5.7 | 6.1 | 0.5 |

- With slips means that now and then a wrong letter is typed, then deleted. In Gõ Nhanh, typing laf, then k, then deleting the k leaves laf instead of là. Its own test helper gives the same result when restoring English is on, which is the default.
- When the mark keys come in varying positions, Vilex gets 2.2 wrong and Gõ Nhanh 2.3. That gap is within the margin of error.
- No engine reaches 0, partly because of typing mistakes in the source text itself, such as NVƠNN.

## English with Telex on

Measured on 48,176 words, typed without switching to English mode.

| Input method | Wrong words per 1,000 | Sentences with every word right |
| --- | --- | --- |
| Vilex | **0.5** | **99.1%** |
| Gõ Nhanh | 111.5 | 24.0% |
| Bamboo | 120.6 | 22.6% |
| UniKey for Fcitx5 | 128.7 | 20.1% |
| OpenKey, Windows defaults | 134.3 | 19.0% |
| OpenKey, macOS defaults | 295.6 | 5.1% |
| Gõ Key | 192.5 | 11.0% |

The other engines restore words that cannot be Vietnamese, but of, is and this turn into valid syllables: ò, í, thí. Vilex also looks at the words around them. In practice, people who use the other tools switch to English mode first, so they see fewer errors but have to keep switching. With VNI keys, every engine leaves English almost untouched.

## Where Vilex loses

| Problem | Example | Who does better |
| --- | --- | --- |
| VNI keys in Mix, because Mix still accepts Telex keys | SARS gives SÁ, Hooks gives Hốk | All five others. Choosing VNI in Vilex fixes it |
| Some English words in Vietnamese technical text with Telex | props gives próp, Hooks gives Hốk. These two are 101 of the 122 errors in that text | Gõ Nhanh keeps both |
| Đ on its own | Dd stays Dd | All five others |
| Names that are not Vietnamese syllables | Lăk stays Lawk | Gõ Nhanh and Bamboo |
| Pressing a key again to remove a mark | 22 of 37 cases right. Most of the rest are ww and aaa, kept this way on purpose | Gõ Nhanh and OpenKey, 34 of 37 |
| Time per key | About 0.02 ms, slower than most, but too short to notice | UniKey, OpenKey, Gõ Nhanh and Gõ Key |

Vilex has also run on far fewer real computers than the other tools, and has no text shortcuts and no older encodings such as TCVN3. See the [full list of limits](development.md#full-list-of-limits).

## Problems reported by users

core/tests/community.txt collects typing problems reported for many Vietnamese input methods. On 520 of its cases Vilex gets 500 right, Gõ Nhanh 442, OpenKey 408, UniKey for Fcitx5 405, Bamboo 385 and Gõ Key 379. **This is not a fair ranking**, because Vilex was fixed using these very cases. One more case has a key outside ASCII that the test programs could not take, so it was left out for everyone.

## How the engines were measured

- Correct text is turned into keys, the same keys go into each engine, and the result is compared word by word. Both hoà and hòa count as right.
- Only the engine is measured. Lost letters in Excel, address bars or terminals are not covered.
- Each engine runs with its default settings. OpenKey uses its Windows defaults, except in the row that says macOS. Vilex is treated as already knowing whether the person types Telex or VNI, which it remembers from earlier typing.
- None of these texts had been used to tune Vilex. They now have been looked at for errors, so a later comparison should use other texts if Vilex is fixed with them.
- The UniKey figures are for the open source engine in fcitx5-unikey, not the UniKey app for Windows. The test program matches 1,293 of the 1,307 Telex cases in that project's own tests. The other 14 are all words with three o's.
- The engines were built from the source code below, which can be newer than the latest release.
- Not measured, because they need a real device, are closed or could not be built here: EVKey, UniKey for Windows, PHTV, GoTiengViet, Laban Key and the input methods built into Windows and macOS.
- The counts are in [results/input-methods.csv](../results/input-methods.csv). The small programs that drive each engine are not in this repo yet.

| Measured | Version |
| --- | --- |
| Vilex | 0.1.0-beta.6 (195adf4) |
| Gõ Nhanh | [d301338](https://github.com/khaphanspace/gonhanh.org) |
| Bamboo | [49e03d7](https://github.com/BambooEngine/ibus-bamboo) |
| UniKey for Fcitx5 | [722076b](https://github.com/fcitx/fcitx5-unikey) |
| OpenKey | [89c2fd3](https://github.com/tuyenvm/OpenKey) |
| Gõ Key | [b197c57](https://github.com/huytd/goxkey) |

| Text | Size |
| --- | --- |
| News: [UD Vietnamese VTB](https://github.com/UniversalDependencies/UD_Vietnamese-VTB), CC BY-SA 4.0 | 3,000 sentences |
| Medical news: [PhoNER COVID19](https://github.com/VinAIResearch/PhoNER_COVID19) | 3,000 sentences |
| Technical: [React docs in Vietnamese](https://github.com/reactjs/vi.react.dev) | 2,254 sentences |
| English: [UD English GUM](https://github.com/UniversalDependencies/UD_English-GUM), CC BY-NC-SA 4.0 | 3,000 sentences |

## Classic Telex and VNI rules

This older comparison is kept because it covers things the one above does not, such as typing without marks and the number of keys.

- **VNI** is the most accurate when all marks are typed.
- **Vilex** keeps English almost untouched while still using Telex keys, and is the only method here that lets you leave out vowel marks.
- **Telex with syllable check** matches Vilex on chat messages with all marks typed, but breaks about 12 in 100 English words.

The figures come from a simulation on version 0.1.0-alpha.3, no real people have tested it yet. Version 0.1.0-beta.1 has not been measured again on these two texts, because they are not in the repo; the generated test cases in [development](development.md#testing) have been run again. Telex and VNI here are rewritten from the classic rules, not UniKey, EVKey or Gõ Nhanh.

### Share of words that come out right

| Method | English on the web | Vietnamese chat messages |
| --- | --- | --- |
| Plain Telex | 51.80% | 99.30% |
| Telex with syllable check | 87.56% | 99.82% |
| VNI | 100% | 99.99% |
| Vilex default, Telex keys | 99.95% | 99.82% |
| Vilex default, VNI keys | 99.95% | 99.88% |
| Vilex with guessing on, all marks | 99.91% | 99.79% |
| Vilex with guessing on, no vowel marks | 99.91% | 95.06% |
| Vilex with guessing on, no marks | 99.91% | 77.68% |

Wrong words are counted before pressing Shift. In chat messages with all marks typed the Telex way, one tap fixes 92% of the words Vilex gets wrong.

### Writing whole sentences in English

Besides the final text, it also matters whether the text jumps around while you type. Measured on 171,530 words:

| Input method | Right when the sentence ends | Right as soon as space is pressed | Keys that make the current word look different |
| --- | --- | --- | --- |
| Telex with syllable check | 87.56% | 87.56% | 26.73% |
| Vilex alpha.2, guessing on by default | 99.78% | 99.53% | 1.84% |
| Vilex alpha.3, guessing on | 99.91% | 99.83% | 0.21% |
| Vilex alpha.3, off by default | 99.95% | 99.91% | 0.21% |

For this reason Guess missing marks is off by default since alpha.3. When it is off you only get the marks you typed: toi di hoc stays as typed, tooi ddi hocj gives tôi đi học. People who often type without marks should turn it back on.

### Mix or a single method

The default is Mix, which accepts Telex, VNI and English. If you only use one method, choose Telex or VNI and the keys of the other method never become marks. VNI is the safest choice for people who write a lot of English, because marks typed with digits never match an English word. With Telex there are still a few words with two readings, as in Mix: queen, max, cow.

### Keys per syllable in chat messages

Not counting spaces: Telex, VNI and Vilex with all marks all take 4.46. Vilex without vowel marks takes 3.91, which is 12% fewer. Vilex without any marks takes 3.22, which is 28% fewer, but gets more than a fifth of the words wrong.

### The same word in each method

Each word is typed on its own, run with the code in the repo.

| Keys | Plain Telex | Telex with check | VNI | Vilex |
| --- | --- | --- | --- | --- |
| server | sêvr | server | server | server |
| pass | pas | pass | pass | pass |
| mix | mĩ | mĩ | mix | mix |
| test | tét | tét | test | test |
| web | ưeb | web | web | web |
| A4 | A4 | A4 | Ã | A4 |
| too | tô | tô | too | tô (wrong) |
| car | cả | cả | car | cả (wrong) |
| own | ơn | ơn | own | ơn (wrong) |
| queue | quêu | quêu | queue | quêu (wrong) |
| max-width | mẵ-idth | max-width | max-width | max-width |

### Strengths and weaknesses

| Method | Good at | Not so good at |
| --- | --- | --- |
| Telex | Familiar, hands stay on the letters, needs no model | Breaks English, often needs switching between English and Vietnamese |
| VNI | The most accurate, never touches English | Puts keys on the number row, clashes with real numbers such as A4 |
| Vilex | Accepts both ways of typing, keeps English, fills in vowel marks if turned on, one key to fix a word | Wrong on English words that match Vietnamese ones, weak without marks, needs a 4 MB model |

The project once considered two new methods. Counting spaces, Gõ Kết needs the fewest keys (4.40 per syllable, Telex 5.67) but takes the most relearning. Gõ Tâm needs 5.55, but its F and J keys are the opposite of Telex. Vilex was chosen because people used to Telex or VNI can type with it right away.

### How it was measured

- The machine turns correct text into keys, types them again, then compares each word with the original.
- The English text is the train part of [UD English EWT](https://github.com/UniversalDependencies/UD_English-EWT) (CC BY-SA 4.0), measured only after the rules were finished. Errors in the test and dev parts of this set were looked at while fixing the rules. The chat messages come from [ViLexNorm](https://github.com/ngxtnhi/ViLexNorm) (CC BY-NC-SA 4.0, no commercial use). According to the project's notes, these two sources are only used for measuring, not for training.
- The first parameters were tuned on the dev set. Later rounds of fixes also looked at the ViLexNorm test set to avoid breaking it, so the chat figures may be slightly better than in real use.
- The raw results are in [results](../results): english.txt (English), ablation_test.txt and ablation_dev.txt (chat messages), nhieu_ca.txt (generated cases), test_cu.txt and test_thuan.txt (the first version, measured on Tatoeba), ung_vien.txt (Gõ Tâm, Gõ Kết), pha.txt (81 hard cases).
- Figures on Wikipedia are not in the table, because the model also learned from Wikipedia.
- The first version was measured on Tatoeba sentences: 99.47% right on mixed Vietnamese and English sentences, 95.11% for Telex with check, 100% for VNI. How that mixed set was made was not recorded, so it cannot be measured again.
- Chat messages across versions, all marks typed the Telex way: 99.72%, then 99.79%, now 99.82%. Without marks: 76.27%, then 77.69%, now 77.68%.
- Removing the model part by part shows that the syllable trigram table, which takes 55% of the size, does not help on chat messages and even costs 0.02 to 0.33 points if the typist keeps one habit. This has not been measured on other kinds of text, so the current version still keeps it. Details are in the [paper](../paper/vilex.pdf).
- max and mã share the same keys in Telex. Vilex looks at the words before and after to choose: giá max, mã giảm giá. On its own it gives max, and if a number follows it becomes mã số. Sentences without a clear hint can still be wrong, and then you tap Shift.

To measure again, see [Running the paper's experiments again](development.md#running-the-papers-experiments-again).
