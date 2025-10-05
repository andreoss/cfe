use app::{StorageError, StorageResult, UserRepository};
use domain::{Bio, Email, Role, Score, User, UserId, Username};
use sqlx::{FromRow, PgPool};
use time::OffsetDateTime;

pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct Row {
    id: uuid::Uuid,
    username: String,
    email: String,
    password_hash: String,
    bio: Option<String>,
    role: String,
    deregistered_at: Option<OffsetDateTime>,
    confirmed_at: Option<OffsetDateTime>,
    score: i32,
    created_at: OffsetDateTime,
}

fn role_to_str(role: Role) -> &'static str {
    role.as_str()
}

fn role_from_str(raw: &str) -> Role {
    Role::parse(raw).unwrap_or(Role::User)
}

fn to_user(row: Row) -> User {
    let bio = row
        .bio
        .as_deref()
        .and_then(|b| Bio::parse(b).expect("stored bio is valid"));
    User::from_parts(
        UserId::new(row.id),
        Username::parse(&row.username).expect("stored username is valid"),
        Email::parse(&row.email).expect("stored email is valid"),
        row.password_hash,
        bio,
        role_from_str(&row.role),
        row.deregistered_at,
        row.confirmed_at,
        Score::of(row.score),
        row.created_at,
    )
}

#[async_trait::async_trait]
impl UserRepository for PgUserRepository {
    async fn find_by_username(&self, username: &Username) -> StorageResult<Option<User>> {
        Ok(sqlx::query_as::<_, Row>(
            "SELECT id, username, email, password_hash, bio, role, deregistered_at, confirmed_at, score, created_at FROM users WHERE username = $1",
        )
        .bind(username.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(StorageError::new)?
        .map(to_user))
    }

    async fn find_by_email(&self, email: &Email) -> StorageResult<Option<User>> {
        Ok(sqlx::query_as::<_, Row>(
            "SELECT id, username, email, password_hash, bio, role, deregistered_at, confirmed_at, score, created_at FROM users WHERE email = $1",
        )
        .bind(email.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(StorageError::new)?
        .map(to_user))
    }

    async fn find_by_id(&self, id: UserId) -> StorageResult<Option<User>> {
        Ok(sqlx::query_as::<_, Row>(
            "SELECT id, username, email, password_hash, bio, role, deregistered_at, confirmed_at, score, created_at FROM users WHERE id = $1",
        )
        .bind(id.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(StorageError::new)?
        .map(to_user))
    }

    async fn save(&self, user: &User) -> StorageResult<()> {
        sqlx::query(
            "INSERT INTO users (id, username, email, password_hash, role, score) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(user.id().as_uuid())
        .bind(user.username().as_str())
        .bind(user.email().as_str())
        .bind(user.password_hash())
        .bind(role_to_str(user.role()))
        .bind(user.score().value())
        .execute(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(())
    }

    async fn update(&self, user: &User) -> StorageResult<()> {
        sqlx::query(
            "UPDATE users SET username = $2, email = $3, password_hash = $4, bio = $5, \
             role = $6, deregistered_at = $7, confirmed_at = $8, score = $9 WHERE id = $1",
        )
        .bind(user.id().as_uuid())
        .bind(user.username().as_str())
        .bind(user.email().as_str())
        .bind(user.password_hash())
        .bind(user.bio().map(Bio::as_str))
        .bind(role_to_str(user.role()))
        .bind(user.deregistered_at())
        .bind(user.confirmed_at())
        .bind(user.score().value())
        .execute(&self.pool)
        .await
        .map_err(StorageError::new)?;
        Ok(())
    }

    async fn count(&self) -> StorageResult<u64> {
        let (count,): (i64,) = sqlx::query_as("SELECT count(*) FROM users")
            .fetch_one(&self.pool)
            .await
            .map_err(StorageError::new)?;
        Ok(count as u64)
    }

    async fn find_at_or_below_score(&self, score: i32) -> StorageResult<Vec<User>> {
        Ok(sqlx::query_as::<_, Row>(
            "SELECT id, username, email, password_hash, bio, role, deregistered_at, confirmed_at, score, created_at FROM users WHERE score <= $1",
        )
        .bind(score)
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?
        .into_iter()
        .map(to_user)
        .collect())
    }

    async fn find_unconfirmed_before(&self, cutoff: OffsetDateTime) -> StorageResult<Vec<User>> {
        Ok(sqlx::query_as::<_, Row>(
            "SELECT id, username, email, password_hash, bio, role, deregistered_at, confirmed_at, score, created_at FROM users WHERE confirmed_at IS NULL AND created_at < $1",
        )
        .bind(cutoff)
        .fetch_all(&self.pool)
        .await
        .map_err(StorageError::new)?
        .into_iter()
        .map(to_user)
        .collect())
    }
}
