# Rust tuần 04-12-26 — Bản nháp có Undo

## Phạm vi
Chương 1–9, mức cơ bản. Dùng for/match, Option/Result/?, String, Vec, HashMap, struct và enum chứa dữ liệu. Không trait/generic tự viết, lifetime tường minh, closure, iterator adapters, unsafe hoặc dependency. Không unwrap/expect/panic để xử lý đầu vào sai trong implementation. Chỉ mô phỏng trong bộ nhớ, không UI/file.

## Bài 1 — Đếm scalar, không đếm byte
`scalar_len(text: &str) -> usize` đếm Unicode scalar values bằng for trên chars(), không dùng .count(). "" → 0; "Đỏ🦀" → 3; "e\u{301}" → 2. Không trim và không chuẩn hóa Unicode. Gợi ý: biến đếm tăng mỗi lần duyệt.

## Bài 2 — Gộp các nhãn trùng liên tiếp
`collapse_runs(labels: Vec<String>) -> Vec<String>` chỉ giữ một nhãn của mỗi đoạn liên tiếp giống hệt nhau. Giữ nguyên thứ tự, khoảng trắng, rỗng và Unicode. [A,A,B,A] → [A,B,A], không phải [A,B]. [] → []; ["","", " "] → [""," "]. Nhận ownership đầu vào, không clone String; dùng for và Vec::last để so sánh trước khi move nhãn.

## Bài 3 — Mô tả thay đổi độ dài bằng enum
`length_change(before: usize, after: usize) -> LengthChange` trả:
- Equal { len } khi bằng nhau;
- Grew { by } khi after lớn hơn;
- Shrank { by } khi after nhỏ hơn.
by là chênh lệch chính xác, không underflow kể cả before/after = usize::MAX. Ví dụ 3→5 là Grew{2}; 5→0 là Shrank{5}. Không cần derive trait; harness dùng match.

## 4 câu hỏi hiểu bản chất
1. String::len khác scalar_len thế nào? Vì sao "e\u{301}" không thể mặc định coi là một char?
2. Trong collapse_runs, last() trả kiểu gì? Vì sao cần kết thúc việc mượn trước push? Nhận Vec bằng giá trị cho phép move nhãn ra sao?
3. Vì sao không thể tùy ý move field String ra khỏi &mut self rồi để field trống? std::mem::replace đảm bảo field còn hợp lệ thế nào? (Chỉ mô tả.)
4. Err và ? có tự khôi phục lịch sử đã sửa trước đó không? Vì sao bản nháp cần kiểm tra đủ trước khi ghi? Vẽ cây module và phân biệt library crate với binary main.

## Mini project — Draft có ba bước Undo
Draft gồm current String và history Vec<String>, private. new() bắt đầu current="" và lịch sử rỗng. Lịch sử theo thứ tự cũ nhất đến mới nhất; tối đa **3** bản cũ. Không tự loại bản cũ khi đầy.

| API | Hợp đồng |
| --- | --- |
| text() -> &str | Mượn nội dung hiện tại |
| history() -> &[String] | Mượn lịch sử nguyên văn, không clone |
| change_to(new_text: String) -> Result<bool, EditError> | Theo thứ tự: dài quá 20 scalar → TooLong; giống nguyên văn current → Ok(false); lịch sử đã có 3 bản → HistoryFull; còn lại lưu bản current cũ vào cuối history, đổi current sang new_text, Ok(true). |
| undo() -> Result<(), EditError> | Không lịch sử → NoHistory; còn lại lấy bản cuối làm current, bỏ current vừa thay; không ghi current vào history, không có redo. |
| preview_change(text: &str) -> LengthChange | Gọi bài 1 và bài 3 để so độ dài current với text; không đổi trạng thái và không áp giới hạn 20 ở bước xem trước. |
| history_lengths() -> HashMap<usize, usize> | Map mới đếm số bản history theo scalar_len. Dùng for và entry/or_insert. Không đếm current; không key có count=0; thứ tự map bất kỳ. |

Nội dung rỗng, khoảng trắng, xuống dòng đều hợp lệ và giữ nguyên; giới hạn dựa trên toàn nội dung, không trim. Mọi Err và Ok(false) giữ nguyên current và toàn history. Trường hợp lịch sử đầy nhưng new_text bằng current vẫn phải Ok(false). Trường hợp quá dài ưu tiên TooLong trước HistoryFull.

Ví dụ đổi ""→"A"→"B"→"🦀" cho history ["","A","B"]. Đổi tiếp "C" lỗi HistoryFull; undo() khôi phục "B", history ["","A"]. Đổi "C" lúc này thành công và history ["","A","B"]. Undo hết trở lại "", rồi undo nữa lỗi NoHistory.

Không clone String hoặc cả Draft để cập nhật. Được dùng std::mem::replace (API thư viện được cho phép trong bài; không cần viết generic), Vec::pop và push để chuyển ownership mà luôn giữ field hợp lệ. Không cần xóa/insert theo index. Cách lưu không được thay đổi các field/API đã cho.

Giữ basics/draft là module private, re-export public API tại lib.rs. Không thêm trait/derive chỉ để so enum. Snapshot dùng clone trong main chỉ phục vụ kiểm tra. Gợi ý: làm bài nhỏ, getters/new trước, rồi change_to, undo và thống kê. Chỉ đụng dữ liệu sau khi đủ điều kiện.

## Chạy và nộp
```bash
cd week-04-12-26/solution
cargo check --all-targets
cargo run
```
Thay todo, giữ API/assert gốc. Khung biên dịch nhưng chạy dừng ở todo đến khi làm xong. Khi hiện “Tất cả case đã pass”, push để nộp review; review vẫn xét thiết kế, ownership, độ rõ và biên ngoài case main. CI PENDING chỉ xác nhận biên dịch khung, chưa phải pass assert.
