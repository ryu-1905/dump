-- v3 normalized + localized JSONB schema:
-- - Consolidate all (col, col_vi) pairs into a single JSONB column { "en": ..., "vi"?: ... }
-- - Consolidate case_studies.sections and questions.spec inner localized fields to { "en": ..., "vi"?: ... }
-- - Unify questions.answer_key & client_answers.submitted_answer to JSON arrays (e.g. ["b"] or [{"s1": "c1"}, {"s2": "c2"}])
-- - Normalize 3NF: remove redundant exam_id and question_index from client_answers, client_question_flags, and question_notes

-- 1. exams.description
ALTER TABLE exams
    ALTER COLUMN description TYPE JSONB USING jsonb_strip_nulls(
        jsonb_build_object('en', description, 'vi', NULLIF(btrim(description_vi), ''))
    ),
    DROP COLUMN description_vi,
    ADD CONSTRAINT chk_exams_description_localized CHECK (
        jsonb_typeof(description) = 'object' AND description ? 'en'
    );

-- 2. topics.name
ALTER TABLE topics
    ALTER COLUMN name TYPE JSONB USING jsonb_strip_nulls(
        jsonb_build_object('en', name, 'vi', NULLIF(btrim(name_vi), ''))
    ),
    DROP COLUMN name_vi,
    ADD CONSTRAINT chk_topics_name_localized CHECK (
        jsonb_typeof(name) = 'object' AND name ? 'en'
    );

-- 3. case_studies.title & sections
ALTER TABLE case_studies
    ALTER COLUMN title TYPE JSONB USING jsonb_strip_nulls(
        jsonb_build_object('en', title, 'vi', NULLIF(btrim(title_vi), ''))
    ),
    DROP COLUMN title_vi,
    ADD CONSTRAINT chk_case_studies_title_localized CHECK (
        jsonb_typeof(title) = 'object' AND title ? 'en'
    );

UPDATE case_studies
SET sections = COALESCE((
    SELECT jsonb_agg(
        jsonb_build_object(
            'id', s->'id',
            'title', CASE
                WHEN jsonb_typeof(s->'title') = 'object' THEN s->'title'
                ELSE jsonb_strip_nulls(jsonb_build_object(
                    'en', s->'title',
                    'vi', CASE WHEN NULLIF(btrim(COALESCE(s->>'titleVi', '')), '') IS NOT NULL THEN to_jsonb(s->>'titleVi') ELSE NULL END
                ))
            END,
            'content', CASE
                WHEN jsonb_typeof(s->'content') = 'object' THEN s->'content'
                ELSE jsonb_strip_nulls(jsonb_build_object(
                    'en', s->'content',
                    'vi', CASE WHEN NULLIF(btrim(COALESCE(s->>'contentVi', '')), '') IS NOT NULL THEN to_jsonb(s->>'contentVi') ELSE NULL END
                ))
            END
        )
        ORDER BY ord
    )
    FROM jsonb_array_elements(sections) WITH ORDINALITY AS t(s, ord)
), '[]'::jsonb);

-- 4. mock_exams.title
ALTER TABLE mock_exams
    ALTER COLUMN title TYPE JSONB USING jsonb_strip_nulls(
        jsonb_build_object('en', title, 'vi', NULLIF(btrim(title_vi), ''))
    ),
    DROP COLUMN title_vi,
    ADD CONSTRAINT chk_mock_exams_title_localized CHECK (
        jsonb_typeof(title) = 'object' AND title ? 'en'
    );

-- 5. questions localized columns (prompt, explanation, keywords) & spec
ALTER TABLE questions
    ALTER COLUMN prompt TYPE JSONB USING jsonb_strip_nulls(
        jsonb_build_object('en', prompt, 'vi', NULLIF(btrim(prompt_vi), ''))
    ),
    ALTER COLUMN explanation TYPE JSONB USING jsonb_strip_nulls(
        jsonb_build_object('en', explanation, 'vi', NULLIF(btrim(explanation_vi), ''))
    ),
    ALTER COLUMN keywords DROP DEFAULT,
    ALTER COLUMN keywords TYPE JSONB USING CASE
        WHEN cardinality(keywords_vi) > 0 THEN jsonb_build_object('en', to_jsonb(keywords), 'vi', to_jsonb(keywords_vi))
        ELSE jsonb_build_object('en', to_jsonb(keywords))
    END,
    ALTER COLUMN keywords SET DEFAULT '{"en": []}'::jsonb,
    DROP COLUMN prompt_vi,
    DROP COLUMN explanation_vi,
    DROP COLUMN keywords_vi,
    ADD CONSTRAINT chk_questions_prompt_localized CHECK (
        jsonb_typeof(prompt) = 'object' AND prompt ? 'en'
    ),
    ADD CONSTRAINT chk_questions_explanation_localized CHECK (
        jsonb_typeof(explanation) = 'object' AND explanation ? 'en'
    ),
    ADD CONSTRAINT chk_questions_keywords_localized CHECK (
        jsonb_typeof(keywords) = 'object' AND jsonb_typeof(keywords->'en') = 'array'
    );

UPDATE questions
SET spec = jsonb_set(
    spec,
    '{options}',
    COALESCE((
        SELECT jsonb_agg(
            jsonb_build_object(
                'id', opt->'id',
                'label', opt->'label',
                'text', CASE
                    WHEN jsonb_typeof(opt->'text') = 'object' THEN opt->'text'
                    ELSE jsonb_strip_nulls(jsonb_build_object(
                        'en', opt->'text',
                        'vi', CASE WHEN NULLIF(btrim(COALESCE(opt->>'textVi', '')), '') IS NOT NULL THEN to_jsonb(opt->>'textVi') ELSE NULL END
                    ))
                END
            )
            ORDER BY ord
        )
        FROM jsonb_array_elements(spec->'options') WITH ORDINALITY AS t(opt, ord)
    ), '[]'::jsonb)
)
WHERE question_type IN ('single_choice', 'multiple_choice')
  AND jsonb_typeof(spec->'options') = 'array';

UPDATE questions
SET spec = jsonb_set(
    spec,
    '{slots}',
    COALESCE((
        SELECT jsonb_agg(
            jsonb_build_object(
                'id', slot->'id',
                'label', CASE
                    WHEN jsonb_typeof(slot->'label') = 'object' THEN slot->'label'
                    ELSE jsonb_strip_nulls(jsonb_build_object(
                        'en', slot->'label',
                        'vi', CASE WHEN NULLIF(btrim(COALESCE(slot->>'labelVi', '')), '') IS NOT NULL THEN to_jsonb(slot->>'labelVi') ELSE NULL END
                    ))
                END,
                'choices', COALESCE((
                    SELECT jsonb_agg(
                        jsonb_build_object(
                            'id', ch->'id',
                            'text', CASE
                                WHEN jsonb_typeof(ch->'text') = 'object' THEN ch->'text'
                                ELSE jsonb_strip_nulls(jsonb_build_object(
                                    'en', ch->'text',
                                    'vi', CASE WHEN NULLIF(btrim(COALESCE(ch->>'textVi', '')), '') IS NOT NULL THEN to_jsonb(ch->>'textVi') ELSE NULL END
                                ))
                            END
                        )
                        ORDER BY c_ord
                    )
                    FROM jsonb_array_elements(slot->'choices') WITH ORDINALITY AS ct(ch, c_ord)
                ), '[]'::jsonb)
            )
            ORDER BY s_ord
        )
        FROM jsonb_array_elements(spec->'slots') WITH ORDINALITY AS st(slot, s_ord)
    ), '[]'::jsonb)
)
WHERE question_type = 'hotspot'
  AND jsonb_typeof(spec->'slots') = 'array';

UPDATE questions
SET spec = jsonb_set(
    jsonb_set(
        spec,
        '{pool}',
        COALESCE((
            SELECT jsonb_agg(
                jsonb_build_object(
                    'id', p->'id',
                    'text', CASE
                        WHEN jsonb_typeof(p->'text') = 'object' THEN p->'text'
                        ELSE jsonb_strip_nulls(jsonb_build_object(
                            'en', p->'text',
                            'vi', CASE WHEN NULLIF(btrim(COALESCE(p->>'textVi', '')), '') IS NOT NULL THEN to_jsonb(p->>'textVi') ELSE NULL END
                        ))
                    END
                )
                ORDER BY p_ord
            )
            FROM jsonb_array_elements(spec->'pool') WITH ORDINALITY AS pt(p, p_ord)
        ), '[]'::jsonb)
    ),
    '{targets}',
    COALESCE((
        SELECT jsonb_agg(
            jsonb_build_object(
                'id', tgt->'id',
                'label', CASE
                    WHEN jsonb_typeof(tgt->'label') = 'object' THEN tgt->'label'
                    ELSE jsonb_strip_nulls(jsonb_build_object(
                        'en', tgt->'label',
                        'vi', CASE WHEN NULLIF(btrim(COALESCE(tgt->>'labelVi', '')), '') IS NOT NULL THEN to_jsonb(tgt->>'labelVi') ELSE NULL END
                    ))
                END
            )
            ORDER BY t_ord
        )
        FROM jsonb_array_elements(spec->'targets') WITH ORDINALITY AS tt(tgt, t_ord)
    ), '[]'::jsonb)
)
WHERE question_type = 'drag_drop'
  AND jsonb_typeof(spec->'pool') = 'array'
  AND jsonb_typeof(spec->'targets') = 'array';

-- 6. Unify answer_key and submitted_answer to JSON arrays
DO $$
DECLARE
    r RECORD;
BEGIN
    FOR r IN
        SELECT conname
        FROM pg_constraint
        WHERE conrelid = 'questions'::regclass
          AND contype = 'c'
          AND pg_get_constraintdef(oid) LIKE '%answer_key%'
    LOOP
        EXECUTE format('ALTER TABLE questions DROP CONSTRAINT %I', r.conname);
    END LOOP;
END $$;

UPDATE questions
SET answer_key = (
    SELECT COALESCE(jsonb_agg(jsonb_build_object(e.key, e.value) ORDER BY e.key), '[]'::jsonb)
    FROM jsonb_each(answer_key) AS e(key, value)
)
WHERE answer_key IS NOT NULL
  AND jsonb_typeof(answer_key) = 'object';

UPDATE client_answers
SET submitted_answer = (
    SELECT COALESCE(jsonb_agg(jsonb_build_object(e.key, e.value) ORDER BY e.key), '[]'::jsonb)
    FROM jsonb_each(submitted_answer) AS e(key, value)
)
WHERE jsonb_typeof(submitted_answer) = 'object';

ALTER TABLE questions
    ADD CONSTRAINT chk_questions_answer_key_v3 CHECK (
        (question_type = 'simulation' AND answer_key IS NULL AND max_points = 0)
        OR (question_type = 'single_choice' AND jsonb_typeof(answer_key) = 'array' AND jsonb_array_length(answer_key) = 1 AND max_points = 1)
        OR (question_type = 'multiple_choice' AND jsonb_typeof(answer_key) = 'array' AND jsonb_array_length(answer_key) >= 2 AND max_points >= 1)
        OR (question_type IN ('hotspot', 'drag_drop') AND jsonb_typeof(answer_key) = 'array' AND max_points >= 1)
    );

ALTER TABLE client_answers
    ADD CONSTRAINT chk_client_answers_submitted_array CHECK (
        jsonb_typeof(submitted_answer) = 'array'
    );

-- 7. Normalize 3NF: remove redundant exam_id and question_index from child tables
DO $$
DECLARE
    r RECORD;
BEGIN
    FOR r IN
        SELECT conrelid::regclass AS tbl, conname
        FROM pg_constraint
        WHERE contype = 'f'
          AND confrelid = 'questions'::regclass
          AND conrelid IN ('client_answers'::regclass, 'client_question_flags'::regclass, 'question_notes'::regclass)
    LOOP
        EXECUTE format('ALTER TABLE %s DROP CONSTRAINT %I', r.tbl, r.conname);
    END LOOP;
END $$;

DROP INDEX IF EXISTS idx_client_answers_nav;
DROP INDEX IF EXISTS idx_client_answers_wrong;
DROP INDEX IF EXISTS idx_client_flags_nav;
DROP INDEX IF EXISTS idx_question_notes_question_created;

ALTER TABLE client_answers
    DROP COLUMN exam_id,
    DROP COLUMN question_index,
    ADD CONSTRAINT client_answers_question_id_fkey FOREIGN KEY (question_id) REFERENCES questions(id) ON DELETE CASCADE;

CREATE INDEX idx_client_answers_client
    ON client_answers (client_id);

ALTER TABLE client_question_flags
    DROP COLUMN exam_id,
    DROP COLUMN question_index,
    ADD CONSTRAINT client_question_flags_question_id_fkey FOREIGN KEY (question_id) REFERENCES questions(id) ON DELETE CASCADE;

CREATE INDEX idx_client_flags_client
    ON client_question_flags (client_id);

ALTER TABLE question_notes
    DROP COLUMN exam_id,
    ADD CONSTRAINT question_notes_question_id_fkey FOREIGN KEY (question_id) REFERENCES questions(id) ON DELETE CASCADE;

CREATE INDEX idx_question_notes_question_created
    ON question_notes (question_id, created_at DESC, id DESC);
