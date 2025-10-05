use app::{StorageError, StorageResult, VersionRepository};
use domain::{Body, Title, UserId, Version, VersionId, VersionOf};
use sqlx::{FromRow, MySqlPool};
use time::OffsetDateTime;

pub struct MySqlVersionRepository {
    pool: MySqlPool,
}

impl MySqlVersionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct VersionRow {
    id: uuid::Uuid,
    subject_kind: String,
    subject_id: uuid::Uuid,
    title: Option<String>,
    body: String,
    editor_id: uuid::Uuid,
    written_at: OffsetDateTime,
}

fn to_version(row: VersionRow) -> Option<Version> {
    let of = VersionOf::parse(&row.subject_kind).ok()?;
    let title = match &row.title {
        Some(title) => Some(Title::parse(title).ok()?),
        None => None,
    };
    let body = Body::parse(&row.body).ok()?;
    Some(Version::new(
        VersionId::new(row.id),
        of,
        row.subject_id,
        title,
        body,
        UserId::new(row.editor_id),
        row.written_at,
    ))
}

#[async_trait::async_trait]
impl VersionRepository for MySqlVersionRepository {
    async fn save(&self, version: &Version) -> StorageResult<()> {
        sqlx::query(
            "INSERT INTO versions (id, subject_kind, subject_id, title, body, editor_id, \
             written_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(version.id().as_uuid())
        .bind(version.of().as_str())
        .bind(version.subject_id())
        .bind(version.title().map(|t| t.as_str()))
        .bind(version.body().as_str())
        .bind(version.editor_id().as_uuid())
        .bind(version.written_at())
        .execute(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(())
    }

    async fn list_for(&self, of: VersionOf, subject_id: uuid::Uuid) -> StorageResult<Vec<Version>> {
        let rows = sqlx::query_as::<_, VersionRow>(
            "SELECT id, subject_kind, subject_id, title, body, editor_id, written_at \
             FROM versions WHERE subject_kind = ? AND subject_id = ? ORDER BY written_at ASC",
        )
        .bind(of.as_str())
        .bind(subject_id)
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(rows.into_iter().filter_map(to_version).collect())
    }

    async fn find(&self, id: VersionId) -> StorageResult<Option<Version>> {
        let found = sqlx::query_as::<_, VersionRow>(
            "SELECT id, subject_kind, subject_id, title, body, editor_id, written_at \
             FROM versions WHERE id = ?",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(found.and_then(to_version))
    }
}
