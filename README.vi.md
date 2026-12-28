<p align="center"><img src="docs/images/icon.png" width="112" alt="Biểu tượng T taskbar"></p>
<h1 align="center">T taskbar</h1>
<p align="center"><a href="README.md">English</a> | <b>Tiếng Việt</b></p>
<p align="center">Thanh taskbar gọn nhẹ thay cho taskbar của Windows 11: chạy hết chiều ngang, biểu tượng trong khung bo góc, tự chia chiều rộng từng phần.</p>
<p align="center"><a href="https://github.com/tuanpa-1702/t-taskbar/releases/latest"><b>Tải về</b></a> · <a href="CHANGELOG.md">Có gì mới</a></p>

![Taskbar chạy hết chiều ngang màn hình](docs/images/taskbar.png)

![Các ứng dụng, mỗi biểu tượng trong một ô cùng cỡ](docs/images/taskbar-apps.png)

![RAM, CPU, thời tiết, mạng, âm thanh, pin và giờ](docs/images/taskbar-status.png)

## Tính năng

- **Nền liền hết chiều ngang**, các phần ngăn nhau bằng vạch đứng. Kéo vạch sang trái hoặc phải để đổi chiều rộng; tỉ lệ được lưu riêng cho màn hình chính và màn hình phụ.
- **Biểu tượng đồng đều:** mỗi ứng dụng nằm trong một ô vuông bo góc cùng cỡ, kiểu macOS.
- **Chỉnh độ bo góc** cho từng thành phần, từ vuông đến tròn hẳn.
- **Hiệu ứng lướt sóng:** ứng dụng nhô lên khi chuột lướt qua, chỉnh được độ cao.
- **Viền đỏ** quanh ứng dụng đang có thông báo. Viền tự mất khi ứng dụng ngừng báo, hoặc bấm chuột phải → *Đánh dấu đã đọc*.
- **Nhiều màn hình:** màn hình phụ hiện ứng dụng đang mở trên đó, căn trái, cùng thời tiết, mạng, âm thanh, pin và giờ.
- **Start và tìm kiếm**, Alt+Tab, cài đặt nhanh, trình phát nhạc, lịch, việc cần làm, hẹn giờ, danh sách đã sao chép.
- **16 ngôn ngữ**, có tiếng Việt.

| Menu Start | Wi‑Fi, âm thanh và cài đặt nhanh |
|---|---|
| ![Menu Start mở phía trên thanh](docs/images/start.png) | ![Cài đặt nhanh: mạng, Bluetooth, âm thanh, độ sáng, âm lượng](docs/images/quick.png) |

| Menu tùy chọn | Giao diện |
|---|---|
| ![Menu khi bấm chuột phải](docs/images/menu.png) | ![Trang cài đặt giao diện với các thanh trượt bo góc](docs/images/settings.png) |

## Tài nguyên sử dụng

Bản 1.0.0 trên Windows 11 bản dựng 26300, Core i5-1335U, hai màn hình (1920×1200 và 1920×1080), tháng 12/2026:

| | |
|---|---|
| RAM sau khi khởi động, theo Task Manager | **28 MB** |
| RAM sau mười phút, đã mở các bảng | khoảng 41 MB |
| CPU khi không thao tác | khoảng 1,1 % của một nhân |
| Dung lượng chương trình | 3,3 MB, chỉ một file |

## Cài đặt

Tải `Ttaskbar.exe` từ [trang phát hành](https://github.com/tuanpa-1702/t-taskbar/releases/latest). Chỉ có một file, không cần quyền quản trị.

```
Ttaskbar.exe --try        chạy thử cạnh taskbar của Windows, không ẩn gì
Ttaskbar.exe              chạy thật, thay taskbar của Windows
Ttaskbar.exe --install    chép vào thư mục chương trình và tạo lối tắt
Ttaskbar.exe --quit       thoát
Ttaskbar.exe --restore    đưa taskbar của Windows trở lại
```

File chưa được ký số nên Windows có thể cảnh báo ở lần mở đầu. Bạn có thể đối chiếu mã SHA-256 ghi trong trang phát hành.

Cần Windows 11 bản x64. Đã chạy trên bản dựng 26300.

## Các thiết lập chính

| Muốn làm gì | Vào đâu |
|---|---|
| Bật hoặc tắt nền liền | *Settings → Bar → Full width* |
| Hiện trên mọi màn hình | *Settings → Bar → On every screen* |
| Bật hoặc tắt khung biểu tượng, đổi cỡ | *Settings → Bar → Apps* |
| Chỉnh độ bo góc | *Settings → Appearance → Corner rounding* |
| Độ cao của sóng | *Settings → Bar → Apps → Wave height* |

Cài đặt nằm trong `%LOCALAPPDATA%\Smooth`, dùng chung với Smooth, nên mỗi lúc chỉ chạy được một trong hai ứng dụng.

## Tự build

Cần [Rust](https://rustup.rs) và Visual Studio C++ Build Tools, hoặc toolchain `x86_64-pc-windows-gnu` kèm MinGW-w64.

```
cargo build --release -p smooth-shell
```

File chạy nằm ở `target\release\Ttaskbar.exe`.

## Riêng tư

Không thu thập dữ liệu, không cần tài khoản, không tự tìm bản cập nhật. Ứng dụng chỉ kết nối mạng cho những gì bạn bật, chẳng hạn thời tiết từ [Open-Meteo](https://open-meteo.com).

## Nguồn gốc và giấy phép

T taskbar là bản sửa đổi từ [Smooth 0.6.0](https://github.com/fursonek/smooth) của fursonek và các cộng sự; phần lớn chương trình là công của họ. Những thay đổi được liệt kê trong [CHANGELOG.md](CHANGELOG.md).

Phát hành theo [GNU GPL phiên bản 3](LICENSE), như bản gốc. Các thư viện `motion`, `shapes` và `compose` theo MIT hoặc Apache 2.0. Dữ liệu thời tiết của Open-Meteo, CC BY 4.0. Dự án độc lập, không liên quan đến Microsoft.
