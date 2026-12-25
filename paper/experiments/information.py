"""How much of a Vietnamese syllable is carried by letters, vowel quality and tone.

usage: information.py vi_full.txt ../../core/src/syl.rs   (vi_full.txt from FrequencyWords, 2018)
"""

import collections
import math
import re
import sys
import unicodedata

ACUTE, GRAVE, HOOK, TILDE, DOT = "\u0301", "\u0300", "\u0309", "\u0303", "\u0323"
TONES = {ACUTE, GRAVE, HOOK, TILDE, DOT}
ONSETS = "b c ch d đ g gh gi h k kh l m n ng ngh nh p ph r s t th tr v x qu".split()


def read_rhymes(path):
    """The rhyme list is kept in one place, the Rust source."""
    with open(path, encoding="utf8") as file:
        return set(re.search(r'pub const RHYMES: &str = "(.*?)"', file.read())[1].split())


def split_tone(word):
    """Return the word without its tone marks, and the tone marks."""
    marks = unicodedata.normalize("NFD", word)
    tone = "".join(c for c in marks if c in TONES)
    base = "".join(c for c in marks if c not in TONES)
    return unicodedata.normalize("NFC", base), tone


def is_syllable(base, tone, rhymes):
    if len(tone) > 1:
        return False
    for onset in [""] + ONSETS:
        rhyme = base[len(onset) :]
        if base.startswith(onset) and rhyme in rhymes:
            # a final stop only takes the acute or the dot below
            if not re.search("(c|p|t|ch)$", rhyme) or tone in (ACUTE, DOT):
                return True
    return base == "gi"


def plain(base):
    """Letters without vowel quality: đ becomes d, ơ becomes o."""
    return "".join("d" if c == "đ" else unicodedata.normalize("NFD", c)[0] for c in base)


def quality_keys(base):
    """Keys needed for vowel quality. ươ takes one key, not two."""
    return sum(c in "ăâêôơưđ" for c in base) - ("ươ" in base)


def count_syllables(path, rhymes):
    counts = collections.Counter()
    with open(path, encoding="utf8") as file:
        for line in file:
            word, count = line.rsplit(" ", 1)
            base, tone = split_tone(word.lower())
            if is_syllable(base, tone, rhymes):
                counts[(base, tone)] += int(count)
    return counts


def entropy(counts):
    total = sum(counts.values())
    return -sum(n / total * math.log2(n / total) for n in counts.values())


# name, what the user types, how many keys it takes
SCHEMES = [
    ("letters", lambda b, t: plain(b), lambda b, t: len(b)),
    ("letters+quality", lambda b, t: b, lambda b, t: len(b) + quality_keys(b)),
    ("letters+tone", lambda b, t: (plain(b), t), lambda b, t: len(b) + len(t)),
    ("all", lambda b, t: (b, t), lambda b, t: len(b) + quality_keys(b) + len(t)),
]


def main():
    counts = count_syllables(sys.argv[1], read_rhymes(sys.argv[2]))
    total = sum(counts.values())
    full = entropy(counts)
    print("tokens", total, "types", len(counts))
    print("H(syllable)", round(full, 3))
    for name, typed, key_count in SCHEMES:
        groups = collections.Counter()
        most_common = collections.Counter()
        keys = 0
        for (base, tone), count in counts.items():
            group = typed(base, tone)
            groups[group] += count
            most_common[group] = max(most_common[group], count)
            keys += key_count(base, tone) * count
        accuracy = 100 * sum(most_common.values()) / total
        print(
            f"{name} keys {keys / total:.2f} acc {accuracy:.1f}"
            f" residual H {full - entropy(groups):.3f} groups {len(groups)}"
        )


if __name__ == "__main__":
    main()
