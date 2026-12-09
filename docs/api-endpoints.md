# Backend API Endpoints Specification

This document defines the HTTP + JSON contract expected by the SvelteKit frontend (`frontend/src/lib/api/` and `frontend/src/lib/types/`) for the Rust + PostgreSQL backend.

## Base Configuration

- **Base URL:** Configured via `PUBLIC_API_BASE_URL` in `.env` (default: `http://localhost:8080`, **no `/api` prefix**). Endpoint paths below are relative to this base URL (e.g. `/exams`, `/exam/:id`).
- **Mock Toggle:** Set `PUBLIC_TEST_FLAG=N` in `.env` to switch the frontend from mock data to these real backend endpoints (`Y` for mock mode).
- **CORS:** Configured via bracketed `CORS_ORIGIN` in `.env` (e.g. `[http://localhost:5173]` or `[https://dump.ryu.mooo.com]`), allowing methods `GET, POST, PUT, PATCH, DELETE, OPTIONS` and headers `Content-Type, X-Client-Id`.

## Common Request Headers

| Header | Required | Description |
| :--- | :--- | :--- |
| `Content-Type` | Yes (on `POST`, `PUT`, `PATCH`) | `application/json` |
| `X-Client-Id` | Required (except `/health`, `/client/register`, `GET /image/:id`) | Client identifier (`3–64` ASCII chars: `[a-zA-Z0-9_-]`, provisioned via `POST /client/register` on first visit and stored in `localStorage` key `dump_client_id`) used to isolate and persist user progress per `(client_id, exam_id)`. |

---

## Endpoints

### 1. List Exams (Paginated, Searchable, Filterable)

Returns a paginated list of exam summaries with the client's current progress.

- **Method & Path:** `GET /exams` (`totalQuestions` excludes non-gradable `simulation` questions)
- **Query Parameters:**

| Param | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `page` | integer (`>= 1`) | `1` | Page number (1-based). |
| `limit` | integer (`1..100`) | `6` | Items per page. |
| `q` | string | `""` | Case-insensitive search across `code`, `title`, and `vendor`. |
| `status` | string | omitted (`all`) | Filter by progress: `in_progress`, `not_started`, or `completed`. |

- **Response (`200 OK` — `PaginatedExamsResponse`):**

```json
{
  "items": [
    {
      "id": "mb-330",
      "code": "MB-330",
      "title": "Microsoft Dynamics 365 Supply Chain Management",
      "vendor": "Microsoft",
      "totalQuestions": 120,
      "answeredCount": 42,
      "lastQuestionIndex": 43,
      "updatedAt": "2026-11-20"
    }
  ],
  "total": 34,
  "page": 1,
  "limit": 6,
  "totalPages": 6
}
```

---

### 2. Get Exam Overview

Returns full metadata and per-topic progress for a single exam without loading the questions array.

- **Method & Path:** `GET /exam/:id`
- **Path Parameters:**
  - `id`: Exam identifier (e.g. `mb-330`).
- **Response (`200 OK` — `ExamDetail`):**

```json
{
  "id": "mb-330",
  "code": "MB-330",
  "title": "Microsoft Dynamics 365 Supply Chain Management",
  "vendor": "Microsoft",
  "totalQuestions": 120,
  "answeredCount": 42,
  "lastQuestionIndex": 43,
  "updatedAt": "2026-11-20",
  "description": {
    "en": "Practice questions covering product information, inventory control, procurement, sales, and warehouse management in Dynamics 365 Supply Chain Management.",
    "vi": "Bộ câu hỏi luyện tập về quản lý thông tin sản phẩm, kiểm soát tồn kho, mua hàng, bán hàng và quản lý kho trong Dynamics 365 Supply Chain Management."
  },
  "topics": [
    {
      "id": "pim",
      "name": { "en": "Implement Product Information Management", "vi": "Triển khai quản lý thông tin sản phẩm" },
      "questionCount": 30,
      "answeredCount": 30,
      "startQuestionIndex": 1,
      "continueQuestionIndex": null
    },
    {
      "id": "inv",
      "name": { "en": "Implement Inventory Management", "vi": "Triển khai quản lý tồn kho" },
      "questionCount": 35,
      "answeredCount": 12,
      "startQuestionIndex": 31,
      "continueQuestionIndex": 43
    }
  ],
  "questionTypes": [
    {
      "questionType": "single_choice",
      "questionCount": 193,
      "answeredCount": 10,
      "startQuestionIndex": 2,
      "continueQuestionIndex": null
    }
  ],
  "caseStudies": [
    {
      "id": "trey-research",
      "title": { "en": "Trey Research", "vi": "Trey Research" },
      "questionCount": 12,
      "answeredCount": 0,
      "startQuestionIndex": 101,
      "continueQuestionIndex": null
    }
  ],
  "questionSeries": [
    {
      "id": "series-1",
      "title": { "en": "Series 1: Purchasing & Vendor Agreement", "vi": "Chuỗi 1: Mua hàng & Thỏa thuận nhà cung cấp" },
      "questionCount": 4,
      "answeredCount": 0,
      "startQuestionIndex": 48,
      "continueQuestionIndex": null
    }
  ],
  "mockExams": [
    {
      "id": "mock-1",
      "title": { "en": "MB-330 Mock Exam 1", "vi": "Đề thi thử MB-330 số 1" },
      "durationMinutes": 100,
      "passingScore": 700,
      "questionCount": 58,
      "answeredCount": 0,
      "startQuestionIndex": 2,
      "continueQuestionIndex": null
    }
  ]
}
```

> **Note on `continueQuestionIndex`:** Only the single topic / question type / case study / question series / mock exam containing `lastQuestionIndex` returns a non-null `continueQuestionIndex` (equal to `lastQuestionIndex`); all others return `null`.

---

### 3. Get Single Question for Practice

Loads one question by its actual exam question number (`q`), optionally scoped by `mode`/`id` and filtered by `filter`. When both `mode` and `filter` are `all` (omitted), it also **records that question as `lastQuestionIndex`** for the client.

- **Method & Path:** `GET /exam/:id/questions`
- **Path Parameters:**
  - `id`: Exam identifier (e.g. `mb-330`).
- **Query Parameters:**

| Param | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `q` | integer | `lastQuestionIndex` (in `mode=all&filter=all`) or first question in scope | Actual 1-based exam question number (`question.index`, e.g. `31`–`65` for topic `inv`). |
| `mode` | string | omitted (`all`) | Optional mutually-exclusive practice scope: `all`, `topic`, `case_study`, `series`, `question_type`, or `mock`. |
| `id` | string | omitted | Scope target identifier required for `topic` (`topicId`), `question_type` (`single_choice` \| `multiple_choice` \| `hotspot` \| `drag_drop` \| `simulation`), `mock` (`mockExamId`), and optional for `case_study` / `series` (omit for all Case Studies or all Yes/No Series, or pass `caseStudyId` / `seriesId`). |
| `filter` | string | omitted (`all`) | Optional scope filter: `all`, `wrong` (previously answered incorrectly), or `flagged` (marked for review). |

- **Side Effect:** Updates `client_exam_progress.last_question_id` in PostgreSQL for `(client_id, exam_id)` when `mode` and `filter` are both `all` (omitted).
- **Response (`200 OK` — `ExamQuestionPayload`):**

```json
{
  "exam": {
    "id": "mb-330",
    "code": "MB-330",
    "title": "Microsoft Dynamics 365 Supply Chain Management",
    "vendor": "Microsoft",
    "totalQuestions": 459,
    "answeredCount": 42,
    "lastQuestionIndex": 43,
    "updatedAt": "2026-11-28",
    "description": { "en": "...", "vi": "..." },
    "topics": [
      {
        "id": "pim",
        "name": { "en": "Implement Product Information Management", "vi": "Triển khai quản lý thông tin sản phẩm" },
        "questionCount": 30,
        "answeredCount": 30,
        "startQuestionIndex": 1,
        "continueQuestionIndex": null
      }
    ],
    "questionTypes": [],
    "caseStudies": [],
    "questionSeries": [],
    "mockExams": []
  },
  "totalInScope": 35,
  "currentIndex": 43,
  "question": {
    "id": "mb-330-q-43",
    "topicId": "inv",
    "caseStudyId": "adventure-works",
    "seriesId": null,
    "index": 43,
    "questionType": "single_choice",
    "prompt": { "en": "...", "vi": "..." },
    "spec": {
      "options": [
        { "id": "a", "label": "A", "text": { "en": "...", "vi": "..." } }
      ]
    },
    "answerKey": ["a"],
    "maxPoints": 1,
    "explanation": { "en": "...", "vi": "..." },
    "keywords": {
      "en": ["Location directives", "Restrict by unit", "Pallet"],
      "vi": ["Chỉ dẫn vị trí kho", "Giới hạn theo đơn vị", "Pallet"]
    }
  },
  "caseStudy": {
    "id": "adventure-works",
    "title": { "en": "Adventure Works Cycles", "vi": "Adventure Works Cycles" },
    "sections": [
      { "id": "overview", "title": { "en": "Overview", "vi": "Tổng quan" }, "content": { "en": "...", "vi": "..." } }
    ]
  },
  "questionSeries": {
    "id": "series-1",
    "title": { "en": "Series 1: Purchasing & Vendor Agreement", "vi": "Chuỗi 1: Mua hàng & Thỏa thuận nhà cung cấp" },
    "scenario": { "en": "...", "vi": "..." }
  },
  "answer": {
    "questionId": "mb-330-q-43",
    "submittedAnswer": ["a"],
    "earnedPoints": 1,
    "maxPoints": 1,
    "isCorrect": true
  },
  "isFlagged": false,
  "navItems": [
    { "index": 31, "status": "correct", "isFlagged": false },
    { "index": 32, "status": "incorrect", "isFlagged": true },
    { "index": 43, "status": "unanswered", "isFlagged": false }
  ],
  "answeredCount": 42,
  "flaggedCount": 3
}
```

- `answer` is `null` if the client has not answered this question yet; `caseStudy` and `questionSeries` are omitted when the question is standalone.
- `questionType` is one of `"single_choice" | "multiple_choice" | "hotspot" | "drag_drop" | "simulation"`.
- `navItems[].status` is one of `"unanswered" | "correct" | "incorrect"`; `navItems[].isFlagged` is independent of `status`.
- Images in `prompt`, `explanation`, and `caseStudy.sections` are embedded directly as `<img src="/image/<id>" alt="..." loading="lazy" />` and served via `GET /image/{id}`.
- Health check endpoint: `GET /health` returns `200 OK` (`{ "status": "ok" }`).

---

### 4. Submit Answer

Evaluates the submitted answer (choice array or slot/target map) with partial credit, persists the answer and `lastQuestionIndex` for `(client_id, exam_id)`, and returns the graded result.

- **Validation:** Enforces exact selection counts per question type — `single_choice` requires exactly `1` option, `multiple_choice` requires exactly `spec.requiredCount` (or `answerKey.length`) options, `hotspot` requires all slots, and `drag_drop` requires all targets. Violations return `400 Bad Request`.

- **Method & Path:** `POST /exam/:id/question/:questionId/answer`
- **Path Parameters:**
  - `id`: Exam identifier (e.g. `mb-330`).
  - `questionId`: Question identifier (e.g. `mb-330-q-43`).
- **Request Body (`SubmitAnswerRequest`):**

```json
{
  "submittedAnswer": ["a"]
}
```

*(For `hotspot` / `drag_drop`, `submittedAnswer` is an array of single-key objects such as `[{ "s1": "c1" }, { "s2": "c2" }]`.)*

- **Response (`200 OK` — `ExamAnswerRecord`):**

```json
{
  "questionId": "mb-330-q-43",
  "submittedAnswer": ["a"],
  "earnedPoints": 1,
  "maxPoints": 1,
  "isCorrect": true
}
```

- **`DELETE /exam/:id/question/:questionId/answer`**: Deletes the client's submitted answer for a single question (returning it to unanswered) and returns `{ "questionId": "...", "reset": true }`.
- **`DELETE /exam/:id/answers`**: Accepts optional scope query parameters (`mode`, `id`).
  - When scoped, deletes only submitted answers (`client_answers`) for questions matching that scope, leaving other mock exams, topics, and flags intact.
  - When unscoped, clears all submitted answers (`client_answers`) and `client_exam_progress` for `(client_id, exam_id)` while **preserving `client_question_flags`**.
  - Returns `{ "examId": "...", "reset": true }`.

---

### 5. Mark for Review Flags (`client_question_flags`)

Marks or unmarks a question for review (works independently both **before** and **after** answering). Requires `X-Client-Id`.

- **`PUT /exam/:id/question/:questionId/flag`**: No body required. Upserts flag and returns `{ "questionId": "...", "isFlagged": true }`.
- **`DELETE /exam/:id/question/:questionId/flag`**: Removes the flag and returns `{ "questionId": "...", "isFlagged": false }`.

---

### 6. Community Question Notes (`question_notes`)

Shared per-question study notes visible to all users; each user can create multiple notes and edit/delete their own (`X-Client-Id`).

- **`GET /exam/:id/question/:questionId/notes`**: Returns `{ "items": QuestionNote[], "maxDepth": number }` where `items` is the nested recursive tree (`{ id, questionId, parentId?, clientId, content, createdAt, updatedAt, isOwner, upvotes, downvotes, score, myVote, replies: QuestionNote[] }`) and `maxDepth` is the configured `NOTE_MAX_DEPTH` (default `5`); root notes are ordered by `score DESC, createdAt DESC` and nested `replies` are ordered chronologically (`createdAt ASC`).
- **`POST /exam/:id/question/:questionId/notes`**: Requires `X-Client-Id`. Body `{ "content": "...", "parentId"?: number }` (`1..2000` chars; supports multi-level recursive replies up to `NOTE_MAX_DEPTH` in `.env`, default `5`, and returns `400` when exceeding max depth). Returns created `QuestionNote`.
- **`PATCH /exam/:id/question/:questionId/notes/:noteId`**: Requires `X-Client-Id` (owner only). Body `{ "content": "..." }`. Returns updated `QuestionNote`.
- **`DELETE /exam/:id/question/:questionId/notes/:noteId`**: Requires `X-Client-Id` (owner only). Returns `{ "id": ..., "deleted": true }`.
- **`POST /exam/:id/question/:questionId/notes/:noteId/vote`**: Requires `X-Client-Id`. Body `{ "vote": 1 | -1 | 0 }` (`0` removes vote). Returns `{ noteId, upvotes, downvotes, score, myVote }`.

---

### 7. Register / Ensure / Rename / Sync Client ID

- **`POST /client/register`**: Allocates and registers a fresh unique UUID v4 client ID in `clients`. Returns `{ "clientId": "..." }`.
- **`POST /client/exist`**: Verifies an existing `X-Client-Id` from `localStorage` exists in `clients` (returns `404 Not Found` if absent). Returns `{ "clientId": "..." }`.
- **`PUT /client/id`**: Renames the current `X-Client-Id` to `{ "newClientId": "..." }` (`3–64` chars `[a-zA-Z0-9_-]`), migrating `client_exam_progress`, `client_answers`, `client_question_flags`, `question_notes`, and `question_note_votes` via `ON UPDATE CASCADE`. Returns `409 Conflict` if `newClientId` already exists.
- **`POST /client/sync`**: Syncs to an existing `{ "targetClientId": "..." }` from another device. Locks both rows in deterministic order, merges non-conflicting `client_answers`, `client_question_flags`, `client_exam_progress`, `question_note_votes`, and reassigns `question_notes` from the current `X-Client-Id` to `targetClientId` (preserving `targetClientId`'s existing rows on conflict), deletes the old `X-Client-Id` row from `clients`, and returns `{ "clientId": targetClientId }`.

---

### 8. Mock Exam Score Report

Computes the score report on the fly for a mock exam from current `client_answers` and `client_question_flags`.

- **Method & Path:** `GET /exam/:id/mock/:mockExamId/report`
- **Path Parameters:**
  - `id`: Exam identifier (e.g. `mb-330`).
  - `mockExamId`: Mock exam identifier (e.g. `mock-1`).
- **Response (`200 OK` — `MockExamReport`):**

```json
{
  "examId": "mb-330",
  "examCode": "MB-330",
  "examTitle": "Microsoft Dynamics 365 Supply Chain Management",
  "mockExamId": "mock-1",
  "title": { "en": "MB-330 Mock Exam 1", "vi": "Đề thi thử MB-330 số 1" },
  "durationMinutes": 100,
  "passingScore": 700,
  "totalQuestions": 50,
  "earnedPoints": 34,
  "totalMaxPoints": 50,
  "percentage": 68.0,
  "scaledScore": 680,
  "passed": false,
  "pointsNeededToPass": 1,
  "questionsNeededToPass": 1,
  "topics": [
    {
      "id": "pim",
      "name": { "en": "Implement Product Information Management", "vi": "Triển khai quản lý thông tin sản phẩm" },
      "questionCount": 12,
      "correctCount": 9,
      "earnedPoints": 9,
      "maxPoints": 12,
      "percentage": 75.0
    }
  ],
  "questions": [
    {
      "order": 1,
      "questionId": "mb-330-q-1",
      "questionIndex": 1,
      "topicId": "pim",
      "topicName": { "en": "Implement Product Information Management", "vi": "Triển khai quản lý thông tin sản phẩm" },
      "status": "correct",
      "earnedPoints": 1,
      "maxPoints": 1,
      "isFlagged": false
    }
  ]
}
```

---

### 9. Get Image File

Streams an image stored in PostgreSQL (`images.data`) by its canonical `images.id`. Does **not** require `X-Client-Id` so standard `<img>` tags can load images directly.

- **Method & Path:** `GET /image/:id`
- **Path Parameters:**
  - `id`: Image identifier (e.g. `mb-330-q052_img1`).
- **Response (`200 OK` / `304 Not Modified`):** Raw binary image bytes with `Content-Type`, `Cache-Control: public, max-age=86400`, strong `ETag` (`"<sha256>"`, skipping `BYTEA` transfer on `304`), `X-Content-Type-Options: nosniff`, and `Content-Security-Policy: sandbox`.

---

## Error Responses

Non-2xx responses (`400 Bad Request`, `403 Forbidden`, `404 Not Found`, `409 Conflict`, `500 Internal Server Error`) return `{ "error": "..." }` JSON and are parsed into `ApiError` (`isApiError`) by `frontend/src/lib/api/http.ts` and `client.ts`.

> **Flag Preservation Policy:** `DELETE /exam/:id/answers` (both full-exam and scoped resets) never deletes `client_question_flags`. Flags are only removed via `DELETE /exam/:id/question/:questionId/flag`.
