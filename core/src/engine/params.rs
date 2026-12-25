//! Tham số của bộ đoán chữ. Mọi số đều là chi phí, tức -ln(xác suất): càng lớn càng khó xảy ra.
use super::STYLES;

/// Tham số chỉnh được bằng bin/tune.rs trên tập dev
#[derive(Clone, Debug)]
pub struct Params {
    /// trọng số của mô hình ngôn ngữ
    pub lm_weight: f32,
    /// cộng thêm khi không có cặp từ trong mô hình
    pub backoff_bigram: f32,
    /// cộng thêm khi không có bộ ba từ trong mô hình
    pub backoff_trigram: f32,
    /// từ này cùng thứ tiếng với từ trước
    pub stay_language: f32,
    /// chuyển từ tiếng Việt sang tiếng Anh
    pub switch_to_english: f32,
    /// chuyển từ tiếng Anh sang tiếng Việt
    pub switch_to_vietnamese: f32,
    /// mở câu bằng tiếng Anh
    pub start_english: f32,
    /// từ tiếng Anh không có trong từ điển
    pub unknown_english: f32,
    pub en_bias: f32,
    /// xác suất người quen gõ thanh lại bỏ thanh
    pub skip_tone: f32,
    /// phím thanh nằm giữa từ
    pub tone_mid_word: f32,
    /// trần chi phí ngôn ngữ của một chữ đã gõ đủ dấu
    pub lm_cap: f32,
    /// gõ đè một dấu đã có
    pub retype_mark: f32,
    /// có dấu mũ mà thiếu thanh, ở người quen gõ không dấu
    pub hat_without_tone: f32,
    /// từ mượn trùng phím với một âm tiết
    pub loan_word: f32,
    /// âm tiết hiếm, địa danh, tiếng lóng
    pub rare_syllable: f32,
    /// xác suất bỏ dấu mũ của người chỉ gõ thanh
    pub skip_hat: f32,
    /// xác suất vẫn gõ dấu của người quen gõ không dấu
    pub bare_with_mark: f32,
    /// gõ dấu bằng chữ khi quen dùng số, hoặc ngược lại
    pub other_channel: f32,
    /// phím dấu mũ nằm xa chữ của nó
    pub distant_mark: f32,
    /// phím thanh đứng trước nguyên âm
    pub tone_before_vowel: f32,
    /// gõ đôi phím dấu để huỷ dấu
    pub cancelled_mark: f32,
    /// thói quen gõ cũ phai dần theo từng từ
    pub habit_decay: f32,
    /// chi phí ban đầu của từng thói quen gõ, theo thứ tự của STYLES
    pub style_prior: [f32; STYLES],
    /// thưởng cho cách viết mà người dùng đã tự chọn
    pub fixed_bonus: f32,
    /// phạt khi tự bù dấu mũ cho một từ đã gõ thanh và đã đủ nghĩa
    pub add_hat: f32,
    /// như trên, khi chưa có từ nào phía trước
    pub add_hat_first: f32,
    /// số giả thuyết giữ lại sau mỗi từ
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

// ---- Ngưỡng độ hay gặp của một từ. Nhỏ hơn ngưỡng là hay gặp hơn

/// Từ Anh rất hay gặp: the, my, is
pub(super) const BASIC_ENGLISH: f32 = 6.3;
/// Từ không dấu mà cả hai thứ tiếng đều hay dùng (an, in, me, than, do):
/// đứng giữa câu tiếng Anh thì không ngắt câu tiếng Anh
pub(super) const SHARED_WORD: f32 = 8.0;
/// Từ Anh hay gặp. Từ điển còn lẫn nhiều chuỗi lạ ở phần hiếm hơn
pub(super) const COMMON_ENGLISH: f32 = 12.0;
/// Từ Anh ít gặp hơn COMMON_ENGLISH vẫn được tính, miễn là hay gặp hơn âm tiết kia: ops, bots, json
pub(super) const KNOWN_ENGLISH: f32 = 13.0;
/// Âm tiết Việt hiếm tới mức phải đứng cạnh từ quen mới được chọn, như pút (puts)
pub(super) const SCARCE_SYLLABLE: f32 = 12.4;
/// Âm tiết hiếm hơn mức này thì không dùng cặp với từ lạ:
/// são hay đi với từ lạ chỉ vì São Paulo, làm sao review thành são review
pub(super) const ODD_SYLLABLE: f32 = 10.0;

// ---- Mức phạt và mức thưởng

/// Hai chữ o là ô, nên đọc thành oo như xoong thì bị phạt
pub(super) const LITERAL_OO: f32 = 3.0;
/// Đã gõ dấu mũ mà không gõ gạch của đ
pub(super) const MISSING_BAR: f32 = 3.0;
/// Đã gõ thanh mà không gõ gạch của đ
pub(super) const MISSING_BAR_WITH_TONE: f32 = 3.0;
/// Đã gõ thanh mà không gõ mũ: ddojc là đọc, ít khi là độc
pub(super) const MISSING_HAT_WITH_TONE: f32 = 3.0;
/// p đứng một mình gần như không mở đầu âm tiết Việt nào, trừ vài từ mượn như pin:
/// paanj là phận gõ sót h
pub(super) const MISSING_H: f32 = 4.0;
/// Âm tiết hiếm hơn hẳn từ Anh trùng phím
pub(super) const RARER_THAN_ENGLISH: f32 = 3.0;
/// Âm tiết không có trong mô hình nhưng đúng luật chính tả
pub(super) const VALID_SYLLABLE: f32 = 9.0;
/// Âm tiết không có trong mô hình nhưng gõ đủ cả mũ lẫn thanh: loắt choắt
pub(super) const FULLY_MARKED_RARE: f32 = 9.0;
/// Phạt chữ để nguyên khi phím cũng ra trọn một từ Việt rất hay gặp: từ Anh (car, cả)
pub(super) const TWIN_WORD: f32 = 4.0;
/// Như TWIN_WORD, cho tên nước ngoài (maxi, mãi)
pub(super) const TWIN_NAME: f32 = 5.0;
/// Từ Anh như these, there, where: chỉ ra chữ Việt nếu gõ thanh trước rồi mới gõ mũ, ít ai gõ vậy
pub(super) const HAT_AFTER_TONE: f32 = 4.0;
/// Đã viết từ hai từ Anh liền nhau thì mỗi từ thêm chừng này khó quay về tiếng Việt
pub(super) const LONG_ENGLISH: f32 = 1.0;
pub(super) const LONG_ENGLISH_MAX: u8 = 3;
/// Trần của bộ đếm đang viết tiếng Anh, xem Engine::english_streak
pub(super) const ENGLISH_STREAK_MAX: u8 = 6;
/// Thưởng khi từ bên cạnh cho biết phải hiểu theo cách nào, xem HINTS
pub(super) const HINT: f32 = 6.0;
/// Chưa có từ nào bên cạnh thì nghiêng về đúng những phím đã gõ, từ kế tiếp vẫn đổi lại được
pub(super) const HINT_ALONE: f32 = 2.0;
/// Phạt âm tiết Việt đứng cạnh một từ không quen, khi phím cũng là từ Anh hay gặp.
/// Tính cho nhóm bound trong HINTS và cho âm tiết hiếm như pút (puts)
pub(super) const ALONE: f32 = 10.0;
/// Gõ đè thanh mà cả dãy phím là từ Anh hay gặp: cars, parts, charts.
/// Gõ sai thanh rồi sửa hiếm hơn viết từ Anh
pub(super) const RETYPED_TONE: f32 = 6.0;
/// Phạt mỗi dấu máy tự thêm khi người dùng tắt Đoán dấu còn thiếu
pub(super) const GUESS_OFF: f32 = 12.0;
/// Hai kênh gõ dấu (bằng chữ, bằng số) chênh nhau hơn mức này thì coi như đã biết người này quen
/// kênh nào. Một dấu đã gõ là đủ, xem other_channel
pub(super) const SURE_CHANNEL: f32 = 2.0;
/// Phạt cách hiểu số là dấu trong a4, co2, top1 khi người gõ quen gõ dấu bằng chữ
pub(super) const REAL_NUMBER: f32 = 20.0;
