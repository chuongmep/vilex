<div align="center">

<img src="desktop/ui/vilex.svg" width="88" alt="Biểu tượng Vilex">

# Vilex

**Gõ tiếng Việt bằng Telex, VNI hay trộn cả hai, xen tiếng Anh mà không cần chuyển chế độ**

[![Demo](docs/anh/badge/demo.svg)](https://vilex.chuongpqvn.workers.dev/)
[![License: MIT](docs/anh/badge/license.svg)](LICENSE)
[![Paper: PDF](docs/anh/badge/paper.svg)](paper/vilex.pdf)
[![Version 0.1.0 alpha](docs/anh/badge/version.svg)](desktop/Cargo.toml)
[![Model: 4 MB](docs/anh/badge/model.svg)](docs/mo-hinh.md)
[![Platforms](docs/anh/badge/platform.svg)](#cài-đặt)

**[Gõ thử ngay trên web](https://vilex.chuongpqvn.workers.dev/)**, không cần cài

<img src="docs/anh/cua-so.png" width="900" alt="Cửa sổ Vilex mở rộng và thu nhỏ">

</div>

Thiếu dấu mũ thì máy tự bù theo câu. Đoán sai thì chạm Shift để đổi từ đó. Mọi thứ chạy trên máy bạn, không gửi gì ra ngoài.

| Bạn gõ | Vilex ra |
| --- | --- |
| `tooi vuwaf push code leen server` | tôi vừa push code lên server |
| `to6i ye6u tie6ng1 vie6t5` | tôi yêu tiếng việt |
| `toi dang hocj cachs gox nhanh` | tôi đang học cách gõ nhanh |

## Cài đặt

macOS và Linux:

```
curl -fsSL https://raw.githubusercontent.com/chuongmep/vilex/main/cai.sh | sh
```

Windows 10 trở lên:

```
curl.exe -fsSL https://raw.githubusercontent.com/chuongmep/vilex/main/cai.ps1 | powershell -NoProfile -Command -
```

Khi có bản mới, bấm Cập nhật trong cửa sổ Vilex, hoặc chạy lại lệnh trên. Vilex chỉ nối mạng khi bạn bấm nút này. Lệnh chỉ dùng được cho mọi người khi repo công khai và đã có bản phát hành.

| Hệ máy | Làm một lần sau khi cài | Gỡ |
| --- | --- | --- |
| Windows | Không có | Thoát Vilex, xoá thư mục %LOCALAPPDATA%\Programs\Vilex |
| macOS 11 trở lên | Bật Vilex trong mục Trợ năng | Thoát Vilex, xoá Vilex.app |
| Linux có IBus | Thêm Tiếng Việt (Vilex) trong cài đặt bàn phím. GNOME: nhấn Super+Space để chọn | Chạy setup.sh --go trong gói tải về |

## Dùng

| Thao tác | Việc |
| --- | --- |
| Chạm Shift | Đổi từ vừa gõ sang cách hiểu kế tiếp |
| Ctrl+Shift | Bật tắt |
| Đóng cửa sổ | Vilex vẫn chạy ở khay hoặc thanh trình đơn |
| Tạm dừng | Nhường mọi phím cho bộ gõ khác của máy |

## Lưu ý

Đây là bản thử. Bản macOS chưa chạy trên máy Mac thật, bản Windows mới thử trên Wine. Trên Windows, hãy tắt Vilex khi gõ mật khẩu. Xem [giới hạn đầy đủ](docs/phat-trien.md#giới-hạn-đầy-đủ).

## Tài liệu

- [Bài nghiên cứu](paper/vilex.pdf), tiếng Anh
- [So với Telex và VNI](docs/so-sanh.md)
- [Mô hình lấy từ đâu, đào tạo ra sao](docs/mo-hinh.md)
- [30 vấn đề của Telex và VNI](docs/30-van-de.md)
- [Tự build, kiểm tra và cấu trúc mã](docs/phat-trien.md)

## Giấy phép

Mã nguồn theo [MIT](LICENSE), ai cũng được sao chép và dùng miễn phí. Mô hình theo CC BY-SA 4.0, xem [nguồn dữ liệu](docs/mo-hinh.md). Từ điển Nhật trên trang gõ thử theo [BSD của Mozc và IPAdic](GIAY-PHEP-MOZC-IPADIC.txt), phông chữ theo [SIL OFL](desktop/ui/OFL.txt).

Copyright 2026 [@chuongmep](https://github.com/chuongmep). Liên hệ: chuongpqvn@gmail.com
