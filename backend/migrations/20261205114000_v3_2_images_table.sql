-- v3.2 normalized images table + 3NF join tables:
-- - Store image metadata and disk path in `images`
-- - Link questions and case studies via `question_images` and `case_study_images`
-- - Drop `questions.images` and `case_studies.images` JSONB columns

CREATE TABLE images (
    id TEXT PRIMARY KEY,
    file_path TEXT NOT NULL UNIQUE,
    mime_type TEXT NOT NULL DEFAULT 'image/webp',
    alt TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE question_images (
    question_id TEXT NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    image_id TEXT NOT NULL REFERENCES images(id) ON DELETE CASCADE,
    sort_order INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (question_id, image_id)
);

CREATE INDEX idx_question_images_lookup
    ON question_images (question_id, sort_order);

CREATE TABLE case_study_images (
    exam_id TEXT NOT NULL,
    case_study_id TEXT NOT NULL,
    image_id TEXT NOT NULL REFERENCES images(id) ON DELETE CASCADE,
    sort_order INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (exam_id, case_study_id, image_id),
    FOREIGN KEY (exam_id, case_study_id) REFERENCES case_studies(exam_id, id) ON DELETE CASCADE
);

CREATE INDEX idx_case_study_images_lookup
    ON case_study_images (exam_id, case_study_id, sort_order);

INSERT INTO images (id, file_path, mime_type, alt)
SELECT DISTINCT ON (canonical_id)
    canonical_id,
    file_path,
    CASE lower(substring(file_path FROM '\.([^.]+)$'))
        WHEN 'webp' THEN 'image/webp'
        WHEN 'png' THEN 'image/png'
        WHEN 'jpg' THEN 'image/jpeg'
        WHEN 'jpeg' THEN 'image/jpeg'
        WHEN 'gif' THEN 'image/gif'
        WHEN 'svg' THEN 'image/svg+xml'
        ELSE 'application/octet-stream'
    END,
    NULLIF(btrim(alt_text), '')
FROM (
    SELECT
        replace(regexp_replace(regexp_replace(ltrim(img->>'url', '/'), '^images/', ''), '\.[^.]+$', ''), '/', '-') AS canonical_id,
        ltrim(img->>'url', '/') AS file_path,
        img->>'alt' AS alt_text
    FROM questions, jsonb_array_elements(images) AS img
    WHERE img->>'url' IS NOT NULL AND btrim(img->>'url') <> ''
    UNION ALL
    SELECT
        replace(regexp_replace(regexp_replace(ltrim(img->>'url', '/'), '^images/', ''), '\.[^.]+$', ''), '/', '-') AS canonical_id,
        ltrim(img->>'url', '/') AS file_path,
        img->>'alt' AS alt_text
    FROM case_studies, jsonb_array_elements(images) AS img
    WHERE img->>'url' IS NOT NULL AND btrim(img->>'url') <> ''
) src
ORDER BY canonical_id, alt_text NULLS LAST
ON CONFLICT (id) DO NOTHING;

INSERT INTO question_images (question_id, image_id, sort_order)
SELECT
    q.id,
    replace(regexp_replace(regexp_replace(ltrim(img->>'url', '/'), '^images/', ''), '\.[^.]+$', ''), '/', '-'),
    ord::integer
FROM questions q,
     jsonb_array_elements(q.images) WITH ORDINALITY AS t(img, ord)
WHERE img->>'url' IS NOT NULL AND btrim(img->>'url') <> ''
ON CONFLICT (question_id, image_id) DO NOTHING;

INSERT INTO case_study_images (exam_id, case_study_id, image_id, sort_order)
SELECT
    cs.exam_id,
    cs.id,
    replace(regexp_replace(regexp_replace(ltrim(img->>'url', '/'), '^images/', ''), '\.[^.]+$', ''), '/', '-'),
    ord::integer
FROM case_studies cs,
     jsonb_array_elements(cs.images) WITH ORDINALITY AS t(img, ord)
WHERE img->>'url' IS NOT NULL AND btrim(img->>'url') <> ''
ON CONFLICT (exam_id, case_study_id, image_id) DO NOTHING;

ALTER TABLE questions
    DROP COLUMN images;

ALTER TABLE case_studies
    DROP COLUMN images;
