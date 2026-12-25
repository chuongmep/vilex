//! Danh sách từ tự soạn, giúp phân biệt từ mượn với chữ Việt trùng phím.
//! Trong các chuỗi danh sách, mỗi từ có dấu cách ở cả hai bên để tìm trọn từ.

/// Chữ vừa là từ mượn vừa là cách gõ Telex đúng của một từ Việt rất hay gặp,
/// nên phải nhìn từ bên cạnh mới biết.
/// Mô hình đếm từ Wikipedia nên không biết "giá max" hay "chơi max". Danh sách tự soạn.
pub(super) struct Hint {
    pub raw: &'static str,
    /// đứng trước từ mượn
    pub before: &'static str,
    /// đứng sau từ mượn
    pub after: &'static str,
    /// đứng trước từ Việt
    pub vi_before: &'static str,
    /// đứng sau từ Việt
    pub vi_after: &'static str,
    /// chữ Việt này hầu như chỉ đi với vài từ quen, như ơn trong cảm ơn:
    /// đứng cạnh từ lạ thì hiểu là từ mượn
    pub bound: bool,
}

const fn bound(raw: &'static str, vi_before: &'static str, vi_after: &'static str) -> Hint {
    Hint {
        raw,
        before: "",
        after: "",
        vi_before,
        vi_after,
        bound: true,
    }
}

/// Muốn thêm một từ thì thêm một dòng vào bảng này
#[rustfmt::skip]
const HINTS: [Hint; 15] = [
    // max hay mã
    Hint {
        raw: "max",
        before: " giá độ mức chơi lên bật lượng loa hình ngon đẹp rẻ vui gắng điểm trị nâng đạt ưu \
            lương giảm đến tới min pro full size cày đánh hay nhanh mạnh to cao sáng nóng \
            lạnh chậm khỏe khoẻ tầm khoảng phê xinh đỉnh đắt chất đông volume ",
        after: " điểm giá tốc level ping size speed cấp lương min pro lực công damage dame hp ",
        vi_before: "",
        vi_after: " số vạch nguồn hóa hoá giảm xác này đó kia đây của là lỗi code otp qr pin zip \
            khách nhân hàng sản đơn bưu độc gì nào mới cũ đúng sai bảo truy đăng khuyến ưu \
            vùng tỉnh máy lớp học lệnh chứng cổ thẻ tài giao và có không bị ",
        bound: false,
    },
    // air hay ải
    bound(
        "air",
        " cửa vượt qua ",
        " nam ",
    ),
    // best hay bét
    bound(
        "best",
        " đứng hạng nát chót say bẹp ",
        " nhè bảng lớp ",
    ),
    // bots hay bót
    bound(
        "bots",
        " đồn lô ",
        " giặc gác ",
    ),
    // docs hay dóc
    bound(
        "docs",
        " nói chuyện ",
        " tổ ",
    ),
    // last hay lát
    bound(
        "last",
        " một chờ đợi chốc mấy vài từng thành gạch đá lúc xếp lót ốp thể hai ba bốn năm cắt \
          thái ",
        " nữa sau nền sàn gạch đá đường sân mỏng bánh thịt cá chanh cam giò chả phô khoai dứa \
          xoài chuối vỉa ",
    ),
    // low hay lơ
    bound(
        "low",
        " làm giả phớt xanh ngó bơ tỉnh ngây đừng ",
        " đi là đãng lửng mơ ngơ lớ xe mình tôi tao em anh nó luôn tịt láo lắc thơ ",
    ),
    // mix hay mĩ
    bound(
        "mix",
        " nước người châu bắc nam âu hoa mậu tinh thẩm sang ở đi hàng đồng lính quân thuần đô \
          mỹ ",
        " thuật miều phẩm nhân mãn lệ tho ",
    ),
    // ops hay óp
    bound(
        "ops",
        " cua ọp ",
        " ép ",
    ),
    // own hay ơn
    bound(
        "own",
        " cảm cám biết vô làm trả đền nhớ đội mang chịu tạ hàm ban gia công thâm vong đáp \
          quên lòng nặng ",
        " trời cha mẹ nghĩa huệ chúa phước phúc đảng bác phật tổ thầy cô sâu nặng cứu sinh \
          dưỡng đức thánh ",
    ),
    // row hay rơ
    bound(
        "row",
        " ăn độ bị ",
        " moóc le ma ",
    ),
    // see hay sê
    bound(
        "see",
        " sum son ",
        " ri nô ",
    ),
    // six hay sĩ
    bound(
        "six",
        " bác ca nghệ tiến chiến thạc họa hoạ nhạc liệt nha binh dũng văn thi võ y tu giáo \
          đạo kẻ hạ thượng trung đại tướng viện nữ nho hàn ẩn danh chí học thân trí tráng tử \
          vệ cư du ",
        " quan tử số diện khí phu nhân nông hiền lâm hoạn thế lắm quá hão ",
    ),
    // this hay thí: thí điểm, thí sinh, thí nghiệm. Đứng đầu câu hay sau chữ Anh thì vẫn là this
    Hint {
        raw: "this",
        before: "",
        after: "",
        vi_before: "",
        vi_after: " điểm sinh nghiệm chủ mạng ",
        bound: false,
    },
    // trust hay trút
    bound(
        "trust",
        " như mưa lột ào ",
        " giận bỏ xuống hết hơi nước vào ra lên được gánh bầu cơn sạch cả linh nỗi ",
    ),
];

/// Công thức, mã hay viết hoa mà trùng cách gõ VNI của một chữ
pub(super) const CODES: &str = " co2 so2 no2 ";
/// Mã viết hoa một chữ cái vẫn được hiểu là VNI: O73 là Ở, U73 là Ử
pub(super) const CAPITAL_VNI: &str = " o73 u73 ";

/// Từ mượn tiếng Anh hay chen vào câu tiếng Việt và trùng phím với một âm tiết. Danh sách tự soạn.
#[rustfmt::skip]
pub(super) const LOAN_WORDS: &str = " app asap bar bias boom boost boot boots bot box bug burn bus case cast charm chat check \
    cheers chef chip chips class clip code combo cool cost course cron cup cups deal demo \
    design dev disk door dress drums error ex farm file fit fix flex food form free game gas \
    gif gift gifts gym host hosts how hub inbox jeans jet job laser last lazy lens less like \
    link list live look loop loops loot mail mask max meet meme menu mess message mix mobile \
    mood most nerf next norm now offer order out owner page paper park part party pass past \
    pasta paste per pet pets plus pose post poster power pro push queen quest queue report \
    reset resort rest review roast robot room root rose router sale scan server set setup sex \
    sexy ship shop show sir six size slow smart snack sofa software sort source spa staff \
    star start status step stock store story stress style super support surf task tasks tax \
    taxi team test text theme themes there these tips toast tool top topic tour toxic trap \
    trend trip type update user vest video view virus visa vs wax web week wow zoom ";

pub(super) fn find_hint(raw: &str) -> Option<&'static Hint> {
    HINTS.iter().find(|h| h.raw.eq_ignore_ascii_case(raw))
}

/// Danh sách có chứa trọn từ này không, không phân biệt hoa thường
pub(super) fn listed(list: &str, word: &str) -> bool {
    list.contains(&format!(" {} ", word.to_lowercase()))
}
