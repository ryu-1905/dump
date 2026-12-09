# PostgreSQL Database Schema & Migrations

This document describes the PostgreSQL 19 schema, constraints, indexes, and migration/seed workflow for the `dump` application (v3.7 normalized localized schema).

## 1. Entity-Relationship Diagram

![PostgreSQL Database Schema](./database-schema.svg)

```mermaid
erDiagram
    exams ||--o{ topics : has
    exams ||--o{ case_studies : contains
    exams ||--o{ question_series : contains
    case_studies ||--o{ case_study_images : attaches
    question_series ||--o{ question_series_images : attaches
    images ||--o{ case_study_images : referenced_by
    images ||--o{ question_series_images : referenced_by
    questions ||--o{ question_images : attaches
    images ||--o{ question_images : referenced_by
    exams ||--o{ mock_exams : defines
    mock_exams ||--o{ mock_exam_questions : includes
    questions ||--o{ mock_exam_questions : assigned_to
    topics ||--o{ questions : groups
    case_studies ||--o{ questions : contextualizes
    question_series ||--o{ questions : groups
    exams ||--o{ client_exam_progress : tracks
    questions ||--o{ client_answers : answered_by
    questions ||--o{ client_question_flags : flagged_by
    questions ||--o{ question_notes : annotated_by
    clients ||--o{ client_exam_progress : owns
    clients ||--o{ client_answers : submits
    clients ||--o{ client_question_flags : marks
    clients ||--o{ question_notes : writes
    question_notes ||--o{ question_note_votes : receives
    clients ||--o{ question_note_votes : casts

    clients {
        text id PK
        timestamptz created_at
        timestamptz updated_at
    }

    exams {
        text id PK
        text code
        text title
        text vendor
        jsonb description
        timestamptz updated_at
        timestamptz created_at
    }

    topics {
        text exam_id PK,FK
        text id PK
        jsonb name
        int sort_order
    }

    case_studies {
        text exam_id PK,FK
        text id PK
        jsonb title
        jsonb sections
    }

    question_series {
        text exam_id PK,FK
        text id PK
        jsonb title
        jsonb scenario
        int sort_order
    }

    question_series_images {
        text exam_id PK,FK
        text series_id PK,FK
        text image_id PK,FK
        int sort_order
    }

    images {
        text id PK
        text mime_type
        text alt
        bytea data
        text sha256 "GENERATED"
        timestamptz created_at
    }

    question_images {
        text question_id PK,FK
        text image_id PK,FK
        int sort_order
    }

    case_study_images {
        text exam_id PK,FK
        text case_study_id PK,FK
        text image_id PK,FK
        int sort_order
    }

    mock_exams {
        text exam_id PK,FK
        text id PK
        jsonb title
        smallint duration_minutes
        smallint passing_score
        int sort_order
    }

    mock_exam_questions {
        text exam_id PK,FK
        text mock_exam_id PK,FK
        text question_id PK,FK
        int sort_order
    }

    questions {
        text id PK
        text exam_id FK
        text topic_id FK
        text case_study_id FK
        text series_id FK
        int question_index
        question_type question_type
        jsonb prompt
        jsonb spec
        jsonb answer_key
        smallint max_points
        jsonb explanation
        jsonb keywords
    }

    client_exam_progress {
        text client_id PK,FK
        text exam_id PK,FK
        text last_question_id FK
        timestamptz updated_at
    }

    client_answers {
        text client_id PK,FK
        text question_id PK,FK
        jsonb submitted_answer
        smallint earned_points
        boolean is_correct
        timestamptz answered_at
    }

    client_question_flags {
        text client_id PK,FK
        text question_id PK,FK
        timestamptz flagged_at
    }

    question_notes {
        bigint id PK
        text question_id FK
        bigint parent_id FK
        text client_id FK
        text content
        timestamptz created_at
        timestamptz updated_at
    }

    question_note_votes {
        bigint note_id PK,FK
        text client_id PK,FK
        smallint vote
        timestamptz updated_at
    }
```

### Table Relationship Overview (Text Diagram)

```text
exams (id PK)
 ├──< topics (PK: exam_id, id | FK: exam_id -> exams.id)
 │     └──< questions (id PK | UNIQUE: (exam_id, id), (exam_id, question_index))
 ├──< case_studies (PK: exam_id, id | FK: exam_id -> exams.id)
 │     ├──< questions (FK: (exam_id, case_study_id) -> case_studies, ON DELETE SET NULL (case_study_id))
 │     └──< case_study_images (FK -> case_studies, FK -> images ON DELETE RESTRICT)
 ├──< question_series (PK: exam_id, id | FK: exam_id -> exams.id)
 │     ├──< questions (FK: (exam_id, series_id) -> question_series, ON DELETE SET NULL (series_id))
 │     └──< question_series_images (FK -> question_series, FK -> images ON DELETE RESTRICT)
 ├──< mock_exams (PK: exam_id, id | FK: exam_id -> exams.id)
 │     └──< mock_exam_questions (FK -> mock_exams, FK -> questions)
 └──< client_exam_progress (PK: client_id, exam_id | FK -> clients.id, exams.id, (exam_id, last_question_id) -> questions ON DELETE SET NULL (last_question_id))

questions (id PK)
 ├──< client_answers (PK: client_id, question_id | FK: question_id -> questions.id)
 ├──< client_question_flags (PK: client_id, question_id | FK: question_id -> questions.id)
 ├──< question_images (FK -> questions.id, FK -> images.id ON DELETE RESTRICT)
 └──< question_notes (id PK | UNIQUE: (question_id, id) | FK: question_id -> questions.id, (question_id, parent_id) -> question_notes, client_id -> clients.id)
       └──< question_note_votes (PK: note_id, client_id | FK: note_id -> question_notes.id)

clients (id PK)
 ├──< client_exam_progress (ON UPDATE CASCADE, ON DELETE CASCADE)
 ├──< client_answers (ON UPDATE CASCADE, ON DELETE CASCADE)
 ├──< client_question_flags (ON UPDATE CASCADE, ON DELETE CASCADE)
 ├──< question_notes (ON UPDATE CASCADE, ON DELETE CASCADE)
 └──< question_note_votes (ON UPDATE CASCADE, ON DELETE CASCADE)
```

---

## 2. Key Design Decisions & JSONB Shapes

- **Pure Storage & Structural Integrity (Logic in Rust):** PostgreSQL stores data, enforces foreign keys/CHECK constraints, and accelerates reads with indexes. No DB triggers or `GENERATED ALWAYS AS` columns are used; the Rust backend computes `earned_points`, `is_correct`, and `updated_at`.
- **Native PostgreSQL `ENUM` (`question_type`):**
  ```sql
  CREATE TYPE question_type AS ENUM (
      'single_choice',
      'multiple_choice',
      'hotspot',
      'drag_drop',
      'simulation'
  );
  ```
- **Localized JSONB Objects (`{ "en": ..., "vi"?: ... }`):** Bilingual fields (`exams.description`, `topics.name`, `case_studies.title`, `mock_exams.title`, `questions.prompt`, `questions.explanation`, `questions.keywords`, plus nested `sections` and `spec` labels/texts) are stored as single `JSONB` objects with a required `"en"` key and optional `"vi"` key.
- **Normalized `case_studies` Table:** Stores shared scenario context (`sections` JSONB array `[{ id, title: { en, vi? }, content: { en, vi? } }]`) once per case study so multi-question scenarios render in a Microsoft-style tabbed split pane without duplicating content.
- **Normalized `question_series` Table:** Groups Microsoft-style Yes/No Repeated Scenario questions (`series_id` on `questions`, mutually exclusive with `case_study_id` via `CHECK (case_study_id IS NULL OR series_id IS NULL)`) with bilingual `title`, shared `scenario` JSONB (`{ "en", "vi"? }`), `question_series_images` join table, and `sort_order`, while keeping `question_type = 'single_choice'` and trimming each question's `prompt` to its unique `Solution:` section.
- **Normalized `images` Table & Join Tables (`question_images`, `case_study_images`):** Stores image bytes (`data BYTEA`, `STORAGE EXTERNAL`), generated `sha256` hash (`GENERATED ALWAYS ... STORED`), `mime_type`, and `alt` directly in PostgreSQL and serves bytes via `GET /image/{id}` with strong `ETag` (`304 Not Modified` skips reading `data`). `question_images.image_id` and `case_study_images.image_id` use `ON DELETE RESTRICT` so PostgreSQL blocks deleting an image while any question or case study still references it, and lets admins query which inline `<img src="/image/<id>" ... />` tags need updating before deleting.
- **Polymorphic Array `questions.answer_key` and `client_answers.submitted_answer`:**
  - `single_choice`: `spec = { "options": [{ "id", "label", "text": { "en", "vi"? } }] }`, `answer_key = ["b"]` (1 element, `max_points = 1`), `submitted_answer = ["b"]`.
  - `multiple_choice`: `spec = { "options": [...], "requiredCount": 2 }`, `answer_key = ["b", "d"]` (`>= 2` elements, `max_points >= 1`), `submitted_answer = ["b", "d"]`.
  - `hotspot`: `spec = { "mode": "dropdown" | "yes_no", "slots": [{ "id", "label": { "en", "vi"? }, "choices": [{ "id", "text": { "en", "vi"? } }] }] }`, `answer_key = [{ "s1": "c1" }, { "s2": "c2" }]`, `submitted_answer = [{ "s1": "c1" }, { "s2": "c2" }]`.
  - `drag_drop`: `spec = { "mode": "matching" | "sequence", "reusable": true | false, "pool": [{ "id", "text": { "en", "vi"? } }], "targets": [{ "id", "label": { "en", "vi"? } }] }`, `answer_key = [{ "t1": "p1" }, ...]`, `submitted_answer = [{ "t1": "p1" }, ...]`.
  - `simulation`: `spec = {}`, `answer_key = NULL`, `max_points = 0` (frontend shows step-by-step explanation directly).
- **3NF Child Tables (`client_answers`, `client_question_flags`, `question_notes`):** Reference `questions(id)` directly without redundant `exam_id` or `question_index` columns.
- **Independent `client_question_flags` Table ("Mark for review"):** Kept separate from `client_answers` so users can flag or unflag any question **both before and after answering**, while keeping `client_answers` strictly for submitted answers.
- **Inline HTML Images (`<img src="/image/<id>" ... />`):** `questions.prompt`, `questions.explanation`, and `case_studies.sections` embed `<img src="/image/<id>" alt="..." loading="lazy" />` directly in HTML strings (frontend prefixes `PUBLIC_API_BASE_URL` before `/image/`), while binary image bytes live once in `images.data` (`BYTEA`).
- **Per-Client Isolation (`clients.id TEXT`):** `clients` registers each active `X-Client-Id` and enforces `ON UPDATE CASCADE` to `client_exam_progress`, `client_answers`, `client_question_flags`, `question_notes`, and `question_note_votes`.

---

## 3. Indexes

| Table | Index | Type / Purpose |
| :--- | :--- | :--- |
| `exams` | `idx_exams_updated_at (updated_at DESC)` | Default exam list ordering |
| `topics` | `idx_topics_exam_sort (exam_id, sort_order)` | Ordered topic listing per exam |
| `questions` | `idx_questions_exam_topic_index (exam_id, topic_id, question_index)` | Topic-scoped question lookup & navigator |
| `questions` | `idx_questions_case_study (exam_id, case_study_id) WHERE case_study_id IS NOT NULL` | **Partial Index:** Fast filtering of case study questions |
| `question_series` | `idx_question_series_exam_order (exam_id, sort_order, id)` | Ordered Yes/No series listing per exam |
| `question_series_images` | `idx_question_series_images_image_id (image_id)` | Fast `ON DELETE RESTRICT` checks & reverse lookup of series using an image |
| `questions` | `idx_questions_series (exam_id, series_id) WHERE series_id IS NOT NULL` | **Partial Index:** Fast filtering of Yes/No series questions |
| `questions` | `UNIQUE (exam_id, question_index)` | Fast `q` lookup and unique numbering per exam |
| `questions` | `UNIQUE (exam_id, id)` | Target for `mock_exam_questions` & `client_exam_progress` composite FKs |
| `mock_exams` | `idx_mock_exams_exam_order (exam_id, sort_order, id)` | Ordered mock exam listing per exam |
| `mock_exam_questions` | `idx_mock_exam_questions_exam_question (exam_id, question_id)` | Reverse lookup of mock exams containing a question |
| `client_exam_progress` | `idx_client_exam_progress_exam (exam_id)` | Cascade deletes & per-exam lookup |
| `client_exam_progress` | `idx_client_exam_progress_last_question (exam_id, last_question_id) WHERE last_question_id IS NOT NULL` | **Partial Index:** Fast FK `ON DELETE SET NULL` on question delete |
| `client_answers` | `idx_client_answers_question (question_id)` | FK cascade delete lookup when removing a question |
| `client_question_flags` | `idx_client_flags_question (question_id)` | FK cascade delete lookup when removing a question |
| `question_notes` | `idx_question_notes_question_created (question_id, created_at DESC, id DESC)` | Fast listing of notes per question |
| `question_notes` | `idx_question_notes_client (client_id)` | Cascade updates/deletes when renaming or syncing a client ID |
| `question_notes` | `idx_question_notes_parent (parent_id) WHERE parent_id IS NOT NULL` | **Partial Index:** Fast lookup of nested replies per parent note |
| `question_note_votes` | `idx_question_note_votes_client (client_id)` | Cascade updates/deletes when renaming or syncing a client ID |
| `question_images` | `idx_question_images_image_id (image_id)` | Fast `ON DELETE RESTRICT` checks & reverse lookup of questions using an image |
| `question_images` | `idx_question_images_lookup (question_id, sort_order)` | Ordered images per question |
| `case_study_images` | `idx_case_study_images_image_id (image_id)` | Fast `ON DELETE RESTRICT` checks & reverse lookup of case studies using an image |
| `case_study_images` | `idx_case_study_images_lookup (case_study_id, sort_order)` | Ordered images per case study |

---

## 4. Migrations & Seeding

All connection settings are read from the repository-root `.env` (`PGHOST`, `PGPORT`, `PGUSER`, `PGPASSWORD`, `PGDATABASE`).

```powershell
# Apply pending migrations
sqlx migrate run --source backend/migrations

# Check migration status
sqlx migrate info --source backend/migrations
```
