//! Parameters of the word guesser. Every number is a cost, -ln(probability): higher is less likely.
use super::STYLES;

/// Parameters that bin/tune.rs can tune on the dev set
#[derive(Clone, Debug)]
pub struct Params {
    /// weight of the language model
    pub lm_weight: f32,
    /// added when the model does not have the pair
    pub backoff_bigram: f32,
    /// added when the model does not have the trigram
    pub backoff_trigram: f32,
    /// this word is in the same language as the previous one
    pub stay_language: f32,
    /// switch from Vietnamese to English
    pub switch_to_english: f32,
    /// switch from English to Vietnamese
    pub switch_to_vietnamese: f32,
    /// start a sentence in English
    pub start_english: f32,
    /// English word that is not in the dictionary
    pub unknown_english: f32,
    pub en_bias: f32,
    /// probability that someone who types tones skips one
    pub skip_tone: f32,
    /// tone key in the middle of the word
    pub tone_mid_word: f32,
    /// cap on the language cost of a word typed with all marks
    pub lm_cap: f32,
    /// typing over a mark that is already there
    pub retype_mark: f32,
    /// has a vowel mark but no tone, for people who usually type no marks
    pub hat_without_tone: f32,
    /// loanword that shares keys with a syllable
    pub loan_word: f32,
    /// rare syllables, place names, slang
    pub rare_syllable: f32,
    /// probability that a tones-only typist skips a vowel mark
    pub skip_hat: f32,
    /// probability that someone who usually types no marks still types one
    pub bare_with_mark: f32,
    /// marks as letters when digits are the habit, or the other way round
    pub other_channel: f32,
    /// vowel mark key far from its letter
    pub distant_mark: f32,
    /// tone key before the vowel
    pub tone_before_vowel: f32,
    /// mark key doubled to cancel the mark
    pub cancelled_mark: f32,
    /// old typing habits fade with every word
    pub habit_decay: f32,
    /// initial cost of each typing habit, in the order of STYLES
    pub style_prior: [f32; STYLES],
    /// bonus for a spelling the user chose
    pub fixed_bonus: f32,
    /// penalty for filling in a vowel mark in a word that has its tone and already makes sense
    pub add_hat: f32,
    /// as above, when there is no word before it
    pub add_hat_first: f32,
    /// number of hypotheses kept after each word
    pub beam: usize,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            lm_weight: 0.85,
            backoff_bigram: 0.96,
            backoff_trigram: 0.576,
            stay_language: 0.045,
            switch_to_english: 4.5,
            switch_to_vietnamese: 2.1,
            start_english: 1.9,
            unknown_english: 6.0,
            en_bias: 0.0,
            skip_tone: 0.003,
            tone_mid_word: 3.75,
            lm_cap: 11.0,
            retype_mark: 3.0,
            hat_without_tone: 3.1,
            loan_word: 6.5,
            rare_syllable: 13.0,
            skip_hat: 0.56,
            bare_with_mark: 0.058,
            other_channel: 3.2,
            distant_mark: 2.0,
            tone_before_vowel: 7.8,
            cancelled_mark: 4.4,
            habit_decay: 0.92,
            style_prior: [0.7, 2.75, 1.9, 3.0, 2.0],
            fixed_bonus: 5.0,
            add_hat: 1.0,
            add_hat_first: 2.0,
            beam: 40,
        }
    }
}

// ---- Thresholds for how common a word is. Below the threshold means more common

/// Very common English words: the, my, is
pub(super) const BASIC_ENGLISH: f32 = 6.3;
/// Words without marks that both languages use often (an, in, me, than, do):
/// inside an English sentence they do not break it
pub(super) const SHARED_WORD: f32 = 8.0;
/// Common English words. The rarer part of the dictionary still has many odd strings
pub(super) const COMMON_ENGLISH: f32 = 12.0;
/// English words rarer than COMMON_ENGLISH still count if more common than the syllable: ops, bots, json
pub(super) const KNOWN_ENGLISH: f32 = 13.0;
/// Vietnamese syllables so rare that they need a familiar neighbour to be chosen, such as pút (puts)
pub(super) const SCARCE_SYLLABLE: f32 = 12.4;
/// Syllables rarer than this do not use pairs with unknown words:
/// são often goes with unknown words only because of São Paulo, which would turn review into são review
pub(super) const ODD_SYLLABLE: f32 = 10.0;

// ---- Penalties and bonuses

/// Two o's make ô, so reading them as oo as in xoong gets a penalty
pub(super) const LITERAL_OO: f32 = 3.0;
/// oo for ô in a word whose other marks, two or more, are digits: D9oong2
pub(super) const DIGITS_AND_DOUBLE_O: f32 = 8.0;
/// A vowel mark was typed but not the bar of đ
pub(super) const MISSING_BAR: f32 = 3.0;
/// A tone was typed but not the bar of đ
pub(super) const MISSING_BAR_WITH_TONE: f32 = 3.0;
/// A tone was typed but no vowel mark: ddojc is đọc, rarely độc
pub(super) const MISSING_HAT_WITH_TONE: f32 = 3.0;
/// p alone starts almost no Vietnamese syllable, apart from a few loanwords such as pin:
/// paanj is phận with a missing h
pub(super) const MISSING_H: f32 = 4.0;
/// Syllable much rarer than the English word with the same keys
pub(super) const RARER_THAN_ENGLISH: f32 = 3.0;
/// Syllable that is not in the model but follows the spelling rules
pub(super) const VALID_SYLLABLE: f32 = 9.0;
/// Syllable not in the model but typed with two kinds of marks: loắt choắt, Đrăk
pub(super) const FULLY_MARKED_RARE: f32 = 9.0;
/// Penalty for text left as typed when the keys give a very common Vietnamese word: English (car, cả)
pub(super) const TWIN_WORD: f32 = 4.0;
/// Like TWIN_WORD, for foreign names (maxi, mãi)
pub(super) const TWIN_NAME: f32 = 5.0;
/// English such as these, there, where: only Vietnamese if the tone comes before the vowel mark, which is rare
pub(super) const HAT_AFTER_TONE: f32 = 4.0;
/// After two English words in a row, each further word makes going back to Vietnamese this much harder
pub(super) const LONG_ENGLISH: f32 = 1.0;
pub(super) const LONG_ENGLISH_MAX: u8 = 3;
/// Cap of the English counter, see Engine::english_streak
pub(super) const ENGLISH_STREAK_MAX: u8 = 6;
/// Bonus when a neighbouring word tells which reading is right, see HINTS
pub(super) const HINT: f32 = 6.0;
/// With no neighbour yet, lean towards exactly the keys typed, the next word can still change it
pub(super) const HINT_ALONE: f32 = 2.0;
/// Penalty for a Vietnamese syllable next to an unfamiliar word when the keys are also common English.
/// Applies to the bound group in HINTS and to rare syllables such as pút (puts)
pub(super) const ALONE: f32 = 10.0;
/// A tone typed over another where the keys are a common English word: cars, parts, charts.
/// Correcting a wrong tone is rarer than writing English
pub(super) const RETYPED_TONE: f32 = 6.0;
/// Penalty for each mark added by the machine when Guess missing marks is off
pub(super) const GUESS_OFF: f32 = 12.0;
/// Cost of a word without marks kept as typed when Guess missing marks is off: chuong. Below English that is not in the
/// dictionary, but high enough that the switch key still offers readings with two or three guessed marks, such as được
pub(super) const UNMARKED_WORD: f32 = 18.0;
/// When the two ways of typing marks (letters, digits) differ by more than this, we know which one
/// this person uses. One typed mark is enough, see other_channel
pub(super) const SURE_CHANNEL: f32 = 2.0;
/// Penalty for reading a name such as Nora as a syllable nobody uses: nỏa
pub(super) const UNKNOWN_NAME: f32 = 14.0;
/// Cost of conf and other names in NAMES_BESIDE_CODE as typed inside a Vietnamese sentence. A hint outweighs it
pub(super) const NAME_ASKED_FOR: f32 = 10.3;
/// Penalty for reading a word of CODE_NAMES or TOOL_NAMES as a syllable
pub(super) const CODE_NAME: f32 = 20.0;
/// Most that a name in FOREIGN_NAMES costs as typed, the same as other names with a capital
pub(super) const KNOWN_NAME: f32 = 8.0;
/// Spelling cost above which a rare syllable with a capital is a foreign name: a tone before the vowel, or changed after
/// another letter
pub(super) const ODD_ORDER: f32 = 6.0;
/// The same for a syllable the model has never seen: also a tone changed (Burks) or a vowel mark typed late (Hamas)
pub(super) const LATE_MARK: f32 = 2.0;
/// Least cost of keeping U27 or A2 as a code when it starts a sentence
pub(super) const OPENING_CODE: f32 = 18.0;
/// Penalty for reading the digit as a mark in a4, co2, top1 when the typist uses letters for marks
pub(super) const REAL_NUMBER: f32 = 20.0;
/// The last letter held down after a whole marked syllable: vàooo
pub(super) const HELD_LETTER: f32 = 2.0;
/// Vietnamese initials: ĐL, SĐT, ƯCLN. High enough that DDL in an English sentence stays as typed
pub(super) const INITIALS: f32 = 5.0;
/// Penalty for reading a word of ENGLISH_ACRONYMS as a syllable
pub(super) const ACRONYM: f32 = 13.0;
/// Most that an acronym in the lists costs as typed
pub(super) const KNOWN_ACRONYM: f32 = 8.0;
/// A syllable rarer than this, in capitals next to a word in small letters, is more likely an acronym: ISP, SARS
pub(super) const RARE_IN_CAPITALS: f32 = 12.0;
/// The tone key stands between two equal vowels that are held: horoo is hỏoo, not hổo
pub(super) const TONE_BEFORE_HELD: f32 = 12.0;
/// Shortened words: khphá, qcáo
pub(super) const SHORTENED: f32 = 2.0;
/// qas kept as typed
pub(super) const PLAIN_QAS: f32 = 12.0;
/// quá written qá. More than SHORTENED, because qas in an English sentence is the plural of qa
pub(super) const QUA_WITHOUT_U: f32 = 7.0;
/// Vietnamese short forms in small letters: đc, đt, sđt
pub(super) const SHORT_FORM: f32 = 5.5;
/// dcd, dmd kept as typed, low enough that an English sentence keeps them
pub(super) const PLAIN_LATE_BAR: f32 = 7.0;
/// A marked name followed by initials: KiênTV
pub(super) const NAME_INITIALS: f32 = 2.0;
/// Last vowel pressed twice to cancel a mark: totoo
pub(super) const CANCELLED_FAR_MARK: f32 = 1.0;
/// Bonus for reading ww as a cancelled w
pub(super) const DOUBLED_W: f32 = 3.0;
/// One extra letter after a whole syllable with three marks or more: dduowjcd
pub(super) const STRAY_LETTER: f32 = 4.0;
/// Loanwords in JOINED_WORDS
pub(super) const JOINED_WORD: f32 = 0.0;
/// Least cost of keeping aj, or a5 from someone who types marks as digits: it is ạ
pub(super) const POLITE_WORD: f32 = 20.0;
/// A number written right after a word with VNI marks: đot87
pub(super) const NUMBER_TAIL: f32 = 2.0;
