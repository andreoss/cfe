use crate::mysql::comment::{COMMENT_COLUMNS, CommentRow, to_comment};
use crate::mysql::topic::{TOPIC_COLUMNS, TopicRow, to_topic, try_tags_for};
use app::{ActivityRepository, StorageError, StorageResult};
use domain::ContentItem;
use sqlx::MySqlPool;
use time::OffsetDateTime;

pub struct MySqlActivityRepository {
    pool: MySqlPool,
}

impl MySqlActivityRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl ActivityRepository for MySqlActivityRepository {
    async fn recent(&self, limit: u32) -> StorageResult<Vec<ContentItem>> {
        let bound = limit as i64;
        let topic_rows = sqlx::query_as::<_, TopicRow>(&format!(
            "SELECT {TOPIC_COLUMNS} FROM topics \
             WHERE deleted_at IS NULL ORDER BY created_at DESC LIMIT ?"
        ))
        .bind(bound)
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?;

        let comment_rows = sqlx::query_as::<_, CommentRow>(&format!(
            "SELECT {COMMENT_COLUMNS} FROM comments \
             WHERE deleted_at IS NULL ORDER BY created_at DESC LIMIT ?"
        ))
        .bind(bound)
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?;

        let mut dated: Vec<(OffsetDateTime, ContentItem)> = Vec::new();
        for row in topic_rows {
            let created_at = row.created_at;
            let tags = try_tags_for(&self.pool, row.id).await?;
            dated.push((created_at, ContentItem::Topic(to_topic(row, tags))));
        }
        for row in comment_rows {
            let created_at = row.created_at;
            dated.push((created_at, ContentItem::Comment(to_comment(row))));
        }
        Ok(crate::ranking::newest_first(dated, limit))
    }
}
