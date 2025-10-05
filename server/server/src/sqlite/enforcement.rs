use crate::sqlite::conn::Db;
use crate::sqlite::topic::{
    bool_value, opt_time, opt_uuid, read_opt_time, read_opt_uuid, read_time, read_uuid,
    time_to_value, uuid_value,
};
use app::{EnforcementRepository, StorageError, StorageResult};
use domain::{Ban, Reason, UserId, Warning, WarningId};
use rusqlite::Row;
use rusqlite::types::Value;
use time::OffsetDateTime;

pub struct SqliteEnforcementRepository {
    db: Db,
}

impl SqliteEnforcementRepository {
    pub fn new(db: Db) -> Self {
        Self { db }
    }
}

fn stored_moderator(id: UserId) -> Value {
    if id.is_scheduled_work() {
        opt_uuid(None)
    } else {
        opt_uuid(Some(id.as_uuid()))
    }
}

fn ban_row(
    row: &Row,
) -> (
    Option<uuid::Uuid>,
    String,
    OffsetDateTime,
    Option<OffsetDateTime>,
) {
    (
        read_opt_uuid(row, 0),
        row.get(1).expect("read reason"),
        read_time(row, 2),
        read_opt_time(row, 3),
    )
}

fn warning_row(
    row: &Row,
) -> (
    uuid::Uuid,
    uuid::Uuid,
    uuid::Uuid,
    String,
    OffsetDateTime,
    bool,
) {
    (
        read_uuid(row, 0),
        read_uuid(row, 1),
        read_uuid(row, 2),
        row.get(3).expect("read reason"),
        read_time(row, 4),
        row.get(5).expect("read acknowledged"),
    )
}

async fn load<T, F>(db: &Db, f: F) -> StorageResult<Vec<T>>
where
    T: Send + 'static,
    F: FnOnce(&rusqlite::Connection) -> StorageResult<Vec<T>> + Send + 'static,
{
    db.try_call(f).await
}

#[async_trait::async_trait]
impl EnforcementRepository for SqliteEnforcementRepository {
    async fn save_ban(&self, user_id: UserId, ban: &Ban) -> StorageResult<()> {
        self.db
            .try_execute(
                "INSERT INTO bans (user_id, moderator_id, reason, banned_at, until) \
                 VALUES (?, ?, ?, ?, ?) \
                 ON CONFLICT (user_id) DO UPDATE SET moderator_id = EXCLUDED.moderator_id, \
                 reason = EXCLUDED.reason, banned_at = EXCLUDED.banned_at, until = EXCLUDED.until",
                vec![
                    uuid_value(user_id.as_uuid()),
                    stored_moderator(ban.moderator_id()),
                    Value::Text(ban.reason().as_str().to_owned()),
                    time_to_value(ban.banned_at()),
                    opt_time(ban.until()),
                ],
            )
            .await
    }

    async fn find_ban(&self, user_id: UserId) -> StorageResult<Option<Ban>> {
        let id = user_id.as_uuid();
        let rows: Vec<_> = load(&self.db, move |conn| {
            let mut stmt = conn
                .prepare(
                    "SELECT moderator_id, reason, banned_at, until FROM bans WHERE user_id = ?",
                )
                .map_err(StorageError::new)?;
            let mapped = stmt
                .query_map([uuid_value(id)], |row| Ok(ban_row(row)))
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
        let Some((moderator_id, reason, banned_at, until)) = rows.into_iter().next() else {
            return Ok(None);
        };
        Ok(Some(Ban::new(
            moderator_id
                .map(UserId::new)
                .unwrap_or_else(UserId::scheduled_work),
            Reason::parse(&reason).expect("stored reason is valid"),
            banned_at,
            until,
        )))
    }

    async fn delete_ban(&self, user_id: UserId) -> StorageResult<()> {
        self.db
            .try_execute(
                "DELETE FROM bans WHERE user_id = ?",
                vec![uuid_value(user_id.as_uuid())],
            )
            .await
    }

    async fn save_warning(&self, warning: &Warning) -> StorageResult<()> {
        self.db
            .try_execute(
                "INSERT INTO warnings (id, user_id, moderator_id, reason, created_at, \
                 acknowledged) VALUES (?, ?, ?, ?, ?, ?) \
                 ON CONFLICT (id) DO UPDATE SET acknowledged = EXCLUDED.acknowledged",
                vec![
                    uuid_value(warning.id().as_uuid()),
                    uuid_value(warning.user_id().as_uuid()),
                    uuid_value(warning.moderator_id().as_uuid()),
                    Value::Text(warning.reason().as_str().to_owned()),
                    time_to_value(warning.created_at()),
                    bool_value(warning.is_acknowledged()),
                ],
            )
            .await
    }

    async fn list_warnings(&self, user_id: UserId) -> StorageResult<Vec<Warning>> {
        let id = user_id.as_uuid();
        let rows: Vec<_> = load(&self.db, move |conn| {
            let mut stmt = conn
                .prepare(
                    "SELECT id, user_id, moderator_id, reason, created_at, acknowledged \
                     FROM warnings WHERE user_id = ? ORDER BY created_at DESC",
                )
                .map_err(StorageError::new)?;
            let mapped = stmt
                .query_map([uuid_value(id)], |row| Ok(warning_row(row)))
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
        Ok(rows
            .into_iter()
            .map(
                |(id, user_id, moderator_id, reason, created_at, acknowledged)| {
                    Warning::from_parts(
                        WarningId::new(id),
                        UserId::new(user_id),
                        UserId::new(moderator_id),
                        Reason::parse(&reason).expect("stored reason is valid"),
                        created_at,
                        acknowledged,
                    )
                },
            )
            .collect())
    }

    async fn save_ignore(&self, user_id: UserId, ignored_id: UserId) -> StorageResult<()> {
        self.db
            .try_execute(
                "INSERT INTO ignores (user_id, ignored_id) VALUES (?, ?) \
                 ON CONFLICT (user_id, ignored_id) DO NOTHING",
                vec![
                    uuid_value(user_id.as_uuid()),
                    uuid_value(ignored_id.as_uuid()),
                ],
            )
            .await
    }

    async fn delete_ignore(&self, user_id: UserId, ignored_id: UserId) -> StorageResult<()> {
        self.db
            .try_execute(
                "DELETE FROM ignores WHERE user_id = ? AND ignored_id = ?",
                vec![
                    uuid_value(user_id.as_uuid()),
                    uuid_value(ignored_id.as_uuid()),
                ],
            )
            .await
    }

    async fn list_ignored(&self, user_id: UserId) -> StorageResult<Vec<UserId>> {
        let id = user_id.as_uuid();
        let rows: Vec<uuid::Uuid> = load(&self.db, move |conn| {
            let mut stmt = conn
                .prepare("SELECT ignored_id FROM ignores WHERE user_id = ?")
                .map_err(StorageError::new)?;
            let mapped = stmt
                .query_map([uuid_value(id)], |row| Ok(read_uuid(row, 0)))
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
        Ok(rows.into_iter().map(UserId::new).collect())
    }
}
