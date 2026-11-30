-- Add fixed mock_exams and mock_exam_questions tables for balanced non-overlapping mock exams

CREATE TABLE IF NOT EXISTS mock_exams (
    exam_id TEXT NOT NULL REFERENCES exams(id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    title TEXT NOT NULL,
    title_vi TEXT,
    duration_minutes SMALLINT NOT NULL DEFAULT 100 CHECK (duration_minutes > 0),
    passing_score SMALLINT NOT NULL DEFAULT 700 CHECK (passing_score BETWEEN 1 AND 1000),
    sort_order INTEGER NOT NULL DEFAULT 1 CHECK (sort_order >= 1),
    PRIMARY KEY (exam_id, id)
);

CREATE TABLE IF NOT EXISTS mock_exam_questions (
    exam_id TEXT NOT NULL,
    mock_exam_id TEXT NOT NULL,
    question_id TEXT NOT NULL,
    sort_order INTEGER NOT NULL CHECK (sort_order >= 1),
    PRIMARY KEY (exam_id, mock_exam_id, question_id),
    UNIQUE (exam_id, mock_exam_id, sort_order),
    FOREIGN KEY (exam_id, mock_exam_id) REFERENCES mock_exams(exam_id, id) ON DELETE CASCADE,
    FOREIGN KEY (exam_id, question_id) REFERENCES questions(exam_id, id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_mock_exam_questions_lookup
    ON mock_exam_questions (exam_id, mock_exam_id, sort_order);
