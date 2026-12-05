---
trigger: always_on
---

# Rust Backend Architecture & SQL Conventions

When writing or refactoring code in `backend/src/`:

1. **Consistent Domain Module Naming:**
   - Use the exact same singular module name across all layers (`models/<domain>.rs`, `repositories/<domain>.rs`, `services/<domain>/mod.rs` or `services/<domain>.rs`, `routes/<domain>.rs`). Do not append `_repo` or `_service` suffixes.
   - Large services should split pure domain/grading/report/tree logic into private submodules under `services/<domain>/` with `#[cfg(test)]` unit tests.

2. **Thin Routes & Top-Mounted Router:**
   - Place `pub fn router() -> Router<AppState>` at the top of each `routes/<domain>.rs` file, immediately after imports.
   - `routes/mod.rs` composes top-level domain routers with `.merge(...)`, while each top-level domain router self-nests its prefix once (`.nest("/client", ...)`, `.nest("/exam", ...)`, `.nest("/exams", ...)`, `.nest("/image", ...)`).
   - Keep multi-resource catalog routes under `/exams` (`routes/exams.rs`), and merge single-exam routes (`question`, `mock_exam`) under `/exam` (`routes/exam.rs`), with `routes/question.rs` nesting question-scoped `flag`, `answer`, and `note` routes under `/{id}/question/{question_id}`.
   - Require `ClientId` on all endpoints except `/health`, `/client/register`, and `GET /image/{id}`.
   - Keep route handlers thin: extract inputs (via Axum extractors like `ClientId`), delegate business logic to `services/<domain>`, and return `Result<Json<...>, ApiError>`.

3. **Modular `thiserror` Errors:**
   - Define `#[derive(Debug, Error)]` and `#[non_exhaustive]` error types close to their layer (`<Domain>RepoError` in `repositories/`, `<Domain>Error` in `services/`), including contextual fields (such as offending IDs or values) rather than generic static strings.
   - Keep HTTP status code mapping (`ApiError` + `IntoResponse`) isolated in `routes/error.rs`.

4. **Single-Query Repository Functions & Service-Owned Logic:**
   - Each function in `repositories/` must execute **only one SQL statement**.
   - Business logic, multi-step orchestration, validation, and transaction management (`pool.begin()` / `tx.commit()`) belong in `services/<domain>`, not in `repositories/`.
   - Run independent repository queries concurrently in `services/` using `tokio::try_join!`.
   - Declare SQL constants (`const ..._SQL: &str = r#"\n...\n"#;`) **inside** the repository function that executes them, rather than at module top-level.
   - Uniformly use `r#" ... "#` raw string literals for all SQL queries.
   - Prefer simple `pool: &PgPool` (or `conn: &mut PgConnection` for transactional steps) over generic `<'e, E: sqlx::PgExecutor<'e>>` + `where` bounds.
   - Log each SQL execution (`tracing::debug!(sql = %..._SQL.trim(), ..., "executing SQL")`) and its result (`rows_affected`, `exists`, returned value) with `tracing::debug!`.
