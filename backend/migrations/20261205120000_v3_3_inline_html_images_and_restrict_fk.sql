-- v3.3: inline HTML <img> tags + ON DELETE RESTRICT image reference protection
-- - Replace all [[img:...]] tokens in questions.prompt and questions.explanation with <img src="/image/<id>" alt="..." loading="lazy" />
-- - Change question_images.image_id and case_study_images.image_id FKs to ON DELETE RESTRICT
-- - Add reverse-lookup indexes on image_id for fast impact analysis before deleting an image

DO $$
DECLARE
    q_rec RECORD;
    tok TEXT;
    tok_idx INT;
    img_ids TEXT[];
    img_alts TEXT[];
    img_tag TEXT;
    alt_escaped TEXT;
    new_prompt JSONB;
    new_expl JSONB;
    txt TEXT;
BEGIN
    FOR q_rec IN
        SELECT id, prompt, explanation
        FROM questions
        WHERE prompt::text LIKE '%[[img:%'
           OR COALESCE(explanation::text, '') LIKE '%[[img:%'
    LOOP
        SELECT
            ARRAY_AGG(qi.image_id ORDER BY qi.sort_order ASC, qi.image_id ASC),
            ARRAY_AGG(COALESCE(i.alt, '') ORDER BY qi.sort_order ASC, qi.image_id ASC)
        INTO img_ids, img_alts
        FROM question_images qi
        JOIN images i ON i.id = qi.image_id
        WHERE qi.question_id = q_rec.id;

        IF img_ids IS NULL OR array_length(img_ids, 1) IS NULL THEN
            RAISE EXCEPTION 'Question % has [[img:...]] tokens but no question_images rows', q_rec.id;
        END IF;

        new_prompt := q_rec.prompt;
        new_expl := q_rec.explanation;
        tok_idx := 0;

        FOR tok IN
            SELECT t.m[1]
            FROM regexp_matches(
                COALESCE(q_rec.prompt->>'en', '') || E'\n' ||
                COALESCE(q_rec.prompt->>'vi', '') || E'\n' ||
                COALESCE(q_rec.explanation->>'en', '') || E'\n' ||
                COALESCE(q_rec.explanation->>'vi', ''),
                '\[\[img:([^\]]+)\]\]',
                'g'
            ) WITH ORDINALITY AS t(m, ord)
            GROUP BY t.m[1]
            ORDER BY MIN(t.ord)
        LOOP
            tok_idx := tok_idx + 1;
            IF tok_idx > array_length(img_ids, 1) THEN
                RAISE EXCEPTION 'Question % has more [[img:...]] tokens (%) than question_images (%)',
                    q_rec.id, tok_idx, array_length(img_ids, 1);
            END IF;

            alt_escaped := replace(
                replace(
                    replace(
                        replace(img_alts[tok_idx], '&', '&amp;'),
                        '"', '&quot;'
                    ),
                    '<', '&lt;'
                ),
                '>', '&gt;'
            );
            img_tag := format('<img src="/image/%s" alt="%s" loading="lazy" />', img_ids[tok_idx], alt_escaped);

            IF new_prompt ? 'en' THEN
                txt := replace(new_prompt->>'en', '[[img:' || tok || ']]', img_tag);
                new_prompt := jsonb_set(new_prompt, '{en}', to_jsonb(txt));
            END IF;
            IF new_prompt ? 'vi' THEN
                txt := replace(new_prompt->>'vi', '[[img:' || tok || ']]', img_tag);
                new_prompt := jsonb_set(new_prompt, '{vi}', to_jsonb(txt));
            END IF;
            IF new_expl IS NOT NULL AND new_expl ? 'en' THEN
                txt := replace(new_expl->>'en', '[[img:' || tok || ']]', img_tag);
                new_expl := jsonb_set(new_expl, '{en}', to_jsonb(txt));
            END IF;
            IF new_expl IS NOT NULL AND new_expl ? 'vi' THEN
                txt := replace(new_expl->>'vi', '[[img:' || tok || ']]', img_tag);
                new_expl := jsonb_set(new_expl, '{vi}', to_jsonb(txt));
            END IF;
        END LOOP;

        UPDATE questions
        SET prompt = new_prompt,
            explanation = new_expl
        WHERE id = q_rec.id;
    END LOOP;
END $$;

ALTER TABLE question_images
    DROP CONSTRAINT question_images_image_id_fkey,
    ADD CONSTRAINT question_images_image_id_fkey
        FOREIGN KEY (image_id) REFERENCES images(id) ON DELETE RESTRICT;

ALTER TABLE case_study_images
    DROP CONSTRAINT case_study_images_image_id_fkey,
    ADD CONSTRAINT case_study_images_image_id_fkey
        FOREIGN KEY (image_id) REFERENCES images(id) ON DELETE RESTRICT;

CREATE INDEX IF NOT EXISTS idx_question_images_image_id
    ON question_images (image_id);

CREATE INDEX IF NOT EXISTS idx_case_study_images_image_id
    ON case_study_images (image_id);
