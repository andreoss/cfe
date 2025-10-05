use crate::sqlite::conn::Db;
use crate::sqlite::topic::{
    limit_value, offset_value, opt_time, opt_uuid, read_opt_time, read_opt_uuid, read_time,
    read_uuid, time_to_value, try_count, uuid_value,
};
use app::{InvitationRepository, StorageError, StorageResult};
use domain::{Invitation, InvitationCode, InvitationId, Page, UserId};
use rusqlite::Row;
use rusqlite::types::Value;
use time::OffsetDateTime;

pub struct SqliteInvitationRepository {
    db: Db,
}

impl SqliteInvitationRepository {
    pub fn new(db: Db) -> Self {
        Self { db }
    }
}

const INVITATION_COLUMNS: &str = "id, code, issuer_id, created_at, expires_at, spent_at, spent_by";

struct InvitationRow {
    id: uuid::Uuid,
    code: String,
    issuer_id: uuid::Uuid,
    created_at: OffsetDateTime,
    expires_at: OffsetDateTime,
    spent_at: Option<OffsetDateTime>,
    spent_by: Option<uuid::Uuid>,
}

fn invitation_row(row: &Row) -> InvitationRow {
    InvitationRow {
        id: read_uuid(row, 0),
        code: row.get(1).expect("read code"),
        issuer_id: read_uuid(row, 2),
        created_at: read_time(row, 3),
        expires_at: read_time(row, 4),
        spent_at: read_opt_time(row, 5),
        spent_by: read_opt_uuid(row, 6),
    }
}

fn to_invitation(row: InvitationRow) -> Option<Invitation> {
    InvitationCode::parse(&row.code).ok().map(|code| {
        Invitation::from_parts(
            InvitationId::new(row.id),
            code,
            UserId::new(row.issuer_id),
            row.created_at,
            row.expires_at,
            row.spent_at,
            row.spent_by.map(UserId::new),
        )
    })
}

async fn load_invitations(
    db: &Db,
    sql: String,
    params: Vec<Value>,
) -> StorageResult<Vec<Invitation>> {
    let rows: Vec<InvitationRow> = db
        .try_call(move |conn| {
            let mut stmt = conn.prepare(&sql).map_err(StorageError::new)?;
            let mapped = stmt
                .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                    Ok(invitation_row(row))
                })
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
    Ok(rows.into_iter().filter_map(to_invitation).collect())
}

#[async_trait::async_trait]
impl InvitationRepository for SqliteInvitationRepository {
    async fn save(&self, invitation: &Invitation) -> StorageResult<()> {
        let params = vec![
            uuid_value(invitation.id().as_uuid()),
            Value::Text(invitation.code().as_str().to_owned()),
            uuid_value(invitation.issuer_id().as_uuid()),
            time_to_value(invitation.created_at()),
            time_to_value(invitation.expires_at()),
            opt_time(invitation.spent_at()),
            opt_uuid(invitation.spent_by().map(|by| by.as_uuid())),
        ];
        self.db
            .try_execute(
                "INSERT INTO invitations \
                 (id, code, issuer_id, created_at, expires_at, spent_at, spent_by) \
                 VALUES (?, ?, ?, ?, ?, ?, ?) \
                 ON CONFLICT (id) DO UPDATE SET code = EXCLUDED.code, \
                 issuer_id = EXCLUDED.issuer_id, created_at = EXCLUDED.created_at, \
                 expires_at = EXCLUDED.expires_at, spent_at = EXCLUDED.spent_at, \
                 spent_by = EXCLUDED.spent_by",
                params,
            )
            .await
    }

    async fn claim(&self, id: InvitationId, at: OffsetDateTime) -> StorageResult<bool> {
        let params = [time_to_value(at), uuid_value(id.as_uuid())];
        let changed: usize = self
            .db
            .try_call(move |conn| {
                conn.execute(
                    "UPDATE invitations SET spent_at = ? WHERE id = ? AND spent_at IS NULL",
                    rusqlite::params_from_iter(params.iter()),
                )
                .map_err(StorageError::new)
            })
            .await?;
        Ok(changed == 1)
    }

    async fn attribute(&self, id: InvitationId, by: UserId) -> StorageResult<()> {
        self.db
            .try_execute(
                "UPDATE invitations SET spent_by = ? WHERE id = ?",
                vec![uuid_value(by.as_uuid()), uuid_value(id.as_uuid())],
            )
            .await
    }

    async fn release(&self, id: InvitationId) -> StorageResult<()> {
        self.db
            .try_execute(
                "UPDATE invitations SET spent_at = NULL, spent_by = NULL WHERE id = ?",
                vec![uuid_value(id.as_uuid())],
            )
            .await
    }

    async fn find_by_code(&self, code: &InvitationCode) -> StorageResult<Option<Invitation>> {
        Ok(load_invitations(
            &self.db,
            format!("SELECT {INVITATION_COLUMNS} FROM invitations WHERE code = ?"),
            vec![Value::Text(code.as_str().to_owned())],
        )
        .await?
        .into_iter()
        .next())
    }

    async fn list_by_issuer(
        &self,
        issuer_id: UserId,
        page: Page,
    ) -> StorageResult<Vec<Invitation>> {
        load_invitations(
            &self.db,
            format!(
                "SELECT {INVITATION_COLUMNS} FROM invitations WHERE issuer_id = ? \
                 ORDER BY created_at DESC LIMIT ? OFFSET ?"
            ),
            vec![
                uuid_value(issuer_id.as_uuid()),
                limit_value(page),
                offset_value(page),
            ],
        )
        .await
    }

    async fn count_by_issuer(&self, issuer_id: UserId) -> StorageResult<u64> {
        try_count(
            &self.db,
            "SELECT COUNT(*) FROM invitations WHERE issuer_id = ?",
            vec![uuid_value(issuer_id.as_uuid())],
        )
        .await
    }

    async fn count_outstanding(
        &self,
        issuer_id: UserId,
        now: OffsetDateTime,
    ) -> StorageResult<u64> {
        try_count(
            &self.db,
            "SELECT COUNT(*) FROM invitations \
             WHERE issuer_id = ? AND spent_at IS NULL AND expires_at > ?",
            vec![uuid_value(issuer_id.as_uuid()), time_to_value(now)],
        )
        .await
    }
}
