-- v3.4: Remove redundant indexes, add missing FK/query indexes, and harden referential/path constraints.

-- 1. Drop redundant indexes already covered by PRIMARY KEY or UNIQUE constraints.
DROP INDEX IF EXISTS idx_client_answers_client;
DROP INDEX IF EXISTS idx_client_flags_client;
DROP INDEX IF EXISTS idx_mock_exam_questions_lookup;

-- 2. Add missing indexes for hot lookups and FK cascades.
CREATE INDEX IF NOT EXISTS idx_mock_exam_questions_exam_question
    ON mock_exam_questions (exam_id, question_id);

CREATE INDEX IF NOT EXISTS idx_client_answers_question
    ON client_answers (question_id);

CREATE INDEX IF NOT EXISTS idx_client_flags_question
    ON client_question_flags (question_id);

CREATE INDEX IF NOT EXISTS idx_client_exam_progress_last_question
    ON client_exam_progress (exam_id, last_question_id)
    WHERE last_question_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_mock_exams_exam_order
    ON mock_exams (exam_id, sort_order, id);

-- 3. Fix questions(exam_id, case_study_id) FK: exam_id is NOT NULL, so ON DELETE SET NULL must target case_study_id only.
ALTER TABLE questions
    DROP CONSTRAINT IF EXISTS questions_exam_id_case_study_id_fkey,
    ADD CONSTRAINT questions_exam_id_case_study_id_fkey
        FOREIGN KEY (exam_id, case_study_id)
        REFERENCES case_studies (exam_id, id)
        ON DELETE SET NULL (case_study_id);

-- 4. Prevent cross-question parent links and self-parenting in question_notes.
ALTER TABLE question_notes
    ADD CONSTRAINT question_notes_question_id_id_key UNIQUE (question_id, id);

ALTER TABLE question_notes
    DROP CONSTRAINT IF EXISTS question_notes_parent_id_fkey,
    ADD CONSTRAINT question_notes_question_parent_fkey
        FOREIGN KEY (question_id, parent_id)
        REFERENCES question_notes (question_id, id)
        ON DELETE CASCADE,
    ADD CONSTRAINT chk_question_notes_not_self_parent
        CHECK (parent_id IS DISTINCT FROM id);

-- 5. Enforce safe relative file_path on images.
ALTER TABLE images
    ADD CONSTRAINT chk_images_file_path_safe
        CHECK (
            length(btrim(file_path)) > 0
            AND file_path NOT LIKE '/%'
            AND file_path NOT LIKE '%..%'
            AND file_path NOT LIKE '%\%'
        );
