-- v3.7: Add localized scenario JSONB to question_series and question_series_images join table.

ALTER TABLE question_series
    ADD COLUMN IF NOT EXISTS scenario JSONB;

ALTER TABLE question_series
    DROP CONSTRAINT IF EXISTS chk_question_series_scenario_en,
    ADD CONSTRAINT chk_question_series_scenario_en
        CHECK (scenario IS NULL OR (jsonb_typeof(scenario) = 'object' AND scenario ? 'en'));

CREATE TABLE IF NOT EXISTS question_series_images (
    exam_id    TEXT    NOT NULL,
    series_id  TEXT    NOT NULL,
    image_id   TEXT    NOT NULL REFERENCES images(id) ON DELETE RESTRICT,
    sort_order INTEGER NOT NULL DEFAULT 1 CHECK (sort_order >= 1),
    PRIMARY KEY (exam_id, series_id, image_id),
    FOREIGN KEY (exam_id, series_id) REFERENCES question_series(exam_id, id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_question_series_images_image_id
    ON question_series_images (image_id);
