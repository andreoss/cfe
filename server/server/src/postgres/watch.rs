use crate::postgres::topic::{TopicRow, aliased_columns, to_topic};
use app::{StorageError, StorageResult, WatchRepository};
use domain::{Page, Topic, TopicId, UserId, Watch};
use sqlx::{FromRow, PgPool};
use time::OffsetDateTime;

pub struct PgWatchRepository {
    pool: PgPool,
}

impl PgWatchRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct Row {
    user_id: uuid::Uuid,
    topic_id: uuid::Uuid,
    created_at: OffsetDateTime,
}

fn to_watch(row: Row) -> Watch {
    Watch::new(
        UserId::new(row.user_id),
        TopicId::new(row.topic_id),
        row.created_at,
    )
}

#[async_trait::async_trait]
impl WatchRepository for PgWatchRepository {
    async fn save(&self, watch: &Watch) -> StorageResult<()> {
        sqlx::query(
            "INSERT INTO watches (user_id, topic_id, created_at) VALUES ($1, $2, $3) \
             ON CONFLICT (user_id, topic_id) DO NOTHING",
        )
        .bind(watch.user_id().as_uuid())
        .bind(watch.topic_id().as_uuid())
        .bind(watch.created_at())
        .execute(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(())
    }

    async fn delete(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<()> {
        sqlx::query("DELETE FROM watches WHERE user_id = $1 AND topic_id = $2")
            .bind(user_id.as_uuid())
            .bind(topic_id.as_uuid())
            .execute(&self.pool)
            .await
            .map_err(StorageError::new)?;
        Ok(())
    }

    async fn find(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<Option<Watch>> {
        Ok(sqlx::query_as::<_, Row>(
            "SELECT user_id, topic_id, created_at FROM watches \
             WHERE user_id = $1 AND topic_id = $2",
        )
        .bind(user_id.as_uuid())
        .bind(topic_id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(StorageError::new)?
        .map(to_watch))
    }

    async fn watchers(&self, topic_id: TopicId) -> StorageResult<Vec<UserId>> {
        Ok(sqlx::query_scalar::<_, uuid::Uuid>(
            "SELECT user_id FROM watches WHERE topic_id = $1 ORDER BY created_at",
        )
        .bind(topic_id.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?
        .into_iter()
        .map(UserId::new)
        .collect())
    }

    async fn list_topics(&self, user_id: UserId, page: Page) -> StorageResult<Vec<Topic>> {
        Ok(sqlx::query_as::<_, TopicRow>(&format!(
            "SELECT {} FROM watches w JOIN topics t ON t.id = w.topic_id \
             WHERE w.user_id = $1 AND t.deleted_at IS NULL \
             ORDER BY w.created_at DESC \
             LIMIT $2 OFFSET $3",
            aliased_columns("t")
        ))
        .bind(user_id.as_uuid())
        .bind(page.limit() as i64)
        .bind(page.offset() as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?
        .into_iter()
        .map(to_topic)
        .collect())
    }

    async fn count_topics(&self, user_id: UserId) -> StorageResult<u64> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM watches w JOIN topics t ON t.id = w.topic_id \
             WHERE w.user_id = $1 AND t.deleted_at IS NULL",
        )
        .bind(user_id.as_uuid())
        .fetch_one(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(count as u64)
    }
}
