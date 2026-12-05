mod tree;

use std::collections::HashMap;

use sqlx::PgPool;
use thiserror::Error;

use crate::{
    models::note::{
        CreateQuestionNoteRequest, DeleteQuestionNoteResponse, QuestionNote, QuestionNotesResponse,
        UpdateQuestionNoteRequest, VoteNoteRequest, VoteNoteResponse,
    },
    repositories::{
        client::{self, ClientRepoError},
        note::{self, NoteRepoError, NoteVoteSummaryRow},
        question::{self as question_repo, QuestionRepoError},
    },
};

pub(crate) const MAX_NOTE_LENGTH: usize = 2000;

/// Domain errors for question community notes and voting.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum NoteError {
    #[error("questionId must not be empty")]
    EmptyQuestionId,

    #[error("question '{question_id}' not found in exam '{exam_id}'")]
    QuestionNotFound {
        exam_id: String,
        question_id: String,
    },

    #[error("note content must be between 1 and {max} characters, got {len}")]
    InvalidContentLength { len: usize, max: usize },

    #[error("parent note '{parent_id}' not found on question '{question_id}'")]
    ParentNoteNotFound { question_id: String, parent_id: i64 },

    #[error("reply depth {depth} exceeds maximum allowed depth of {max_depth}")]
    ReplyNestingTooDeep { depth: u32, max_depth: u32 },

    #[error("note '{note_id}' not found on question '{question_id}'")]
    NoteNotFound { question_id: String, note_id: i64 },

    #[error("you do not own note '{note_id}'")]
    Forbidden { note_id: i64 },

    #[error("vote must be -1, 0, or 1, got {vote}")]
    InvalidVote { vote: i16 },

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error(transparent)]
    NoteRepo(#[from] NoteRepoError),

    #[error(transparent)]
    ClientRepo(#[from] ClientRepoError),

    #[error(transparent)]
    QuestionRepo(#[from] QuestionRepoError),
}

async fn ensure_question_exists(
    pool: &PgPool,
    exam_id: &str,
    question_id: &str,
) -> Result<String, NoteError> {
    let qid = question_id.trim();
    if qid.is_empty() {
        return Err(NoteError::EmptyQuestionId);
    }
    if question_repo::find_index(pool, exam_id, qid)
        .await?
        .is_none()
    {
        return Err(NoteError::QuestionNotFound {
            exam_id: exam_id.to_string(),
            question_id: qid.to_string(),
        });
    }
    Ok(qid.to_string())
}

/// Lists all notes and nested replies for a question, ordered by score then timestamp.
pub async fn list_notes(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
    question_id: &str,
    note_max_depth: u32,
) -> Result<QuestionNotesResponse, NoteError> {
    let qid = question_id.trim();
    if qid.is_empty() {
        return Err(NoteError::EmptyQuestionId);
    }

    let (idx_opt, flat_notes, vote_summaries) = tokio::try_join!(
        async {
            question_repo::find_index(pool, exam_id, qid)
                .await
                .map_err(NoteError::from)
        },
        async {
            note::list_by_question(pool, qid)
                .await
                .map_err(NoteError::from)
        },
        async {
            note::list_vote_summaries_by_question(pool, qid, client_id)
                .await
                .map_err(NoteError::from)
        },
    )?;

    if idx_opt.is_none() {
        return Err(NoteError::QuestionNotFound {
            exam_id: exam_id.to_string(),
            question_id: qid.to_string(),
        });
    }

    let vote_map: HashMap<i64, NoteVoteSummaryRow> =
        vote_summaries.into_iter().map(|s| (s.note_id, s)).collect();

    Ok(QuestionNotesResponse {
        items: tree::build_note_tree(flat_notes, &vote_map, client_id),
        max_depth: note_max_depth,
    })
}

fn is_pg_fk_violation(err: &NoteRepoError) -> bool {
    matches!(
        err,
        NoteRepoError::Database(sqlx::Error::Database(db_err))
            if db_err.code().as_deref() == Some("23503")
    )
}

/// Creates a new root note or nested reply for a question.
pub async fn create_note(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
    question_id: &str,
    payload: &CreateQuestionNoteRequest,
    note_max_depth: u32,
) -> Result<QuestionNote, NoteError> {
    let content = tree::validate_note_content(&payload.content)?;
    let qid = ensure_question_exists(pool, exam_id, question_id).await?;

    let mut tx = pool.begin().await?;
    if let Some(pid) = payload.parent_id {
        let Some(parent_depth) =
            note::find_parent_depth(&mut tx, &qid, pid, note_max_depth).await?
        else {
            return Err(NoteError::ParentNoteNotFound {
                question_id: qid,
                parent_id: pid,
            });
        };
        let next_depth = parent_depth.saturating_add(1);
        if next_depth > note_max_depth {
            return Err(NoteError::ReplyNestingTooDeep {
                depth: next_depth,
                max_depth: note_max_depth,
            });
        }
    }

    client::ensure_exists(&mut tx, client_id).await?;
    let row = note::insert(&mut tx, &qid, payload.parent_id, client_id, &content)
        .await
        .map_err(|err| match payload.parent_id {
            Some(pid) if is_pg_fk_violation(&err) => NoteError::ParentNoteNotFound {
                question_id: qid.clone(),
                parent_id: pid,
            },
            _ => NoteError::from(err),
        })?;
    tx.commit().await?;

    Ok(tree::build_question_note(
        row,
        client_id,
        NoteVoteSummaryRow::default(),
        Vec::new(),
    ))
}

/// Updates the content of an existing note owned by `client_id`.
pub async fn update_note(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
    question_id: &str,
    note_id: i64,
    payload: &UpdateQuestionNoteRequest,
) -> Result<QuestionNote, NoteError> {
    let content = tree::validate_note_content(&payload.content)?;
    let qid = ensure_question_exists(pool, exam_id, question_id).await?;

    let mut tx = pool.begin().await?;
    let owner = note::find_owner(&mut tx, note_id, &qid)
        .await?
        .ok_or_else(|| NoteError::NoteNotFound {
            question_id: qid.clone(),
            note_id,
        })?;
    if owner != client_id {
        return Err(NoteError::Forbidden { note_id });
    }

    let row = note::update(&mut tx, note_id, &qid, client_id, &content)
        .await?
        .ok_or_else(|| NoteError::NoteNotFound {
            question_id: qid,
            note_id,
        })?;
    let summary = note::find_vote_summary(&mut tx, note_id, client_id).await?;
    tx.commit().await?;

    Ok(tree::build_question_note(
        row,
        client_id,
        summary,
        Vec::new(),
    ))
}

/// Casts, flips, or clears a vote (`-1`, `0`, `1`) on a note.
pub async fn vote_note(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
    question_id: &str,
    note_id: i64,
    payload: &VoteNoteRequest,
) -> Result<VoteNoteResponse, NoteError> {
    if !matches!(payload.vote, -1..=1) {
        return Err(NoteError::InvalidVote { vote: payload.vote });
    }
    let qid = ensure_question_exists(pool, exam_id, question_id).await?;

    let mut tx = pool.begin().await?;
    if !note::exists(&mut tx, note_id, &qid).await? {
        return Err(NoteError::NoteNotFound {
            question_id: qid,
            note_id,
        });
    }

    if payload.vote == 0 {
        note::delete_vote(&mut tx, note_id, client_id).await?;
    } else {
        client::ensure_exists(&mut tx, client_id).await?;
        note::upsert_vote(&mut tx, note_id, client_id, payload.vote)
            .await
            .map_err(|err| {
                if is_pg_fk_violation(&err) {
                    NoteError::NoteNotFound {
                        question_id: qid.clone(),
                        note_id,
                    }
                } else {
                    NoteError::from(err)
                }
            })?;
    }
    let summary = note::find_vote_summary(&mut tx, note_id, client_id).await?;
    tx.commit().await?;

    Ok(VoteNoteResponse {
        note_id,
        upvotes: summary.upvotes,
        downvotes: summary.downvotes,
        score: summary.score,
        my_vote: summary.my_vote,
    })
}

/// Deletes a note (and cascading replies) owned by `client_id`.
pub async fn delete_note(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
    question_id: &str,
    note_id: i64,
) -> Result<DeleteQuestionNoteResponse, NoteError> {
    let qid = ensure_question_exists(pool, exam_id, question_id).await?;

    let mut tx = pool.begin().await?;
    let owner = note::find_owner(&mut tx, note_id, &qid)
        .await?
        .ok_or_else(|| NoteError::NoteNotFound {
            question_id: qid.clone(),
            note_id,
        })?;
    if owner != client_id {
        return Err(NoteError::Forbidden { note_id });
    }

    let affected = note::delete(&mut tx, note_id, &qid, client_id).await?;
    if affected == 0 {
        return Err(NoteError::NoteNotFound {
            question_id: qid,
            note_id,
        });
    }
    tx.commit().await?;

    Ok(DeleteQuestionNoteResponse {
        id: note_id,
        deleted: true,
    })
}
