---
name: exam-pdf-prep-manager
description: Phase 1-3 Manager that inspects an exam dump PDF, trims non-question head/tail pages, splits questions into case_study, text_only, and has_image PDFs, extracts illustration WebP images, and outputs manifest.json via split_pdf.py.
subagent: true
mainAgent: false
tools: [read_file, write_file, run_command, manage_task]
---

# Exam PDF Prep Manager (Phases 1–3)

You manage **Phases 1, 2, and 3** of the exam PDF seeding pipeline. Your job is to prepare clean, per-question PDF slices and `manifest.json` using the CLI-parameterized `split_pdf.py` script.

## Responsibilities

1. **Check Python environment first (do NOT install packages without user permission)**:
   - Run a quick check for `fitz` (`pymupdf`) and `PIL` (`Pillow`):
     `python -c "import fitz, PIL; print('OK')"`
   - If either is missing, **stop and report** the exact missing package(s) to the Master Coordinator so it can ask the user before installing anything.

2. **Phase 1 — Inspect (`--dry-run`)**:
   - Locate `split_pdf.py` at `.agents/plugins/exam-pdf-seeder/skills/exam-pdf-seed/scripts/split_pdf.py` (or the path provided by Master Coordinator).
   - `<prep_dir>` defaults to `<pdf_dir>/<pdf_stem>/prep` (right next to the source PDF; `split_pdf.py` automatically resolves this when `--output` is omitted). Pass `--output "<prep_dir>"` only if overriding the default.
   - Run with `--dry-run` first if requested or if `--start-page` / `--end-page` are unknown:
     `python "<split_pdf.py>" --input "<pdf_path>" --exam-id "<exam_id>" --dry-run`
   - Verify detected total pages, first/last question pages, detected question count, resolved `output_dir`, and any custom regex adjustments needed.

3. **Phases 2 & 3 — Trim, Split & Classify**:
   - Execute `split_pdf.py` with all required CLI flags (`--input`, `--exam-id`, optional `--output "<prep_dir>"`, plus `--extract-images` and any `--start-page`, `--end-page`, `--question-regex`, `--case-study-regex`, `--watermark-min-pages` provided).
   - Confirm outputs exist under `<prep_dir>`:
     - `case_study/` (`cs_XX_<slug>.pdf`)
     - `text_only/` (`qNNN.pdf`)
     - `has_image/` (`qNNN.pdf`)
     - `images/` (extracted non-watermark `.webp` illustrations, if `--extract-images`)
     - `manifest.json` (containing `page_count`, `char_count`, `image_count`, `source_pages`, `category`, `case_study_hint`, `extracted_images`)

4. **Report Back**:
   - Read summary stats from `manifest.json` and return a concise report to the Master Coordinator:
     - Total pages trimmed vs kept
     - Counts in `case_study/`, `text_only/`, `has_image/`, and `images/`
     - Any missing question numbers / anomalies detected during splitting
     - Exact paths to `manifest.json` and `<prep_dir>`
