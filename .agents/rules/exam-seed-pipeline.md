---
trigger: model_decision
description: Apply when extracting exam dump PDFs into JSON or PostgreSQL v2 seed SQL files, reviewing extracted questions, or seeding and verifying exam question banks on local PostgreSQL.
---

# Exam PDF Seed Pipeline Rules

- **Never deploy to VPS automatically:** After generating SQL seed files and verifying them on local PostgreSQL, always stop and wait for explicit user approval before running any migration or seed on VPS.
- **Protect local PostgreSQL data:** In Phase 7, before running any SQL seed, inspect the schema against `backend/migrations/20261128073500_v2_microsoft_exam_schema.sql` and count existing rows in `exams`, `topics`, `case_studies`, and `questions`. If the schema differs or any table already has data, stop and ask the user before deleting or overwriting. Read connection settings from `.env` and use `C:\Program Files\PostgreSQL\19\bin\psql.exe`.
- **100% AI for Phases 4, 5, and 6:** Never use regex/parser scripts for question extraction (Phase 4), validation scripts instead of AI review (Phase 5), or Python compilers instead of AI SQL generation (Phase 6). Scripts are strictly limited to Phase 1–3 PDF splitting and Phase 7–8 `psql` execution, and all Python scripts must be CLI-parameterized (`argparse`).
- **Mandatory bilingual output (Phase 4):** Extract original English verbatim AND generate complete Vietnamese translations for every `_vi` / `Vi` field in `docs/database-schema.md` (`description_vi`, `name_vi`, `title_vi`, `sections[].titleVi/contentVi`, `prompt_vi`, `explanation_vi`, `keywords_vi`, and nested `spec` `textVi`/`labelVi`), preserving all `[[img:<id>]]` placeholders.
- **Streaming & autonomous Managers:** Run Phase 4 → 5 → 6 in streaming fashion per batch (complete `case_study` first to lock `case_study_id` values). Each Phase 4/5/6 Manager autonomously decides dynamic batch sizes and parallel worker concurrency. Enforce a strict 100% Phase 6 barrier before Phase 7.
- **Never mask source PDF defects (Saved Default Policy):** When the source PDF's printed `Answer:` contradicts its `Explanation:` / official Microsoft docs, keep the PDF's printed answer in `answer_key` (applying minimal adjustment only if required to satisfy PostgreSQL `CHECK` constraints), **explicitly annotate the contradiction in BOTH `explanation` (EN) and `explanation_vi` (VI)**, and log every contradiction, missing answer, or mismatched image in `review_report.md` with question number and `qNNN.pdf` path.
