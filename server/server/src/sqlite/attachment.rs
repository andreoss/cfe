use crate::sqlite::conn::Db;
use crate::sqlite::topic::{read_time, read_uuid, time_to_value, try_count, uuid_value};
use app::{AttachmentRepository, StorageError, StorageResult};
use domain::{Attachment, AttachmentId, ImageFormat, TopicId, UserId};
use rusqlite::Row;
use rusqlite::types::Value;
use time::OffsetDateTime;

pub struct SqliteAttachmentRepository {
    db: Db,
}

impl SqliteAttachmentRepository {
    pub fn new(db: Db) -> Self {
        Self { db }
    }
}

const ATTACHMENT_COLUMNS: &str = "id, topic_id, content_type, bytes, uploaded_by, uploaded_at";

struct AttachmentRow {
    id: uuid::Uuid,
    topic_id: uuid::Uuid,
    content_type: String,
    bytes: Vec<u8>,
    uploaded_by: uuid::Uuid,
    uploaded_at: OffsetDateTime,
}

fn attachment_row(row: &Row) -> AttachmentRow {
    AttachmentRow {
        id: read_uuid(row, 0),
        topic_id: read_uuid(row, 1),
        content_type: row.get(2).expect("read content type"),
        bytes: row.get(3).expect("read bytes"),
        uploaded_by: read_uuid(row, 4),
        uploaded_at: read_time(row, 5),
    }
}

fn to_attachment(row: AttachmentRow) -> Option<Attachment> {
    let format = ImageFormat::parse(&row.content_type)?;
    Some(Attachment::from_parts(
        AttachmentId::new(row.id),
        TopicId::new(row.topic_id),
        format,
        row.bytes,
        UserId::new(row.uploaded_by),
        row.uploaded_at,
    ))
}

async fn load_attachments(
    db: &Db,
    sql: String,
    params: Vec<Value>,
) -> StorageResult<Vec<Attachment>> {
    let rows: Vec<AttachmentRow> = db
        .try_call(move |conn| {
            let mut stmt = conn.prepare(&sql).map_err(StorageError::new)?;
            let mapped = stmt
                .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                    Ok(attachment_row(row))
                })
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
    Ok(rows.into_iter().filter_map(to_attachment).collect())
}

#[async_trait::async_trait]
impl AttachmentRepository for SqliteAttachmentRepository {
    async fn save(&self, attachment: &Attachment) -> StorageResult<()> {
        let params = vec![
            uuid_value(attachment.id().as_uuid()),
            uuid_value(attachment.topic_id().as_uuid()),
            Value::Text(attachment.format().content_type().to_owned()),
            Value::Blob(attachment.bytes().to_vec()),
            uuid_value(attachment.uploaded_by().as_uuid()),
            time_to_value(attachment.uploaded_at()),
        ];
        self.db
            .try_execute(
                "INSERT INTO attachments \
                 (id, topic_id, content_type, bytes, uploaded_by, uploaded_at) \
                 VALUES (?, ?, ?, ?, ?, ?)",
                params,
            )
            .await
    }

    async fn find(&self, id: AttachmentId) -> StorageResult<Option<Attachment>> {
        Ok(load_attachments(
            &self.db,
            format!("SELECT {ATTACHMENT_COLUMNS} FROM attachments WHERE id = ?"),
            vec![uuid_value(id.as_uuid())],
        )
        .await?
        .into_iter()
        .next())
    }

    async fn list_for(&self, topic_id: TopicId) -> StorageResult<Vec<Attachment>> {
        load_attachments(
            &self.db,
            format!(
                "SELECT {ATTACHMENT_COLUMNS} FROM attachments \
                 WHERE topic_id = ? ORDER BY uploaded_at ASC"
            ),
            vec![uuid_value(topic_id.as_uuid())],
        )
        .await
    }

    async fn count_for(&self, topic_id: TopicId) -> StorageResult<u64> {
        try_count(
            &self.db,
            "SELECT COUNT(*) FROM attachments WHERE topic_id = ?",
            vec![uuid_value(topic_id.as_uuid())],
        )
        .await
    }

    async fn delete(&self, id: AttachmentId) -> StorageResult<()> {
        self.db
            .try_execute(
                "DELETE FROM attachments WHERE id = ?",
                vec![uuid_value(id.as_uuid())],
            )
            .await
    }
}
