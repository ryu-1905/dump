use std::collections::HashMap;

use crate::{
    models::note::QuestionNote,
    repositories::note::{NoteVoteSummaryRow, QuestionNoteRow},
    services::note::{MAX_NOTE_LENGTH, NoteError},
};

pub(crate) fn validate_note_content(raw: &str) -> Result<String, NoteError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if !(1..=MAX_NOTE_LENGTH).contains(&len) {
        return Err(NoteError::InvalidContentLength {
            len,
            max: MAX_NOTE_LENGTH,
        });
    }
    Ok(trimmed.to_string())
}

pub(crate) fn build_question_note(
    row: QuestionNoteRow,
    client_id: &str,
    summary: NoteVoteSummaryRow,
    replies: Vec<QuestionNote>,
) -> QuestionNote {
    let is_owner = row.client_id == client_id;
    QuestionNote {
        id: row.id,
        question_id: row.question_id,
        parent_id: row.parent_id,
        client_id: row.client_id,
        content: row.content,
        created_at: row.created_at,
        updated_at: row.updated_at,
        is_owner,
        upvotes: summary.upvotes,
        downvotes: summary.downvotes,
        score: summary.score,
        my_vote: summary.my_vote,
        replies,
    }
}

pub(crate) fn build_note_tree(
    flat_notes: Vec<QuestionNoteRow>,
    vote_map: &HashMap<i64, NoteVoteSummaryRow>,
    client_id: &str,
) -> Vec<QuestionNote> {
    let mut children_map: HashMap<Option<i64>, Vec<QuestionNote>> = HashMap::new();
    for row in flat_notes {
        let summary = vote_map.get(&row.id).copied().unwrap_or_default();
        let parent_id = row.parent_id;
        children_map
            .entry(parent_id)
            .or_default()
            .push(build_question_note(row, client_id, summary, Vec::new()));
    }

    fn attach_replies(
        parent_id: i64,
        children_map: &mut HashMap<Option<i64>, Vec<QuestionNote>>,
    ) -> Vec<QuestionNote> {
        let mut replies = children_map.remove(&Some(parent_id)).unwrap_or_default();
        replies.sort_by(|a, b| {
            a.created_at
                .cmp(&b.created_at)
                .then_with(|| a.id.cmp(&b.id))
        });
        for reply in &mut replies {
            reply.replies = attach_replies(reply.id, children_map);
        }
        replies
    }

    let mut roots = children_map.remove(&None).unwrap_or_default();
    roots.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| b.created_at.cmp(&a.created_at))
            .then_with(|| b.id.cmp(&a.id))
    });
    for root in &mut roots {
        root.replies = attach_replies(root.id, &mut children_map);
    }
    roots
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note_row(id: i64, parent_id: Option<i64>, created_at: &str) -> QuestionNoteRow {
        QuestionNoteRow {
            id,
            question_id: "q1".to_string(),
            parent_id,
            client_id: "c1".to_string(),
            content: format!("Note {id}"),
            created_at: created_at.to_string(),
            updated_at: created_at.to_string(),
        }
    }

    #[test]
    fn validates_note_content_utf8_char_count() {
        assert!(validate_note_content("   ").is_err());
        let ok_vi = "ấ".repeat(2000);
        assert_eq!(validate_note_content(&ok_vi).unwrap().chars().count(), 2000);
        let too_long = "ấ".repeat(2001);
        assert!(matches!(
            validate_note_content(&too_long),
            Err(NoteError::InvalidContentLength {
                len: 2001,
                max: 2000
            })
        ));
    }

    #[test]
    fn builds_note_tree_sorted_by_score_then_date_and_chronological_replies() {
        let rows = vec![
            note_row(1, None, "2026-12-01T10:00:00Z"),
            note_row(2, None, "2026-12-02T10:00:00Z"),
            note_row(3, Some(1), "2026-12-02T12:00:00Z"),
            note_row(4, Some(1), "2026-12-02T11:00:00Z"),
        ];
        let mut votes = HashMap::new();
        votes.insert(
            1,
            NoteVoteSummaryRow {
                note_id: 1,
                upvotes: 5,
                downvotes: 1,
                score: 4,
                my_vote: 1,
            },
        );
        let tree = build_note_tree(rows, &votes, "c1");
        assert_eq!(tree.len(), 2);
        assert_eq!(tree[0].id, 1); // higher score first
        assert_eq!(tree[0].my_vote, 1);
        assert_eq!(tree[0].replies.len(), 2);
        assert_eq!(tree[0].replies[0].id, 4); // earlier reply first
        assert_eq!(tree[0].replies[1].id, 3);
    }
}
