---
title: ARGVUS Viewer
description: Hiển thị hình ảnh và tài liệu PDF, mỗi lần một thư mục, với phóng to, xoay, hình thu nhỏ, tìm kiếm, trình chiếu, in ấn và điều khiển bằng bàn phím.
---

# ARGVUS Viewer

ARGVUS Viewer mở hình ảnh và tài liệu PDF. Ứng dụng cũng hiển thị các hình ảnh và tài liệu khác trong cùng thư mục, để bạn có thể duyệt qua chúng bằng bàn phím hoặc chuột. Ứng dụng chỉ chạy trên máy tính của bạn. Nó không truy cập mạng và không gửi dữ liệu telemetry.

ARGVUS Viewer vẫn hoạt động khi không có màn hình nền ARGVUS. Với gói `argvus`, ứng dụng dùng giao diện và ngôn ngữ ARGVUS, và `argvus viewer` chạy cùng lệnh với cùng đối số.

```bash
argvus-viewer                     # trang bắt đầu với các nút mở
argvus-viewer photo.jpg           # một hình ảnh, cùng các hình ảnh khác trong thư mục của nó
argvus-viewer report.pdf          # một tài liệu PDF
argvus-viewer ~/Pictures          # một thư mục, bắt đầu từ tệp đầu tiên
```

## Mở tệp

Đưa một tệp, một thư mục hoặc nhiều tệp trên dòng lệnh, thả chúng vào cửa sổ, hoặc dùng thanh công cụ và **Ctrl+O** (tệp) hoặc **Ctrl+Shift+O** (thư mục).

- Một tệp được mở cùng các tệp hình ảnh và tài liệu được hỗ trợ khác trong thư mục của nó, theo thứ tự tên. Thư mục con và tệp ẩn không được liệt kê.
- Một thư mục được mở tại tệp đầu tiên của nó.
- Nhiều tệp chỉ hiển thị các tệp đó, theo thứ tự đã đưa vào.
- Mỗi lần khởi động mở một cửa sổ riêng, và tiêu đề cửa sổ là tên tệp.
- Danh sách theo dõi thư mục. Tệp mới, tệp bị xóa và tệp đổi tên tự xuất hiện hoặc biến mất.
- Tệp trong thư mục được nhận diện theo phần mở rộng. Tệp mà bạn chỉ định còn được nhận diện là PDF theo nội dung.

Định dạng được hỗ trợ: PNG, JPEG, WebP, GIF (kể cả ảnh động), SVG, BMP, TIFF, ICO, JPEG XL, AVIF, HEIC và HEIF (các định dạng này cần `libheif`), và PDF. Những hình ảnh khác mà GdkPixbuf có thể giải mã sẽ mở khi bạn chỉ định trực tiếp.

## Di chuyển giữa các tệp và trang

- **Right** và **Left** (hoặc **L** và **H**) di chuyển hình ảnh hoặc trang lớn hơn cửa sổ. Khi vừa khít, chúng chuyển sang trang tiếp theo hoặc trước đó, hoặc sang tệp tiếp theo hoặc trước đó nếu chỉ có một trang.
- **Down** và **Up** cuộn hình ảnh hoặc trang lớn hơn.
- **N** và **P** chuyển đến tệp tiếp theo và trước đó. **Page Down** và **Page Up** chuyển đến trang tiếp theo và trước đó.
- **Space** cuộn phần còn lại của trang, sau đó chuyển sang trang hoặc tệp tiếp theo. **Backspace** quay lại.
- **Home** và **End** chuyển đến trang hoặc tệp đầu tiên và cuối cùng.
- **G** (hoặc **Ctrl+G**) yêu cầu nhập một số: trang của PDF hoặc tệp trong thư mục.

## Phóng to và xoay

- **+** và **-** phóng to và thu nhỏ theo từng bước. **0** làm hình vừa cửa sổ, **W** làm vừa chiều rộng, và **1** hiển thị kích thước thật.
- Bản vẽ (SVG) và trang PDF được vẽ lại mỗi khi phóng to, nên luôn sắc nét.
- **R** xoay sang phải, và **Shift+R** xoay sang trái. **M** và **Shift+M** lật trái sang phải hoặc trên xuống dưới.
- Ảnh chụp được xoay theo hướng EXIF của chúng khi mở.
- Xoay và lật chỉ thay đổi những gì hiển thị trên màn hình. Trình xem không bao giờ thay đổi tệp.

## Hình thu nhỏ và thông tin

- **T** hiển thị hoặc ẩn dải hình ảnh nhỏ. Dải này hiển thị các tệp của thư mục, hoặc các trang khi đang mở một PDF nhiều trang.
- **I** hiển thị bảng thông tin: tên, thư mục, loại, tiêu đề, tác giả, số trang hoặc kích thước, dung lượng và ngày sửa đổi. Tiêu đề và tác giả chỉ xuất hiện đối với tài liệu PDF.

## Trình chiếu và toàn màn hình

- **S** (hoặc **F5**) bắt đầu trình chiếu toàn màn hình. Mỗi tệp hoặc trang hiển thị 5 giây theo mặc định. **[** làm trình chiếu nhanh hơn và **]** chậm hơn, từ 1 đến 60 giây.
- Khi trình chiếu đang chạy, màn hình không chuyển sang chế độ ngủ. PDF có mật khẩu sẽ bị bỏ qua.
- **F** (hoặc **F11**) bật hoặc tắt toàn màn hình. Ở chế độ toàn màn hình, thanh công cụ hiện ra khi con trỏ di chuyển.
- **A** tạm dừng hoặc phát một hình ảnh động.

## Tài liệu PDF

- PDF hiển thị một trang mỗi lần. **Page Up** và **Page Down** đổi trang, và con lăn chuột cuộn trang.
- **Ctrl+F** (hoặc **/**) tìm văn bản trong tài liệu. **Enter** chuyển đến kết quả tiếp theo và **Shift+Enter** đến kết quả trước đó. Các kết quả khớp được tô sáng.
- PDF có mật khẩu sẽ yêu cầu nhập mật khẩu. Mật khẩu chỉ được giữ trong bộ nhớ khi tài liệu đang mở.
- **Ctrl+C** sao chép văn bản của trang.

## Sao chép, in và thùng rác

- **Ctrl+C** sao chép hình ảnh, hoặc đối với PDF là văn bản của trang.
- **Ctrl+Shift+C** sao chép đường dẫn của tệp.
- **Ctrl+P** mở hộp thoại in của hệ thống. Hình ảnh được làm vừa trang và xoay như trên màn hình. Với PDF, hộp thoại in bắt đầu từ trang đang hiển thị trên màn hình. In cần CUPS.
- **E** mở tệp trong một ứng dụng khác mà bạn chọn.
- **Delete** chuyển tệp vào thùng rác của màn hình nền. Trình xem hỏi trước, và **Hủy** được chọn sẵn.

## Bàn phím

Phím đầu tiên của mỗi dòng được hiển thị trong trang trợ giúp. Các phím khác cũng hoạt động. Ctrl+Q và Q đóng cửa sổ.

| Phím | Cũng là | Thao tác |
|---|---|---|
| → | L | Tiếp theo, hoặc sang phải |
| ← | H | Trước đó, hoặc sang trái |
| ↓ | J | Xuống dưới |
| ↑ | K | Lên trên |
| N | | Tệp tiếp theo |
| P | | Tệp trước |
| Page Down | | Trang tiếp theo |
| Page Up | | Trang trước |
| Space | | Tiếp tục |
| Backspace | Shift+Space | Quay lại |
| Home | | Trang hoặc tệp đầu tiên |
| End | | Trang hoặc tệp cuối cùng |
| G | Ctrl+G | Đến trang hoặc tệp |
| Ctrl+F | / | Tìm trong tài liệu |
| + | =, Ctrl++, Ctrl+= | Phóng to |
| - | Ctrl+- | Thu nhỏ |
| 0 | Ctrl+0 | Vừa cửa sổ |
| 1 | | Kích thước thật |
| W | | Vừa chiều rộng |
| R | | Xoay phải |
| Shift+R | | Xoay trái |
| M | | Lật ngang |
| Shift+M | | Lật dọc |
| F | F11 | Toàn màn hình |
| S | F5 | Trình chiếu |
| [ | | Trình chiếu nhanh hơn |
| ] | | Trình chiếu chậm hơn |
| A | | Tạm dừng hoặc phát ảnh động |
| T | | Hình thu nhỏ |
| I | | Thông tin |
| O | | Sắp xếp theo tên hoặc mới nhất |
| Ctrl+O | | Mở tệp |
| Ctrl+Shift+O | | Mở thư mục |
| E | | Mở bằng ứng dụng khác |
| Ctrl+R | | Đọc lại |
| Ctrl+C | | Sao chép ảnh hoặc văn bản của trang |
| Ctrl+Shift+C | | Sao chép đường dẫn |
| Ctrl+P | | In |
| Delete | | Chuyển vào thùng rác |
| ? | F1 | Phím tắt |
| Q | Ctrl+Q | Đóng |

**Escape** thoát khỏi thứ đang mở ở sâu nhất: trang phím tắt, một câu hỏi, trình chiếu hoặc toàn màn hình. Nó không đóng cửa sổ.

## Chuột

| Thao tác | Tác dụng |
|---|---|
| Con lăn | Phóng to hình ảnh. Cuộn PDF. |
| Ctrl+con lăn | Phóng to |
| Cuộn bàn di chuột | Di chuyển hình ảnh hoặc trang |
| Chụm (bàn di chuột) | Phóng to |
| Kéo | Di chuyển hình ảnh hoặc trang |
| Nhấp đúp | Toàn màn hình |
| Nút bên | Tệp trước và tệp tiếp theo |
| Nhấp vào hình thu nhỏ | Mở tệp hoặc trang đó |
| Thả tệp hoặc thư mục | Mở chúng |

## Cài đặt

Cửa sổ lưu tùy chọn vào `$XDG_CONFIG_HOME/argvus/viewer/config.toml` (mặc định `~/.config/argvus/viewer/config.toml`) khi bạn thay đổi chúng.

| Cài đặt | Khóa | Giá trị | Mặc định | Thay đổi bằng |
|---|---|---|---|---|
| Hình thu nhỏ | `thumbnails` | `true`, `false` | `true` | T |
| Sắp xếp | `sort` | `"name"`, `"newest"` | `"name"` | O |
| Thời gian trình chiếu | `slideshow_seconds` | 1 đến 60 | `5` | [ và ] |

Tệp không hợp lệ sẽ bị bỏ qua, và giá trị mặc định được dùng.

## Dòng lệnh

```text
argvus-viewer [PATH]... [-f|--fullscreen] [-s|--slideshow] [-p|--page NUMBER]
              [--completions SHELL] [-h|--help] [-V|--version]
```

- `PATH` là một tệp hoặc thư mục. Địa chỉ `file://` từ trình quản lý tệp được chấp nhận.
- `-f` mở ở chế độ toàn màn hình. `-s` bắt đầu trình chiếu ở chế độ toàn màn hình.
- `-p NUMBER` mở tài liệu tại trang đó. Trang được đếm từ 1.
- `--completions SHELL` in ra tập lệnh tự hoàn thành của `bash`, `elvish`, `fish`, `powershell` hoặc `zsh`.

## Ứng dụng mặc định

Trên màn hình ARGVUS, ARGVUS Viewer là trình xem hình ảnh và trình xem PDF mặc định. Các ứng dụng mặc định đã lưu trước đó vẫn được giữ nguyên. Để chọn, hãy mở ARGVUS Control Center, vào **Tùy chọn > Ứng dụng mặc định**, rồi chọn **ARGVUS Viewer** cho **Trình xem ảnh** và **Trình xem PDF**. Ngoài ARGVUS, cài đặt gói không thay đổi ứng dụng mặc định.

## Khắc phục sự cố

- **Tệp AVIF, HEIC hoặc HEIF không mở được.** Cài đặt `libheif`. Nếu thiếu, cửa sổ sẽ báo rằng tệp không mở được và đưa ra lý do từ bộ tải.
- **In không hoạt động.** Cài đặt `cups`. Máy in được thêm trong ARGVUS Control Center, tại **Phần cứng và kết nối > Máy in**.
- **Hình ảnh bị xoay sai chiều.** Trình xem làm theo hướng được lưu trong ảnh. Dùng **R** hoặc **Shift+R** để xoay trên màn hình; tệp không bị thay đổi.
