# Comparing Telex, VNI and Vilex

- **VNI** is the most accurate when all marks are typed.
- **Vilex** keeps English almost untouched while still using Telex keys, and is the only method here that lets you leave out vowel marks.
- **Telex with syllable check** matches Vilex on chat messages with all marks typed, but breaks about 12 in 100 English words.

The figures come from a simulation on version 0.1.0-alpha.3, no real people have tested it yet. Version 0.1.0-beta.1 has not been measured again on these two texts, because they are not in the repo; the generated test cases in [development](development.md#testing) have been run again. Telex and VNI here are rewritten from the classic rules, not UniKey, EVKey or Gõ Nhanh.

## Share of words that come out right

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

## Writing whole sentences in English

Besides the final text, it also matters whether the text jumps around while you type. Measured on 171,530 words:

| Input method | Right when the sentence ends | Right as soon as space is pressed | Keys that make the current word look different |
| --- | --- | --- | --- |
| Telex with syllable check | 87.56% | 87.56% | 26.73% |
| Vilex alpha.2, guessing on by default | 99.78% | 99.53% | 1.84% |
| Vilex alpha.3, guessing on | 99.91% | 99.83% | 0.21% |
| Vilex alpha.3, off by default | 99.95% | 99.91% | 0.21% |

For this reason Guess missing marks is off by default since alpha.3. When it is off you only get the marks you typed: toi di hoc stays as typed, tooi ddi hocj gives tôi đi học. People who often type without marks should turn it back on.

## Mix or a single method

The default is Mix, which accepts Telex, VNI and English. If you only use one method, choose Telex or VNI and the keys of the other method never become marks. VNI is the safest choice for people who write a lot of English, because marks typed with digits never match an English word. With Telex there are still a few words with two readings, as in Mix: queen, max, cow.

## Keys per syllable in chat messages

Not counting spaces: Telex, VNI and Vilex with all marks all take 4.46. Vilex without vowel marks takes 3.91, which is 12% fewer. Vilex without any marks takes 3.22, which is 28% fewer, but gets more than a fifth of the words wrong.

## The same word in each method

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

## Strengths and weaknesses

| Method | Good at | Not so good at |
| --- | --- | --- |
| Telex | Familiar, hands stay on the letters, needs no model | Breaks English, often needs switching between English and Vietnamese |
| VNI | The most accurate, never touches English | Puts keys on the number row, clashes with real numbers such as A4 |
| Vilex | Accepts both ways of typing, keeps English, fills in vowel marks if turned on, one key to fix a word | Wrong on English words that match Vietnamese ones, weak without marks, needs a 4 MB model |

The project once considered two new methods. Counting spaces, Gõ Kết needs the fewest keys (4.40 per syllable, Telex 5.67) but takes the most relearning. Gõ Tâm needs 5.55, but its F and J keys are the opposite of Telex. Vilex was chosen because people used to Telex or VNI can type with it right away.

## How it was measured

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
