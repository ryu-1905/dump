---
name: exam-standards
description: >-
  Reference standards for real certification exams (Microsoft, Oracle Java, AWS, etc.)
  including duration, question counts, passing scores, section navigation rules,
  question types, and domain weights. Use when designing, implementing, or configuring
  mock exam simulation features, timers, scoring thresholds, question sampling presets,
  or adding real exam format specifications for a new vendor or exam code.
---

# Quy chuẩn Đề thi Thật (Real Exam Standards)

Skill này lưu trữ quy chuẩn cấu trúc đề thi thật theo từng hãng/hệ thống chứng chỉ, dùng làm nguồn tham chiếu duy nhất khi thiết kế, cấu hình và kiểm thử tính năng **Giả lập Thi thử (Mock Exam)** trong hệ thống.

## Khi nào sử dụng skill này

- Khi thiết kế hoặc cập nhật chế độ **Giả lập Thi thử (Mock Exam)** (thời gian làm bài, bật/tắt đồng hồ, số câu hỏi, ngưỡng đạt, luật điều hướng).
- Khi thêm preset hoặc cấu hình mặc định cho một mã đề thi mới (ví dụ `MB-330`, `AZ-900`, `1Z0-829`...).
- Khi cần tra cứu hoặc bổ sung quy chuẩn đề thi chính thức của một hãng chứng chỉ.

## Danh mục quy chuẩn theo hãng (`references/`)

> Chỉ đọc file `references/<vendor>.md` tương ứng với hãng của đề thi đang xử lý để tiết kiệm context.

| Hãng / Hệ thống | File tham chiếu | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| **Microsoft Credentials** | [references/microsoft.md](./references/microsoft.md) | Đang áp dụng | Chuẩn chung (Fundamentals, Role-Based, Specialty) & chi tiết `MB-330` |
| **Oracle / Java** | `references/oracle-java.md` *(dự kiến)* | Chưa tạo | Bổ sung khi thêm đề thi Java (1Z0-819, 1Z0-829...) |
| **AWS** | `references/aws.md` *(dự kiến)* | Chưa tạo | Bổ sung khi thêm đề thi AWS |

## Quy trình áp dụng khi làm tính năng Thi thử (Mock Exam)

1. **Xác định hãng & mã đề thi:** Mở đúng file `references/<vendor>.md` liên quan.
2. **Áp dụng thông số thi:** Lấy `Exam Duration` (hỗ trợ nút bật/tắt tính giờ), số lượng câu hỏi mặc định, thang điểm, ngưỡng đạt và quy ước quy đổi điểm giả lập.
3. **Áp dụng cấu trúc & luật điều hướng:** Thiết lập cách gom câu hỏi (Standalone, Case Study, Repeated Scenario) và quyền quay lại/đánh dấu xem lại (*Mark for review*) theo đúng đặc thù của hãng.

## Quy trình bổ sung hãng hoặc mã đề thi mới

1. **Tra cứu tài liệu chính thức:** Chỉ lấy thông số từ trang tài liệu chính thức của hãng tổ chức thi (không tự đoán số câu, thời gian hay tỷ trọng).
2. **Tạo hoặc cập nhật file trong `references/`:**
   - Tạo `references/<vendor>.md` (nếu là hãng mới) hoặc thêm mục mới vào file hãng đã có.
   - Giữ cấu trúc 6 mục thống nhất:
     1. Phân loại cấp độ & Bảng thông số thời lượng / chính sách
     2. Cách chấm điểm & Ngưỡng đạt
     3. Cấu trúc phần thi (Sections) & Luật điều hướng
     4. Các dạng câu hỏi
     5. Chi tiết từng mã đề thi & Preset gợi ý cho Mock Exam
     6. Nguồn tham khảo chính thức
3. **Cập nhật danh mục:** Thêm dòng tương ứng vào bảng **Danh mục quy chuẩn theo hãng** trong `SKILL.md` này.
