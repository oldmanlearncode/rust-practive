# Rust tuần 18-12-26 — Kế hoạch CPU/RAM cho homelab

## Phạm vi
Chương 1–9, mức cơ bản. Dùng for/match, Option, Result, ?, Vec, String, HashMap, struct, enum chứa dữ liệu và module/re-export. Không trait/generic tự viết, lifetime tường minh, closure, iterator adapters, unsafe hoặc dependency. Không unwrap/expect/panic để xử lý input sai. Đây là mô phỏng trong bộ nhớ, không tạo VM hoặc tài nguyên cloud thật.

## Bài 1 — Tính phần tài nguyên còn thiếu
`shortfall(available: u32, requested: u32) -> Option<u32>` trả None khi requested <= available; ngược lại Some(số còn thiếu). (3,5) → Some(2); (3,3) → None; (0,0) → None. Không tràn/underflow với u32::MAX. Gợi ý: so sánh trước phép trừ.

## Bài 2 — Kiểm tra yêu cầu VM
`validate_request(cpu: u32, ram: u32) -> Result<(), PlanError>`: CPU phải trong 1..=4, RAM trong 1..=24 (đơn vị GiB nguyên). CPU sai → InvalidCpu, ưu tiên trước InvalidRam. Không yêu cầu tỉ lệ RAM/CPU. (1,24),(4,1) hợp lệ; 0, u32::MAX không hợp lệ cho từng tài nguyên. Không phân tích chuỗi, không đặt thêm quy tắc cloud. Gợi ý: dùng Result<(),_> cho phép kiểm tra dùng ? tại caller.

## Bài 3 — Chia danh sách sở hữu tại một vị trí
`split_owned(names: Vec<String>, at: usize) -> Result<(Vec<String>, Vec<String>), String>`: at <= len hợp lệ; trả hai vector sở hữu, trái chứa [0,at), phải chứa [at,len), giữ nguyên thứ tự, nhãn trùng/rỗng/Unicode. at=0 cho trái rỗng; at=len cho phải rỗng. at>len (kể cả usize::MAX) → Err("out_of_range"). Không clone String. Đầu vào truyền bằng giá trị, kể cả Err cũng không trả lại vector cho caller. Dùng for, biến đếm và push, không dùng split_off/drain/iterator adapters. Ví dụ [A,Ảnh🦀,B], at=1 → ([A],[Ảnh🦀,B]).

## 4 câu hỏi hiểu bản chất
1. Vì sao shortfall trả Option<u32>, còn validate_request trả Result<(),PlanError>? None ở đây có nghĩa thao tác thất bại không?
2. Khi split_owned trả Err, caller có tự lấy lại names không? Nếu muốn giữ nguồn khi index sai, cần thay đổi hợp đồng ownership ra sao (chỉ mô tả, giữ API bài)?
3. get(name) và remove(name) từ HashMap<String,Vm> trả kiểu gì? Tại sao remove có thể trả Vm sở hữu mà không clone?
4. ? có hoàn lại CPU/RAM đã sửa trước đó không? Vì sao phải kiểm tra cả hai tài nguyên trước insert? Vẽ cây module và phân biệt binary crate với library crate.

## Mini project — ResourcePlan
Plan có giới hạn CPU/RAM cố định và HashMap<String,Vm> private. Vm chứa cpu/ram, không chứa tên (tên do key sở hữu). Không có lịch sử chuyển điểm hay giao tiếp hạ tầng.

| API | Hợp đồng |
| --- | --- |
| new(cpu_limit,ram_limit) -> Result<Self,PlanError> | Giới hạn theo cùng quy tắc bài 2, gọi helper bằng ?. Plan rỗng |
| len() | Số VM |
| limits() -> (u32,u32) | Hai giới hạn ban đầu, không thay đổi |
| available() -> (u32,u32) | Giới hạn trừ tổng đang dùng; không lưu bộ đếm dư thừa trong struct |
| vm(name) -> Option<&Vm> | Dùng get; key nguyên văn, không tạo VM nếu thiếu |
| Vm::cpu()/ram() | Trả u32 Copy |
| allocate(name:String,cpu,ram) -> Result<(),PlanError> | Kiểm tra theo thứ tự bên dưới, thành công move tên vào map, không clone key |
| remove(name:&str) -> Option<Vm> | Xóa và trả ownership Vm; thiếu → None và không đổi. Tài nguyên lập tức được giải phóng |
| ram_by_cpu() -> HashMap<u32,u32> | Map mới gom tổng RAM theo số CPU mỗi VM, dùng for + entry/or_insert. Không key có tổng 0; thứ tự bất kỳ |

allocate kiểm tra:
1. name.trim() rỗng → BlankName;
2. validate_request bằng ? (InvalidCpu rồi InvalidRam);
3. key đã tồn tại → Duplicate;
4. thiếu CPU → CpuShortfall { missing };
5. thiếu RAM → RamShortfall { missing }.
Dùng shortfall cho hai bước cuối. **Mọi Err giữ nguyên toàn plan**. Không insert giá trị mặc định, không ghi đè VM cũ. Tên giữ nguyên, " A " khác "A", phân biệt hoa thường, không chuẩn hóa Unicode. Không giới hạn độ dài tên.

Ví dụ plan(4,24): cấp (Ảnh🦀,2,16), còn (2,8). Cấp (Wiki,1,9) lỗi RamShortfall{1}, chưa thêm key. Cấp (Wiki,1,8) thành công, còn (1,0). Xóa Ảnh🦀 trả Vm(2,16), còn (3,16). Hai VM CPU=1 dùng RAM 8 và 4 thì ram_by_cpu có 1→12; snapshot cũ không đổi sau thao tác mới.

Giữ basics/plan private, public API re-export ở lib.rs, field private theo khung. Không clone Vm hoặc toàn map để cập nhật. Không yêu cầu trait/derive cho Vm/PlanError, main dùng match. Tổng CPU/RAM tối đa 4/24 nên có thể cộng u32 bình thường khi invariant đã được giữ. Gợi ý: tính available bằng borrow ngắn, xác thực hết, sau đó mới insert. remove không cần rollback.

## Chạy và nộp
```bash
cd week-18-12-26/solution
cargo check --all-targets
cargo run
```
Thay todo, giữ API/assert gốc. Khung biên dịch nhưng chạy sẽ dừng ở todo. Khi hiện “Tất cả case đã pass”, push để nộp review; review vẫn xét thiết kế, ownership, độ rõ và biên ngoài case sẵn có. CI PENDING chỉ xác nhận khung biên dịch, không phải đã pass assert.
