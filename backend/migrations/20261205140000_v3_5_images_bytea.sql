-- v3.5: Store image bytes directly in PostgreSQL (BYTEA) with generated SHA-256 ETag.

ALTER TABLE images
    DROP CONSTRAINT IF EXISTS chk_images_file_path_safe,
    DROP COLUMN IF EXISTS file_path,
    ADD COLUMN data BYTEA,
    ADD COLUMN sha256 TEXT GENERATED ALWAYS AS (
        CASE
            WHEN data IS NOT NULL AND octet_length(data) > 0
            THEN encode(sha256(data), 'hex')
            ELSE NULL
        END
    ) STORED;

ALTER TABLE images
    ALTER COLUMN data SET STORAGE EXTERNAL;
