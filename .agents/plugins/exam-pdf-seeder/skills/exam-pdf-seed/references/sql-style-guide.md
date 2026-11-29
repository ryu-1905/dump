# PostgreSQL v2 SQL Style Guide (Phase 6)

Reference template: `backend/seeds/002_mb330_v2_sample.sql`
Target schema: `backend/migrations/20261128073500_v2_microsoft_exam_schema.sql`

## 1. Foreign-Key File Ordering

Name files with zero-padded numeric prefixes so Phase 7 executes them safely in order:
1. `01_exam_and_topics.sql` (`exams` + `topics`)
2. `02_case_studies.sql` (`case_studies`)
3. `03_questions_<range>.sql`, `04_questions_<range>.sql`, ... (`questions`)

## 2. Idempotent Upsert Pattern

- `exams`: `ON CONFLICT (id) DO UPDATE SET code = EXCLUDED.code, title = EXCLUDED.title, vendor = EXCLUDED.vendor, description = EXCLUDED.description, description_vi = EXCLUDED.description_vi, updated_at = EXCLUDED.updated_at;`
- `topics`: `ON CONFLICT (exam_id, id) DO UPDATE SET name = EXCLUDED.name, name_vi = EXCLUDED.name_vi, sort_order = EXCLUDED.sort_order;`
- `case_studies`: `ON CONFLICT (exam_id, id) DO UPDATE SET title = EXCLUDED.title, title_vi = EXCLUDED.title_vi, sections = EXCLUDED.sections, images = EXCLUDED.images;`
- `questions`: `ON CONFLICT (id) DO UPDATE SET exam_id = EXCLUDED.exam_id, topic_id = EXCLUDED.topic_id, case_study_id = EXCLUDED.case_study_id, question_index = EXCLUDED.question_index, question_type = EXCLUDED.question_type, prompt = EXCLUDED.prompt, prompt_vi = EXCLUDED.prompt_vi, spec = EXCLUDED.spec, answer_key = EXCLUDED.answer_key, max_points = EXCLUDED.max_points, explanation = EXCLUDED.explanation, explanation_vi = EXCLUDED.explanation_vi, keywords = EXCLUDED.keywords, keywords_vi = EXCLUDED.keywords_vi, images = EXCLUDED.images;`

## 3. Safe String & JSONB Quoting

Use tagged dollar-quoting so apostrophes (`'`), backslashes (`\`), and multiline prose never cause syntax errors:
- Text columns (`prompt`, `prompt_vi`, `explanation`, `explanation_vi`, `description`, `description_vi`, `name_vi`, `title_vi`): `$txt$...$txt$` (or unique tag `$txt_q42$...$txt_q42$`)
- JSONB columns (`spec`, `answer_key`, `sections`, `images`): `$json$...$json$::jsonb` (preserving all nested `titleVi`, `contentVi`, `textVi`, `labelVi` keys)
- Array columns (`keywords`, `keywords_vi`): `ARRAY['...']` (using `$txt$...$txt$` for elements containing apostrophes)
- NULL values: bare `NULL` (only for `case_study_id` when standalone, or `answer_key` on `simulation`; all `_vi` fields are mandatory per `docs/database-schema.md`)

## 4. Required PostgreSQL `CHECK` Constraints

- `single_choice`: `jsonb_typeof(answer_key) = 'array' AND jsonb_array_length(answer_key) = 1 AND max_points = 1`
- `multiple_choice`: `jsonb_typeof(answer_key) = 'array' AND jsonb_array_length(answer_key) >= 2 AND max_points >= 1`
- `hotspot`: `jsonb_typeof(answer_key) = 'object' AND max_points >= 1`
- `drag_drop`: `jsonb_typeof(answer_key) = 'object' AND max_points >= 1`
- `simulation`: `answer_key IS NULL AND max_points = 0`
