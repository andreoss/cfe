use crate::sqlite::conn::Db;
use crate::sqlite::topic::{int_value, read_uuid, uuid_value};
use app::{SectionRepository, StorageError, StorageResult};
use domain::{PostScore, Section, SectionId, Slug, Title};
use rusqlite::Row;
use rusqlite::types::Value;

pub struct SqliteSectionRepository {
    db: Db,
}

impl SqliteSectionRepository {
    pub fn new(db: Db) -> Self {
        Self { db }
    }
}

const SECTION_COLUMNS: &str = "id, slug, title, topics_score";

struct SectionRow {
    id: uuid::Uuid,
    slug: String,
    title: String,
    topics_score: i32,
}

fn section_row(row: &Row) -> SectionRow {
    SectionRow {
        id: read_uuid(row, 0),
        slug: row.get(1).expect("read slug"),
        title: row.get(2).expect("read title"),
        topics_score: row.get(3).expect("read topics_score"),
    }
}

fn to_section(row: SectionRow) -> Section {
    Section::from_parts(
        SectionId::new(row.id),
        Slug::parse(&row.slug).expect("stored slug is valid"),
        Title::parse(&row.title).expect("stored title is valid"),
        PostScore::from_db(row.topics_score),
    )
}

async fn load_sections(db: &Db, sql: String, params: Vec<Value>) -> StorageResult<Vec<Section>> {
    let rows: Vec<SectionRow> = db
        .try_call(move |conn| {
            let mut stmt = conn.prepare(&sql).map_err(StorageError::new)?;
            let mapped = stmt
                .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                    Ok(section_row(row))
                })
                .map_err(StorageError::new)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(StorageError::new)?);
            }
            Ok(out)
        })
        .await?;
    Ok(rows.into_iter().map(to_section).collect())
}

#[async_trait::async_trait]
impl SectionRepository for SqliteSectionRepository {
    async fn save(&self, section: &Section) -> StorageResult<()> {
        self.db
            .try_execute(
                "INSERT INTO sections (id, slug, title, topics_score) VALUES (?, ?, ?, ?)",
                vec![
                    uuid_value(section.id().as_uuid()),
                    Value::Text(section.slug().as_str().to_owned()),
                    Value::Text(section.title().as_str().to_owned()),
                    int_value(section.topics_score().to_db()),
                ],
            )
            .await
    }

    async fn update(&self, section: &Section) -> StorageResult<()> {
        self.db
            .try_execute(
                "UPDATE sections SET title = ?, topics_score = ? WHERE id = ?",
                vec![
                    Value::Text(section.title().as_str().to_owned()),
                    int_value(section.topics_score().to_db()),
                    uuid_value(section.id().as_uuid()),
                ],
            )
            .await
    }

    async fn find_by_slug(&self, slug: &Slug) -> StorageResult<Option<Section>> {
        Ok(load_sections(
            &self.db,
            format!("SELECT {SECTION_COLUMNS} FROM sections WHERE slug = ?"),
            vec![Value::Text(slug.as_str().to_owned())],
        )
        .await?
        .into_iter()
        .next())
    }

    async fn find_by_id(&self, id: SectionId) -> StorageResult<Option<Section>> {
        Ok(load_sections(
            &self.db,
            format!("SELECT {SECTION_COLUMNS} FROM sections WHERE id = ?"),
            vec![uuid_value(id.as_uuid())],
        )
        .await?
        .into_iter()
        .next())
    }

    async fn list(&self) -> StorageResult<Vec<Section>> {
        load_sections(
            &self.db,
            format!("SELECT {SECTION_COLUMNS} FROM sections ORDER BY title"),
            Vec::new(),
        )
        .await
    }
}
