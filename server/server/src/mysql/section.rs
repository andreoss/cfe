use app::{SectionRepository, StorageError, StorageResult};
use domain::{PostScore, Section, SectionId, Slug, Title};
use sqlx::{FromRow, MySqlPool};

pub struct MySqlSectionRepository {
    pool: MySqlPool,
}

impl MySqlSectionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct SectionRow {
    id: uuid::Uuid,
    slug: String,
    title: String,
    topics_score: i32,
}

fn to_section(row: SectionRow) -> Section {
    Section::from_parts(
        SectionId::new(row.id),
        Slug::parse(&row.slug).expect("stored slug is valid"),
        Title::parse(&row.title).expect("stored title is valid"),
        PostScore::from_db(row.topics_score),
    )
}

#[async_trait::async_trait]
impl SectionRepository for MySqlSectionRepository {
    async fn save(&self, section: &Section) -> StorageResult<()> {
        sqlx::query("INSERT INTO sections (id, slug, title, topics_score) VALUES (?, ?, ?, ?)")
            .bind(section.id().as_uuid())
            .bind(section.slug().as_str())
            .bind(section.title().as_str())
            .bind(section.topics_score().to_db())
            .execute(&self.pool)
            .await
            .map_err(StorageError::new)?;
        Ok(())
    }

    async fn update(&self, section: &Section) -> StorageResult<()> {
        sqlx::query("UPDATE sections SET title = ?, topics_score = ? WHERE id = ?")
            .bind(section.title().as_str())
            .bind(section.topics_score().to_db())
            .bind(section.id().as_uuid())
            .execute(&self.pool)
            .await
            .map_err(StorageError::new)?;
        Ok(())
    }

    async fn find_by_slug(&self, slug: &Slug) -> StorageResult<Option<Section>> {
        Ok(sqlx::query_as::<_, SectionRow>(
            "SELECT id, slug, title, topics_score FROM sections WHERE slug = ?",
        )
        .bind(slug.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(StorageError::new)?
        .map(to_section))
    }

    async fn find_by_id(&self, id: SectionId) -> StorageResult<Option<Section>> {
        Ok(sqlx::query_as::<_, SectionRow>(
            "SELECT id, slug, title, topics_score FROM sections WHERE id = ?",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(StorageError::new)?
        .map(to_section))
    }

    async fn list(&self) -> StorageResult<Vec<Section>> {
        Ok(sqlx::query_as::<_, SectionRow>(
            "SELECT id, slug, title, topics_score FROM sections ORDER BY title",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?
        .into_iter()
        .map(to_section)
        .collect())
    }
}
