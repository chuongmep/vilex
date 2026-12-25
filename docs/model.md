# The files in the model folder

The model folder holds two kinds of files: trained data (ship.bin) and the Rust core built to wasm. The project made everything itself from open data. It does not download any ready-made model and does not call any AI service while you type.

| File | What it is | Where it comes from | Used by | Can it be rebuilt? |
| --- | --- | --- | --- | --- |
| ship.bin (4 MB) | The model that guesses words | Trained with core/src/bin/train.rs | Desktop and web page | Yes if you have the data, but it may not be identical |
| vilex_core.wasm (242 KB) | The typing core for browsers | Built from the core folder | Web page and tests | Yes, a rebuild is identical byte for byte |
| nhat-loi-cu.wasm (230 KB) | The core of an earlier prototype, with Japanese, Gõ Tâm and Gõ Kết | Built from old Rust code | Japanese typing on the web page, and tests/other-methods.mjs | Not yet, the old source code is not in the repo |

The web page does not read the model folder directly. It reads base64 copies in page:

| File in page | Original |
| --- | --- |
| mo-hinh.txt | model/ship.bin |
| loi.txt | model/vilex_core.wasm |
| nhat-loi.txt | model/nhat-loi-cu.wasm |
| nhat-tu-dien.txt | The 5.9 MB Japanese dictionary, found only in page. Built from Mozc data for the earlier prototype, the code that built it is not in the repo |

## ship.bin

This is a statistical model that counts groups of three syllables (trigrams), not a neural network. It contains:

| Part | Count |
| --- | --- |
| Vietnamese syllables, with frequency | 6,895 |
| Foreign words common in Vietnamese text | 6,000 |
| Syllable pairs | 400,000 |
| Syllable trigrams | 650,000 |
| English words, with frequency | 40,000 |
| Letter trigrams, for scoring unknown English words | 19,683 cells |

### Data sources

| Source | Used for | License |
| --- | --- | --- |
| [viwik18](https://github.com/NTT123/viwik18), Vietnamese Wikipedia from August 2018 | counting syllables, pairs and trigrams | CC BY-SA, following Wikipedia |
| [FrequencyWords](https://github.com/hermitdave/FrequencyWords), OpenSubtitles subtitles | frequencies in spoken language | CC BY-SA 4.0 |
| [wordfreq](https://github.com/rspeer/wordfreq) | Vietnamese and English frequencies | CC BY-SA 4.0 |

To be confirmed: train.rs can also read a file of spoken text, talk.txt. The repo does not record whether this file was used for ship.bin or where it came from. According to the project's notes, ship.bin does not use any data that forbids commercial use. This should be cleared up before selling a product.

### Training steps

1. Read Wikipedia, split it into passages and drop number sequences that were already spelled out as words.
2. Build the vocabulary: well-formed syllables that appear at least 12 times, or 40 times in subtitles, or are in wordfreq. Add the 6,000 most common foreign words.
3. Count single syllables, pairs and trigrams of adjacent syllables.
4. Blend the single frequencies: 30% Wikipedia, 45% subtitles, 25% wordfreq, to sound less like an encyclopedia.
5. Prune: pairs seen fewer than 2 times and trigrams seen fewer than 3 times are dropped, then only the entries that improve guessing the most are kept.
6. Compress: 1 byte per probability, 2 bytes per key. Two keys may occasionally collide, in exchange for a small file.
7. Tune the core's parameters with tune.rs on the dev set. The parameters are in core/src/engine/params.rs, not in ship.bin.

### While you type

The core lists the possible readings of a key sequence, scores each one by the two words before it, your typing habit and the chance that you are writing English, then picks the reading with the best total score. When you tap Shift to change a word, your choice is remembered on your computer. The model itself does not learn again.

### Training again

The data is not in the repo because each source has its own license. Prepare a folder with:

| File | Content of each line |
| --- | --- |
| wiki/ | the files in the dataset folder of viwik18 |
| vi_sub.txt | word, space, count (FrequencyWords) |
| vi_wf.txt | word, tab, frequency (Vietnamese wordfreq) |
| en_wf.txt | lowercase word a to z, tab, frequency (English wordfreq) |
| talk.txt | optional, one spoken sentence |

```
cd core
cargo build --release
./target/release/train /path/to/data new.bin 400000 650000 1
./target/release/tune new.bin 600 300 /path/to/dev-sets
```

400000 and 650000 are the numbers of pairs and trigrams to keep, and they match the current ship.bin. The last number is the weight of talk.txt. The weight used for ship.bin was not recorded. These commands have only been tried with a small set of fake data.

## vilex_core.wasm

The same Rust code as the desktop app, with a different entry point in core/src/api.rs. This file does not contain the model, the web page loads ship.bin separately.

```
cd core
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/vilex_core.wasm ../model/
base64 -w0 ../model/vilex_core.wasm > ../page/loi.txt
base64 -w0 ../model/ship.bin > ../page/mo-hinh.txt
```

The desktop app does not need the wasm file: it compiles core directly and embeds ship.bin in the executable.

## nhat-loi-cu.wasm

Loaded only when Japanese is turned on in the demo page. It goes with page/nhat-tu-dien.txt, which holds the dictionary and the word connection table of [Mozc](https://github.com/google/mozc). Example: `toukyou` gives 東京. The license is BSD, together with the IPAdic license, see [LICENSE-MOZC-IPADIC.txt](../LICENSE-MOZC-IPADIC.txt).

To change the Japanese part, someone has to find the old code or write it again. The desktop app does not use this file.

## License

A release must credit the sources, and ship.bin should stay under CC BY-SA. The source code of the repo is under [MIT](../LICENSE). No lawyer has reviewed this section.
