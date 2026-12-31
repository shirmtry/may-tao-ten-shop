# ✨ Máy Tạo Tên Shop
**Chưa nghĩ ra tên shop? Chọn ngành, chọn phong cách, bấm một cái là có cả chục cái tên để chọn.**

_Máy gợi ý tên shop theo ngành và phong cách, chạy 100% trên trình duyệt._

![Rust](https://img.shields.io/badge/Rust-WebAssembly-1d4e3e?style=for-the-badge&logo=rust)
![Privacy](https://img.shields.io/badge/Privacy-100%25%20Client--Side-1d4e3e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-22c55e?style=for-the-badge)

## 💡 Tại sao lại làm tool này?

Đặt tên shop là bước đầu tiên mà hay **bí nhất**. Tool này ghép từ có sẵn theo ngành hàng để bạn có nhiều ý tưởng trong vài giây.

Tên gợi ý là **tên gốc**, bạn nên kiểm tra trùng trên các sàn và mạng xã hội trước khi chốt.

## ✨ Tính năng nổi bật

* 🎲 **Gợi ý 12 tên mỗi lần**: Tổ hợp từ theo ngành và phong cách, bấm Tạo thêm để đổi ý tưởng.
* 🏷️ **8 ngành hàng**: Thời trang, đồ ăn, mỹ phẩm, handmade, thú cưng, công nghệ, nhà cửa, quà tặng.
* ⭐ **Lưu tên thích**: Lưu lại danh sách tên ưng ý để chọn dần.
* 📋 **Copy một chạm**: Bấm vào tên là copy, bấm ⭐ là lưu.
* 🔒 **Riêng tư 100%**: Mọi thứ xử lý ngay trên máy bạn. Không có server, không lưu dữ liệu của bạn đi đâu cả.

## 🚀 Chạy nhanh trên máy

Cài Rust stable bằng rustup. Chạy hai lệnh sau một lần để cài đích WebAssembly và Trunk.

```shell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

```shell
git clone https://github.com/shirmtry/may-tao-ten-shop.git
cd may-tao-ten-shop
cargo test --locked
trunk serve
```

Mở http://localhost:5173. Trunk biên dịch Rust thành WebAssembly và tạo mã nạp mô-đun cho trình duyệt.

```shell
trunk build --release
```

Đưa nguyên thư mục `dist/` lên máy chủ tĩnh. Máy chủ cần trả về `application/wasm` cho tệp `.wasm`. Đường dẫn tài nguyên tương đối cho phép đặt ứng dụng trong thư mục con. Có thể dùng các lệnh npm cũ sau khi cài Trunk.

Dữ liệu cũ trong localStorage được đọc lại khi bạn dùng cùng trình duyệt, giao thức, tên miền và cổng.

## 🎮 Cách dùng

1. Chọn ngành hàng và phong cách.
2. Bấm Tạo tên để xem 12 gợi ý.
3. Bấm vào một tên để copy, bấm ⭐ để lưu vào danh sách thích.
4. Chưa ưng? Bấm Tạo tên lần nữa để có ý tưởng mới.

## ☕ Donate / Ủng hộ tác giả

Nếu thấy tool giúp bạn tiết kiệm thời gian, mời tác giả ly cà phê nha **hẹ hẹ**!

| Ngân hàng | Số tài khoản |
| --- | --- |
| **MB Bank** | `0374756847` |

Made with ❤️ & Rust · **Máy Tạo Tên Shop**
