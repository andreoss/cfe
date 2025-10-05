use crate::sqlite::conn::Db;
use crate::sqlite::topic::{
    limit_value, offset_value, opt_time, opt_uuid, read_opt_time, read_opt_uuid, read_time,
    read_uuid, time_to_value, try_count, uuid_value,
};
use app::{ReportRepository, StorageError, StorageResult};
use domain::{
    CommentId, Page, Reason, Report, ReportId, ReportKind, ReportTarget, TopicId, UserId,
};
use rusqlite::Row;
use rusqlite::types::Value;
use time::OffsetDateTime;

pub struct SqliteReportRepository {
    db: Db,
}

impl SqliteReportRepository {
    pub fn new(db: Db) -> Self {
        Self { db }
    }
}

const REPORT_COLUMNS: &str = "id, topic_id, comment_id, reporter_id, kind, reason, created_at, \
     closed_by, closed_at";

struct ReportRow {
    id: uuid::Uuid,
    topic_id: uuid::Uuid,
    comment_id: Option<uuid::Uuid>,
    reporter_id: uuid::Uuid,
    kind: String,
    reason: String,
    created_at: OffsetDateTime,
    closed_by: Option<uuid::Uuid>,
    closed_at: Option<OffsetDateTime>,
}

fn report_row(row: &Row) -> ReportRow {
    ReportRow {
        id: read_uuid(row, 0),
        topic_id: read_uuid(row, 1),
        comment_id: read_opt_uuid(row, 2),
        reporter_id: read_uuid(row, 3),
        kind: row.get(4).expect("read kind"),
        reason: row.get(5).expect("read reason"),
        created_at: read_time(row, 6),
        closed_by: read_opt_uuid(row, 7),
        closed_at: read_opt_time(row, 8),
    }
}

fn to_report(row: ReportRow) -> Report {
    let topic_id = TopicId::new(row.topic_id);
    let target = match row.comment_id {
        Some(comment_id) => ReportTarget::Comment(topic_id, CommentId::new(comment_id)),
        None => ReportTarget::Topic(topic_id),
    };
    Report::from_parts(
        ReportId::new(row.id),
        target,
        UserId::new(row.reporter_id),
        ReportKind::parse(&row.kind).expect("stored kind is valid"),
        Reason::parse(&row.reason).expect("stored reason is valid"),
        row.created_at,
        row.closed_by.map(UserId::new),
        row.closed_at,
    )
}

async fn load_reports(db: &Db, sql: String, params: Vec<Value>) -> StorageResult<Vec<Report>> {
    let rows: Vec<ReportRow> = db
        .try_call(move |conn| {
            let mut stmt = conn.prepare(&sql).map_err(StorageError::new)?;
            let mapped = stmt
                .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                    Ok(report_row(row))
                })
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
    Ok(rows.into_iter().map(to_report).collect())
}

#[async_trait::async_trait]
impl ReportRepository for SqliteReportRepository {
    async fn save(&self, report: &Report) -> StorageResult<()> {
        let params = vec![
            uuid_value(report.id().as_uuid()),
            uuid_value(report.target().topic_id().as_uuid()),
            opt_uuid(report.target().comment_id().map(|c| c.as_uuid())),
            uuid_value(report.reporter_id().as_uuid()),
            Value::Text(report.kind().as_str().to_owned()),
            Value::Text(report.reason().as_str().to_owned()),
            time_to_value(report.created_at()),
        ];
        self.db
            .try_execute(
                "INSERT INTO reports \
                 (id, topic_id, comment_id, reporter_id, kind, reason, created_at) \
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
                params,
            )
            .await
    }

    async fn update(&self, report: &Report) -> StorageResult<()> {
        let params = vec![
            opt_uuid(report.closed_by().map(|u| u.as_uuid())),
            opt_time(report.closed_at()),
            uuid_value(report.id().as_uuid()),
        ];
        self.db
            .try_execute(
                "UPDATE reports SET closed_by = ?, closed_at = ? WHERE id = ?",
                params,
            )
            .await
    }

    async fn find_by_id(&self, id: ReportId) -> StorageResult<Option<Report>> {
        Ok(load_reports(
            &self.db,
            format!("SELECT {REPORT_COLUMNS} FROM reports WHERE id = ?"),
            vec![uuid_value(id.as_uuid())],
        )
        .await?
        .into_iter()
        .next())
    }

    async fn list_open(&self, page: Page) -> StorageResult<Vec<Report>> {
        load_reports(
            &self.db,
            format!(
                "SELECT {REPORT_COLUMNS} FROM reports \
                 WHERE closed_at IS NULL ORDER BY created_at DESC LIMIT ? OFFSET ?"
            ),
            vec![limit_value(page), offset_value(page)],
        )
        .await
    }

    async fn count_open(&self) -> StorageResult<u64> {
        try_count(
            &self.db,
            "SELECT COUNT(*) FROM reports WHERE closed_at IS NULL",
            Vec::new(),
        )
        .await
    }

    async fn count_open_for_topic(&self, topic_id: TopicId) -> StorageResult<u64> {
        try_count(
            &self.db,
            "SELECT COUNT(*) FROM reports WHERE topic_id = ? AND closed_at IS NULL",
            vec![uuid_value(topic_id.as_uuid())],
        )
        .await
    }

    async fn find_open_by_reporter(
        &self,
        reporter_id: UserId,
        target: ReportTarget,
    ) -> StorageResult<Option<Report>> {
        let (clause, params) = match target.comment_id() {
            Some(comment_id) => (
                "reporter_id = ? AND comment_id = ? AND closed_at IS NULL",
                vec![
                    uuid_value(reporter_id.as_uuid()),
                    uuid_value(comment_id.as_uuid()),
                ],
            ),
            None => (
                "reporter_id = ? AND topic_id = ? AND comment_id IS NULL AND closed_at IS NULL",
                vec![
                    uuid_value(reporter_id.as_uuid()),
                    uuid_value(target.topic_id().as_uuid()),
                ],
            ),
        };
        Ok(load_reports(
            &self.db,
            format!("SELECT {REPORT_COLUMNS} FROM reports WHERE {clause}"),
            params,
        )
        .await?
        .into_iter()
        .next())
    }

    async fn count_by_reporter_since(
        &self,
        reporter_id: UserId,
        since: OffsetDateTime,
    ) -> StorageResult<u64> {
        try_count(
            &self.db,
            "SELECT COUNT(*) FROM reports WHERE reporter_id = ? AND created_at >= ?",
            vec![uuid_value(reporter_id.as_uuid()), time_to_value(since)],
        )
        .await
    }
}
