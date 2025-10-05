use crate::sqlite::conn::Db;
use crate::sqlite::topic::{int_value, read_time, read_uuid, time_to_value, uuid_value};
use app::{PollRepository, StorageError, StorageResult};
use domain::{Poll, PollId, PollOption, PollOptionId, Question, TopicId, UserId, Vote};
use rusqlite::types::Value;
use time::OffsetDateTime;

pub struct SqlitePollRepository {
    db: Db,
}

impl SqlitePollRepository {
    pub fn new(db: Db) -> Self {
        Self { db }
    }
}

struct PollRow {
    id: uuid::Uuid,
    topic_id: uuid::Uuid,
    question: String,
    created_at: OffsetDateTime,
}

async fn load<T, F>(db: &Db, f: F) -> StorageResult<Vec<T>>
where
    T: Send + 'static,
    F: FnOnce(&rusqlite::Connection) -> StorageResult<Vec<T>> + Send + 'static,
{
    db.try_call(f).await
}

#[async_trait::async_trait]
impl PollRepository for SqlitePollRepository {
    async fn save(&self, poll: &Poll) -> StorageResult<()> {
        self.db
            .try_execute(
                "INSERT INTO polls (id, topic_id, question, created_at) VALUES (?, ?, ?, ?)",
                vec![
                    uuid_value(poll.id().as_uuid()),
                    uuid_value(poll.topic_id().as_uuid()),
                    Value::Text(poll.question().as_str().to_owned()),
                    time_to_value(poll.created_at()),
                ],
            )
            .await?;
        for (position, option) in poll.options().iter().enumerate() {
            self.db
                .try_execute(
                    "INSERT INTO poll_options (id, poll_id, text, position) VALUES (?, ?, ?, ?)",
                    vec![
                        uuid_value(option.id().as_uuid()),
                        uuid_value(poll.id().as_uuid()),
                        Value::Text(option.text().as_str().to_owned()),
                        int_value(position as i32),
                    ],
                )
                .await?;
        }
        Ok(())
    }

    async fn find_by_topic(&self, topic_id: TopicId) -> StorageResult<Option<Poll>> {
        let id = topic_id.as_uuid();
        let rows: Vec<PollRow> = load(&self.db, move |conn| {
            let mut stmt = conn
                .prepare("SELECT id, topic_id, question, created_at FROM polls WHERE topic_id = ?")
                .map_err(StorageError::new)?;
            let mapped = stmt
                .query_map([uuid_value(id)], |row| {
                    Ok(PollRow {
                        id: read_uuid(row, 0),
                        topic_id: read_uuid(row, 1),
                        question: row.get(2).expect("read question"),
                        created_at: read_time(row, 3),
                    })
                })
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
        let Some(row) = rows.into_iter().next() else {
            return Ok(None);
        };
        let poll_id = row.id;
        let options: Vec<PollOption> = load(&self.db, move |conn| {
            let mut stmt = conn
                .prepare("SELECT id, text FROM poll_options WHERE poll_id = ? ORDER BY position")
                .map_err(StorageError::new)?;
            let mapped = stmt
                .query_map([uuid_value(poll_id)], |row| {
                    Ok((
                        read_uuid(row, 0),
                        row.get::<_, String>(1).expect("read text"),
                    ))
                })
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?
        .into_iter()
        .map(|(id, text)| {
            PollOption::new(
                PollOptionId::new(id),
                Question::parse(&text).expect("stored option is valid"),
            )
        })
        .collect();
        Ok(Some(
            Poll::new(
                PollId::new(row.id),
                TopicId::new(row.topic_id),
                Question::parse(&row.question).expect("stored question is valid"),
                options,
                row.created_at,
            )
            .expect("stored poll is valid"),
        ))
    }

    async fn save_vote(&self, vote: &Vote) -> StorageResult<()> {
        self.db
            .try_execute(
                "INSERT INTO poll_votes (poll_id, user_id, option_id, created_at) \
                 VALUES (?, ?, ?, ?) \
                 ON CONFLICT (poll_id, user_id) \
                 DO UPDATE SET option_id = EXCLUDED.option_id, created_at = EXCLUDED.created_at",
                vec![
                    uuid_value(vote.poll_id().as_uuid()),
                    uuid_value(vote.user_id().as_uuid()),
                    uuid_value(vote.option_id().as_uuid()),
                    time_to_value(vote.created_at()),
                ],
            )
            .await
    }

    async fn counts(&self, poll_id: PollId) -> StorageResult<Vec<(PollOptionId, u64)>> {
        let id = poll_id.as_uuid();
        let rows: Vec<(uuid::Uuid, i64)> = load(&self.db, move |conn| {
            let mut stmt = conn
                .prepare(
                    "SELECT o.id AS option_id, COUNT(v.user_id) AS total \
                     FROM poll_options o LEFT JOIN poll_votes v ON v.option_id = o.id \
                     WHERE o.poll_id = ? GROUP BY o.id, o.position ORDER BY o.position",
                )
                .map_err(StorageError::new)?;
            let mapped = stmt
                .query_map([uuid_value(id)], |row| {
                    Ok((read_uuid(row, 0), row.get::<_, i64>(1).expect("read total")))
                })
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
            .map(|(option_id, total)| (PollOptionId::new(option_id), total as u64))
            .collect())
    }

    async fn find_vote(
        &self,
        poll_id: PollId,
        user_id: UserId,
    ) -> StorageResult<Option<PollOptionId>> {
        let params = [uuid_value(poll_id.as_uuid()), uuid_value(user_id.as_uuid())];
        let rows: Vec<uuid::Uuid> = load(&self.db, move |conn| {
            let mut stmt = conn
                .prepare("SELECT option_id FROM poll_votes WHERE poll_id = ? AND user_id = ?")
                .map_err(StorageError::new)?;
            let mapped = stmt
                .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                    Ok(read_uuid(row, 0))
                })
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
        Ok(rows.into_iter().next().map(PollOptionId::new))
    }
}
