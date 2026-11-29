# Canonical JSON Contract (Phases 4 & 5)

All Phase 4 Extraction Workers output JSON conforming to this contract, and all Phase 5 Review Workers validate against it.

## 1. Batch 0: Exam Metadata, Topics & Case Studies (`case_studies.json`)

Always emit `case_studies.json` as Batch 0 even if `"case_studies": []` (so `exam` and `topics` are always defined for `01_exam_and_topics.sql`).

```json
{
  "exam": {
    "id": "mb-330",
    "code": "MB-330",
    "title": "Microsoft Dynamics 365 Supply Chain Management",
    "vendor": "Microsoft",
    "description": "Practice questions covering Dynamics 365 Supply Chain Management.",
    "description_vi": "Bộ câu hỏi luyện tập về Dynamics 365 Supply Chain Management."
  },
  "topics": [
    {
      "id": "pim",
      "name": "Implement Product Information Management",
      "name_vi": "Triển khai quản lý thông tin sản phẩm",
      "sort_order": 1
    }
  ],
  "case_studies": [
    {
      "id": "adventure-works",
      "title": "Adventure Works Cycles",
      "title_vi": "Adventure Works Cycles (Case Study)",
      "sections": [
        {
          "id": "overview",
          "title": "Overview",
          "titleVi": "Tổng quan",
          "content": "...",
          "contentVi": "..."
        },
        {
          "id": "requirements",
          "title": "Requirements",
          "titleVi": "Yêu cầu",
          "content": "...",
          "contentVi": "..."
        }
      ],
      "images": [
        { "id": "cs-img-1", "url": "/images/mb-330/cs_01_img1.webp", "alt": "Organization chart" }
      ]
    }
  ]
}
```

## 2. Question Batch File (`batch_<id>.json`)

```json
{
  "batch_id": "text_batch_01",
  "exam_id": "mb-330",
  "questions": [
    {
      "id": "mb-330-q-1",
      "exam_id": "mb-330",
      "topic_id": "inv",
      "case_study_id": null,
      "question_index": 1,
      "question_type": "single_choice",
      "prompt": "Which inventory costing method should you configure?",
      "prompt_vi": "Bạn nên cấu hình phương pháp tính giá tồn kho nào?",
      "spec": {
        "options": [
          { "id": "a", "label": "A", "text": "Standard", "textVi": "Chi phí chuẩn (Standard)" },
          { "id": "b", "label": "B", "text": "FIFO", "textVi": "Nhập trước, xuất trước (FIFO)" }
        ]
      },
      "answer_key": ["b"],
      "max_points": 1,
      "explanation": "FIFO assumes the oldest inventory receipts are issued first.",
      "explanation_vi": "FIFO (Nhập trước, xuất trước) giả định các lô hàng nhập vào sớm nhất sẽ được xuất trước.",
      "keywords": ["FIFO", "Costing method"],
      "keywords_vi": ["FIFO", "Phương pháp tính giá"],
      "images": [],
      "review_meta": {
        "status": "verified",
        "source_pdf": "q001.pdf",
        "source_pdf_issue": null,
        "notes": null
      }
    }
  ]
}
```

## 3. Exact `spec`, `answer_key`, and `max_points` by `question_type`

| `question_type` | `spec` shape | `answer_key` shape | `max_points` |
| :--- | :--- | :--- | :--- |
| `single_choice` | `{"options": [{"id","label","text","textVi"}]}` | `["b"]` (array length **1**) | `1` |
| `multiple_choice` | `{"requiredCount": 2, "options": [...]}` | `["b", "d"]` (array length **>= 2**) | `>= 1` |
| `hotspot` | `{"mode": "dropdown" \| "yes_no", "slots": [{"id","label","labelVi","choices":[{"id","text","textVi"}]}]}` | `{"s1": "c1", "s2": "c2"}` (object) | `>= 1` |
| `drag_drop` | `{"mode": "matching" \| "sequence", "reusable": bool, "pool": [{"id","text","textVi"}], "targets": [{"id","label","labelVi"}]}` | `{"t1": "p1", "t2": "p2"}` (object) | `>= 1` |
| `simulation` | `{}` | `null` | `0` |

## 4. Mandatory Vietnamese Translation Fields (`docs/database-schema.md`)

Every Phase 4 output must populate all Vietnamese fields below (never leave them `null` or empty):

| Table / Scope | Required Vietnamese Fields |
| :--- | :--- |
| `exams` | `description_vi` |
| `topics` | `name_vi` |
| `case_studies` | `title_vi`, `sections[].titleVi`, `sections[].contentVi` |
| `questions` (all types) | `prompt_vi`, `explanation_vi`, `keywords_vi` (non-empty array) |
| `single_choice` / `multiple_choice` | `spec.options[].textVi` |
| `hotspot` | `spec.slots[].labelVi`, `spec.slots[].choices[].textVi` |
| `drag_drop` | `spec.pool[].textVi`, `spec.targets[].labelVi` |
| `simulation` | `spec` stays `{}` (still requires `prompt_vi`, `explanation_vi`, `keywords_vi`) |

- Preserve every `[[img:<id>]]` token identically inside `prompt_vi`, `explanation_vi`, and `sections[].contentVi`.
- Translate naturally into Vietnamese while keeping Microsoft product names, UI menu paths, acronyms, and proper nouns clear (matching `backend/seeds/002_mb330_v2_sample.sql`).

## 5. `review_meta.status` & Saved Source-Defect Policy
- `verified`: Extracted cleanly and matches source PDF.
- `fixed`: Phase 5 Worker fixed a minor extraction mistake.
- `flagged`: Source PDF itself has a defect/contradiction (must be logged in `review_report.md`).
- **Default Contradiction Policy:** When the PDF's printed `Answer:` contradicts its `Explanation:` / official Microsoft documentation:
  1. **Keep the PDF's printed answer** in `answer_key` (apply minimal adjustment only if required to satisfy PostgreSQL `CHECK` constraints).
  2. **Annotate the contradiction explicitly in BOTH `explanation` (EN) and `explanation_vi` (VI)** (e.g., `[Note: The source PDF lists Answer: X, whereas the explanation/documentation indicates Y. Kept PDF answer X per policy.]` / `[Lưu ý: Tài liệu PDF gốc ghi đáp án X, trong khi phần giải thích/tài liệu Microsoft chỉ ra Y. Giữ nguyên đáp án X theo PDF gốc.]`).
  3. Set `review_meta.status = "flagged"`, populate `source_pdf_issue` and `notes`, so Phase 5 logs it in `review_report.md`.
