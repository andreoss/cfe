use crate::sqlite::conn::Db;
use crate::sqlite::topic::{read_time, read_uuid, time_to_value, uuid_value};
use app::{SessionRepository, StorageError, StorageResult};
use domain::{Session, SessionId, SessionToken, UserId};
use rusqlite::Row;
use rusqlite::types::Value;
use time::OffsetDateTime;

pub struct SqliteSessionRepository {
    db: Db,
}

impl SqliteSessionRepository {
    pub fn new(db: Db) -> Self {
        Self { db }
    }
}

const SESSION_COLUMNS: &str = "id, user_id, token, expires_at";

struct SessionRow {
    id: uuid::Uuid,
    user_id: uuid::Uuid,
    token: String,
    expires_at: OffsetDateTime,
}

fn session_row(row: &Row) -> SessionRow {
    SessionRow {
        id: read_uuid(row, 0),
        user_id: read_uuid(row, 1),
        token: row.get(2).expect("read token"),
        expires_at: read_time(row, 3),
    }
}

fn to_session(row: SessionRow) -> Session {
    Session::new(
        SessionId::new(row.id),
        UserId::new(row.user_id),
        SessionToken::parse(&row.token).expect("stored token is valid"),
        row.expires_at,
    )
}

async fn load_sessions(db: &Db, sql: String, params: Vec<Value>) -> StorageResult<Vec<Session>> {
    let rows: Vec<SessionRow> = db
        .try_call(move |conn| {
            let mut stmt = conn.prepare(&sql).map_err(StorageError::new)?;
            let mapped = stmt
                .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                    Ok(session_row(row))
                })
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
    Ok(rows.into_iter().map(to_session).collect())
}

#[async_trait::async_trait]
impl SessionRepository for SqliteSessionRepository {
    async fn save(&self, session: &Session) -> StorageResult<()> {
        let params = vec![
            uuid_value(session.id().as_uuid()),
            uuid_value(session.user_id().as_uuid()),
            Value::Text(session.token().as_str().to_owned()),
            time_to_value(session.expires_at()),
        ];
        self.db
            .try_execute(
                "INSERT INTO sessions (id, user_id, token, expires_at) VALUES (?, ?, ?, ?)",
                params,
            )
            .await
    }

    async fn find_by_token(&self, token: &SessionToken) -> StorageResult<Option<Session>> {
        Ok(load_sessions(
            &self.db,
            format!("SELECT {SESSION_COLUMNS} FROM sessions WHERE token = ?"),
            vec![Value::Text(token.as_str().to_owned())],
        )
        .await?
        .into_iter()
        .next())
    }

    async fn touch(&self, id: SessionId, new_expiry: OffsetDateTime) -> StorageResult<()> {
        self.db
            .try_execute(
                "UPDATE sessions SET expires_at = ? WHERE id = ?",
                vec![time_to_value(new_expiry), uuid_value(id.as_uuid())],
            )
            .await
    }

    async fn delete(&self, id: SessionId) -> StorageResult<()> {
        self.db
            .try_execute(
                "DELETE FROM sessions WHERE id = ?",
                vec![uuid_value(id.as_uuid())],
            )
            .await
    }

    async fn delete_for_user(&self, user_id: UserId) -> StorageResult<()> {
        self.db
            .try_execute(
                "DELETE FROM sessions WHERE user_id = ?",
                vec![uuid_value(user_id.as_uuid())],
            )
            .await
    }
}
