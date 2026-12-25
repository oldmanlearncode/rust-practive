# Rust tuần 25-12-26 — Cấu hình bật/tắt theo lô

## Phạm vi
Chương 1–9. Dùng for/match, String/UTF-8, Vec, HashMap, Option, Result, enum chứa dữ liệu và module/re-export. Không trait/generic tự viết, lifetime tường minh, closure, iterator adapters, unsafe hoặc dependency. Không unwrap/expect/panic để xử lý đầu vào sai. Đây là mô phỏng trong bộ nhớ, không bật/tắt dịch vụ thật.

## Bài 1 — Đọc một giá trị bật/tắt
`parse_switch(text: &str) -> Option<bool>`: trim hai đầu rồi nhận đúng "on" → Some(true), "off" → Some(false); còn lại None. Phân biệt hoa thường. " on\n" hợp lệ, "ON", "true", "", "o n" không hợp lệ. Không sửa hoặc lấy ownership chuỗi nguồn. Gợi ý: match trên lát chuỗi đã trim; false vẫn là giá trị hợp lệ.

## Bài 2 — Đếm lần chuyển trạng thái
`count_flips(states: &[bool]) -> usize` đếm số cặp phần tử liên tiếp khác nhau. [] và [true] → 0; [false,true,true,false] → 2. Không tính trạng thái đầu tiên là một lần chuyển. Không sửa slice. Dùng for và Option<bool> lưu trạng thái trước, không windows/iterator adapters.

## Bài 3 — Ghép cấu hình sở hữu
`merge_overrides(base: HashMap<String,bool>, overrides: HashMap<String,bool>) -> HashMap<String,bool>`: key chỉ có ở một map được giữ; key trùng lấy giá trị overrides, kể cả false. Giữ nguyên key Unicode/khoảng trắng/rỗng. Không clone key hoặc toàn map; được dùng insert và for nhận ownership. Ví dụ base A=true,B=false; overrides A=false,C=true → A=false,B=false,C=true. Hai map rỗng → rỗng. Không yêu cầu thứ tự HashMap. Gợi ý: map đầu vào được sở hữu, không cần mượn chúng để trả kết quả.

## 4 câu hỏi hiểu bản chất
1. None khác Some(false) thế nào? Vì sao không thể dùng false để đồng thời biểu diễn giá trị off và lỗi nhập?
2. Option<bool> có Copy không? Còn Option<String>? Việc giữ trạng thái trước trong count_flips có mượn slice sau khi hàm kết thúc không?
3. insert với key String chuyển ownership như thế nào? Vì sao merge_overrides không cần clone? Caller có còn dùng hai map đã truyền không?
4. Nếu cập nhật từng dòng rồi dùng ? gặp lỗi ở dòng sau, Rust có rollback không? Tại sao cần tách kiểm tra toàn lô khỏi bước ghi? Vẽ cây module và API re-export.

## Mini project — SwitchBoard
SwitchBoard lưu HashMap<String,bool> private. Tên không trắng sau trim nhưng **lưu nguyên văn**, phân biệt hoa thường, không chuẩn hóa Unicode. " A " khác "A".

| API | Hợp đồng |
| --- | --- |
| new() | Bảng rỗng |
| register(name:String, enabled:bool) -> Result<(),BoardError> | Tên trắng → BlankName; key trùng → Duplicate; còn lại move tên vào map, không ghi đè |
| state(name:&str) -> Option<bool> | Dùng get, trả bản Copy; thiếu không tạo key |
| states() -> &HashMap<String,bool> | Getter mượn chỉ đọc để kiểm tra toàn bảng |
| apply_batch(changes:&[(String,String)]) -> Result<(),BatchError> | Xác thực theo quy tắc dưới, chỉ sau khi toàn lô hợp lệ mới cập nhật. Gọi parse_switch, không tự viết lại quy tắc on/off |
| counts() -> HashMap<bool,usize> | Map mới đếm số key theo true/false; dùng for + entry/or_insert; không có nhóm count=0 |
| into_states(self) -> HashMap<String,bool> | Consume bảng, move map ra ngoài, không clone |

Quy tắc apply_batch:
- Duyệt dòng theo thứ tự, index bắt đầu 0.
- Trong mỗi dòng: tên trắng → BlankName { index }; value không qua parse_switch → InvalidValue { index }; key không tồn tại → UnknownName { index }. Trả lỗi đầu tiên.
- Tên trong lô tra cứu nguyên văn, không trim key. Value mới được trim bởi parse_switch.
- Nếu có bất kỳ Err: **toàn bộ bảng giữ nguyên**; không tạo key ngầm; không sửa input.
- Nếu hợp lệ: áp dụng theo thứ tự; tên trùng trong lô được phép và lần cuối quyết định trạng thái cuối. Lô rỗng là Ok và không đổi.
- Không clone toàn map để thử ghi/rollback. Không cần concurrency hay transaction framework.

Ví dụ A=false,B=true; lô [(A,on),(B,invalid)] bị lỗi index 1 và A vẫn false. Lô [(A,on),(A,off)] thành công, cuối cùng A=false. Key chứa Unicode như "Ảnh🦀" dùng bình thường.

Giữ basics/board private, API public re-export ở lib.rs, fields private theo khung. Không thêm derive/trait chỉ để so enum. Snapshot clone ở main chỉ phục vụ kiểm tra, không cho phép clone trong phần cập nhật. Gợi ý: đọc/xác thực bằng borrow trước, sau đó dùng borrow mutable để ghi; không giữ kết quả get qua một lần thay map.

## Chạy và nộp
```bash
cd week-25-12-26/solution
cargo check --all-targets
cargo run
```
Thay todo, giữ API/assert gốc. Khung biên dịch nhưng chạy dừng ở todo tới khi hoàn thành. Khi hiện “Tất cả case đã pass”, push để nộp review; review vẫn xét thiết kế, ownership, độ rõ và các biên ngoài main. CI PENDING chỉ xác nhận khung biên dịch, chưa phải đã pass assert.
