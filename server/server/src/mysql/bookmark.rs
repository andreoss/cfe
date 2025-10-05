use crate::mysql::topic::{TOPIC_COLUMNS, TopicRow, to_topic, try_tags_for};
use app::{BookmarkRepository, StorageError, StorageResult};
use domain::{Bookmark, Page, Topic, TopicId, UserId};
use sqlx::MySqlPool;

pub struct MySqlBookmarkRepository {
    pool: MySqlPool,
}

impl MySqlBookmarkRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl BookmarkRepository for MySqlBookmarkRepository {
    async fn save(&self, bookmark: &Bookmark) -> StorageResult<()> {
        sqlx::query(
            "INSERT IGNORE INTO bookmarks (user_id, topic_id, created_at) VALUES (?, ?, ?)",
        )
        .bind(bookmark.user_id().as_uuid())
        .bind(bookmark.topic_id().as_uuid())
        .bind(bookmark.created_at())
        .execute(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(())
    }

    async fn delete(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<()> {
        sqlx::query("DELETE FROM bookmarks WHERE user_id = ? AND topic_id = ?")
            .bind(user_id.as_uuid())
            .bind(topic_id.as_uuid())
            .execute(&self.pool)
            .await
            .map_err(StorageError::new)?;
        Ok(())
    }

    async fn exists(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<bool> {
        let count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM bookmarks WHERE user_id = ? AND topic_id = ?",
        )
        .bind(user_id.as_uuid())
        .bind(topic_id.as_uuid())
        .fetch_one(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(count > 0)
    }

    async fn list_topics(&self, user_id: UserId, page: Page) -> StorageResult<Vec<Topic>> {
        let rows = sqlx::query_as::<_, TopicRow>(&format!(
            "SELECT {} FROM bookmarks b JOIN topics t ON t.id = b.topic_id \
             WHERE b.user_id = ? AND t.deleted_at IS NULL \
             ORDER BY b.created_at DESC LIMIT ? OFFSET ?",
            TOPIC_COLUMNS
                .split(", ")
                .map(|c| format!("t.{c}"))
                .collect::<Vec<_>>()
                .join(", ")
        ))
        .bind(user_id.as_uuid())
        .bind(page.limit() as i64)
        .bind(page.offset() as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?;
        let mut topics = Vec::with_capacity(rows.len());
        for row in rows {
            let tags = try_tags_for(&self.pool, row.id).await?;
            topics.push(to_topic(row, tags));
        }
        Ok(topics)
    }

    async fn count_topics(&self, user_id: UserId) -> StorageResult<u64> {
        let count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM bookmarks b JOIN topics t ON t.id = b.topic_id \
             WHERE b.user_id = ? AND t.deleted_at IS NULL",
        )
        .bind(user_id.as_uuid())
        .fetch_one(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(count as u64)
    }
}
