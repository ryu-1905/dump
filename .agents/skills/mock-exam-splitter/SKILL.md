---
name: mock-exam-splitter
description: >-
  Split an exam's PostgreSQL question bank into N non-overlapping mock exam sets
  balanced across Case Studies, question_type, and topic_id according to exam-standards,
  verify zero overlap and 100% coverage, and optionally export JSON presets.
---

# Chia Bộ Đề Thi Thử Cân Bằng (Mock Exam Splitter)

Skill này chia ngân hàng câu hỏi của một kỳ thi trong PostgreSQL thành **N bộ đề thi thử cố định không trùng câu**, giữ nguyên vẹn từng **Case Study** và cân bằng đồng thời 2 chiều **`topic_id` + `question_type`** giữa tất cả các đề.

## Điều kiện tiên quyết

- File `.env` tại thư mục gốc repository có đầy đủ `PGHOST`, `PGPORT`, `PGUSER`, `PGPASSWORD`, `PGDATABASE`.
- PostgreSQL 19 CLI tại `C:\Program Files\PostgreSQL\19\bin\psql.exe` (có thể ghi đè qua biến môi trường `PG_PSQL`).
- Python 3 (chỉ dùng thư viện chuẩn, không cần cài package ngoài).

## Quy trình 4 bước

1. **Đọc quy chuẩn hãng từ `exam-standards`:**
   Mở `.agents/skills/exam-standards/references/<vendor>.md` (ví dụ `microsoft.md`) để lấy khung số câu (`40–60`), thời gian làm bài (`100 phút`), ngưỡng đạt (`700 / 1000`) và quy tắc Case Study.
2. **Chạy thử phân tích & chia đề (Read-only Dry Run):**
   ```powershell
   python .agents/skills/mock-exam-splitter/scripts/split_mock_exams.py --exam-id mb-330
   ```
   *(Script chỉ chạy `SELECT` đọc dữ liệu từ PostgreSQL, không ghi hay sửa database.)*
3. **Kiểm tra báo cáo cân bằng:**
   Xác nhận các tiêu chí bắt buộc trong output:
   - `Overlap`: `0` câu trùng giữa các đề.
   - `Coverage`: `100%` tổng số câu hỏi đủ điều kiện trong DB đều được phân bổ (mặc định loại bỏ câu `simulation`).
   - `Case Studies`: mỗi Case Study nằm trọn vẹn trong đúng 1 đề.
   - Ma trận `question_type` và `topic_id` phân bổ đều giữa các đề.
4. **Xuất JSON (khi cần nạp vào backend/seed):**
   ```powershell
   python .agents/skills/mock-exam-splitter/scripts/split_mock_exams.py --exam-id mb-330 --output-json path/to/mb330_mock_exams.json
   ```

## Tham số CLI (`split_mock_exams.py`)

| Tham số | Mặc định | Ý nghĩa |
| --- | --- | --- |
| `--exam-id` | *(bắt buộc)* | Mã `exams.id` trong PostgreSQL (ví dụ `mb-330`) |
| `--num-exams` | *(tự động)* | Số lượng đề cần chia; nếu bỏ trống sẽ tự chọn theo số Case Study nếu số câu/đề nằm trong `min..max` |
| `--min-questions` | `40` | Số câu tối thiểu mỗi đề theo quy chuẩn |
| `--max-questions` | `60` | Số câu tối đa mỗi đề theo quy chuẩn |
| `--duration-minutes` | `100` | Thời gian làm bài (phút) gắn vào metadata từng đề |
| `--passing-score` | `700` | Ngưỡng điểm đạt quy đổi (`/1000`) gắn vào metadata |
| `--seed` | `42` | Random seed cố định để kết quả chia đề tái lập 100% |
| `--exclude-types` | `simulation` | Danh sách `question_type` (cách nhau bởi dấu phẩy) cần loại khỏi đề thi thử |
| `--include-simulation` | `false` | Gộp lại câu `simulation` vào đề thi thử (ghi đè `--exclude-types`) |
| `--case-studies-per-exam` | `1` | Số Case Study nguyên vẹn mỗi đề (tự xoay vòng cân bằng nếu thiếu) |
| `--series-per-exam` | `2` | Số bộ Yes/No Series nguyên vẹn mỗi đề (tự xoay vòng cân bằng nếu thiếu) |
| `--output-json` | *(không xuất)* | Đường dẫn file JSON đầu ra |
| `--output-sql` | *(không xuất)* | Đường dẫn file SQL seed idempotent cho `mock_exams` và `mock_exam_questions` |
