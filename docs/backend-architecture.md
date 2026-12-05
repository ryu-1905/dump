# Backend Architecture & Tech Stack

This document describes the technology stack, folder structure, request flow, and conventions used in the `backend/` Rust service.

## 1. Technology Stack

| Layer | Crate / Tool | Version (from `backend/Cargo.toml`) | Purpose |
| :--- | :--- | :--- | :--- |
| **Language** | Rust (Edition 2024) | `1.100.0` | Memory-safe, high-performance API server |
| **Web Framework** | `axum` | `0.8.9` | HTTP routing, extractors (`Path`, `Query`, `State`, `Json`, `HeaderMap`), `IntoResponse` |
| **Async Runtime** | `tokio` (`rt-multi-thread`, `macros`, `net`, `fs`, `signal`, `time`) | `1.54.1` | Async I/O, multi-threaded runtime, and graceful shutdown |
| **Database Toolkit** | `sqlx` (`runtime-tokio`, `tls-rustls`, `postgres`, `macros`) | `0.9.1` | PostgreSQL connection pool (`PgPool`), strongly-typed `FromRow` queries, and migrations |
| **Middleware** | `tower-http` (`cors`, `trace`) | `0.7.1` | CORS (bracketed `CORS_ORIGIN`, `GET/POST/PUT/PATCH/DELETE/OPTIONS`, `Content-Type`, `X-Client-Id`) and HTTP tracing |
| **Error Handling** | `thiserror` | `2.0.21` | Layered `<Domain>RepoError` / `<Domain>Error` mapped in `routes/error.rs` (`ApiError`) |
| **Serialization** | `serde` / `serde_json` | `1.0.229` / `1.0.154` | `camelCase` JSON DTOs matching `frontend/src/lib/types/` |
| **Config & Logging** | `dotenvy` / `tracing` / `tracing-subscriber` | `0.15.7` / `0.1.44` / `0.3.23` | Environment loading from root `.env` (with masked PG password) and structured logs |

---

## 2. Directory Structure

- **CORS:** Configured via bracketed `CORS_ORIGIN` (e.g. `[http://localhost:5173]`), allowing `GET, POST, PUT, PATCH, DELETE, OPTIONS` and `Content-Type, X-Client-Id`.
- **Migrations (`backend/migrations/`):** Ordered SQLx migrations from `20261127144440_init.sql` through `20261205130000_v3_4_indexes_and_constraints.sql` (v3.4).

```text
backend/
├── Cargo.toml
├── migrations/                                     # Ordered SQLx PostgreSQL migrations (init -> v3.4)
├── seeds/                                          # Idempotent v3+ seed SQL scripts
└── src/
    ├── main.rs                                     # Config load, router, CorsLayer, TraceLayer, graceful shutdown
    ├── config.rs                                   # Config::from_env() (masked PG password, pool timeouts, CORS, ports)
    ├── state.rs                                    # AppState { pool, note_max_depth, image_storage_dir }
    ├── extractors/
    │   └── client_id.rs                            # ClientId extractor & CLIENT_ID_HEADER validation
    ├── models/
    │   ├── common.rs                               # LocalizedText, QuestionType, QuestionFilter, PracticeScope, NavItem
    │   ├── exam.rs                                 # ExamSummary, ExamDetail, ExamListQuery, ResetExamQuery/Response
    │   ├── question.rs                             # ExamQuestion, CaseStudy, ExamQuestionPayload, FlagQuestionResponse
    │   ├── answer.rs                               # AnswerValue, SubmitAnswerRequest, ResetQuestionResponse
    │   ├── note.rs                                 # QuestionNote, QuestionNotesResponse, VoteNoteRequest/Response
    │   ├── mock_exam.rs                            # MockExamReport, MockExamTopicReport, MockExamQuestionReportItem
    │   └── client.rs                               # ClientInfoResponse, RenameClientRequest, SyncClientRequest
    ├── repositories/                               # Single-SQL-statement repositories (1 table-group per module)
    │   ├── answer.rs, client.rs, exam.rs, image.rs, mock_exam.rs, note.rs, question.rs
    ├── services/                                   # Business logic, transactions, tokio::try_join!, #[cfg(test)]
    │   ├── answer/ (mod.rs, grading.rs)
    │   ├── exam/ (mod.rs, stats.rs)
    │   ├── question/ (mod.rs, selector.rs)
    │   ├── mock_exam/ (mod.rs, report.rs)
    │   ├── note/ (mod.rs, tree.rs)
    │   ├── client.rs
    │   └── image.rs
    └── routes/
        ├── mod.rs                                  # /health + domain routers (no /api prefix)
        ├── error.rs                                # ApiError -> 400/403/404/409/500 JSON
        └── answer.rs, client.rs, exam.rs, exams.rs, image.rs, mock_exam.rs, note.rs, question.rs
```

---

## 3. Request & Data Flow

```mermaid
flowchart LR
    Browser["SvelteKit Browser Client (X-Client-Id)"] -->|HTTP + JSON| CORS["tower-http CorsLayer + TraceLayer"]
    CORS --> Routes["routes/* (ClientId Extractor, Path/Query/Json)"]
    Routes --> Services["services/* (try_join!, Transactions, Grading)"]
    Services --> Repos["repositories/* (Single-Query SQLx)"]
    Repos --> PG[("PostgreSQL 19")]
    Routes -->|Err(ApiError)| Error["routes/error.rs (400 / 403 / 404 / 409 / 500 JSON)"]
```

- **Auth & Identity:** All routes require `X-Client-Id` (`3–64` ASCII `[a-zA-Z0-9_-]`) except `GET /health`, `POST /client/register`, and `GET /image/{id}`.
- **Simulation Exclusion:** `QuestionType::Simulation` is excluded from `total_questions` and `question_count` denominators so `completed` status and 100% progress remain reachable.
- **Flag Preservation:** `DELETE /exam/{id}/answers` resets answers (and `client_exam_progress` on full reset) while preserving `client_question_flags`. Flags are removed only via `DELETE /exam/{id}/question/{question_id}/flag`.
- **Image Serving (`GET /image/{id}`):** Canonicalizes paths to block symlink escapes and serves with `X-Content-Type-Options: nosniff`, `Content-Security-Policy: sandbox`, `Cache-Control: public, max-age=86400`, and weak `ETag` / `304 Not Modified`.

---

## 4. Local Development Commands

```powershell
Push-Location backend
cargo watch -x run
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
Pop-Location
```
