use crate::sqlite::conn::Db;
use crate::sqlite::topic::{opt_text, read_uuid, try_count, uuid_value};
use app::{StorageError, StorageResult, TagRepository};
use domain::{Slug, Tag, TagDescription, UserId};
use rusqlite::Row;
use rusqlite::types::Value;

pub struct SqliteTagRepository {
    db: Db,
}

impl SqliteTagRepository {
    pub fn new(db: Db) -> Self {
        Self { db }
    }
}

const TAG_COLUMNS: &str = "slug, description, means";

struct TagRow {
    slug: String,
    description: Option<String>,
    means: Option<String>,
}

fn tag_row(row: &Row) -> TagRow {
    TagRow {
        slug: row.get(0).expect("read slug"),
        description: row.get(1).expect("read description"),
        means: row.get(2).expect("read means"),
    }
}

fn to_tag(row: TagRow) -> Option<Tag> {
    let slug = Slug::parse(&row.slug).ok()?;
    let description = match row.description {
        Some(raw) => Some(TagDescription::parse(&raw).ok()?),
        None => None,
    };
    let means = match row.means {
        Some(raw) => Some(Slug::parse(&raw).ok()?),
        None => None,
    };
    Some(Tag::from_parts(slug, description, means))
}

async fn load_tags(db: &Db, sql: String, params: Vec<Value>) -> StorageResult<Vec<Tag>> {
    let rows: Vec<TagRow> = db
        .try_call(move |conn| {
            let mut stmt = conn.prepare(&sql).map_err(StorageError::new)?;
            let mapped = stmt
                .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                    Ok(tag_row(row))
                })
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
    Ok(rows.into_iter().filter_map(to_tag).collect())
}

#[async_trait::async_trait]
impl TagRepository for SqliteTagRepository {
    async fn save(&self, tag: &Tag) -> StorageResult<()> {
        let params = vec![
            Value::Text(tag.slug().as_str().to_owned()),
            opt_text(tag.description().map(|d| d.as_str())),
            opt_text(tag.means().map(|m| m.as_str())),
        ];
        self.db
            .try_execute(
                "INSERT INTO tags (slug, description, means) VALUES (?, ?, ?) \
                 ON CONFLICT (slug) \
                 DO UPDATE SET description = excluded.description, means = excluded.means",
                params,
            )
            .await
    }

    async fn find(&self, slug: &Slug) -> StorageResult<Option<Tag>> {
        Ok(load_tags(
            &self.db,
            format!("SELECT {TAG_COLUMNS} FROM tags WHERE slug = ?"),
            vec![Value::Text(slug.as_str().to_owned())],
        )
        .await?
        .into_iter()
        .next())
    }

    async fn list(&self) -> StorageResult<Vec<Tag>> {
        load_tags(
            &self.db,
            format!("SELECT {TAG_COLUMNS} FROM tags ORDER BY slug"),
            Vec::new(),
        )
        .await
    }

    async fn follow(&self, user_id: UserId, slug: &Slug) -> StorageResult<()> {
        self.db
            .try_execute(
                "INSERT INTO tag_follows (user_id, slug) VALUES (?, ?) \
                 ON CONFLICT (user_id, slug) DO NOTHING",
                vec![
                    uuid_value(user_id.as_uuid()),
                    Value::Text(slug.as_str().to_owned()),
                ],
            )
            .await
    }

    async fn unfollow(&self, user_id: UserId, slug: &Slug) -> StorageResult<()> {
        self.db
            .try_execute(
                "DELETE FROM tag_follows WHERE user_id = ? AND slug = ?",
                vec![
                    uuid_value(user_id.as_uuid()),
                    Value::Text(slug.as_str().to_owned()),
                ],
            )
            .await
    }

    async fn is_following(&self, user_id: UserId, slug: &Slug) -> StorageResult<bool> {
        Ok(try_count(
            &self.db,
            "SELECT COUNT(*) FROM tag_follows WHERE user_id = ? AND slug = ?",
            vec![
                uuid_value(user_id.as_uuid()),
                Value::Text(slug.as_str().to_owned()),
            ],
        )
        .await?
            > 0)
    }

    async fn followed_by(&self, user_id: UserId) -> StorageResult<Vec<Slug>> {
        let params = [uuid_value(user_id.as_uuid())];
        let slugs: Vec<String> = self
            .db
            .try_call(move |conn| {
                let mut stmt = conn
                    .prepare("SELECT slug FROM tag_follows WHERE user_id = ? ORDER BY slug")
                    .map_err(StorageError::new)?;
                let mapped = stmt
                    .query_map(rusqlite::params_from_iter(params.iter()), |row| row.get(0))
                    .map_err(StorageError::new)?;
                let mut out = Vec::new();
                for row in mapped {
                    out.push(row.map_err(StorageError::new)?);
                }
                Ok(out)
            })
            .await?;
        Ok(slugs
            .into_iter()
            .filter_map(|slug| Slug::parse(&slug).ok())
            .collect())
    }

    async fn followers(&self, slug: &Slug) -> StorageResult<Vec<UserId>> {
        let params = [Value::Text(slug.as_str().to_owned())];
        let rows: Vec<UserId> = self
            .db
            .try_call(move |conn| {
                let mut stmt = conn
                    .prepare("SELECT user_id FROM tag_follows WHERE slug = ? ORDER BY user_id")
                    .map_err(StorageError::new)?;
                let mapped = stmt
                    .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                        Ok(UserId::new(read_uuid(row, 0)))
                    })
                    .map_err(StorageError::new)?;
                let mut out = Vec::new();
                for row in mapped {
                    out.push(row.map_err(StorageError::new)?);
                }
                Ok(out)
            })
            .await?;
        Ok(rows)
    }
}
