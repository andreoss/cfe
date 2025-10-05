use crate::invitations::Admission;
use crate::ports::{PasswordHasher, StorageError, UserRepository};
use domain::{Email, User, UserId, Username};

#[derive(Debug, PartialEq, Eq)]
pub enum RegisterError {
    Storage(StorageError),
    UsernameTaken,
    EmailTaken,
}

pub async fn register(
    repo: &(impl UserRepository + ?Sized),
    hasher: &(impl PasswordHasher + ?Sized),
    new_id: UserId,
    username: Username,
    email: Email,
    plain_password: &str,
    _admission: &Admission,
) -> Result<User, RegisterError> {
    if repo
        .find_by_username(&username)
        .await
        .map_err(RegisterError::Storage)?
        .is_some()
    {
        return Err(RegisterError::UsernameTaken);
    }
    if repo
        .find_by_email(&email)
        .await
        .map_err(RegisterError::Storage)?
        .is_some()
    {
        return Err(RegisterError::EmailTaken);
    }
    let password_hash = hasher.hash(plain_password);
    let user = User::register(new_id, username, email, password_hash);
    repo.save(&user).await.map_err(RegisterError::Storage)?;
    Ok(user)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invitations::{InvitationSettings, admit};
    use crate::test_support::{FakeHasher, FakeInvitationRepo, FakeUserRepo};
    use time::OffsetDateTime;

    async fn open_admission() -> Admission {
        admit(
            &FakeInvitationRepo::new(),
            &InvitationSettings::default(),
            None,
            OffsetDateTime::UNIX_EPOCH,
        )
        .await
        .unwrap()
    }

    fn username(raw: &str) -> Username {
        Username::parse(raw).unwrap()
    }

    fn email(raw: &str) -> Email {
        Email::parse(raw).unwrap()
    }

    #[tokio::test]
    async fn registers_new_user() {
        let repo = FakeUserRepo::new();
        let hasher = FakeHasher;
        let id = UserId::new(uuid::Uuid::nil());
        let user = register(
            &repo,
            &hasher,
            id,
            username("alice_01"),
            email("alice@example.com"),
            "secret",
            &open_admission().await,
        )
        .await
        .unwrap();
        assert_eq!(user.password_hash(), "hashed:secret");
        assert!(
            repo.find_by_username(&username("alice_01"))
                .await
                .unwrap()
                .is_some()
        );
    }

    #[tokio::test]
    async fn nobody_becomes_an_operator_by_registering_first() {
        let repo = FakeUserRepo::new();
        let hasher = FakeHasher;
        let user = register(
            &repo,
            &hasher,
            UserId::new(uuid::Uuid::nil()),
            username("alice_01"),
            email("alice@example.com"),
            "secret",
            &open_admission().await,
        )
        .await
        .unwrap();
        assert_eq!(user.role(), domain::Role::User);
    }

    #[tokio::test]
    async fn later_registered_users_are_plain_users() {
        let existing = User::register(
            UserId::new(uuid::Uuid::nil()),
            username("alice_01"),
            email("alice@example.com"),
            "hash".to_owned(),
        );
        let repo = FakeUserRepo::with(existing);
        let hasher = FakeHasher;
        let user = register(
            &repo,
            &hasher,
            UserId::new(uuid::Uuid::max()),
            username("bob_02"),
            email("bob@example.com"),
            "secret",
            &open_admission().await,
        )
        .await
        .unwrap();
        assert_eq!(user.role(), domain::Role::User);
    }

    #[tokio::test]
    async fn rejects_taken_username() {
        let existing = User::register(
            UserId::new(uuid::Uuid::nil()),
            username("alice_01"),
            email("alice@example.com"),
            "hash".to_owned(),
        );
        let repo = FakeUserRepo::with(existing);
        let hasher = FakeHasher;
        let result = register(
            &repo,
            &hasher,
            UserId::new(uuid::Uuid::nil()),
            username("alice_01"),
            email("other@example.com"),
            "secret",
            &open_admission().await,
        )
        .await;
        assert_eq!(result, Err(RegisterError::UsernameTaken));
    }

    #[tokio::test]
    async fn rejects_taken_email() {
        let existing = User::register(
            UserId::new(uuid::Uuid::nil()),
            username("alice_01"),
            email("alice@example.com"),
            "hash".to_owned(),
        );
        let repo = FakeUserRepo::with(existing);
        let hasher = FakeHasher;
        let result = register(
            &repo,
            &hasher,
            UserId::new(uuid::Uuid::nil()),
            username("bob_02"),
            email("alice@example.com"),
            "secret",
            &open_admission().await,
        )
        .await;
        assert_eq!(result, Err(RegisterError::EmailTaken));
    }
}
