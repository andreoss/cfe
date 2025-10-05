use crate::mysql::comment::{COMMENT_COLUMNS, CommentRow, to_comment};
use crate::mysql::topic::{TOPIC_COLUMNS, TopicRow, to_topic, try_tags_for};
use crate::ranking::{SEARCH_LIMIT, arrange};
use app::{SearchRepository, StorageError, StorageResult};
use domain::{ContentItem, Criteria, Order};
use sqlx::{FromRow, MySqlPool};

pub struct MySqlSearchRepository {
    pool: MySqlPool,
}

impl MySqlSearchRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct RankedTopic {
    #[sqlx(flatten)]
    topic: TopicRow,
    score: f32,
}

#[derive(FromRow)]
struct RankedComment {
    #[sqlx(flatten)]
    comment: CommentRow,
    score: f32,
}

fn ordering(order: Order) -> &'static str {
    match order {
        Order::Relevance => "score DESC",
        Order::Newest => "created_at DESC",
        Order::Oldest => "created_at ASC",
    }
}

#[async_trait::async_trait]
impl SearchRepository for MySqlSearchRepository {
    async fn search(&self, criteria: &Criteria) -> StorageResult<Vec<ContentItem>> {
        let query = criteria.query();
        let by = ordering(criteria.order());
        let topic_rows = if criteria.scope().covers_topics() {
            sqlx::query_as::<_, RankedTopic>(&format!(
                "SELECT {TOPIC_COLUMNS}, MATCH(title, body) AGAINST (?) AS score FROM topics \
                 WHERE deleted_at IS NULL AND MATCH(title, body) AGAINST (?) \
                 ORDER BY {by} LIMIT ?"
            ))
            .bind(query.as_str())
            .bind(query.as_str())
            .bind(SEARCH_LIMIT)
            .fetch_all(&self.pool)
            .await
            .map_err(StorageError::new)?
        } else {
            Vec::new()
        };

        let comment_rows = if criteria.scope().covers_comments() {
            sqlx::query_as::<_, RankedComment>(&format!(
                "SELECT {COMMENT_COLUMNS}, MATCH(body) AGAINST (?) AS score FROM comments \
                 WHERE deleted_at IS NULL AND MATCH(body) AGAINST (?) \
                 ORDER BY {by} LIMIT ?"
            ))
            .bind(query.as_str())
            .bind(query.as_str())
            .bind(SEARCH_LIMIT)
            .fetch_all(&self.pool)
            .await
            .map_err(StorageError::new)?
        } else {
            Vec::new()
        };

        let mut ranked: Vec<(f32, ContentItem)> = Vec::new();
        for row in topic_rows {
            let tags = try_tags_for(&self.pool, row.topic.id).await?;
            ranked.push((row.score, ContentItem::Topic(to_topic(row.topic, tags))));
        }
        for row in comment_rows {
            ranked.push((row.score, ContentItem::Comment(to_comment(row.comment))));
        }
        Ok(arrange(criteria.order(), ranked, |a, b| {
            b.0.total_cmp(&a.0)
        }))
    }
}
