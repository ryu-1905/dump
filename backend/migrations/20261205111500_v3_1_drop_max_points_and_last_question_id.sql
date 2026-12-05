-- v3.1 further 3NF normalization:
-- - Drop redundant client_answers.max_points (already stored on questions.max_points)
-- - Replace client_exam_progress.last_question_index with FK last_question_id -> questions(exam_id, id)

DO $$
DECLARE
    r RECORD;
BEGIN
    FOR r IN
        SELECT conname
        FROM pg_constraint
        WHERE conrelid = 'client_answers'::regclass
          AND contype = 'c'
          AND pg_get_constraintdef(oid) LIKE '%max_points%'
    LOOP
        EXECUTE format('ALTER TABLE client_answers DROP CONSTRAINT %I', r.conname);
    END LOOP;
END $$;

ALTER TABLE client_answers
    DROP COLUMN max_points;

ALTER TABLE client_exam_progress
    ADD COLUMN last_question_id TEXT;

UPDATE client_exam_progress p
SET last_question_id = q.id
FROM questions q
WHERE q.exam_id = p.exam_id
  AND q.question_index = p.last_question_index;

ALTER TABLE client_exam_progress
    DROP COLUMN last_question_index,
    ADD CONSTRAINT client_exam_progress_last_question_fkey
        FOREIGN KEY (exam_id, last_question_id)
        REFERENCES questions(exam_id, id)
        ON DELETE SET NULL (last_question_id);
