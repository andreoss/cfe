use crate::paging::Paged;
use crate::ports::{NotificationRepository, StorageError, StorageResult};
use domain::{Notification, NotificationId, Page, UserId};
use time::OffsetDateTime;

#[derive(Debug, PartialEq, Eq)]
pub enum MarkReadError {
    Storage(StorageError),
    NotFound,
}

pub async fn list_notifications(
    repo: &(impl NotificationRepository + ?Sized),
    recipient_id: UserId,
    page: Page,
) -> StorageResult<Paged<Notification>> {
    let items = repo.list_by_recipient(recipient_id, page).await?;
    let total = repo.count_by_recipient(recipient_id).await?;
    Ok(Paged::new(items, page, total))
}

pub async fn count_unread(
    repo: &(impl NotificationRepository + ?Sized),
    recipient_id: UserId,
) -> StorageResult<u64> {
    repo.count_unread(recipient_id).await
}

pub async fn mark_read(
    repo: &(impl NotificationRepository + ?Sized),
    recipient_id: UserId,
    id: NotificationId,
    now: OffsetDateTime,
) -> Result<Notification, MarkReadError> {
    let notification = repo
        .find_by_id(id)
        .await
        .map_err(MarkReadError::Storage)?
        .ok_or(MarkReadError::NotFound)?;
    if notification.recipient_id() != recipient_id {
        return Err(MarkReadError::NotFound);
    }
    let read = notification.marked_read(now);
    repo.update(&read).await.map_err(MarkReadError::Storage)?;
    Ok(read)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{FakeNotificationRepo, FaultNotificationRepo};
    use domain::{CommentId, TopicId};

    fn recipient() -> UserId {
        UserId::new(uuid::Uuid::nil())
    }

    fn notification(id: uuid::Uuid, owner: UserId) -> Notification {
        Notification::new(
            NotificationId::new(id),
            owner,
            UserId::new(uuid::Uuid::max()),
            TopicId::new(uuid::Uuid::nil()),
            CommentId::new(uuid::Uuid::nil()),
            OffsetDateTime::UNIX_EPOCH,
        )
    }

    #[tokio::test]
    async fn lists_only_the_recipients_own_notifications() {
        let repo = FakeNotificationRepo::new();
        repo.save(&notification(uuid::Uuid::from_u128(1), recipient()))
            .await
            .unwrap();
        repo.save(&notification(
            uuid::Uuid::from_u128(2),
            UserId::new(uuid::Uuid::max()),
        ))
        .await
        .unwrap();
        let listed = list_notifications(&repo, recipient(), Page::first())
            .await
            .unwrap();
        assert_eq!(listed.items.len(), 1);
        assert_eq!(listed.items[0].recipient_id(), recipient());
    }

    #[tokio::test]
    async fn counts_only_unread_notifications() {
        let repo = FakeNotificationRepo::new();
        repo.save(&notification(uuid::Uuid::from_u128(1), recipient()))
            .await
            .unwrap();
        let read = notification(uuid::Uuid::from_u128(2), recipient())
            .marked_read(OffsetDateTime::UNIX_EPOCH);
        repo.save(&read).await.unwrap();
        assert_eq!(count_unread(&repo, recipient()).await.unwrap(), 1);
    }

    #[tokio::test]
    async fn marks_an_own_notification_read() {
        let repo = FakeNotificationRepo::new();
        let n = notification(uuid::Uuid::from_u128(1), recipient());
        repo.save(&n).await.unwrap();
        let marked = mark_read(&repo, recipient(), n.id(), OffsetDateTime::UNIX_EPOCH)
            .await
            .unwrap();
        assert!(marked.is_read());
        assert_eq!(count_unread(&repo, recipient()).await.unwrap(), 0);
    }

    #[tokio::test]
    async fn refuses_to_mark_someone_elses_notification_read() {
        let repo = FakeNotificationRepo::new();
        let n = notification(uuid::Uuid::from_u128(1), UserId::new(uuid::Uuid::max()));
        repo.save(&n).await.unwrap();
        let result = mark_read(&repo, recipient(), n.id(), OffsetDateTime::UNIX_EPOCH).await;
        assert_eq!(result, Err(MarkReadError::NotFound));
    }

    #[tokio::test]
    async fn refuses_to_mark_an_unknown_notification_read() {
        let repo = FakeNotificationRepo::new();
        let result = mark_read(
            &repo,
            recipient(),
            NotificationId::new(uuid::Uuid::from_u128(9)),
            OffsetDateTime::UNIX_EPOCH,
        )
        .await;
        assert_eq!(result, Err(MarkReadError::NotFound));
    }

    #[tokio::test]
    async fn a_notification_list_that_cannot_be_read_is_a_storage_fault() {
        let result = list_notifications(&FaultNotificationRepo, recipient(), Page::first()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn an_unread_count_that_cannot_be_read_is_a_storage_fault() {
        let result = count_unread(&FaultNotificationRepo, recipient()).await;
        assert_eq!(result, Err(StorageError::new("away")));
    }

    #[tokio::test]
    async fn a_notification_that_cannot_be_read_is_a_storage_fault() {
        let result = mark_read(
            &FaultNotificationRepo,
            recipient(),
            NotificationId::new(uuid::Uuid::nil()),
            OffsetDateTime::UNIX_EPOCH,
        )
        .await;
        assert_eq!(
            result,
            Err(MarkReadError::Storage(StorageError::new("away")))
        );
    }
}
