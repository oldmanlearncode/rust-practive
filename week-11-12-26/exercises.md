# Rust tuần 11-12-26 — Album ảnh có phân trang

## Phạm vi
Chương 1–9, mức cơ bản. Dùng for/match, Option/Result/?, slices, String, Vec, HashMap, struct, enum chứa dữ liệu và module. Không trait/generic tự viết, lifetime tường minh, closure, iterator adapters, unsafe hoặc dependency. Không unwrap/expect/panic để xử lý input sai. Không cần ảnh thật, file, Immich hoặc HTTP.

## Bài 1 — Đếm số trang không overflow
`page_count(total: usize, size: usize) -> Result<usize, PageError>`. size=0 → InvalidSize. Còn lại trả số trang cần chứa total phần tử. total=0 → Ok(0); (5,2) → Ok(3); (4,2) → Ok(2). Phải đúng cả total/size=usize::MAX, không cộng tràn. Gợi ý: dùng thương và số dư thay vì cộng size vào total.

## Bài 2 — Mượn một trang
`page_at(items: &[String], page: usize, size: usize) -> Result<&[String], PageError>`. Trang bắt đầu từ 0. Gọi page_count bằng ?; size=0 ưu tiên InvalidSize, sau đó page không tồn tại → OutOfRange, kể cả items rỗng. Trang cuối có thể ngắn hơn size. Trả slice mượn, không clone hoặc sửa items; giữ thứ tự/nguyên văn.
Ví dụ [A,B,C,D,E], page=2,size=2 → [E]. page=usize::MAX,size=usize::MAX với vector nhỏ phải trả lỗi không panic; page=0,size=usize::MAX trả toàn bộ vector. Gợi ý: xác thực trang trước phép nhân/cắt; tránh overflow khi tính đầu/cuối. Slice của Vec<String> cắt theo index phần tử, khác byte offset bên trong String.

## Bài 3 — Gom tên theo scalar đầu
`group_initials(names: Vec<String>) -> HashMap<char, Vec<String>>`. Nhận ownership, gom theo Unicode scalar đầu tiên. Bỏ tên rỗng; giữ nguyên khoảng trắng, tên trùng và thứ tự trong mỗi nhóm. Không trim hoặc lowercase, không chuẩn hóa Unicode. ["Ảnh","A","Ảnh",""] → 'Ả':[Ảnh,Ảnh], 'A':[A]. " A" nằm nhóm ' ', "🦀x" nằm nhóm '🦀'. Không clone String, dùng for, entry/or_insert. Được dùng chars().next() để lấy một Option<char>; không dùng adapters. Không yêu cầu thứ tự key HashMap.

## 4 câu hỏi hiểu bản chất
1. Vì sao công thức (total+size-1)/size có thể lỗi? Vì sao phải kiểm tra size trước phép chia?
2. page_at trả &[String] khác Vec<String> thế nào? Giữ slice để dùng sau items.push có xung đột borrowing không? Vì sao get/index của Vec<String> không cho move String tùy ý?
3. chars().next() trả kiểu gì? Vì sao byte đầu không đủ làm key Unicode? for trên names cho phép move String vào map thế nào?
4. Album::into_groups(self) khác current(&self) thế nào về ownership? ? có tự hoàn lại thay đổi active_page trước đó không? Vẽ cây binary/library crate của khung.

## Mini project — Album tên ảnh
Album có names Vec<String>, page_size usize và active_page usize, private. Không xóa/sắp xếp lại ảnh. Cho phép trùng tên; không tự chuẩn hóa Unicode.

| API | Hợp đồng |
| --- | --- |
| new(size) -> Result<Self,PageError> | Chỉ size 1..=10, sai → InvalidSize; album rỗng, active_page=0 |
| add(name: String) -> Result<usize,PageError> | trim rỗng → BlankName và không đổi; còn lại move nguyên văn vào cuối, trả index, giữ active_page |
| len(), size() | Số tên / page_size |
| state() -> ViewState | Rỗng → Empty; còn lại At { page: active_page, total_pages } |
| current() -> &[String] | Rỗng → slice rỗng; còn lại dùng page_at lấy trang hiện tại, không clone |
| go_to(page) -> Result<(),PageError> | Trang không tồn tại → OutOfRange (kể cả rỗng/usize::MAX); thành công đổi active_page. Mọi Err giữ nguyên names, size, active_page |
| next() -> bool | Có trang tiếp → đổi sang đó, true; rỗng/trang cuối → false, không đổi; không quay vòng |
| resize(size) -> Result<(),PageError> | Chỉ 1..=10; sai → InvalidSize, giữ toàn bộ trạng thái. Hợp lệ đặt size mới, reset active_page=0, kể cả size bằng size cũ |
| into_groups(self) | Consume album, gọi group_initials với names, trả map sở hữu; không clone vector |

Ví dụ 5 ảnh size=2, go_to(2) thấy ảnh cuối; resize(3) trở về trang 0, thấy 3 ảnh đầu. add vào trang cuối không tự nhảy trang; các phần tử hiển thị được tính theo dữ liệu mới.

Giữ basics/album private, public API re-export tại lib.rs. Field private, không thêm derive/trait để so enum. Được dùng page_count/page_at trong album; không được sao chép lại thuật toán phân trang. Báo lỗi trước khi ghi; không clone cả album để thử thay đổi. Getter mượn; into_groups chuyển ownership. Gợi ý: làm bài nhỏ, new/getters trước rồi điều hướng; xử lý album rỗng riêng vì không có trang 0 hợp lệ.

## Chạy và nộp
```bash
cd week-11-12-26/solution
cargo check --all-targets
cargo run
```
Thay todo, giữ API/assert gốc. Khung biên dịch nhưng chạy dừng ở todo tới khi hoàn thành. Khi hiện “Tất cả case đã pass”, push để nộp review; review còn xét ownership, thiết kế, độ rõ và biên ngoài main. CI PENDING chỉ xác nhận biên dịch khung, không phải assert đã pass.
