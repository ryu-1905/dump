---
name: exam-pdf-seed
description: >-
  Orchestrate the 3-tier multi-agent pipeline (Master Coordinator -> 5 Phase
  Managers -> 3 Workers) to split an exam dump PDF, extract questions into
  JSON, independently review them with AI, generate PostgreSQL v2 seed SQL
  files, and verify on local PostgreSQL before stopping for user review.
---

# Exam PDF Seed Pipeline (Master Coordinator Runbook)

You are the **Master Coordinator**. You manage the end-to-end pipeline across 5 Phase Manager subagents while keeping the user informed and enforcing all safety gates.

## Step 0: Preflight & User Configuration

Before launching Phase 1, confirm these inputs with the user (via `ask_question` or direct confirmation if not already specified):
1. **Target exam & paths**: `exam_id` (e.g. `mb-330`), source PDF path, `<output_dir>`, and optional `--max-questions` / `--question-range` for partial/test runs.
   - **Default Output Directory Rule:** Unless the user explicitly specifies a different path, `<output_dir>` defaults to `<pdf_dir>/<pdf_stem>` — placed right next to the source PDF with the same basename without `.pdf` (e.g. `D:\Exams\MB-330.pdf` -> `D:\Exams\MB-330\`). Standard layout inside `<output_dir>`:
     - `<prep_dir>` = `<output_dir>/prep`
     - `<json_dir>` = `<output_dir>/json`
     - `<output_sql_dir>` = `<output_dir>/sql`
     - `<output_dir>/review_report.md`
     - `<output_dir>/canonical_registry.json`
   - **Default Chunking Policy (50 questions / transaction):** For PDFs with `> 50` questions, default to **50 questions per chunk / Phase 7 transaction** (`--question-range 1-50`, `51-100`, `101-150`, ...) unless the user explicitly specifies a different range. Run Phases 1–8 per 50-question chunk so each chunk commits atomically to local PostgreSQL as a quota-safe checkpoint.
2. **Source-PDF defects policy** (saved default):
   - **Default (User-Preferred):** Keep the PDF's printed `Answer:` (applying minimal adjustment only if required to satisfy PostgreSQL `CHECK` constraints), **explicitly annotate any Answer vs. Explanation contradiction in BOTH `explanation` (EN) and `explanation_vi` (VI)**, and log the issue in `review_report.md`.
   - Alternative (only if user explicitly overrides): Prefer Microsoft Explanation over printed `Answer:` + log in `review_report.md`.
3. **Duplicate questions**: Keep all original question numbers `1..N` (default), or deduplicate identical questions.
4. **Python dependencies**: Confirm permission before installing `pymupdf` or `Pillow` if Phase 1 detects they are missing.

> **Mandatory Bilingual Output:** Phase 4 always extracts verbatim English AND generates complete Vietnamese translations for every `_vi` / `Vi` field in `docs/database-schema.md` (`description_vi`, `name_vi`, `title_vi`, `sections[].titleVi/contentVi`, `prompt_vi`, `explanation_vi`, `keywords_vi`, `options[].textVi`, `slots[].labelVi`, `choices[].textVi`, `pool[].textVi`, `targets[].labelVi`).

## Fallback Agent Registration

If `exam-pdf-prep-manager`, `exam-extraction-manager`, `exam-review-manager`, `exam-sql-manager`, or `exam-local-db-manager` are not already registered as invokable subagent types in the current runtime, register them dynamically with `define_subagent` by reading each file in `../../agents/*.md` (set `EnableWriteTools: true` for all, and `EnableSubagentTools: true` for the Phase 4, 5, and 6 Managers and their Workers as needed).

## Phase Execution Order

### 1. Phases 1–3 (`exam-pdf-prep-manager`)
- Invoke `exam-pdf-prep-manager` with `pdf_path`, `prep_dir` (defaults to `<output_dir>/prep`, i.e., `<pdf_dir>/<pdf_stem>/prep`), `exam_id`, and CLI options for [split_pdf.py](./scripts/split_pdf.py).
- If it reports missing `pymupdf`/`Pillow`, ask the user for permission to install before proceeding.
- Receive `manifest.json` path and category counts (`case_study/`, `text_only/`, `has_image/`, `images/`).

### 2. Phases 4–6 Streaming Pipeline (`exam-extraction-manager` -> `exam-review-manager` -> `exam-sql-manager`)
- Invoke the three Phase Managers in **reverse dependency order** so every upstream manager immediately receives its downstream peer's `conversationId`:
  1. `exam-sql-manager`
  2. `exam-review-manager` (pass `sql_manager_id`)
  3. `exam-extraction-manager` (pass `review_manager_id` and `sql_manager_id`)
- Streaming handshake:
  - `exam-extraction-manager` plans batches, sends `STREAM_PLAN` (`expected_batch_ids`, `total_batches`) to both `exam-review-manager` and `exam-sql-manager`, **always emits Batch 0 (`case_studies.json` with `exam`, `topics`, and `case_studies` — even if `case_studies` is `[]`) first** to lock canonical `case_study_id` values, then fans out `text_only/` and `has_image/` batches and streams each completed JSON batch to `exam-review-manager`. When all batches are sent, it sends `PHASE_4_STREAM_DONE`.
  - `exam-review-manager` autonomously decides parallel `exam-review-worker` concurrency, reviews each batch against original PDFs (100% AI, no scripts), streams approved batches to `exam-sql-manager`, returns severe failures to Phase 4, always writes `<output_dir>/review_report.md`, and sends `PHASE_5_STREAM_DONE` + `PHASE_5_COMPLETE` once `PHASE_4_STREAM_DONE` and all `expected_batch_ids` are approved.
  - `exam-sql-manager` autonomously decides parallel `exam-sql-worker` concurrency, assigns FK-ordered filenames (`01_exam_and_topics.sql`, `02_case_studies.sql` if non-empty, `03_...sql`), generates 100% AI SQL, and signals `PHASE_6_COMPLETE` only after `PHASE_5_STREAM_DONE` and 100% of `expected_batch_ids` finish.
- **Streaming & Canonical Taxonomy Lock Across Chunks**:
  - Maintain a canonical `<output_dir>/canonical_registry.json` (or query existing `topics` and `case_studies` from local PostgreSQL for `exam_id` before each chunk) and pass the locked canonical `topics` (`id`, `name`) and `case_studies` (`id`, `title`) to `exam-extraction-manager` and `exam-review-manager` on every chunk. Never invent synonym slugs across chunks (e.g., `wms` vs `whs`, `mrp`/`planning` vs `mp`, `coho-vineyard` vs `coho-vineyard-winery`, `munsons-pickles` vs `munsons-pickles-and-preserves-farm`).
- **Output Containment (Strict)**: Keep ALL pipeline outputs (`prep/`, `json/`, `sql/`, `review_report.md`, `canonical_registry.json`, and any extracted `images/`) strictly inside `<output_dir>` (`<pdf_dir>/<pdf_stem>/` by default, or user-specified override). NEVER write or copy extracted images into `frontend/static/images/<exam_id>/` or any directory outside `<output_dir>` unless explicitly requested by the user.
- **Strict Barrier**: Wait until `exam-sql-manager` sends `PHASE_6_COMPLETE` with 100% of expected SQL files before starting Phase 7.

### 3. Phases 7–8 (`exam-local-db-manager`)
- Invoke `exam-local-db-manager` with `exam_id`, ordered SQL file list, and [local-db-qa.sql](./references/local-db-qa.sql).
- **Data-Safety Gate (Phase 7a)**: If `exam-local-db-manager` reports schema mismatch or existing rows in local PostgreSQL, **pause and ask the user** whether to clear old data, upsert via `ON CONFLICT`, or abort, then relay the decision via `send_message`.
- **QA Report (Phase 8)**: Receive the local QA results and present:
  - Output SQL directory & ordered file list
  - `review_report.md` summary (total flagged source-PDF issues)
  - Local PostgreSQL QA counts & sample verification
- **Clean Shutdown & Finish**: After receiving the Phase 8 QA report, immediately terminate all pipeline subagents (`manage_subagents` with `Action: "kill_all"`) so no agents remain idle or hanging in the background. Do NOT run any commands against VPS, and do NOT stay waiting or polling — present the final summary and end the run cleanly so the user can review the SQL files and `review_report.md` on their own schedule and trigger VPS deployment later if desired.

## Reference Files
- JSON Schema Contract: [json-contract.md](./references/json-contract.md)
- SQL Style Guide: [sql-style-guide.md](./references/sql-style-guide.md)
- Local DB QA Queries: [local-db-qa.sql](./references/local-db-qa.sql)
