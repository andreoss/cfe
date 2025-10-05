use crate::sqlite::conn::Db;
use crate::sqlite::topic::{
    limit_value, offset_value, read_time, read_uuid, tagged_columns, time_to_value, try_count,
    try_load_topics, uuid_value,
};
use app::{StorageError, StorageResult, WatchRepository};
use domain::{Page, Topic, TopicId, UserId, Watch};
use rusqlite::types::Value;

pub struct SqliteWatchRepository {
    db: Db,
}

impl SqliteWatchRepository {
    pub fn new(db: Db) -> Self {
        Self { db }
    }
}

#[async_trait::async_trait]
impl WatchRepository for SqliteWatchRepository {
    async fn save(&self, watch: &Watch) -> StorageResult<()> {
        let params = vec![
            uuid_value(watch.user_id().as_uuid()),
            uuid_value(watch.topic_id().as_uuid()),
            time_to_value(watch.created_at()),
        ];
        self.db
            .try_execute(
                "INSERT INTO watches (user_id, topic_id, created_at) VALUES (?, ?, ?) \
                 ON CONFLICT (user_id, topic_id) DO NOTHING",
                params,
            )
            .await
    }

    async fn delete(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<()> {
        self.db
            .try_execute(
                "DELETE FROM watches WHERE user_id = ? AND topic_id = ?",
                vec![
                    uuid_value(user_id.as_uuid()),
                    uuid_value(topic_id.as_uuid()),
                ],
            )
            .await
    }

    async fn find(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<Option<Watch>> {
        let params = [
            uuid_value(user_id.as_uuid()),
            uuid_value(topic_id.as_uuid()),
        ];
        let found: Vec<Watch> = self
            .db
            .try_call(move |conn| {
                let mut stmt = conn
                    .prepare(
                        "SELECT user_id, topic_id, created_at FROM watches \
                         WHERE user_id = ? AND topic_id = ?",
                    )
                    .map_err(StorageError::new)?;
                let mapped = stmt
                    .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                        Ok(Watch::new(
                            UserId::new(read_uuid(row, 0)),
                            TopicId::new(read_uuid(row, 1)),
                            read_time(row, 2),
                        ))
                    })
                    .map_err(StorageError::new)?;
                let mut out = Vec::new();
                for row in mapped {
                    out.push(row.map_err(StorageError::new)?);
                }
                Ok(out)
            })
            .await?;
        Ok(found.into_iter().next())
    }

    async fn watchers(&self, topic_id: TopicId) -> StorageResult<Vec<UserId>> {
        let params = [uuid_value(topic_id.as_uuid())];
        self.db
            .try_call(move |conn| {
                let mut stmt = conn
                    .prepare("SELECT user_id FROM watches WHERE topic_id = ? ORDER BY created_at")
                    .map_err(StorageError::new)?;
                let mapped = stmt
                    .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                        Ok(UserId::new(read_uuid(row, 0)))
                    })
                    .map_err(StorageError::new)?;
                let mut out = Vec::new();
                for row in mapped {
                    out.push(row.map_err(StorageError::new)?);
                }
                Ok(out)
            })
            .await
    }

    async fn list_topics(&self, user_id: UserId, page: Page) -> StorageResult<Vec<Topic>> {
        let columns = tagged_columns();
        let sql = format!(
            "SELECT {columns} FROM watches w JOIN topics t ON t.id = w.topic_id \
             WHERE w.user_id = ? AND t.deleted_at IS NULL \
             ORDER BY w.created_at DESC LIMIT ? OFFSET ?"
        );
        let params: Vec<Value> = vec![
            uuid_value(user_id.as_uuid()),
            limit_value(page),
            offset_value(page),
        ];
        try_load_topics(&self.db, sql, params).await
    }

    async fn count_topics(&self, user_id: UserId) -> StorageResult<u64> {
        try_count(
            &self.db,
            "SELECT COUNT(*) FROM watches w JOIN topics t ON t.id = w.topic_id \
             WHERE w.user_id = ? AND t.deleted_at IS NULL",
            vec![uuid_value(user_id.as_uuid())],
        )
        .await
    }
}
