use app::{CommentRepository, StorageError, StorageResult};
use domain::{
    Body, Comment, CommentId, Deletion, Page, Penalty, Reason, Revision, TopicId, UserId,
};
use sqlx::{FromRow, PgPool};
use time::OffsetDateTime;

pub struct PgCommentRepository {
    pool: PgPool,
}

impl PgCommentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

const SELECT_COLUMNS: &str = "id, topic_id, author_id, parent_id, body, created_at, \
    deleted_reason, deleted_by, deleted_at, deletion_penalty, edited_by, edited_at";

#[derive(FromRow)]
struct Row {
    id: uuid::Uuid,
    topic_id: uuid::Uuid,
    author_id: uuid::Uuid,
    parent_id: Option<uuid::Uuid>,
    body: String,
    created_at: OffsetDateTime,
    deleted_reason: Option<String>,
    deleted_by: Option<uuid::Uuid>,
    deleted_at: Option<OffsetDateTime>,
    deletion_penalty: i32,
    edited_by: Option<uuid::Uuid>,
    edited_at: Option<OffsetDateTime>,
}

fn to_revision(row: &Row) -> Option<Revision> {
    match (row.edited_by, row.edited_at) {
        (Some(editor_id), Some(edited_at)) => {
            Some(Revision::new(UserId::new(editor_id), edited_at))
        }
        _ => None,
    }
}

fn to_deletion(row: &Row) -> Option<Deletion> {
    match (&row.deleted_reason, row.deleted_by, row.deleted_at) {
        (Some(reason), Some(moderator_id), Some(deleted_at)) => Some(Deletion::new(
            UserId::new(moderator_id),
            Reason::parse(reason).expect("stored reason is valid"),
            Penalty::parse(row.deletion_penalty).unwrap_or_default(),
            deleted_at,
        )),
        _ => None,
    }
}

fn stored_penalty(deletion: Option<&Deletion>) -> i32 {
    deletion.map(|d| d.penalty()).unwrap_or_default().value()
}

fn to_comment(row: Row) -> Comment {
    let deleted = to_deletion(&row);
    let edited = to_revision(&row);
    Comment::from_parts(
        CommentId::new(row.id),
        TopicId::new(row.topic_id),
        UserId::new(row.author_id),
        row.parent_id.map(CommentId::new),
        Body::parse(&row.body).expect("stored body is valid"),
        row.created_at,
        deleted,
        edited,
    )
}

#[async_trait::async_trait]
impl CommentRepository for PgCommentRepository {
    async fn save(&self, comment: &Comment) -> StorageResult<()> {
        sqlx::query(
            "INSERT INTO comments (id, topic_id, author_id, parent_id, body, created_at, \
             deletion_penalty) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(comment.id().as_uuid())
        .bind(comment.topic_id().as_uuid())
        .bind(comment.author_id().as_uuid())
        .bind(comment.parent_id().map(|p| p.as_uuid()))
        .bind(comment.body().as_str())
        .bind(comment.created_at())
        .bind(stored_penalty(comment.deletion()))
        .execute(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(())
    }

    async fn update(&self, comment: &Comment) -> StorageResult<()> {
        sqlx::query(
            "UPDATE comments SET body = $2, deleted_reason = $3, deleted_by = $4, \
             deleted_at = $5, edited_by = $6, edited_at = $7, deletion_penalty = $8 \
             WHERE id = $1",
        )
        .bind(comment.id().as_uuid())
        .bind(comment.body().as_str())
        .bind(comment.deletion().map(|d| d.reason().as_str()))
        .bind(comment.deletion().map(|d| d.moderator_id().as_uuid()))
        .bind(comment.deletion().map(|d| d.deleted_at()))
        .bind(comment.revision().map(|r| r.editor_id().as_uuid()))
        .bind(comment.revision().map(|r| r.edited_at()))
        .bind(stored_penalty(comment.deletion()))
        .execute(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(())
    }

    async fn find_by_id(&self, id: CommentId) -> StorageResult<Option<Comment>> {
        let found = sqlx::query_as::<_, Row>(&format!(
            "SELECT {SELECT_COLUMNS} FROM comments WHERE id = $1"
        ))
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(found.map(to_comment))
    }

    async fn list_by_topic(&self, topic_id: TopicId, page: Page) -> StorageResult<Vec<Comment>> {
        let rows = sqlx::query_as::<_, Row>(&format!(
            "WITH RECURSIVE roots AS (\
             SELECT id FROM comments WHERE topic_id = $1 AND parent_id IS NULL \
             ORDER BY created_at ASC LIMIT $2 OFFSET $3\
             ), tree AS (\
             SELECT id FROM roots \
             UNION ALL \
             SELECT c.id FROM comments c JOIN tree t ON c.parent_id = t.id\
             ) \
             SELECT {SELECT_COLUMNS} FROM comments \
             WHERE topic_id = $1 AND id IN (SELECT id FROM tree) \
             ORDER BY created_at ASC"
        ))
        .bind(topic_id.as_uuid())
        .bind(page.limit() as i64)
        .bind(page.offset() as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(rows.into_iter().map(to_comment).collect())
    }

    async fn count_roots(&self, topic_id: TopicId) -> StorageResult<u64> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM comments WHERE topic_id = $1 AND parent_id IS NULL",
        )
        .bind(topic_id.as_uuid())
        .fetch_one(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(count as u64)
    }
}
