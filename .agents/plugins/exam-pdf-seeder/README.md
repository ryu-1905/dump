# Exam PDF Seeder Pipeline (`exam-pdf-seeder`)

Reusable 3-tier multi-agent pipeline for converting exam dump PDFs into reviewed PostgreSQL v2 seed SQL files and verifying them on local PostgreSQL before VPS deployment.

## Architecture

- **Master Coordinator**: Main agent following `skills/exam-pdf-seed/SKILL.md`.
- **5 Phase Managers** (`agents/`):
  1. `exam-pdf-prep-manager` (Phases 1–3): Inspects PDF, trims non-question head/tail pages, splits into `case_study/`, `text_only/`, and `has_image/` PDFs + `manifest.json` via CLI-parameterized `split_pdf.py`.
  2. `exam-extraction-manager` (Phase 4): Autonomously decides dynamic batch sizes and parallel `exam-extraction-worker` concurrency; completes `case_study/` first, then streams batches to Phase 5.
  3. `exam-review-manager` (Phase 5): Autonomously decides parallel `exam-review-worker` concurrency; independently reviews every batch against source PDFs, streams approved batches to Phase 6, and aggregates `review_report.md`.
  4. `exam-sql-manager` (Phase 6): Autonomously decides parallel `exam-sql-worker` concurrency; assigns FK-ordered `.sql` filenames and signals `PHASE_6_COMPLETE` only when 100% of batches succeed.
  5. `exam-local-db-manager` (Phases 7–8): Checks local PostgreSQL schema & existing rows (pauses to ask user if data exists or schema mismatches), runs all SQL in one transaction (`ON_ERROR_STOP=1`), and executes `local-db-qa.sql`.
- **3 Workers** (`agents/`): `exam-extraction-worker`, `exam-review-worker`, `exam-sql-worker` (100% AI, zero scripts).

## Output Directory Layout

By default, all pipeline outputs are placed right next to the source PDF inside a folder matching its basename (`<pdf_dir>/<pdf_stem>/`):

```text
<pdf_dir>/<pdf_stem>/
├── prep/                   # Phase 1–3: case_study/, text_only/, has_image/, images/, manifest.json
├── json/                   # Phase 4–5: Canonical JSON batches
├── sql/                    # Phase 6: FK-ordered PostgreSQL v2 seed SQL files
├── review_report.md        # Phase 5: Aggregated review & source-PDF defect report
└── canonical_registry.json # Locked canonical topics & case_studies across chunks
```

## CLI Usage (`split_pdf.py`)

```powershell
python .agents/plugins/exam-pdf-seeder/skills/exam-pdf-seed/scripts/split_pdf.py `
  --input "<path/to/exam.pdf>" `
  --exam-id "<exam-code>" `
  --extract-images `
  --max-questions 20
```

`--output` is optional and defaults to `<pdf_dir>/<pdf_stem>/prep` alongside `--input`. Use `--dry-run` for Phase 1 inspection without writing split PDFs, or `--question-range 1-20` to export a specific inclusive range.

## Companion Rule

Pipeline guardrails live in `.agents/rules/exam-seed-pipeline.md` (`trigger: model_decision`).
