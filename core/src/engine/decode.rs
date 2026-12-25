//! Chọn cách hiểu hợp nhất cho một cụm từ: tìm theo chùm, chấm từng cách theo hai từ đứng trước,
//! thói quen gõ và khả năng đang viết tiếng Anh.
use super::{
    keys::split_quotes,
    lexicon::{find_hint, listed, Hint},
    next_english_run,
    params::*,
    Candidate, Context, Engine, Evidence, Lang, Method, Token, STYLES,
};
use crate::model::{NONE, SENTENCE_START, UNKNOWN};
use crate::syl::compose;

/// Cụm ngắn thế này thì không gộp giả thuyết trùng nhau, và giữ chùm rộng gấp ba
const SHORT_PHRASE: usize = 4;
/// Số cách hiểu khác trả về cho mỗi từ
const MAX_ALTS: usize = 8;
/// Khoảng cách khi không còn cách hiểu nào khác
const NO_RIVAL: f32 = 30.0;
/// Cách hiểu bị loại khỏi chùm thì coi như xa ít nhất chừng này
const OUT_OF_BEAM: f32 = 25.0;

/// Mọi thứ cần biết về một từ trước khi tìm. Các danh sách đi song song với candidates
struct Slot {
    candidates: Vec<Candidate>,
    /// phím là một trong những từ Anh cơ bản: the, my, is
    basic: bool,
    /// phím ra trọn một từ Việt rất hay gặp mà cũng là từ Anh
    twin: f32,
    /// phạt âm tiết hiếm hơn hẳn từ Anh trùng phím
    rare: Vec<f32>,
    /// từ Anh hay gặp mà cũng có trong kho tên nước ngoài: sau nó vẫn là câu tiếng Anh
    is_name: Vec<bool>,
    /// chữ để nguyên mà cả hai thứ tiếng đều dùng
    is_shared: Vec<bool>,
    doubts: Vec<Doubt>,
    /// điểm cộng cho từng cặp (từ trước, từ này), xếp theo từ trước. Rỗng: không có chữ nào trong
    /// HINTS
    hints: Vec<f32>,
}

/// Mức phạt một cách đọc ra chữ Việt khi phím cũng là một từ Anh hay gặp
#[derive(Clone, Copy, Default)]
struct Doubt {
    /// khi đứng cạnh từ lạ
    alone: f32,
    /// khi gõ đè thanh
    retyped: f32,
}

#[derive(Clone, Copy)]
struct Hypothesis {
    cost: f32,
    /// phạt vì chữ trước đứng lẻ, trả lại nếu từ sau hay đi với nó; số âm là chưa tính
    alone: f32,
    context: Context,
    /// giả thuyết ở bước trước, và cách hiểu đã chọn ở bước này
    from: usize,
    candidate: usize,
}

/// Kết quả tìm, gộp mọi thói quen gõ
struct Search {
    best: f32,
    /// cách hiểu được chọn cho từng từ
    path: Vec<usize>,
    /// chi phí tốt nhất đi qua từng cách hiểu
    through: Vec<Vec<f32>>,
}

impl Engine {
    /// Giải mã một cụm. locked: chữ đã chốt cho từng từ (rỗng là chưa)
    pub fn decode(&self, words: &[&str], locked: &[&str], before: Context) -> Vec<Token> {
        if words.is_empty() {
            return vec![];
        }
        // dấu nháy ở hai đầu từ là dấu câu: đoán phần chữ, xong rồi gắn lại
        let quoted: Vec<_> = words.iter().map(|word| split_quotes(word)).collect();
        let words: Vec<&str> = quoted.iter().map(|q| q.1).collect();
        let locked: Vec<&str> = locked.iter().map(|text| split_quotes(text).1).collect();
        let slots = self.slots(&words, &locked, before);
        let mut search = Search {
            best: f32::MAX,
            path: vec![0; slots.len()],
            through: slots
                .iter()
                .map(|s| vec![f32::MAX; s.candidates.len()])
                .collect(),
        };
        for style in 0..STYLES {
            self.search_style(style, &slots, before, &mut search);
        }
        (0..words.len())
            .map(|i| {
                let (open, word, close) = quoted[i];
                let token = self.token(word, &slots[i].candidates, i, &search);
                if open.is_empty() && close.is_empty() {
                    token
                } else {
                    token.in_quotes(open, close)
                }
            })
            .collect()
    }

    // ---- chuẩn bị từng từ

    fn slots(&self, words: &[&str], locked: &[&str], before: Context) -> Vec<Slot> {
        let mut candidates: Vec<Vec<Candidate>> = words
            .iter()
            .enumerate()
            .map(|(i, word)| {
                let lock = locked.get(i).copied().unwrap_or("");
                let first = i == 0 && before.before_last == NONE;
                self.candidates(word, lock, first)
            })
            .collect();
        self.keep_real_numbers(words, &mut candidates);
        let hints: Vec<Vec<f32>> = (0..words.len())
            .map(|i| self.hint_scores(words, &candidates, i, before))
            .collect();
        let twins: Vec<f32> = (0..words.len())
            .map(|i| self.twin_penalty(words, &candidates, i))
            .collect();
        words
            .iter()
            .zip(candidates)
            .zip(hints.into_iter().zip(twins))
            .map(|((word, candidates), (hints, twin))| {
                let name = self.foreign_name(&word.to_ascii_lowercase());
                let shared = self.is_shared(word);
                let literal = |c: &Candidate| c.lang == Lang::Vi && c.text == **word;
                Slot {
                    basic: self.is_basic(word),
                    twin,
                    rare: self.rare_penalties(word, &candidates),
                    is_name: candidates
                        .iter()
                        .map(|c| literal(c) && name == Some(c.id))
                        .collect(),
                    is_shared: candidates.iter().map(|c| literal(c) && shared).collect(),
                    doubts: self.doubts(word, &candidates),
                    hints,
                    candidates,
                }
            })
            .collect()
    }

    /// first: chưa có từ nào phía trước
    fn candidates(&self, word: &str, lock: &str, first: bool) -> Vec<Candidate> {
        let mut found = self.analyze(word);
        if !lock.is_empty() {
            found.retain(|c| c.text == lock);
            if found.is_empty() {
                found.push(self.locked_candidate(lock));
            }
        }
        // chữ đúng y như phím đã là một từ thì đừng vội thêm dấu mũ: tes ra té, chỉ kinh tes mới ra
        // tế.
        // Trừ người quen gõ thanh mà bỏ mũ, và trừ gạch của đ: dax vẫn là đã
        let complete =
            |c: &Candidate| c.id != UNKNOWN && c.marks.typed_tone > 0 && c.marks.missing_hats == 0;
        if !self.skips_hats() && found.iter().any(complete) {
            let penalty = if first {
                self.params.add_hat_first
            } else {
                self.params.add_hat
            };
            for c in found.iter_mut().filter(|c| c.marks.typed_tone > 0) {
                let only_bar = c.text.to_lowercase().starts_with('đ') && c.marks.typed_hats == 0;
                if c.marks.missing_hats > only_bar as u8 {
                    c.cost += penalty;
                }
            }
        }
        found
    }

    /// Người đang gõ dấu bằng chữ mà viết a4, co2, top1 thì số đó là số thật, không phải thanh.
    /// Chỉ ở kiểu Mix. hoc5 thì vẫn là học, vì có người gõ mũ bằng chữ mà gõ thanh bằng số
    fn keep_real_numbers(&self, words: &[&str], candidates: &mut [Vec<Candidate>]) {
        if self.method != Method::Mix {
            return;
        }
        let h = &self.habits;
        // dương: quen gõ dấu bằng chữ, âm: quen gõ bằng số
        let habit = h[2].min(h[3]) - h[0].min(h[1]);
        let mut by_letters = habit > SURE_CHANNEL;
        for (i, word) in words.iter().enumerate() {
            if by_letters && self.is_numbered(word) {
                for c in candidates[i].iter_mut().filter(|c| c.marks.digits > 0) {
                    c.cost += REAL_NUMBER;
                }
            }
            by_letters |= habit > -SURE_CHANNEL && self.marked_by_letters(word, &candidates[i]);
        }
    }

    /// Một chữ cái, từ mượn hoặc công thức, rồi tới số: a4, top1, co2.
    /// Một chữ cái mà có cả số của mũ lẫn số của thanh thì vẫn là VNI: o73 là ở.
    /// Từ người dùng đã tự đổi thì theo ý họ
    fn is_numbered(&self, word: &str) -> bool {
        let low = word.to_ascii_lowercase();
        let letters = low.trim_end_matches(|c: char| c.is_ascii_digit());
        let digits = &low[letters.len()..];
        let hat_and_tone = digits.len() == 2 && digits.starts_with(['6', '7', '8']);
        !digits.is_empty()
            && ((letters.len() == 1 && !hat_and_tone)
                || self.is_loan(letters)
                || listed(super::lexicon::CODES, &low))
            && !self.fixed.iter().any(|f| f.0 == low)
    }

    /// Phím ra trọn một chữ Việt có dấu gõ bằng chữ. Từ Anh như box, mix thì chưa nói lên gì
    fn marked_by_letters(&self, word: &str, candidates: &[Candidate]) -> bool {
        let marked = |c: &Candidate| {
            c.is_known_syllable()
                && c.cost < 1.0
                && c.marks.letters > 0
                && c.marks.digits == 0
                && c.marks.is_full()
        };
        !self.is_loan(word)
            && !self.is_english(word, COMMON_ENGLISH)
            && candidates.iter().any(marked)
    }

    /// Chữ đã chốt mà không nằm trong các cách hiểu
    fn locked_candidate(&self, text: &str) -> Candidate {
        let id = self.model.word_id(text);
        Candidate {
            lang: if id == UNKNOWN { Lang::En } else { Lang::Vi },
            id,
            text: text.to_string(),
            cost: 0.0,
            marks: Evidence::default(),
        }
    }

    /// Dãy phím là một từ Anh hay gặp, còn âm tiết đọc ra thì hiếm hơn hẳn hoặc phải ghép dấu gượng
    /// ép:
    /// maps, guns, cars. Chỉ tính khi từ trước không phải tiếng Việt,
    /// vì giữa câu tiếng Việt thì âm tiết vẫn dễ xảy ra hơn
    fn rare_penalties(&self, word: &str, candidates: &[Candidate]) -> Vec<f32> {
        let low = word.to_ascii_lowercase();
        let english = self.model.en.get(low.as_str()).copied();
        let english = english.filter(|c| *c < COMMON_ENGLISH);
        candidates
            .iter()
            .map(|c| {
                let rarer = english.is_some_and(|e| {
                    c.lang == Lang::Vi
                        && c.text != word
                        && (c.cost > 0.0 || self.model.uni(c.id) > e + 1.0)
                });
                if rarer {
                    RARER_THAN_ENGLISH
                } else {
                    0.0
                }
            })
            .collect()
    }

    /// Phím ra trọn một từ Việt rất hay gặp mà cũng là từ Anh: car là cả, been là bên.
    /// Trừ khi đang ở giữa câu tiếng Anh, và trừ khi từ ngay sau là một từ Anh rất hay gặp: cow
    /// and, car or
    fn twin_penalty(&self, words: &[&str], candidates: &[Vec<Candidate>], i: usize) -> f32 {
        let english_next = words.get(i + 1).is_some_and(|next| {
            let vietnamese_too = candidates[i + 1]
                .iter()
                .any(|c| c.is_known_syllable() && c.text == **next);
            self.is_basic(next) && !vietnamese_too
        });
        let word = words[i];
        let common_syllable = |c: &Candidate| {
            c.is_known_syllable()
                && c.cost < 1.0
                && c.text != word
                && c.marks.typed() > 0
                && c.marks.is_full()
                && self.model.uni(c.id) < 7.5
        };
        if !english_next && !self.is_loan(word) && candidates[i].iter().any(common_syllable) {
            TWIN_WORD
        } else {
            0.0
        }
    }

    fn doubts(&self, word: &str, candidates: &[Candidate]) -> Vec<Doubt> {
        let bound = find_hint(word).is_some_and(|h| h.bound);
        let low = word.to_ascii_lowercase();
        let english = self.model.en.get(low.as_str()).copied().unwrap_or(f32::MAX);
        candidates
            .iter()
            .map(|c| {
                if !c.is_known_syllable() || c.text == word || c.marks.letters == 0 {
                    return Doubt::default();
                }
                let rarity = self.model.uni(c.id);
                let english_word =
                    english < COMMON_ENGLISH || (english < KNOWN_ENGLISH && english < rarity);
                if !bound && !english_word {
                    return Doubt::default();
                }
                let letters = self.model.words[c.id as usize].base.len();
                let retyped = word.len() > letters + c.marks.letters as usize;
                Doubt {
                    alone: if bound || rarity > SCARCE_SYLLABLE {
                        ALONE
                    } else {
                        0.0
                    },
                    retyped: if retyped { RETYPED_TONE } else { 0.0 },
                }
            })
            .collect()
    }

    /// Điểm cộng cho từng cặp (từ trước, từ này), chỉ tính khi có một chữ trong HINTS
    fn hint_scores(
        &self,
        words: &[&str],
        candidates: &[Vec<Candidate>],
        i: usize,
        before: Context,
    ) -> Vec<f32> {
        let this = find_hint(words[i]);
        let previous = i.checked_sub(1).and_then(|k| find_hint(words[k]));
        if this.is_none() && previous.is_none() {
            return vec![];
        }
        let outside = self
            .model
            .words
            .get(before.last as usize)
            .map_or_else(String::new, |w| {
                compose(&w.base.iter().collect::<String>(), w.tone, false)
            });
        let neighbours: Vec<&str> = match i {
            0 => vec![&outside],
            _ => candidates[i - 1].iter().map(|c| c.text.as_str()).collect(),
        };
        let alone = i == 0 && matches!(before.last, NONE | SENTENCE_START);
        // Chữ trong bảng không kê từ đứng trước (this) mà đứng sau một từ Anh hay gặp hơn âm
        // tiết Việt cùng mặt chữ (check this, I love this) thì giữ nguyên chữ Anh. Chữ có kê
        // (max) thì đã theo bảng: queen max số vẫn là quên mã số
        let english = |left: &str| {
            let low = left.to_ascii_lowercase();
            let id = self.model.word_id(&low);
            left.is_ascii()
                && self.model.en.get(low.as_str()).is_some_and(|e| {
                    *e < COMMON_ENGLISH && (id == UNKNOWN || *e < self.model.uni(id))
                })
        };
        let mut scores = Vec::with_capacity(neighbours.len() * candidates[i].len());
        for left in neighbours {
            for c in &candidates[i] {
                let kept =
                    this.is_some_and(|h| h.before.is_empty() && c.text.eq_ignore_ascii_case(h.raw));
                let here = this.map_or(0.0, |h| h.score_after(left, &c.text, alone))
                    + if kept && !alone && english(left) {
                        HINT + 2.0
                    } else {
                        0.0
                    };
                let there = previous.map_or(0.0, |h| h.score_before(left, &c.text));
                scores.push(here + there);
            }
        }
        scores
    }

    // ---- tìm theo chùm

    /// Chi phí của các dấu đã gõ và còn thiếu, nếu người này có thói quen gõ thứ style
    pub(super) fn style_cost(&self, style: usize, marks: &Evidence) -> f32 {
        let p = &self.params;
        let times = |n: u8, probability: f32| n as f32 * -probability.ln();
        let (skip_hat, skip_tone) = match style {
            0 | 2 => (0.0003, 0.0001),
            1 | 3 => (p.skip_hat, p.skip_tone),
            _ => (1.0 - p.bare_with_mark, 1.0 - p.bare_with_mark),
        };
        let other_channel = match style {
            0 | 1 => marks.digits,
            2 | 3 => marks.letters,
            _ => 0,
        };
        let half = style == 4 && marks.typed_hats > 0 && marks.missing_tone > 0;
        (if half { p.hat_without_tone } else { 0.0 })
            + times(marks.missing_hats, skip_hat)
            + times(marks.typed_hats, 1.0 - skip_hat)
            + times(marks.missing_tone, skip_tone)
            + times(marks.typed_tone, 1.0 - skip_tone)
            + other_channel as f32 * p.other_channel
    }

    fn search_style(&self, style: usize, slots: &[Slot], before: Context, search: &mut Search) {
        let mut beams: Vec<Vec<Hypothesis>> = Vec::with_capacity(slots.len() + 1);
        beams.push(vec![Hypothesis {
            cost: self.habits[style] + self.params.style_prior[style],
            alone: 0.0,
            context: before,
            from: 0,
            candidate: 0,
        }]);
        let short = slots.len() <= SHORT_PHRASE;
        for slot in slots {
            let next = self.extend(style, slot, &beams[beams.len() - 1], short);
            beams.push(next);
        }
        search.collect(&beams);
    }

    /// Nối thêm một từ vào mọi giả thuyết, rồi giữ lại những giả thuyết tốt nhất
    fn extend(
        &self,
        style: usize,
        slot: &Slot,
        beam: &[Hypothesis],
        short: bool,
    ) -> Vec<Hypothesis> {
        let count = slot.candidates.len();
        let typing: Vec<f32> = slot
            .candidates
            .iter()
            .map(|c| c.cost + self.style_cost(style, &c.marks))
            .collect();
        let mut next: Vec<Hypothesis> = Vec::with_capacity(beam.len() * count);
        for (from, h) in beam.iter().enumerate() {
            for (k, c) in slot.candidates.iter().enumerate() {
                let hint = slot.hints.get(h.candidate * count + k);
                let hint = hint.copied().unwrap_or(0.0);
                let (language, context) = self.language_cost(slot, k, &h.context);
                let (doubt, alone) = self.doubt_cost(slot.doubts[k], c, h, hint > 0.0);
                let fluent = h.context.lang == Lang::Vi && c.cost < self.params.distant_mark;
                let rare = if fluent { 0.0 } else { slot.rare[k] };
                let new = Hypothesis {
                    cost: h.cost + doubt + typing[k] + language + rare - hint,
                    alone,
                    context,
                    from,
                    candidate: k,
                };
                let twin = if short {
                    None
                } else {
                    next.iter_mut().find(|y| y.same_state(&new))
                };
                match twin {
                    Some(old) if new.cost < old.cost => {
                        // english_run giữ theo giả thuyết gặp trước
                        let english_run = old.context.english_run;
                        *old = new;
                        old.context.english_run = english_run;
                    }
                    Some(_) => {}
                    None => next.push(new),
                }
            }
        }
        next.sort_by(|a, b| a.cost.total_cmp(&b.cost));
        next.truncate(if short {
            self.params.beam * 3
        } else {
            self.params.beam
        });
        next
    }

    /// Chi phí ngôn ngữ khi thêm cách hiểu thứ k, và ngữ cảnh sau đó
    fn language_cost(&self, slot: &Slot, k: usize, before: &Context) -> (f32, Context) {
        let p = &self.params;
        let c = &slot.candidates[k];
        let long_english = before.english_run >= 2;
        let (cost, last, lang) = match c.lang {
            Lang::Neutral => (0.0, NONE, before.lang),
            Lang::Vi => {
                let switch = match before.lang {
                    Lang::Vi => p.stay_language,
                    Lang::En => {
                        let run = before.english_run.saturating_sub(1).min(LONG_ENGLISH_MAX);
                        p.switch_to_vietnamese + LONG_ENGLISH * run as f32
                    }
                    Lang::Neutral => 0.35,
                };
                let twin = if slot.is_name[k] && !long_english {
                    slot.twin
                } else {
                    0.0
                };
                let still_english = before.lang == Lang::En && slot.is_shared[k];
                let lang = if slot.is_name[k] || still_english {
                    Lang::En
                } else {
                    Lang::Vi
                };
                (self.sequence_cost(c, before) + switch + twin, c.id, lang)
            }
            Lang::En => {
                let cost = match before.lang {
                    Lang::En => p.stay_language + if long_english { 0.0 } else { slot.twin },
                    Lang::Vi => p.switch_to_english + slot.twin,
                    Lang::Neutral => p.start_english + slot.twin,
                };
                (cost, c.id, Lang::En)
            }
        };
        let context = Context {
            before_last: if c.lang == Lang::Neutral {
                NONE
            } else {
                before.last
            },
            last,
            lang,
            english_run: next_english_run(before.english_run, lang, c.lang, slot.basic),
        };
        (cost, context)
    }

    /// Chữ Việt này có hay đi sau hai từ trước không
    fn sequence_cost(&self, c: &Candidate, before: &Context) -> f32 {
        let p = &self.params;
        let backoff = (p.backoff_bigram, p.backoff_trigram);
        let has_last = !matches!(before.last, UNKNOWN | SENTENCE_START | NONE);
        let odd_pair = c.id == UNKNOWN && has_last && self.model.uni(before.last) > ODD_SYLLABLE;
        let cost = p.lm_weight
            * if odd_pair {
                self.model.uni(UNKNOWN) + p.backoff_bigram
            } else {
                self.model
                    .lm(before.before_last, before.last, c.id, backoff)
            };
        if c.marks.mark_keys() > 0 && c.marks.is_full() {
            cost.min(p.lm_cap)
        } else {
            cost
        }
    }

    /// Từ này đứng cạnh từ lạ thì phạt, từ sau hay đi với nó thì trả lại. Đầu câu thì chờ từ sau
    /// mới tính.
    /// Trả về (chi phí thêm, khoản phạt mang sang từ sau)
    fn doubt_cost(&self, doubt: Doubt, c: &Candidate, h: &Hypothesis, hinted: bool) -> (f32, f32) {
        let (mut cost, mut carried) = (doubt.retyped, 0.0);
        if c.lang == Lang::Neutral || (h.alone == 0.0 && doubt.alone == 0.0) {
            return (cost, carried);
        }
        let last = h.context.last;
        let linked = hinted || (c.id != UNKNOWN && self.model.linked(last, c.id));
        if linked == (h.alone > 0.0) {
            cost -= h.alone;
        }
        if doubt.alone > 0.0 {
            if matches!(last, SENTENCE_START | NONE) {
                carried = -doubt.alone;
            } else if !linked {
                carried = doubt.alone;
                cost += doubt.alone;
            }
        }
        (cost, carried)
    }

    // ---- kết quả

    fn token(&self, raw: &str, candidates: &[Candidate], i: usize, search: &Search) -> Token {
        let mut alts: Vec<(String, Lang, f32)> = vec![];
        for (c, through) in candidates.iter().zip(&search.through[i]) {
            let distance = if *through < f32::MAX {
                through - search.best
            } else {
                let rarity = if c.lang == Lang::Vi {
                    self.model.uni(c.id)
                } else {
                    0.0
                };
                OUT_OF_BEAM + c.cost + self.style_cost(0, &c.marks) + rarity
            };
            match alts.iter_mut().find(|a| a.0 == c.text) {
                Some(a) if distance < a.2 => (a.1, a.2) = (c.lang, distance),
                Some(_) => {}
                None => alts.push((c.text.clone(), c.lang, distance)),
            }
        }
        alts.sort_by(|x, y| x.2.total_cmp(&y.2));
        let chosen = &candidates[search.path[i]];
        let rival = alts.iter().find(|a| a.0 != chosen.text);
        let margin = rival.map_or(NO_RIVAL, |a| a.2);
        alts.truncate(MAX_ALTS);
        Token {
            raw: raw.to_string(),
            text: chosen.text.clone(),
            lang: chosen.lang,
            margin,
            alts,
            marks: chosen.marks,
        }
    }
}

impl Hypothesis {
    fn same_state(&self, other: &Hypothesis) -> bool {
        let (a, b) = (&self.context, &other.context);
        a.before_last == b.before_last
            && a.last == b.last
            && a.lang == b.lang
            && self.candidate == other.candidate
    }
}

impl Search {
    /// Lần ngược từng giả thuyết cuối để biết nó đi qua những cách hiểu nào
    fn collect(&mut self, beams: &[Vec<Hypothesis>]) {
        let count = beams.len() - 1;
        for (end, h) in beams[count].iter().enumerate() {
            let better = h.cost < self.best;
            if better {
                self.best = h.cost;
            }
            let mut at = end;
            for i in (0..count).rev() {
                let step = &beams[i + 1][at];
                let through = &mut self.through[i][step.candidate];
                *through = through.min(h.cost);
                if better {
                    self.path[i] = step.candidate;
                }
                at = step.from;
            }
        }
    }
}

fn is_number(text: &str) -> bool {
    text.bytes().all(|c| c.is_ascii_digit())
}

impl Hint {
    /// Từ trong bảng đứng sau left, và được hiểu là text. alone: không biết từ trước là gì
    fn score_after(&self, left: &str, text: &str, alone: bool) -> f32 {
        if !text.eq_ignore_ascii_case(self.raw) {
            return if listed(self.vi_before, left) {
                HINT
            } else {
                0.0
            };
        }
        if alone {
            return if self.bound { 0.0 } else { HINT_ALONE };
        }
        if listed(self.before, left) {
            HINT + 2.0
        } else {
            0.0
        }
    }

    /// Từ trong bảng được hiểu là left, và đứng trước text
    fn score_before(&self, left: &str, text: &str) -> f32 {
        let number = is_number(text);
        if left.eq_ignore_ascii_case(self.raw) {
            if listed(self.after, text) {
                HINT
            } else if number && text.len() < 4 {
                HINT / 2.0
            } else {
                0.0
            }
        } else if listed(self.vi_after, text) || (number && text.len() > 3) {
            HINT
        } else {
            0.0
        }
    }
}
