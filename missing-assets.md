# Asset còn thiếu

App đang dùng tạm: icon Ionicons/Feather và 3 mặt Pobi (Happy, Speaking, Listening). Mã trong ngoặc là node ID trong Figma
(Figma → chọn layer → Export, SVG cho hình vẽ, PNG 2x cho hình có nhiều màu/đổ bóng). Bỏ file vào `app/assets/` hoặc thư mục `assets/` như lần trước.

## A. Cần để giống Figma (ảnh hưởng nhìn thấy ngay)

| # | Asset | Frame / layer | Hiện đang dùng | Dạng |
|---|---|---|---|---|
| 1 | Logo AURA cạnh chữ "AURA" | LoginScreen → *Group 73* (309:7019) | mặt Pobi | SVG |
| 2 | Pobi các dáng khác (7 dáng) | *Pobi chào bé* (309:6619, tủ truyện) · *Pobi đọc* (309:6593, trang truyện) · *Pobi nhảy mừng cùng sao* (309:6502, S7-05) · *Pobi chúc mừng* (309:6194, S3-05) · *Pobi khen bé* + huy hiệu (309:6701, S4-04) · *Pobi cầm bàn chải* (309:6805, S4-02) · *Pobi* S4-03 (309:6745) | 3 mặt có sẵn | SVG |
| 3 | Bình mật ong 200×240 (đồng hồ chất lỏng) | *Bình mật ong* (309:6798) và bản nhỏ (309:5408) | vẽ bằng CSS | SVG, tách riêng phần thân bình và nắp |
| 4 | Quả bóng thở | S5 → *Group 68* (309:4650), *Group 67* (309:4683) | CSS gradient | SVG |
| 5 | Hình thẻ AAC (12 thẻ + 3 chip gợi ý) | *AAC/Symbol Card* (309:6909): Con muốn, Không muốn, Giúp con, Đi vệ sinh, Đi ngủ, Về nhà, Vui, Buồn, Giận, Lo lắng, Sợ, Mệt · *Predict Chip* (309:6931): Nước, Nữa, Cảm ơn | icon Ionicons | SVG, mỗi thẻ một file |
| 6 | Minh họa truyện và bìa truyện | *Minh họa tình huống* (309:6591, 311×220) · *Bìa truyện* (309:6625, 319×128) | icon trên nền gradient | PNG 2x |
| 7 | Hình tình huống của bài luyện cảm xúc (5 tình huống) | S3-01 → *Tình huống của Pobi* (309:6407) | mặt Pobi | SVG/PNG |
| 8 | Icon hoạt động phía bé | S4-01: *brush* (309:6880), *utensils* (309:6890), *backpack* (309:6898) | icon của phụ huynh | SVG |
| 9 | Icon 6 cảm xúc trong bài luyện | S3-01 → *Cảm xúc* (309:6431…) | Ionicons | SVG |

## B. Hoàn thiện sản phẩm

| # | Asset | Ghi chú |
|---|---|---|
| 10 | Icon app 1024×1024 (+ nền riêng cho Android adaptive icon) và màn khởi động | Figma không có frame này; app đang dùng icon mặc định của Dioxus |
| 11 | File font Lexend (Regular, SemiBold, Bold) | Hiện tải từ Google Fonts khi chạy, offline sẽ dùng font hệ thống. Bản Lexend là OFL (miễn phí); mình tải giúp được nếu bạn đồng ý |
| 12 | Nhạc Pobi khi đánh răng (file âm thanh) | Cần cho màn S4-05 Cài đặt (chưa làm vì thiếu file này) |

## C. (Đã xong) Chữ khớp Figma — dựa trên các file trong app/assets/screens

Figma qua MCP chỉ cho tên layer, không cho chữ, và gói Starter đã hết lượt. Vì vậy phần lớn chữ trong app là mình tự viết.
Gửi **ảnh chụp từng frame** (PNG) hoặc chữ chính xác của các frame này để mình thay:

LoginScreen (309:7007) · S6-01 Parent Gate (309:4878) · S6-02 Locked State (309:4932) · S6-04/05/06 (Truyện xã hội) ·
S6-07/08 (Báo cáo tuần) · S4-01…05 (thời gian biểu của bé) · S3-01…05 · S3-B · S7-01…05 · các frame S1 có chữ gợi ý cảm xúc đang bị ẩn.

Nếu hạn mức Figma reset, mình đọc lại được trực tiếp và không cần bạn xuất.

## D. Màu mình tự thêm (cần bạn xác nhận)

`design-system.md` chỉ có 11 màu. Mình thêm: vàng mật ong `#E2A33F` (bình mật, ngôi sao thưởng, gradient `#F3C768 → #E2A33F`) và nâu đỏ `#A4503F` (nút "Xóa hoạt động").

## E. Còn thiếu sau lượt khớp Figma

- Âm thanh: Mưa rơi / Gió nhẹ / Sóng biển (Góc Bình Yên) và nhạc Pobi đánh răng. App đã có nút chọn nhưng chưa phát tiếng.
- Mục 3 (bình mật), 11 (font Lexend) đã xong: font đóng gói trong app; bình mật vẫn vẽ bằng CSS vì đã giống Figma.
- Chưa có ảnh: bìa/trang truyện ngoài hai truyện "cắt tóc" và "khám răng", Pobi nhiều dáng (mục A2), hình thẻ AAC (A5), hình tình huống cảm xúc (A7).
- Báo cáo tuần: Figma có thẻ AAC và "bước" thời gian biểu, app đang đo truyện đã đọc và hoạt động xong.
