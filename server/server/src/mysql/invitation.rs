use app::{InvitationRepository, StorageError, StorageResult};
use domain::{Invitation, InvitationCode, InvitationId, Page, UserId};
use sqlx::{FromRow, MySqlPool};
use time::OffsetDateTime;

pub struct MySqlInvitationRepository {
    pool: MySqlPool,
}

impl MySqlInvitationRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct InvitationRow {
    id: uuid::Uuid,
    code: String,
    issuer_id: uuid::Uuid,
    created_at: OffsetDateTime,
    expires_at: OffsetDateTime,
    spent_at: Option<OffsetDateTime>,
    spent_by: Option<uuid::Uuid>,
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

#[async_trait::async_trait]
impl InvitationRepository for MySqlInvitationRepository {
    async fn save(&self, invitation: &Invitation) -> StorageResult<()> {
        sqlx::query(
            "INSERT INTO invitations \
             (id, code, issuer_id, created_at, expires_at, spent_at, spent_by) \
             VALUES (?, ?, ?, ?, ?, ?, ?) \
             ON DUPLICATE KEY UPDATE code = VALUES(code), issuer_id = VALUES(issuer_id), \
             created_at = VALUES(created_at), expires_at = VALUES(expires_at), \
             spent_at = VALUES(spent_at), spent_by = VALUES(spent_by)",
        )
        .bind(invitation.id().as_uuid())
        .bind(invitation.code().as_str())
        .bind(invitation.issuer_id().as_uuid())
        .bind(invitation.created_at())
        .bind(invitation.expires_at())
        .bind(invitation.spent_at())
        .bind(invitation.spent_by().map(|u| u.as_uuid()))
        .execute(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(())
    }

    async fn claim(&self, id: InvitationId, at: OffsetDateTime) -> StorageResult<bool> {
        let result =
            sqlx::query("UPDATE invitations SET spent_at = ? WHERE id = ? AND spent_at IS NULL")
                .bind(at)
                .bind(id.as_uuid())
                .execute(&self.pool)
                .await
                .map_err(StorageError::new)?;
        Ok(result.rows_affected() == 1)
    }

    async fn attribute(&self, id: InvitationId, by: UserId) -> StorageResult<()> {
        sqlx::query("UPDATE invitations SET spent_by = ? WHERE id = ?")
            .bind(by.as_uuid())
            .bind(id.as_uuid())
            .execute(&self.pool)
            .await
            .map_err(StorageError::new)?;
        Ok(())
    }

    async fn release(&self, id: InvitationId) -> StorageResult<()> {
        sqlx::query("UPDATE invitations SET spent_at = NULL, spent_by = NULL WHERE id = ?")
            .bind(id.as_uuid())
            .execute(&self.pool)
            .await
            .map_err(StorageError::new)?;
        Ok(())
    }

    async fn find_by_code(&self, code: &InvitationCode) -> StorageResult<Option<Invitation>> {
        Ok(sqlx::query_as::<_, InvitationRow>(
            "SELECT id, code, issuer_id, created_at, expires_at, spent_at, spent_by \
             FROM invitations WHERE code = ?",
        )
        .bind(code.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(StorageError::new)?
        .and_then(to_invitation))
    }

    async fn list_by_issuer(
        &self,
        issuer_id: UserId,
        page: Page,
    ) -> StorageResult<Vec<Invitation>> {
        Ok(sqlx::query_as::<_, InvitationRow>(
            "SELECT id, code, issuer_id, created_at, expires_at, spent_at, spent_by \
             FROM invitations WHERE issuer_id = ? ORDER BY created_at DESC LIMIT ? OFFSET ?",
        )
        .bind(issuer_id.as_uuid())
        .bind(page.limit() as i64)
        .bind(page.offset() as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?
        .into_iter()
        .filter_map(to_invitation)
        .collect())
    }

    async fn count_by_issuer(&self, issuer_id: UserId) -> StorageResult<u64> {
        let count =
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM invitations WHERE issuer_id = ?")
                .bind(issuer_id.as_uuid())
                .fetch_one(&self.pool)
                .await
                .map_err(StorageError::new)?;
        Ok(count as u64)
    }

    async fn count_outstanding(
        &self,
        issuer_id: UserId,
        now: OffsetDateTime,
    ) -> StorageResult<u64> {
        let count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM invitations \
             WHERE issuer_id = ? AND spent_at IS NULL AND expires_at > ?",
        )
        .bind(issuer_id.as_uuid())
        .bind(now)
        .fetch_one(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(count as u64)
    }
}
