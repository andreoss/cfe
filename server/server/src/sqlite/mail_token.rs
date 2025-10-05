use crate::sqlite::conn::Db;
use crate::sqlite::topic::{
    opt_text, opt_time, read_opt_time, read_time, read_uuid, time_to_value, uuid_value,
};
use app::{MailTokenRepository, StorageError, StorageResult};
use domain::{MailToken, MailTokenId, TokenPurpose, UserId};
use rusqlite::Row;
use rusqlite::types::Value;
use time::OffsetDateTime;

pub struct SqliteMailTokenRepository {
    db: Db,
}

impl SqliteMailTokenRepository {
    pub fn new(db: Db) -> Self {
        Self { db }
    }
}

const MAIL_TOKEN_COLUMNS: &str = "id, user_id, purpose, digest, payload, expires_at, redeemed_at";

struct MailTokenRow {
    id: uuid::Uuid,
    user_id: uuid::Uuid,
    purpose: String,
    digest: String,
    payload: Option<String>,
    expires_at: OffsetDateTime,
    redeemed_at: Option<OffsetDateTime>,
}

fn mail_token_row(row: &Row) -> MailTokenRow {
    MailTokenRow {
        id: read_uuid(row, 0),
        user_id: read_uuid(row, 1),
        purpose: row.get(2).expect("read purpose"),
        digest: row.get(3).expect("read digest"),
        payload: row.get(4).expect("read payload"),
        expires_at: read_time(row, 5),
        redeemed_at: read_opt_time(row, 6),
    }
}

fn to_token(row: MailTokenRow) -> MailToken {
    MailToken::from_parts(
        MailTokenId::new(row.id),
        UserId::new(row.user_id),
        TokenPurpose::parse(&row.purpose).expect("stored purpose is valid"),
        row.digest,
        row.payload,
        row.expires_at,
        row.redeemed_at,
    )
}

async fn load_tokens(db: &Db, sql: String, params: Vec<Value>) -> StorageResult<Vec<MailToken>> {
    let rows: Vec<MailTokenRow> = db
        .try_call(move |conn| {
            let mut stmt = conn.prepare(&sql).map_err(StorageError::new)?;
            let mapped = stmt
                .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                    Ok(mail_token_row(row))
                })
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
    Ok(rows.into_iter().map(to_token).collect())
}

#[async_trait::async_trait]
impl MailTokenRepository for SqliteMailTokenRepository {
    async fn save(&self, token: &MailToken) -> StorageResult<()> {
        let params = vec![
            uuid_value(token.id().as_uuid()),
            uuid_value(token.user_id().as_uuid()),
            Value::Text(token.purpose().as_str().to_owned()),
            Value::Text(token.digest().to_owned()),
            opt_text(token.payload()),
            time_to_value(token.expires_at()),
            opt_time(token.redeemed_at()),
        ];
        self.db
            .try_execute(
                "INSERT INTO mail_tokens \
                 (id, user_id, purpose, digest, payload, expires_at, redeemed_at) \
                 VALUES (?, ?, ?, ?, ?, ?, ?) \
                 ON CONFLICT (id) DO UPDATE SET redeemed_at = EXCLUDED.redeemed_at",
                params,
            )
            .await
    }

    async fn find_by_digest(&self, digest: &str) -> StorageResult<Option<MailToken>> {
        Ok(load_tokens(
            &self.db,
            format!("SELECT {MAIL_TOKEN_COLUMNS} FROM mail_tokens WHERE digest = ?"),
            vec![Value::Text(digest.to_owned())],
        )
        .await?
        .into_iter()
        .next())
    }
}
