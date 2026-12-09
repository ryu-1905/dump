-- v3.6: Add normalized question_series table and questions.series_id FK for Yes/No repeated-scenario series.

CREATE TABLE IF NOT EXISTS question_series (
    exam_id    TEXT    NOT NULL REFERENCES exams(id) ON DELETE CASCADE,
    id         TEXT    NOT NULL,
    title      JSONB   NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 1 CHECK (sort_order >= 1),
    PRIMARY KEY (exam_id, id),
    CONSTRAINT chk_question_series_title_en
        CHECK (jsonb_typeof(title) = 'object' AND title ? 'en')
);

CREATE INDEX IF NOT EXISTS idx_question_series_exam_order
    ON question_series (exam_id, sort_order, id);

ALTER TABLE questions
    ADD COLUMN IF NOT EXISTS series_id TEXT;

ALTER TABLE questions
    DROP CONSTRAINT IF EXISTS questions_exam_id_series_id_fkey,
    ADD CONSTRAINT questions_exam_id_series_id_fkey
        FOREIGN KEY (exam_id, series_id)
        REFERENCES question_series (exam_id, id)
        ON DELETE SET NULL (series_id);

ALTER TABLE questions
    DROP CONSTRAINT IF EXISTS chk_questions_case_study_or_series,
    ADD CONSTRAINT chk_questions_case_study_or_series
        CHECK (case_study_id IS NULL OR series_id IS NULL);

CREATE INDEX IF NOT EXISTS idx_questions_series
    ON questions (exam_id, series_id)
    WHERE series_id IS NOT NULL;
