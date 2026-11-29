-- Phase 8 Local PostgreSQL QA Verification Script
-- Usage:
--   psql.exe -h $env:PGHOST -p $env:PGPORT -U $env:PGUSER -d $env:PGDATABASE -v ON_ERROR_STOP=1 -v exam_id='mb-330' -f local-db-qa.sql

\echo '=== 1. Row Counts for Exam ==='
SELECT
    (SELECT COUNT(*) FROM exams WHERE id = :'exam_id') AS exams_count,
    (SELECT COUNT(*) FROM topics WHERE exam_id = :'exam_id') AS topics_count,
    (SELECT COUNT(*) FROM case_studies WHERE exam_id = :'exam_id') AS case_studies_count,
    (SELECT COUNT(*) FROM questions WHERE exam_id = :'exam_id') AS questions_count;

\echo '=== 2. Breakdown by question_type ==='
SELECT question_type, COUNT(*) AS total, MIN(question_index) AS min_idx, MAX(question_index) AS max_idx
FROM questions
WHERE exam_id = :'exam_id'
GROUP BY question_type
ORDER BY question_type;

\echo '=== 3. Breakdown by topic_id ==='
SELECT COALESCE(topic_id, '(null)') AS topic_id, COUNT(*) AS total
FROM questions
WHERE exam_id = :'exam_id'
GROUP BY topic_id
ORDER BY topic_id;

\echo '=== 4. Missing question_index Gaps ==='
WITH bounds AS (
    SELECT COALESCE(MAX(question_index), 0) AS max_idx
    FROM questions
    WHERE exam_id = :'exam_id'
)
SELECT s.missing_index
FROM bounds, generate_series(1, bounds.max_idx) AS s(missing_index)
WHERE NOT EXISTS (
    SELECT 1
    FROM questions q
    WHERE q.exam_id = :'exam_id' AND q.question_index = s.missing_index
)
ORDER BY s.missing_index;

\echo '=== 5. Case Study Join Counts ==='
SELECT cs.id AS case_study_id, cs.title, COUNT(q.id) AS linked_questions
FROM case_studies cs
LEFT JOIN questions q ON q.exam_id = cs.exam_id AND q.case_study_id = cs.id
WHERE cs.exam_id = :'exam_id'
GROUP BY cs.id, cs.title
ORDER BY cs.id;

\echo '=== 6. Representative Sample Per question_type ==='
SELECT DISTINCT ON (question_type)
    question_type,
    id,
    question_index,
    topic_id,
    case_study_id,
    LEFT(prompt, 100) AS prompt_preview,
    answer_key,
    max_points,
    jsonb_array_length(images) AS image_count
FROM questions
WHERE exam_id = :'exam_id'
ORDER BY question_type, question_index;

\echo '=== 7. Missing Vietnamese Translation Audit (Top-Level + Nested JSONB) ==='
SELECT
    (SELECT COUNT(*) FROM exams WHERE id = :'exam_id' AND NULLIF(BTRIM(description_vi), '') IS NULL) AS missing_exam_desc_vi,
    (SELECT COUNT(*) FROM topics WHERE exam_id = :'exam_id' AND NULLIF(BTRIM(name_vi), '') IS NULL) AS missing_topic_name_vi,
    (SELECT COUNT(*) FROM case_studies WHERE exam_id = :'exam_id' AND NULLIF(BTRIM(title_vi), '') IS NULL) AS missing_cs_title_vi,
    (
        SELECT COUNT(*) FROM case_studies cs, jsonb_array_elements(cs.sections) AS sec
        WHERE cs.exam_id = :'exam_id'
          AND (NULLIF(BTRIM(sec->>'titleVi'), '') IS NULL OR NULLIF(BTRIM(sec->>'contentVi'), '') IS NULL)
    ) AS missing_cs_section_vi,
    (SELECT COUNT(*) FROM questions WHERE exam_id = :'exam_id' AND NULLIF(BTRIM(prompt_vi), '') IS NULL) AS missing_prompt_vi,
    (SELECT COUNT(*) FROM questions WHERE exam_id = :'exam_id' AND NULLIF(BTRIM(explanation_vi), '') IS NULL) AS missing_explanation_vi,
    (SELECT COUNT(*) FROM questions WHERE exam_id = :'exam_id' AND COALESCE(array_length(keywords_vi, 1), 0) = 0) AS missing_keywords_vi,
    (
        SELECT COUNT(*) FROM questions q, jsonb_array_elements(COALESCE(q.spec->'options', '[]'::jsonb)) AS opt
        WHERE q.exam_id = :'exam_id' AND q.question_type IN ('single_choice', 'multiple_choice')
          AND NULLIF(BTRIM(opt->>'textVi'), '') IS NULL
    ) AS missing_choice_text_vi,
    (
        SELECT COUNT(*) FROM questions q, jsonb_array_elements(COALESCE(q.spec->'slots', '[]'::jsonb)) AS sl
        WHERE q.exam_id = :'exam_id' AND q.question_type = 'hotspot'
          AND NULLIF(BTRIM(sl->>'labelVi'), '') IS NULL
    ) AS missing_hotspot_label_vi,
    (
        SELECT COUNT(*) FROM questions q,
             jsonb_array_elements(COALESCE(q.spec->'slots', '[]'::jsonb)) AS sl,
             jsonb_array_elements(COALESCE(sl->'choices', '[]'::jsonb)) AS ch
        WHERE q.exam_id = :'exam_id' AND q.question_type = 'hotspot'
          AND NULLIF(BTRIM(ch->>'textVi'), '') IS NULL
    ) AS missing_hotspot_choice_vi,
    (
        SELECT COUNT(*) FROM questions q, jsonb_array_elements(COALESCE(q.spec->'pool', '[]'::jsonb)) AS pl
        WHERE q.exam_id = :'exam_id' AND q.question_type = 'drag_drop'
          AND NULLIF(BTRIM(pl->>'textVi'), '') IS NULL
    ) AS missing_drag_pool_vi,
    (
        SELECT COUNT(*) FROM questions q, jsonb_array_elements(COALESCE(q.spec->'targets', '[]'::jsonb)) AS tg
        WHERE q.exam_id = :'exam_id' AND q.question_type = 'drag_drop'
          AND NULLIF(BTRIM(tg->>'labelVi'), '') IS NULL
    ) AS missing_drag_target_vi;

\echo '=== 8. Duplicate Topic Name / Case Study Title & Empty Group Audit ==='
SELECT 'duplicate_topic_name' AS issue_type, name AS value, COUNT(*) AS occurrences
FROM topics
WHERE exam_id = :'exam_id'
GROUP BY name
HAVING COUNT(*) > 1
UNION ALL
SELECT 'empty_topic' AS issue_type, t.id AS value, 0 AS occurrences
FROM topics t
LEFT JOIN questions q ON q.exam_id = t.exam_id AND q.topic_id = t.id
WHERE t.exam_id = :'exam_id'
GROUP BY t.id
HAVING COUNT(q.id) = 0
UNION ALL
SELECT 'duplicate_case_study_title' AS issue_type, title AS value, COUNT(*) AS occurrences
FROM case_studies
WHERE exam_id = :'exam_id'
GROUP BY title
HAVING COUNT(*) > 1
UNION ALL
SELECT 'empty_case_study' AS issue_type, cs.id AS value, 0 AS occurrences
FROM case_studies cs
LEFT JOIN questions q ON q.exam_id = cs.exam_id AND q.case_study_id = cs.id
WHERE cs.exam_id = :'exam_id'
GROUP BY cs.id
HAVING COUNT(q.id) = 0;
