use crate::sqlite::comment::{COMMENT_COLUMNS, CommentRow, comment_row, to_comment};
use crate::sqlite::conn::Db;
use crate::sqlite::topic::{TOPIC_COLUMNS, TopicRow, to_topic, topic_row, try_tags_for};
use app::{ActivityRepository, StorageError, StorageResult};
use domain::ContentItem;
use rusqlite::types::Value;
use time::OffsetDateTime;

pub struct SqliteActivityRepository {
    db: Db,
}

impl SqliteActivityRepository {
    pub fn new(db: Db) -> Self {
        Self { db }
    }
}

#[async_trait::async_trait]
impl ActivityRepository for SqliteActivityRepository {
    async fn recent(&self, limit: u32) -> StorageResult<Vec<ContentItem>> {
        let bound = limit as i64;
        let topic_sql = format!(
            "SELECT {TOPIC_COLUMNS} FROM topics \
             WHERE deleted_at IS NULL ORDER BY created_at DESC LIMIT ?"
        );
        let topic_rows: Vec<TopicRow> = self
            .db
            .try_call(move |conn| {
                let mut stmt = conn.prepare(&topic_sql).map_err(StorageError::new)?;
                let mapped = stmt
                    .query_map([Value::Integer(bound)], |row| Ok(topic_row(row)))
                    .map_err(StorageError::new)?;
                let mut out = Vec::new();
                for row in mapped {
                    out.push(row.map_err(StorageError::new)?);
                }
                Ok(out)
            })
            .await?;

        let comment_sql = format!(
            "SELECT {COMMENT_COLUMNS} FROM comments \
             WHERE deleted_at IS NULL ORDER BY created_at DESC LIMIT ?"
        );
        let comment_rows: Vec<CommentRow> = self
            .db
            .try_call(move |conn| {
                let mut stmt = conn.prepare(&comment_sql).map_err(StorageError::new)?;
                let mapped = stmt
                    .query_map([Value::Integer(bound)], |row| Ok(comment_row(row)))
                    .map_err(StorageError::new)?;
                let mut out = Vec::new();
                for row in mapped {
                    out.push(row.map_err(StorageError::new)?);
                }
                Ok(out)
            })
            .await?;

        let mut dated: Vec<(OffsetDateTime, ContentItem)> = Vec::new();
        for row in topic_rows {
            let created_at = row.created_at;
            let tags = try_tags_for(&self.db, row.id).await?;
            dated.push((created_at, ContentItem::Topic(to_topic(row, tags))));
        }
        for row in comment_rows {
            let created_at = row.created_at;
            dated.push((created_at, ContentItem::Comment(to_comment(row))));
        }
        Ok(crate::ranking::newest_first(dated, limit))
    }
}
