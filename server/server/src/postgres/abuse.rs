use app::{AbuseRepository, StorageError, StorageResult};
use domain::{
    Address, AddressBlock, AddressPost, BlockMode, ClientString, CommentId, Page, PostRef, Reason,
    TopicId, UserId,
};
use sqlx::{FromRow, PgPool};
use time::OffsetDateTime;

pub struct PgAbuseRepository {
    pool: PgPool,
}

impl PgAbuseRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct BlockRow {
    moderator_id: uuid::Uuid,
    reason: String,
    blocked_at: OffsetDateTime,
    until: Option<OffsetDateTime>,
    mode: String,
}

#[derive(FromRow)]
struct BlockListRow {
    addr: String,
    moderator_id: uuid::Uuid,
    reason: String,
    blocked_at: OffsetDateTime,
    until: Option<OffsetDateTime>,
    mode: String,
}

#[derive(FromRow)]
struct AddressPostRow {
    user_id: uuid::Uuid,
    client: Option<String>,
    created_at: OffsetDateTime,
}

#[derive(FromRow)]
struct TargetRow {
    topic_id: Option<uuid::Uuid>,
    comment_id: Option<uuid::Uuid>,
}

fn rate_subject(addr: &Address) -> String {
    format!("addr:{}", addr.as_str())
}

fn slow_subject(user_id: UserId) -> String {
    format!("user:{}", user_id.as_uuid())
}

#[async_trait::async_trait]
impl AbuseRepository for PgAbuseRepository {
    async fn find_address_block(&self, addr: &Address) -> StorageResult<Option<AddressBlock>> {
        let row = sqlx::query_as::<_, BlockRow>(
            "SELECT moderator_id, reason, blocked_at, until, mode FROM address_blocks \
             WHERE addr = $1",
        )
        .bind(addr.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(row.map(|row| {
            AddressBlock::new(
                addr.clone(),
                UserId::new(row.moderator_id),
                Reason::parse(&row.reason).expect("stored reason is valid"),
                row.blocked_at,
                row.until,
            )
            .with_mode(BlockMode::parse(&row.mode).unwrap_or_default())
        }))
    }

    async fn save_address_block(&self, addr: &Address, block: &AddressBlock) -> StorageResult<()> {
        sqlx::query(
            "INSERT INTO address_blocks (addr, moderator_id, reason, blocked_at, until, mode) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             ON CONFLICT (addr) DO UPDATE SET moderator_id = EXCLUDED.moderator_id, \
             reason = EXCLUDED.reason, blocked_at = EXCLUDED.blocked_at, \
             until = EXCLUDED.until, mode = EXCLUDED.mode",
        )
        .bind(addr.as_str())
        .bind(block.moderator_id().as_uuid())
        .bind(block.reason().as_str())
        .bind(block.blocked_at())
        .bind(block.until())
        .bind(block.mode().as_str())
        .execute(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(())
    }

    async fn delete_address_block(&self, addr: &Address) -> StorageResult<()> {
        sqlx::query("DELETE FROM address_blocks WHERE addr = $1")
            .bind(addr.as_str())
            .execute(&self.pool)
            .await
            .map_err(StorageError::new)?;
        Ok(())
    }

    async fn list_address_blocks(&self) -> StorageResult<Vec<AddressBlock>> {
        let rows = sqlx::query_as::<_, BlockListRow>(
            "SELECT addr, moderator_id, reason, blocked_at, until, mode FROM address_blocks",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(rows
            .into_iter()
            .map(|row| {
                AddressBlock::new(
                    Address::parse(&row.addr).expect("stored address is valid"),
                    UserId::new(row.moderator_id),
                    Reason::parse(&row.reason).expect("stored reason is valid"),
                    row.blocked_at,
                    row.until,
                )
                .with_mode(BlockMode::parse(&row.mode).unwrap_or_default())
            })
            .collect())
    }

    async fn count_posts_by_address(
        &self,
        addr: &Address,
        since: OffsetDateTime,
    ) -> StorageResult<u64> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM post_events WHERE subject = $1 AND created_at >= $2",
        )
        .bind(rate_subject(addr))
        .bind(since)
        .fetch_one(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(count as u64)
    }

    async fn count_posts_by_user(
        &self,
        user_id: UserId,
        since: OffsetDateTime,
    ) -> StorageResult<u64> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM post_events WHERE subject = $1 AND created_at >= $2",
        )
        .bind(slow_subject(user_id))
        .bind(since)
        .fetch_one(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(count as u64)
    }

    async fn last_post_by_user(&self, user_id: UserId) -> StorageResult<Option<OffsetDateTime>> {
        sqlx::query_scalar("SELECT MAX(created_at) FROM post_events WHERE subject = $1")
            .bind(slow_subject(user_id))
            .fetch_one(&self.pool)
            .await
            .map_err(StorageError::new)
    }

    async fn record_post(
        &self,
        user_id: UserId,
        addr: &Address,
        client: Option<&ClientString>,
        target: Option<PostRef>,
        at: OffsetDateTime,
    ) -> StorageResult<()> {
        let client = client.map(|c| c.as_str().to_owned());
        let topic_id = target.and_then(|t| t.topic_id()).map(|id| id.as_uuid());
        let comment_id = target.and_then(|t| t.comment_id()).map(|id| id.as_uuid());
        let mut tx = self.pool.begin().await.map_err(StorageError::new)?;
        sqlx::query(
            "INSERT INTO post_events \
             (subject, kind, user_id, client, topic_id, comment_id, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(rate_subject(addr))
        .bind("rate")
        .bind(user_id.as_uuid())
        .bind(client.as_deref())
        .bind(topic_id)
        .bind(comment_id)
        .bind(at)
        .execute(&mut *tx)
        .await
        .map_err(StorageError::new)?;
        sqlx::query(
            "INSERT INTO post_events \
             (subject, kind, user_id, client, topic_id, comment_id, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(slow_subject(user_id))
        .bind("slow")
        .bind(user_id.as_uuid())
        .bind(client.as_deref())
        .bind(topic_id)
        .bind(comment_id)
        .bind(at)
        .execute(&mut *tx)
        .await
        .map_err(StorageError::new)?;
        tx.commit().await.map_err(StorageError::new)?;
        Ok(())
    }

    async fn refs_from_address_since(
        &self,
        addr: &Address,
        since: OffsetDateTime,
    ) -> StorageResult<Vec<PostRef>> {
        let rows = sqlx::query_as::<_, TargetRow>(
            "SELECT topic_id, comment_id FROM post_events \
             WHERE subject = $1 AND created_at >= $2 \
             AND (topic_id IS NOT NULL OR comment_id IS NOT NULL) \
             ORDER BY created_at DESC",
        )
        .bind(rate_subject(addr))
        .bind(since)
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(rows
            .into_iter()
            .filter_map(|row| {
                PostRef::from_parts(
                    row.topic_id.map(TopicId::new),
                    row.comment_id.map(CommentId::new),
                )
            })
            .collect())
    }

    async fn record_sign_in_failure(
        &self,
        username: &str,
        addr: &Address,
        at: OffsetDateTime,
    ) -> StorageResult<()> {
        sqlx::query(
            "INSERT INTO sign_in_failures (username, addr, created_at) VALUES ($1, $2, $3)",
        )
        .bind(username)
        .bind(addr.as_str())
        .bind(at)
        .execute(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(())
    }

    async fn count_sign_in_failures(
        &self,
        username: &str,
        addr: &Address,
        since: OffsetDateTime,
    ) -> StorageResult<u64> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sign_in_failures \
             WHERE username = $1 AND addr = $2 AND created_at >= $3",
        )
        .bind(username)
        .bind(addr.as_str())
        .bind(since)
        .fetch_one(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(count as u64)
    }

    async fn clear_sign_in_failures(&self, username: &str) -> StorageResult<()> {
        sqlx::query("DELETE FROM sign_in_failures WHERE username = $1")
            .bind(username)
            .execute(&self.pool)
            .await
            .map_err(StorageError::new)?;
        Ok(())
    }

    async fn has_seen_address(&self, user_id: UserId, addr: &Address) -> StorageResult<bool> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM known_addresses WHERE user_id = $1 AND addr = $2",
        )
        .bind(user_id.as_uuid())
        .bind(addr.as_str())
        .fetch_one(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(count > 0)
    }

    async fn remember_address(
        &self,
        user_id: UserId,
        addr: &Address,
        at: OffsetDateTime,
    ) -> StorageResult<()> {
        sqlx::query(
            "INSERT INTO known_addresses (user_id, addr, first_seen) VALUES ($1, $2, $3) \
             ON CONFLICT (user_id, addr) DO NOTHING",
        )
        .bind(user_id.as_uuid())
        .bind(addr.as_str())
        .bind(at)
        .execute(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(())
    }

    async fn posts_from_address(
        &self,
        addr: &Address,
        page: Page,
    ) -> StorageResult<Vec<AddressPost>> {
        let rows = sqlx::query_as::<_, AddressPostRow>(
            "SELECT user_id, client, created_at FROM post_events \
             WHERE subject = $1 AND user_id IS NOT NULL \
             ORDER BY created_at DESC LIMIT $2 OFFSET $3",
        )
        .bind(rate_subject(addr))
        .bind(page.limit() as i64)
        .bind(page.offset() as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(rows
            .into_iter()
            .map(|row| {
                AddressPost::new(
                    UserId::new(row.user_id),
                    addr.clone(),
                    row.client.and_then(|c| ClientString::parse(&c).ok()),
                    row.created_at,
                )
            })
            .collect())
    }

    async fn count_posts_from_address(&self, addr: &Address) -> StorageResult<u64> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM post_events WHERE subject = $1 AND user_id IS NOT NULL",
        )
        .bind(rate_subject(addr))
        .fetch_one(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(count as u64)
    }
}
