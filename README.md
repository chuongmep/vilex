<div align="center">

<img src="desktop/ui/vilex.svg" width="88" alt="Biểu tượng Vilex">

# Vilex

**Gõ tiếng Việt bằng Telex, VNI hay trộn cả hai, xen tiếng Anh mà không cần chuyển chế độ**

[![Demo](docs/anh/badge/demo.svg)](https://vilex.chuongpqvn.workers.dev/)
[![License: MIT](docs/anh/badge/license.svg)](LICENSE)
[![Paper: PDF](docs/anh/badge/paper.svg)](paper/vilex.pdf)
[![Version 0.1.0 beta](docs/anh/badge/version.svg)](desktop/Cargo.toml)
[![Model: 4 MB](docs/anh/badge/model.svg)](docs/mo-hinh.md)
[![Platforms](docs/anh/badge/platform.svg)](#cài-đặt)

**[Gõ thử ngay trên web](https://vilex.chuongpqvn.workers.dev/)**, không cần cài

<img src="docs/anh/cua-so.png" width="900" alt="Cửa sổ Vilex mở rộng và thu nhỏ">

</div>

Gõ đủ dấu thì ra tiếng Việt, câu tiếng Anh thì giữ nguyên. Đoán sai thì chạm Shift để đổi từ đó. Mọi thứ chạy trên máy bạn, không gửi gì ra ngoài.

| Bạn gõ | Vilex ra |
| --- | --- |
| `tooi vuwaf push code leen server` | tôi vừa push code lên server |
| `to6i ye6u tie6ng1 vie6t5` | tôi yêu tiếng việt |
| `These cats are better than those` | These cats are better than those |

Hay gõ thiếu dấu thì bật Đoán dấu còn thiếu trong cửa sổ Vilex: `toi dang hocj cachs gox nhanh` ra tôi đang học cách gõ nhanh. Mục này mặc định tắt, vì khi bật thì tiếng Anh dễ sai hơn.

Cửa sổ Vilex có mục Kiểu gõ:

| Kiểu | Dấu gõ bằng |
| --- | --- |
| Mix, mặc định | Chữ như Telex hoặc số như VNI, trộn thoải mái. Tiếng Anh giữ nguyên |
| Telex | Chỉ bằng chữ. Số vẫn là số |
| VNI | Chỉ bằng số. Chữ vẫn là chữ |
| English | Không thêm dấu |

## Độ chính xác

Tỷ lệ từ ra đúng trước khi chạm Shift, đo bằng máy, chưa có người thật gõ thử:

| Văn bản thật | Telex có kiểm tra âm tiết | VNI | Vilex |
| --- | --- | --- | --- |
| Tiếng Anh trên web, 171.530 từ | 87,56% | 100% | 99,95% |
| Tin nhắn tiếng Việt, 13.035 từ | 99,82% | 99,99% | 99,82% với phím Telex, 99,88% với phím VNI |

Mỗi lần sửa mã còn chạy gần 400.000 ca tự sinh, từ một chữ tới cả đoạn văn. Cách đo và các ca còn sai nằm trong [bài nghiên cứu](paper/vilex.pdf).

## Cài đặt

Tải tệp cho máy bạn ở [trang phát hành](https://github.com/chuongmep/vilex/releases/latest), hoặc bấm Tải về trên [trang gõ thử](https://vilex.chuongpqvn.workers.dev/#ban-cai), không cần gõ lệnh:

| Hệ máy | Tệp | Cài |
| --- | --- | --- |
| macOS 11 trở lên, máy chip Apple M1 trở lên | vilex-macos.dmg | Mở tệp, kéo Vilex vào Applications, rồi mở Vilex |
| Ubuntu, Debian, Mint | vilex-linux-x64.deb | Bấm đúp tệp, bấm Cài đặt, rồi mở Vilex từ danh sách ứng dụng |
| Windows 10 trở lên | vilex-windows-x64.exe | Chạy tệp. Nếu Windows báo đã bảo vệ máy, bấm Thông tin thêm rồi Vẫn chạy |

Hoặc cài bằng một dòng lệnh. macOS và Linux:

```
curl -fsSL https://raw.githubusercontent.com/chuongmep/vilex/main/cai.sh | sh
```

Windows:

```
curl.exe -fsSL https://raw.githubusercontent.com/chuongmep/vilex/main/cai.ps1 | powershell -NoProfile -Command -
```

Khi có bản mới, bấm Cập nhật trong cửa sổ Vilex, hoặc chạy lại lệnh trên. Vilex chỉ nối mạng khi bạn bấm nút này. Tệp tải về và lệnh chỉ dùng được cho mọi người khi repo công khai.

| Hệ máy | Làm một lần sau khi cài | Gỡ |
| --- | --- | --- |
| Windows | Không có | Tắt Mở cùng máy, thoát Vilex, xoá tệp vilex.exe (cài bằng lệnh hay nút Cập nhật thì nằm ở %LOCALAPPDATA%\Programs\Vilex, kèm lối tắt Vilex trong Start), rồi xoá %APPDATA%\vilex và %LOCALAPPDATA%\Vilex |
| macOS 11 trở lên, chip Apple M1 trở lên | Bật Vilex trong mục Trợ năng. Bản chưa được Apple công chứng thì lần mở đầu macOS sẽ chặn: vào Cài đặt hệ thống, Quyền riêng tư và bảo mật, bấm Vẫn mở | Thoát Vilex, xoá Vilex.app và ~/Library/Application Support/vilex |
| Linux có IBus | GNOME: Vilex tự thêm vào danh sách bàn phím lần đầu mở, nhấn Super+Space để chọn. Máy khác: thêm Tiếng Việt (Vilex) trong cài đặt bàn phím | Gỡ gói vilex trong trình quản lý ứng dụng, hoặc chạy setup.sh --go nếu cài bằng lệnh |

## Dùng

| Thao tác | Việc |
| --- | --- |
| Chạm Shift | Đổi từ vừa gõ sang cách hiểu kế tiếp |
| Ctrl+Shift | Đổi qua lại giữa English và kiểu gõ tiếng Việt đang chọn |
| Kéo phần đầu cửa sổ | Di chuyển cửa sổ, trên Windows và macOS |
| Đóng cửa sổ | Vilex vẫn chạy ở khay hoặc thanh trình đơn |
| Tạm dừng | Nhường mọi phím cho bộ gõ khác của máy |

## Lưu ý

Đây là bản thử. Bản macOS chưa chạy trên máy Mac thật. Bản Windows được thử trên Wine và một máy Windows 11 thật, bản Linux với IBus trên X11. Trên Windows, hãy tắt Vilex khi gõ mật khẩu. Xem [giới hạn đầy đủ](docs/phat-trien.md#giới-hạn-đầy-đủ).

## Tài liệu

- [Bài nghiên cứu](paper/vilex.pdf), tiếng Anh
- [So với Telex và VNI](docs/so-sanh.md)
- [Mô hình lấy từ đâu, đào tạo ra sao](docs/mo-hinh.md)
- [30 vấn đề của Telex và VNI](docs/30-van-de.md)
- [Tự build, kiểm tra và cấu trúc mã](docs/phat-trien.md)

## Giấy phép

Mã nguồn theo [MIT](LICENSE), ai cũng được sao chép và dùng miễn phí. Mô hình theo CC BY-SA 4.0, xem [nguồn dữ liệu](docs/mo-hinh.md). Từ điển Nhật trên trang gõ thử theo [BSD của Mozc và IPAdic](GIAY-PHEP-MOZC-IPADIC.txt), phông chữ theo [SIL OFL](desktop/ui/OFL.txt).

Copyright 2026 [@chuongmep](https://github.com/chuongmep). Liên hệ: chuongpqvn@gmail.com
