//! Hand-written word lists that help tell loanwords from Vietnamese words with the same keys.
//! In the list strings every word has a space on both sides, so that whole words can be found.

/// Text that is both a loanword and the correct Telex keys of a very common Vietnamese word,
/// so only the neighbouring words can tell.
/// The model counts from Wikipedia, so it does not know "giá max" or "chơi max". Hand-written list.
pub(super) struct Hint {
    pub raw: &'static str,
    /// comes before the loanword
    pub before: &'static str,
    /// comes after the loanword
    pub after: &'static str,
    /// comes before the Vietnamese word
    pub vi_before: &'static str,
    /// comes after the Vietnamese word
    pub vi_after: &'static str,
    /// this Vietnamese word almost always goes with a few familiar words, like ơn in cảm ơn:
    /// next to an unfamiliar word it is read as the loanword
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

/// Keys that spell a word with oo exactly as typed, but usually the word with ô
const fn bound_oo(raw: &'static str, before: &'static str, after: &'static str) -> Hint {
    Hint {
        raw,
        before,
        after,
        vi_before: "",
        vi_after: "",
        bound: false,
    }
}

/// Words that come before DDL, the database term
pub(super) const DATABASE_WORDS: &str = " sql mysql postgres postgresql sqlite oracle database db \
    schema dbt hive snowflake bigquery flyway migration query script file export generate run dml \
    dcl lệnh câu pháp ngữ ";

/// English words that come right before a noun or a command. None of them is a common Vietnamese word
pub(super) const BEFORE_ENGLISH_NOUN: &str =
    " the this that these with use used using install run running of \
    for from and or sudo rm man brew apt ";

/// Strings in the English dictionary that Vietnamese typists use as short forms: đc, đt
const fn short_form(raw: &'static str) -> Hint {
    Hint {
        raw,
        before: BEFORE_ENGLISH_NOUN,
        after: "",
        vi_before: "",
        vi_after: "",
        bound: false,
    }
}

/// To add a word, add one line to this table
#[rustfmt::skip]
const HINTS: &[Hint] = &[
    // theme or thêm. viết theme and viết thêm are both fine, so those stay thêm, the far more common word
    Hint {
        raw: "theme",
        before: " dark light đổi cài cái file bộ chọn dùng tạo web wordpress vscode game zalo the this a \
            new sửa lưu bản lý lỗi của nhưng mà xong ",
        after: " dark light tối sáng màu park song is and for này mới cũ đó mặc của bị đang bằng trên vẫn ",
        vi_before: "",
        vi_after: "",
        bound: false,
    },
    // tar, the archive format, or tả
    Hint {
        raw: "tar",
        before: " file tệp tin lệnh kho nén dạng bằng gói the a ",
        after: " gz xz zip file command ",
        vi_before: "",
        vi_after: "",
        bound: false,
    },
    // max or mã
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
    // air or ải
    bound(
        "air",
        " cửa vượt qua ",
        " nam ",
    ),
    // best or bét
    bound(
        "best",
        " đứng hạng nát chót say bẹp ",
        " nhè bảng lớp ",
    ),
    // bar, a place to drink or a unit, or bả
    Hint {
        raw: "bar",
        before: " quán quầy mini sky rooftop pub ngoài đi trong ",
        after: " ngoài club pub ",
        vi_before: " bùa ",
        vi_after: " chó chuột vai mồi ",
        bound: false,
    },
    // var, the keyword, or vả
    bound(
        "var",
        " vất nhờ cây quả trái lá sung bị ăn phải cho tát đáng ",
        " lại chăng vào mồm miệng mặt má mỏ cho vỡ đấy ",
    ),
    // char, the type, or chả
    Hint {
        raw: "char",
        before: " const unsigned signed static extern inline register volatile wchar kiểu ",
        after: " const ",
        vi_before: " giò bún nem bánh cơm cá ăn còn tôi nó em anh mình chúng con tao họ thì mà cũng ",
        vi_after: " giò biết hiểu thấy có ai là cần phải sao hề được làm muốn thèm còn ra gì bao mấy lẽ lụa cá quế mực bò leo đâu đi mua nghe ăn uống chịu khác vậy ",
        bound: true,
    },
    // xor, the operation, or xỏ
    Hint {
        raw: "xor",
        before: " a b c x y p q phép cổng hàm lệnh toán and or ",
        after: " and or ",
        vi_before: "",
        vi_after: "",
        bound: false,
    },
    // res, short for result, or ré
    bound(
        "res",
        " khóc kêu la hét cười sốt bệnh ",
        " lên khóc cười ầm to ",
    ),
    // chown, the command, or chơn
    bound(
        "chown",
        " chân ",
        " thành chất chánh ngã ",
    ),
    // dir, a folder, or dỉ
    bound(
        "dir",
        " mũi gỉ ",
        " mũi ",
    ),
    // cors, the browser rule, or có
    Hint {
        raw: "cors",
        before: " lỗi bật tắt chặn cấu bị header policy proxy the ",
        after: " error policy header origin ",
        vi_before: "",
        vi_after: "",
        bound: false,
    },
    // conf, a file name ending, or còn
    Hint {
        raw: "conf",
        before: " file tệp nginx ",
        after: " file ",
        vi_before: "",
        vi_after: "",
        bound: false,
    },
    // bots or bót
    bound(
        "bots",
        " đồn lô ",
        " giặc gác ",
    ),
    // DDL, the database term, or ĐL. On its own it is ĐL
    Hint {
        raw: "ddl",
        before: DATABASE_WORDS,
        after: " sql dml dcl script file statement statements query trigger migration schema \
            database db create alter drop table ",
        vi_before: "",
        vi_after: "",
        bound: true,
    },
    // VDD, the supply voltage of a chip, or VĐ, vô địch
    Hint {
        raw: "vdd",
        before: " chân nguồn áp điện mức the pin to from of vcc gnd vss ",
        after: " pin pins gnd vss vcc rail supply voltage is and to of ",
        vi_before: "",
        vi_after: "",
        bound: false,
    },
    // docs or dóc
    bound(
        "docs",
        " nói chuyện ",
        " tổ ",
    ),
    // dd, the Unix command, or đ
    Hint {
        raw: "dd",
        before: BEFORE_ENGLISH_NOUN,
        after: " if of bs command status count ",
        vi_before: "",
        vi_after: "",
        bound: false,
    },
    // ddc or đc
    short_form("ddc"),
    // ddt, the insecticide, or đt, a phone or a team: ĐT Việt Nam
    Hint {
        raw: "ddt",
        before: " the this that these with use used using install run running of for from and or sudo rm \
            man brew apt thuốc sâu chất hóa hoá phun nhiễm độc lượng ",
        after: " spray insecticide pesticide ",
        vi_before: "",
        vi_after: "",
        bound: true,
    },
    // boson, a particle, or bốn
    Hint {
        raw: "boson",
        before: " hạt ",
        after: " higgs ",
        vi_before: "",
        vi_after: " người con cái xu đồng nghìn ngàn triệu trăm mươi năm tháng ngày giờ lần phương ",
        bound: false,
    },
    // boong or bông
    bound_oo("boong", " tàu trên khoang sàn mặt ", " tàu ke thuyền "),
    // def or dè
    bound(
        "def",
        " e kiêng khinh dặt không chẳng chả nào ai đâu ngờ có rụt đừng cười ",
        " dặt chừng bỉu biểu sẻn xẻn đâu nén ",
    ),
    // dow, as in Dow Jones, or dơ
    Hint {
        raw: "dow",
        before: " số ",
        after: " jones chemical ",
        vi_before: "",
        vi_after: "",
        bound: false,
    },
    // hans, a name, or hán
    bound(
        "hans",
        " nhà chữ tiếng người thời đời quân tộc họ gốc triều vua nước từ âm đông tây hậu tiền lưu bắc hảo đại hung điển thơ sông ",
        " nôm việt tộc văn ngữ học tự hóa hoá cao vũ đế trung thành sở quốc triều gian ",
    ),
    // last or lát
    bound(
        "last",
        " một chờ đợi chốc mấy vài từng thành gạch đá lúc xếp lót ốp thể hai ba bốn năm cắt \
          thái ",
        " nữa sau nền sàn gạch đá đường sân mỏng bánh thịt cá chanh cam giò chả phô khoai dứa \
          xoài chuối vỉa ",
    ),
    // loom, the screen recorder, or lôm
    bound("loom", " côm ", " côm "),
    // low or lơ
    bound(
        "low",
        " làm giả phớt xanh ngó bơ tỉnh ngây đừng ",
        " đi là đãng lửng mơ ngơ lớ xe mình tôi tao em anh nó luôn tịt láo lắc thơ ",
    ),
    // mix or mĩ
    bound(
        "mix",
        " nước người châu bắc nam âu hoa mậu tinh thẩm sang ở đi hàng đồng lính quân thuần đô \
          mỹ ",
        " thuật miều phẩm nhân mãn lệ tho ",
    ),
    // ops or óp
    bound(
        "ops",
        " cua ọp ",
        " ép ",
    ),
    // own or ơn
    bound(
        "own",
        " cảm cám biết vô làm trả đền nhớ đội mang chịu tạ hàm ban gia công thâm vong đáp \
          quên lòng nặng ",
        " trời cha mẹ nghĩa huệ chúa phước phúc đảng bác phật tổ thầy cô sâu nặng cứu sinh \
          dưỡng đức thánh ",
    ),
    // row or rơ
    bound(
        "row",
        " ăn độ bị ",
        " moóc le ma ",
    ),
    // see or sê
    bound(
        "see",
        " sum son ",
        " ri nô ",
    ),
    // six or sĩ
    bound(
        "six",
        " bác ca nghệ tiến chiến thạc họa hoạ nhạc liệt nha binh dũng văn thi võ y tu giáo \
          đạo kẻ hạ thượng trung đại tướng viện nữ nho hàn ẩn danh chí học thân trí tráng tử \
          vệ cư du ",
        " quan tử số diện khí phu nhân nông hiền lâm hoạn thế lắm quá hão ",
    ),
    // this or thí: thí điểm, thí sinh, thí nghiệm. At the start or after English it is still this
    Hint {
        raw: "this",
        before: "",
        after: "",
        vi_before: "",
        vi_after: " điểm sinh nghiệm chủ mạng ",
        bound: false,
    },
    // xoong or xông
    bound_oo("xoong", " cái nồi chiếc bộ rửa nắp quai đáy ", " nồi chảo canh "),
    // trust or trút
    bound(
        "trust",
        " như mưa lột ào ",
        " giận bỏ xuống hết hơi nước vào ra lên được gánh bầu cơn sạch cả linh nỗi ",
    ),
    // zoo or zô, what people shout when they raise a glass
    Hint {
        raw: "zoo",
        before: " the a in san sở ",
        after: " park keeper ",
        vi_before: " ba nào zô dzô một hai ",
        vi_after: " zô nào ",
        bound: false,
    },
];

/// Formulas and codes often written in capitals that match the VNI keys of a word
pub(super) const CODES: &str = " co2 so2 no2 ";
/// Codes that are almost never meant as a word, so they stay even before the typing style is known. Not a1, a2, a3, a5:
/// á, à, ả and ạ are words people type
pub(super) const LONE_CODES: &str = " a4 e1 i3 i5 o1 co2 so2 no2 top1 top5 ";
/// Business terms read with English letters and a digit in the middle. o2o is not ồ
pub(super) const DIGIT_TERMS: &str = " b2b b2c c2c o2o p2p ";
/// Capital codes with one letter are still read as VNI: O73 is Ở, U72 is Ừ. Not U17, U22, U23: football ages
pub(super) const CAPITAL_VNI: &str = " o61 o62 o63 o71 o72 o73 u71 u72 u73 ";
/// The same with the tone typed first, only at the start of a sentence: U27 is Ừ
pub(super) const OPENING_VNI: &str = " o26 o27 o37 u27 u37 ";
/// One capital and one digit, only at the start of a sentence and only from someone who types VNI: A2 is À, E6 is Ê.
/// Not A1, A4: a class, a paper size
pub(super) const OPENING_VOWELS: &str = " a2 e6 o6 o7 y1 ";

/// English initials with two d's: a hard disk, memory types, development methods
pub(super) const ENGLISH_INITIALS: &str =
    " bdd ddc ddd ddk ddos ddp ddr dds ddx fdd hdd mdd pdd sdd \
    ssdd tdd ";

/// English acronyms whose keys give a rare syllable: IMS is not ÍM, POS is not PÓ.
/// ASAP is not ẤP either, nobody types it that way. Not GIF, UPS or AIS: gì, úp and ái are words people write in capitals
pub(super) const ENGLISH_ACRONYMS: &str =
    " asap ats cors emr ems eof eor gis imf ims inf inr ips ir mis oms os pes pis pos ses sos ufm ux wms ";

/// English words that are also a very common Vietnamese word typed with the tone before the vowel mark
pub(super) const HAT_AFTER_TONE_WORDS: &str = " there these ";

/// Names and English words in small letters that are also the full keys of a Vietnamese word: maya is mây, queen is quên.
/// A name would have a capital
pub(super) const NAMES_IN_SMALL: &str = " ana dana lana mari maya mori nero queen rama tana usa ";

/// Foreign names whose keys give a syllable nobody starts with a capital: Musk is not Múk, Pari is not Pải. Not Moon or
/// Gus: Môn and Gú are words. To add one, check first that its syllable is not a word or a place in Vietnam
pub(super) const FOREIGN_NAMES: &str =
    " alisson bern blas bronx brooks burks cafu coats cowan crocs crow dias dodson dowd eros farr fes fisk \
    gana graz greer hawks herrmann herron hirsch hooks hurst karn kern kerns kerri kraus kris kroos lusk \
    marsch masan maura mayra meeks merz musk nix oran orr osan pari parra peres perm poso potos pressley \
    prius prost queens raya reem rene rowan safran sanaa sarri schaeffer sims sisk sono soros starks \
    steen stern suwon tamra thorn trejo tsu tufts ufa vantaa vern weeks weems wong zoro ";

/// More acronyms, whose keys give a syllable people do write in capitals: GIF or GÌ, UPS or ÚP. They stay as typed
/// only next to a word in small letters, where nobody writes a lone Vietnamese word in capitals
pub(super) const ACRONYMS_BESIDE_SMALL: &str =
    " af ais aix aps arn ars asc asm ast boj caf cfo coo cups dasd ddb dde dos eps esp gif hex hof ifs \
    iss lex lis luks mas mips mor mos posix rex ser tar ter tis tsa ucs ups uri urn vax vips vus wmf xor \
    zwj zws ";

/// Acronyms whose syllable never stands alone, so only a word in capitals beside it makes it one: VIX is VĨ in VIX ĐẠI,
/// HUST is HÚT in CẤM HÚT THUỐC, VAR is VẢ in VẤT VẢ
pub(super) const ACRONYMS_NOT_IN_CAPITALS: &str = " dax har hus hust lux mi5 ors var vix vor ";

/// English words in small letters that start with dd and have no vowel
pub(super) const ENGLISH_SHORT_FORMS: &str = " ddl ddr dds ddp ddx ddns ";

/// Vietnamese short forms with đ inside: bđs, cđm, gđ, hđlđ, qđ, qtqđ, sđt
pub(super) const SHORT_FORMS: &str = " bdds cddm gdd hddld hddldd qdd qtqdd sddt ";
/// Short forms whose bar was typed last, in Telex: đc, đcm, đg, đm. Not dtd, a file format
pub(super) const LATE_BAR_FORMS: &str = " dcd dcmd dgd dmd ";
/// The same in VNI. Not d9, a code
pub(super) const LATE_BAR_VNI: &str = " dc9 dcm9 dg9 dk9 dm9 dt9 ";

/// English loanwords often mixed into Vietnamese that share keys with a syllable. Hand-written list.
#[rustfmt::skip]
pub(super) const LOAN_WORDS: &str = " app asan asap bar bias boom boost boot boots bot box bug burn bus caps case cast charm chat check \
    cheers chef chip chips class clip code combo cool cost course cron cup cups deal demo \
    design dev disk door drama dress drums error esc ex farm fax file fit fix flex fomo food form free game gas \
    gif gift gifts gym herpes hex host hosts how hub inbox jeans jet job kana laser last lazy lens less like \
    link list live look loop loops loot mail mask max meet meme menu mess message mix mobile \
    momo mood most nerf next norm now offer order out owner page paper park part party pass past \
    pasta paste peer per pet pets plus pose post poster power pro procs push queen quest queue queues report \
    reset resort rest review roast robot room root rose router sale scan server set setup sex \
    sexy ship shop show sir six size slow smart snack sofa software sort source spa staff \
    star start status step stock store story stress style super support surf tar task tasks tax \
    taxi team test text themes tips toast tool top topic tour toxic trap \
    trend trip type update user vest video view virus visa vs wax web week wow zoom ";

/// Loanwords and foreign places of several syllables written as one word, in the way newspapers write them. To add one,
/// add it here with its marks
#[rustfmt::skip]
pub(super) const JOINED_WORDS: &[&str] = &[
    // Đông Nam Á, the only initials with a tone
    "đná",
    // vehicles, building, clothes
    "ôtô", "môtô", "vôlăng", "ximăng", "bêtông", "côngtenơ", "nilông", "balô", "sơmi", "ăngten",
    // units and money
    "kilôgam", "kilômét", "kilomét", "xentimét", "centimét", "milimét", "nanômét", "nanomét", "đôla", "côta",
    // chemistry, medicine, machines
    "ôxi", "ôxy", "ôxít", "ôxýt", "ôzôn", "nitơ", "magiê", "hyđrô", "hiđrô", "điôxít", "điôxin", "cácbon", "mêtan",
    "êtanol", "prôtêin", "văcxin", "vắcxin", "hêrôin", "côcain", "nơron", "rôbốt", "rađa", "môđun", "lôgic", "lôgíc",
    "urê", "axêtôn", "amôniắc", "glucôzơ", "xenlulôzơ", "nơtron", "vônfram", "silicôn", "lôgarit",
    // food
    "sôcôla", "sôđa", "sođa", "xirô", "ôliu", "patê", "philê",
    // a flower, the officer in charge of a job
    "tigôn", "minđơ",
    // show business, sport
    "êkíp", "cátsê", "cátxê", "ghisê", "ôpêra", "karatê", "môtíp",
    // places and names. xcơ is the middle of Mát-xcơ-va
    "matxcơva", "mátxcơva", "xcơ", "libăng", "inđônêxia", "canađa", "ảrập", "niê", "lăk",
    "lênin", "niutơn", "napôlêông", "xêút", "irắc", "yêmen", "côoét", "gioócđani", "bănglađét", "mêhicô", "cônggô",
    "ănggôla", "camơrun", "êtiôpia", "bêlarút", "luânđôn", "mađrít", "giơnevơ",
];

pub(super) fn find_hint(raw: &str) -> Option<&'static Hint> {
    HINTS.iter().find(|h| h.raw.eq_ignore_ascii_case(raw))
}

/// Names programmers use whose keys give a syllable that is no word, or one that nobody types with these keys:
/// phẩm is not typed param. They stay as typed everywhere, unless they are all in capitals
#[rustfmt::skip]
pub(super) const CODE_NAMES: &str = " argc aux chars curr defs desc dest dirs dist dists dword errp errs espree exe exts foo \
    fws gsize hooks iff iteratee kws lexer lru nix os param params parm passwd perm perms pos posix props \
    resp stderr sys syserr thisp toks usageerr usr vars win32 xpos xrefs ypos ";

/// Developer tools and business software whose keys give a syllable that is no word, or one that nobody types with these
/// keys: jira is not jỉa. They stay as typed everywhere, also with a capital or all in capitals. Not nest, rust, mongo
/// or hono: nét, rút, mông and hôn are words people type
pub(super) const TOOL_NAMES: &str =
    " dask dayjs druid hasura jax jest jira jre json neo4j odoo tox xray ";

/// Names in code whose keys are also a word people type: chả, vả, bù, củ, còn. They stay as typed only next to other code,
/// see typer/code.rs
#[rustfmt::skip]
pub(super) const NAMES_BESIDE_CODE: &str = " eof esm sof chown coro res xor asm ast bits buf cas char conf cors cos cur dd ddir deps dir eps exp ifs sin sw tw uri urn var ver ws ";

/// Whether the list contains this whole word, ignoring case
pub(super) fn listed(list: &str, word: &str) -> bool {
    list.contains(&format!(" {} ", word.to_lowercase()))
}
