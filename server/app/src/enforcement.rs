use crate::ports::{EnforcementRepository, SessionRepository, StorageError, UserRepository};
use domain::{Ban, Reason, Role, User, UserId, Warning, WarningId};
use time::OffsetDateTime;

#[derive(Debug, PartialEq, Eq)]
pub enum EnforcementError {
    Storage(StorageError),
    NotAuthorized,
    UserNotFound,
    NotYourself,
}

fn require_moderator(actor: &User) -> Result<(), EnforcementError> {
    if actor.role().is_moderator() {
        Ok(())
    } else {
        Err(EnforcementError::NotAuthorized)
    }
}

pub async fn ban_user(
    users: &(impl UserRepository + ?Sized),
    sessions: &(impl SessionRepository + ?Sized),
    enforcement: &(impl EnforcementRepository + ?Sized),
    moderator: &User,
    target_id: UserId,
    reason: Reason,
    now: OffsetDateTime,
    until: Option<OffsetDateTime>,
) -> Result<Ban, EnforcementError> {
    require_moderator(moderator)?;
    if moderator.id() == target_id {
        return Err(EnforcementError::NotYourself);
    }
    users
        .find_by_id(target_id)
        .await
        .map_err(EnforcementError::Storage)?
        .ok_or(EnforcementError::UserNotFound)?;
    let ban = Ban::new(moderator.id(), reason, now, until);
    enforcement
        .save_ban(target_id, &ban)
        .await
        .map_err(EnforcementError::Storage)?;
    sessions
        .delete_for_user(target_id)
        .await
        .map_err(EnforcementError::Storage)?;
    Ok(ban)
}

pub async fn lift_ban(
    enforcement: &(impl EnforcementRepository + ?Sized),
    moderator: &User,
    target_id: UserId,
) -> Result<(), EnforcementError> {
    require_moderator(moderator)?;
    enforcement
        .delete_ban(target_id)
        .await
        .map_err(EnforcementError::Storage)?;
    Ok(())
}

pub async fn active_ban(
    enforcement: &(impl EnforcementRepository + ?Sized),
    user_id: UserId,
    now: OffsetDateTime,
) -> Result<Option<Ban>, EnforcementError> {
    enforcement
        .find_ban(user_id)
        .await
        .map_err(EnforcementError::Storage)
        .map(|ban| ban.filter(|b| b.is_active_at(now)))
}

pub async fn promote_to_moderator(
    users: &(impl UserRepository + ?Sized),
    moderator: &User,
    target_id: UserId,
) -> Result<User, EnforcementError> {
    require_moderator(moderator)?;
    let target = users
        .find_by_id(target_id)
        .await
        .map_err(EnforcementError::Storage)?
        .ok_or(EnforcementError::UserNotFound)?;
    let promoted = target.promoted_to_moderator();
    users
        .update(&promoted)
        .await
        .map_err(EnforcementError::Storage)?;
    Ok(promoted)
}

pub async fn set_role(
    users: &(impl UserRepository + ?Sized),
    moderator: &User,
    target_id: UserId,
    role: Role,
) -> Result<User, EnforcementError> {
    require_moderator(moderator)?;
    let target = users
        .find_by_id(target_id)
        .await
        .map_err(EnforcementError::Storage)?
        .ok_or(EnforcementError::UserNotFound)?;
    let updated = target.with_role(role);
    users
        .update(&updated)
        .await
        .map_err(EnforcementError::Storage)?;
    Ok(updated)
}

pub async fn warn_user(
    users: &(impl UserRepository + ?Sized),
    enforcement: &(impl EnforcementRepository + ?Sized),
    moderator: &User,
    id: WarningId,
    target_id: UserId,
    reason: Reason,
    now: OffsetDateTime,
) -> Result<Warning, EnforcementError> {
    require_moderator(moderator)?;
    if moderator.id() == target_id {
        return Err(EnforcementError::NotYourself);
    }
    users
        .find_by_id(target_id)
        .await
        .map_err(EnforcementError::Storage)?
        .ok_or(EnforcementError::UserNotFound)?;
    let warning = Warning::new(id, target_id, moderator.id(), reason, now);
    enforcement
        .save_warning(&warning)
        .await
        .map_err(EnforcementError::Storage)?;
    Ok(warning)
}

pub async fn list_warnings(
    enforcement: &(impl EnforcementRepository + ?Sized),
    user_id: UserId,
) -> Result<Vec<Warning>, EnforcementError> {
    enforcement
        .list_warnings(user_id)
        .await
        .map_err(EnforcementError::Storage)
}

pub async fn acknowledge_warnings(
    enforcement: &(impl EnforcementRepository + ?Sized),
    user_id: UserId,
) -> Result<(), EnforcementError> {
    for warning in enforcement
        .list_warnings(user_id)
        .await
        .map_err(EnforcementError::Storage)?
    {
        if !warning.is_acknowledged() {
            enforcement
                .save_warning(&warning.acknowledged())
                .await
                .map_err(EnforcementError::Storage)?;
        }
    }
    Ok(())
}

pub async fn ignore_user(
    users: &(impl UserRepository + ?Sized),
    enforcement: &(impl EnforcementRepository + ?Sized),
    actor: &User,
    target_id: UserId,
) -> Result<(), EnforcementError> {
    if actor.id() == target_id {
        return Err(EnforcementError::NotYourself);
    }
    users
        .find_by_id(target_id)
        .await
        .map_err(EnforcementError::Storage)?
        .ok_or(EnforcementError::UserNotFound)?;
    enforcement
        .save_ignore(actor.id(), target_id)
        .await
        .map_err(EnforcementError::Storage)?;
    Ok(())
}

pub async fn stop_ignoring(
    enforcement: &(impl EnforcementRepository + ?Sized),
    actor: &User,
    target_id: UserId,
) -> Result<(), EnforcementError> {
    enforcement
        .delete_ignore(actor.id(), target_id)
        .await
        .map_err(EnforcementError::Storage)?;
    Ok(())
}

pub async fn ignored_by(
    enforcement: &(impl EnforcementRepository + ?Sized),
    user_id: UserId,
) -> Result<Vec<UserId>, EnforcementError> {
    enforcement
        .list_ignored(user_id)
        .await
        .map_err(EnforcementError::Storage)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{
        FakeEnforcementRepo, FakeSessionRepo, FakeUserRepo, FaultEnforcementRepo,
    };
    use domain::{Email, Session, SessionId, SessionToken, Username};
    use time::Duration;

    fn moderator() -> User {
        User::register(
            UserId::new(uuid::Uuid::from_u128(1)),
            Username::parse("mod_user").unwrap(),
            Email::parse("m@example.com").unwrap(),
            "hash".to_owned(),
        )
        .promoted_to_moderator()
    }

    fn plain() -> User {
        User::register(
            UserId::new(uuid::Uuid::from_u128(2)),
            Username::parse("plain_user").unwrap(),
            Email::parse("p@example.com").unwrap(),
            "hash".to_owned(),
        )
    }

    fn reason() -> Reason {
        Reason::parse("spam").unwrap()
    }

    fn repos() -> (FakeUserRepo, FakeSessionRepo, FakeEnforcementRepo) {
        let users = FakeUserRepo::with(moderator());
        (users, FakeSessionRepo::new(), FakeEnforcementRepo::new())
    }

    async fn seeded() -> (FakeUserRepo, FakeSessionRepo, FakeEnforcementRepo) {
        let (users, sessions, enforcement) = repos();
        users.save(&plain()).await.unwrap();
        (users, sessions, enforcement)
    }

    #[tokio::test]
    async fn a_moderator_bans_a_user_and_ends_their_sessions() {
        let (users, sessions, enforcement) = seeded().await;
        sessions
            .save(&Session::new(
                SessionId::new(uuid::Uuid::nil()),
                plain().id(),
                SessionToken::parse(&"t".repeat(32)).unwrap(),
                OffsetDateTime::UNIX_EPOCH,
            ))
            .await
            .unwrap();
        let ban = ban_user(
            &users,
            &sessions,
            &enforcement,
            &moderator(),
            plain().id(),
            reason(),
            OffsetDateTime::UNIX_EPOCH,
            None,
        )
        .await
        .unwrap();
        assert_eq!(ban.reason(), &reason());
        assert!(
            active_ban(&enforcement, plain().id(), OffsetDateTime::UNIX_EPOCH)
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            sessions
                .find_by_token(&SessionToken::parse(&"t".repeat(32)).unwrap())
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn a_plain_user_cannot_ban_anyone() {
        let (users, sessions, enforcement) = seeded().await;
        let result = ban_user(
            &users,
            &sessions,
            &enforcement,
            &plain(),
            moderator().id(),
            reason(),
            OffsetDateTime::UNIX_EPOCH,
            None,
        )
        .await;
        assert_eq!(result, Err(EnforcementError::NotAuthorized));
    }

    #[tokio::test]
    async fn a_moderator_cannot_ban_themselves() {
        let (users, sessions, enforcement) = seeded().await;
        let result = ban_user(
            &users,
            &sessions,
            &enforcement,
            &moderator(),
            moderator().id(),
            reason(),
            OffsetDateTime::UNIX_EPOCH,
            None,
        )
        .await;
        assert_eq!(result, Err(EnforcementError::NotYourself));
    }

    #[tokio::test]
    async fn banning_an_unknown_user_is_refused() {
        let (users, sessions, enforcement) = repos();
        let result = ban_user(
            &users,
            &sessions,
            &enforcement,
            &moderator(),
            UserId::new(uuid::Uuid::from_u128(99)),
            reason(),
            OffsetDateTime::UNIX_EPOCH,
            None,
        )
        .await;
        assert_eq!(result, Err(EnforcementError::UserNotFound));
    }

    #[tokio::test]
    async fn a_timed_ban_stops_counting_once_it_lapses() {
        let (users, sessions, enforcement) = seeded().await;
        let start = OffsetDateTime::UNIX_EPOCH;
        ban_user(
            &users,
            &sessions,
            &enforcement,
            &moderator(),
            plain().id(),
            reason(),
            start,
            Some(start + Duration::days(1)),
        )
        .await
        .unwrap();
        assert!(
            active_ban(&enforcement, plain().id(), start)
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            active_ban(&enforcement, plain().id(), start + Duration::days(2))
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn lifting_a_ban_clears_it() {
        let (users, sessions, enforcement) = seeded().await;
        ban_user(
            &users,
            &sessions,
            &enforcement,
            &moderator(),
            plain().id(),
            reason(),
            OffsetDateTime::UNIX_EPOCH,
            None,
        )
        .await
        .unwrap();
        lift_ban(&enforcement, &moderator(), plain().id())
            .await
            .unwrap();
        assert!(
            active_ban(&enforcement, plain().id(), OffsetDateTime::UNIX_EPOCH)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn only_a_moderator_lifts_a_ban() {
        let (_, _, enforcement) = repos();
        assert_eq!(
            lift_ban(&enforcement, &plain(), moderator().id()).await,
            Err(EnforcementError::NotAuthorized)
        );
    }

    #[tokio::test]
    async fn a_warning_reaches_only_its_recipient() {
        let (users, _, enforcement) = seeded().await;
        warn_user(
            &users,
            &enforcement,
            &moderator(),
            WarningId::new(uuid::Uuid::nil()),
            plain().id(),
            reason(),
            OffsetDateTime::UNIX_EPOCH,
        )
        .await
        .unwrap();
        let theirs = list_warnings(&enforcement, plain().id()).await.unwrap();
        assert_eq!(theirs.len(), 1);
        assert!(!theirs[0].is_acknowledged());
        assert!(
            list_warnings(&enforcement, moderator().id())
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn a_moderator_promotes_another_user() {
        let (users, _, _) = seeded().await;
        let promoted = promote_to_moderator(&users, &moderator(), plain().id())
            .await
            .unwrap();
        assert!(promoted.role().is_moderator());
        assert!(
            users
                .find_by_id(plain().id())
                .await
                .unwrap()
                .unwrap()
                .role()
                .is_moderator()
        );
    }

    #[tokio::test]
    async fn a_plain_user_cannot_promote_anyone() {
        let (users, _, _) = seeded().await;
        let result = promote_to_moderator(&users, &plain(), plain().id()).await;
        assert_eq!(result, Err(EnforcementError::NotAuthorized));
    }

    #[tokio::test]
    async fn a_plain_user_cannot_warn() {
        let (users, _, enforcement) = seeded().await;
        let result = warn_user(
            &users,
            &enforcement,
            &plain(),
            WarningId::new(uuid::Uuid::nil()),
            moderator().id(),
            reason(),
            OffsetDateTime::UNIX_EPOCH,
        )
        .await;
        assert_eq!(result, Err(EnforcementError::NotAuthorized));
    }

    #[tokio::test]
    async fn acknowledging_marks_every_outstanding_warning() {
        let (users, _, enforcement) = seeded().await;
        for n in [10u128, 11] {
            warn_user(
                &users,
                &enforcement,
                &moderator(),
                WarningId::new(uuid::Uuid::from_u128(n)),
                plain().id(),
                reason(),
                OffsetDateTime::UNIX_EPOCH,
            )
            .await
            .unwrap();
        }
        acknowledge_warnings(&enforcement, plain().id())
            .await
            .unwrap();
        let theirs = list_warnings(&enforcement, plain().id()).await.unwrap();
        assert_eq!(theirs.len(), 2);
        assert!(theirs.iter().all(|w| w.is_acknowledged()));
    }

    #[tokio::test]
    async fn ignoring_is_one_way_and_per_viewer() {
        let (users, _, enforcement) = seeded().await;
        ignore_user(&users, &enforcement, &moderator(), plain().id())
            .await
            .unwrap();
        assert_eq!(
            ignored_by(&enforcement, moderator().id()).await.unwrap(),
            vec![plain().id()]
        );
        assert!(
            ignored_by(&enforcement, plain().id())
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn ignoring_yourself_is_refused() {
        let (users, _, enforcement) = seeded().await;
        let result = ignore_user(&users, &enforcement, &plain(), plain().id()).await;
        assert_eq!(result, Err(EnforcementError::NotYourself));
    }

    #[tokio::test]
    async fn ignoring_twice_keeps_one_entry_and_can_be_undone() {
        let (users, _, enforcement) = seeded().await;
        for _ in 0..2 {
            ignore_user(&users, &enforcement, &moderator(), plain().id())
                .await
                .unwrap();
        }
        assert_eq!(
            ignored_by(&enforcement, moderator().id())
                .await
                .unwrap()
                .len(),
            1
        );
        stop_ignoring(&enforcement, &moderator(), plain().id())
            .await
            .unwrap();
        assert!(
            ignored_by(&enforcement, moderator().id())
                .await
                .unwrap()
                .is_empty()
        );
    }
    #[tokio::test]
    async fn a_ban_that_cannot_be_stored_is_a_storage_fault() {
        let (users, sessions, _) = seeded().await;
        let result = ban_user(
            &users,
            &sessions,
            &FaultEnforcementRepo,
            &moderator(),
            plain().id(),
            reason(),
            OffsetDateTime::UNIX_EPOCH,
            None,
        )
        .await;
        assert!(matches!(result, Err(EnforcementError::Storage(_))));
    }

    #[tokio::test]
    async fn a_ban_that_cannot_be_lifted_is_a_storage_fault() {
        let result = lift_ban(&FaultEnforcementRepo, &moderator(), plain().id()).await;
        assert_eq!(
            result,
            Err(EnforcementError::Storage(StorageError::new("away")))
        );
    }

    #[tokio::test]
    async fn a_ban_that_cannot_be_read_is_a_storage_fault() {
        let result = active_ban(
            &FaultEnforcementRepo,
            plain().id(),
            OffsetDateTime::UNIX_EPOCH,
        )
        .await;
        assert_eq!(
            result,
            Err(EnforcementError::Storage(StorageError::new("away")))
        );
    }

    #[tokio::test]
    async fn a_warning_that_cannot_be_stored_is_a_storage_fault() {
        let (users, _, _) = seeded().await;
        let result = warn_user(
            &users,
            &FaultEnforcementRepo,
            &moderator(),
            WarningId::new(uuid::Uuid::nil()),
            plain().id(),
            reason(),
            OffsetDateTime::UNIX_EPOCH,
        )
        .await;
        assert!(matches!(result, Err(EnforcementError::Storage(_))));
    }

    #[tokio::test]
    async fn warnings_that_cannot_be_listed_are_a_storage_fault() {
        let result = list_warnings(&FaultEnforcementRepo, plain().id()).await;
        assert_eq!(
            result,
            Err(EnforcementError::Storage(StorageError::new("away")))
        );
    }

    #[tokio::test]
    async fn acknowledgements_that_cannot_be_saved_are_a_storage_fault() {
        let result = acknowledge_warnings(&FaultEnforcementRepo, plain().id()).await;
        assert_eq!(
            result,
            Err(EnforcementError::Storage(StorageError::new("away")))
        );
    }

    #[tokio::test]
    async fn an_ignore_that_cannot_be_stored_is_a_storage_fault() {
        let (users, _, _) = seeded().await;
        let result = ignore_user(&users, &FaultEnforcementRepo, &moderator(), plain().id()).await;
        assert!(matches!(result, Err(EnforcementError::Storage(_))));
    }

    #[tokio::test]
    async fn an_ignore_that_cannot_be_dropped_is_a_storage_fault() {
        let result = stop_ignoring(&FaultEnforcementRepo, &moderator(), plain().id()).await;
        assert_eq!(
            result,
            Err(EnforcementError::Storage(StorageError::new("away")))
        );
    }

    #[tokio::test]
    async fn an_ignore_list_that_cannot_be_read_is_a_storage_fault() {
        let result = ignored_by(&FaultEnforcementRepo, plain().id()).await;
        assert_eq!(
            result,
            Err(EnforcementError::Storage(StorageError::new("away")))
        );
    }
}

#[cfg(test)]
mod role_tests {
    use super::*;
    use crate::test_support::FakeUserRepo;
    use domain::{Email, Username};

    fn keeper() -> User {
        User::register(
            UserId::new(uuid::Uuid::from_u128(1)),
            Username::parse("keeper_01").unwrap(),
            Email::parse("k@example.com").unwrap(),
            "hash".to_owned(),
        )
        .promoted_to_moderator()
    }

    fn reader() -> User {
        User::register(
            UserId::new(uuid::Uuid::from_u128(2)),
            Username::parse("reader_01").unwrap(),
            Email::parse("r@example.com").unwrap(),
            "hash".to_owned(),
        )
    }

    async fn seeded() -> FakeUserRepo {
        let users = FakeUserRepo::with(keeper());
        users.save(&reader()).await.unwrap();
        users
    }

    #[tokio::test]
    async fn a_moderator_grants_and_revokes_the_corrector_role() {
        let users = seeded().await;
        let granted = set_role(&users, &keeper(), reader().id(), Role::Corrector)
            .await
            .unwrap();
        assert!(granted.role().is_corrector());
        assert!(granted.role().may_correct());
        assert!(!granted.role().is_moderator());
        let revoked = set_role(&users, &keeper(), reader().id(), Role::User)
            .await
            .unwrap();
        assert!(!revoked.role().may_correct());
    }

    #[tokio::test]
    async fn a_reader_cannot_grant_a_role() {
        let users = seeded().await;
        let result = set_role(&users, &reader(), keeper().id(), Role::Corrector).await;
        assert_eq!(result, Err(EnforcementError::NotAuthorized));
    }

    #[tokio::test]
    async fn a_corrector_cannot_grant_a_role() {
        let users = seeded().await;
        let corrector = reader().with_role(Role::Corrector);
        let result = set_role(&users, &corrector, keeper().id(), Role::Moderator).await;
        assert_eq!(result, Err(EnforcementError::NotAuthorized));
    }

    #[tokio::test]
    async fn granting_a_role_to_an_unknown_account_is_refused() {
        let users = seeded().await;
        let missing = UserId::new(uuid::Uuid::from_u128(404));
        let result = set_role(&users, &keeper(), missing, Role::Corrector).await;
        assert_eq!(result, Err(EnforcementError::UserNotFound));
    }

    #[tokio::test]
    async fn a_corrector_may_not_ban_or_warn() {
        let users = seeded().await;
        let corrector = reader().with_role(Role::Corrector);
        let sessions = crate::test_support::FakeSessionRepo::new();
        let enforcement = crate::test_support::FakeEnforcementRepo::new();
        assert_eq!(
            ban_user(
                &users,
                &sessions,
                &enforcement,
                &corrector,
                keeper().id(),
                Reason::parse("spam").unwrap(),
                OffsetDateTime::UNIX_EPOCH,
                None,
            )
            .await,
            Err(EnforcementError::NotAuthorized)
        );
        assert_eq!(
            warn_user(
                &users,
                &enforcement,
                &corrector,
                WarningId::new(uuid::Uuid::nil()),
                keeper().id(),
                Reason::parse("spam").unwrap(),
                OffsetDateTime::UNIX_EPOCH,
            )
            .await,
            Err(EnforcementError::NotAuthorized)
        );
    }
}
