use crate::sqlite::conn::Db;
use crate::sqlite::topic::{
    limit_value, offset_value, opt_time, read_opt_time, read_time, read_uuid, time_to_value,
    try_count, uuid_value,
};
use app::{NotificationRepository, StorageError, StorageResult};
use domain::{CommentId, Notification, NotificationId, NotificationKind, Page, TopicId, UserId};
use rusqlite::Row;
use rusqlite::types::Value;
use time::OffsetDateTime;

pub struct SqliteNotificationRepository {
    db: Db,
}

impl SqliteNotificationRepository {
    pub fn new(db: Db) -> Self {
        Self { db }
    }
}

const NOTIFICATION_COLUMNS: &str =
    "id, recipient_id, actor_id, topic_id, comment_id, created_at, read_at, kind";

struct NotificationRow {
    id: uuid::Uuid,
    recipient_id: uuid::Uuid,
    actor_id: uuid::Uuid,
    topic_id: uuid::Uuid,
    comment_id: uuid::Uuid,
    created_at: OffsetDateTime,
    read_at: Option<OffsetDateTime>,
    kind: String,
}

fn notification_row(row: &Row) -> NotificationRow {
    NotificationRow {
        id: read_uuid(row, 0),
        recipient_id: read_uuid(row, 1),
        actor_id: read_uuid(row, 2),
        topic_id: read_uuid(row, 3),
        comment_id: read_uuid(row, 4),
        created_at: read_time(row, 5),
        read_at: read_opt_time(row, 6),
        kind: row.get(7).expect("read kind"),
    }
}

fn to_notification(row: NotificationRow) -> Notification {
    Notification::from_parts(
        NotificationId::new(row.id),
        UserId::new(row.recipient_id),
        UserId::new(row.actor_id),
        TopicId::new(row.topic_id),
        CommentId::new(row.comment_id),
        row.created_at,
        row.read_at,
    )
    .of_kind(NotificationKind::parse(&row.kind).unwrap_or_default())
}

async fn load_notifications(
    db: &Db,
    sql: String,
    params: Vec<Value>,
) -> StorageResult<Vec<Notification>> {
    let rows: Vec<NotificationRow> = db
        .try_call(move |conn| {
            let mut stmt = conn.prepare(&sql).map_err(StorageError::new)?;
            let mapped = stmt
                .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                    Ok(notification_row(row))
                })
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
    Ok(rows.into_iter().map(to_notification).collect())
}

#[async_trait::async_trait]
impl NotificationRepository for SqliteNotificationRepository {
    async fn save(&self, notification: &Notification) -> StorageResult<()> {
        let params = vec![
            uuid_value(notification.id().as_uuid()),
            uuid_value(notification.recipient_id().as_uuid()),
            uuid_value(notification.actor_id().as_uuid()),
            uuid_value(notification.topic_id().as_uuid()),
            uuid_value(notification.comment_id().as_uuid()),
            time_to_value(notification.created_at()),
            Value::Text(notification.kind().as_str().to_owned()),
        ];
        self.db
            .try_execute(
                "INSERT INTO notifications \
                 (id, recipient_id, actor_id, topic_id, comment_id, created_at, kind) \
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
                params,
            )
            .await
    }

    async fn update(&self, notification: &Notification) -> StorageResult<()> {
        let params = vec![
            opt_time(notification.read_at()),
            uuid_value(notification.id().as_uuid()),
        ];
        self.db
            .try_execute("UPDATE notifications SET read_at = ? WHERE id = ?", params)
            .await
    }

    async fn find_by_id(&self, id: NotificationId) -> StorageResult<Option<Notification>> {
        Ok(load_notifications(
            &self.db,
            format!("SELECT {NOTIFICATION_COLUMNS} FROM notifications WHERE id = ?"),
            vec![uuid_value(id.as_uuid())],
        )
        .await?
        .into_iter()
        .next())
    }

    async fn list_by_recipient(
        &self,
        recipient_id: UserId,
        page: Page,
    ) -> StorageResult<Vec<Notification>> {
        load_notifications(
            &self.db,
            format!(
                "SELECT {NOTIFICATION_COLUMNS} FROM notifications \
                 WHERE recipient_id = ? ORDER BY created_at DESC LIMIT ? OFFSET ?"
            ),
            vec![
                uuid_value(recipient_id.as_uuid()),
                limit_value(page),
                offset_value(page),
            ],
        )
        .await
    }

    async fn count_by_recipient(&self, recipient_id: UserId) -> StorageResult<u64> {
        try_count(
            &self.db,
            "SELECT COUNT(*) FROM notifications WHERE recipient_id = ?",
            vec![uuid_value(recipient_id.as_uuid())],
        )
        .await
    }

    async fn count_unread(&self, recipient_id: UserId) -> StorageResult<u64> {
        try_count(
            &self.db,
            "SELECT COUNT(*) FROM notifications WHERE recipient_id = ? AND read_at IS NULL",
            vec![uuid_value(recipient_id.as_uuid())],
        )
        .await
    }
}
