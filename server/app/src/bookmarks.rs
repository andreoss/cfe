use crate::paging::Paged;
use crate::ports::StorageResult;
use crate::ports::{BookmarkRepository, StorageError, TopicRepository};
use domain::{Bookmark, Page, Topic, TopicId, UserId};
use time::OffsetDateTime;

#[derive(Debug, PartialEq, Eq)]
pub enum BookmarkError {
    Storage(StorageError),
    TopicNotFound,
}

pub async fn add_bookmark(
    topics: &(impl TopicRepository + ?Sized),
    bookmarks: &(impl BookmarkRepository + ?Sized),
    user_id: UserId,
    topic_id: TopicId,
    now: OffsetDateTime,
) -> Result<(), BookmarkError> {
    topics
        .find_by_id(topic_id)
        .await
        .map_err(BookmarkError::Storage)?
        .ok_or(BookmarkError::TopicNotFound)?;
    bookmarks
        .save(&Bookmark::new(user_id, topic_id, now))
        .await
        .map_err(BookmarkError::Storage)?;
    Ok(())
}

pub async fn remove_bookmark(
    bookmarks: &(impl BookmarkRepository + ?Sized),
    user_id: UserId,
    topic_id: TopicId,
) -> StorageResult<()> {
    bookmarks.delete(user_id, topic_id).await
}

pub async fn list_bookmarked_topics(
    bookmarks: &(impl BookmarkRepository + ?Sized),
    user_id: UserId,
    page: Page,
) -> StorageResult<Paged<Topic>> {
    let items = bookmarks.list_topics(user_id, page).await?;
    let total = bookmarks.count_topics(user_id).await?;
    Ok(Paged::new(items, page, total))
}

pub async fn is_bookmarked(
    bookmarks: &(impl BookmarkRepository + ?Sized),
    user_id: UserId,
    topic_id: TopicId,
) -> StorageResult<bool> {
    bookmarks.exists(user_id, topic_id).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{FakeBookmarkRepo, FakeTopicRepo, FaultBookmarkRepo};
    use domain::{Body, SectionId, TagSet, Title};

    fn user_id() -> UserId {
        UserId::new(uuid::Uuid::nil())
    }

    fn topic() -> Topic {
        Topic::new(
            TopicId::new(uuid::Uuid::nil()),
            SectionId::new(uuid::Uuid::nil()),
            UserId::new(uuid::Uuid::max()),
            Title::parse("Hello").unwrap(),
            Body::parse("World").unwrap(),
            TagSet::empty(),
            OffsetDateTime::UNIX_EPOCH,
        )
    }

    #[tokio::test]
    async fn saves_a_topic_and_lists_it_back() {
        let topics = FakeTopicRepo::with(topic());
        let bookmarks = FakeBookmarkRepo::new();
        assert!(
            !is_bookmarked(&bookmarks, user_id(), topic().id())
                .await
                .unwrap()
        );
        add_bookmark(
            &topics,
            &bookmarks,
            user_id(),
            topic().id(),
            OffsetDateTime::UNIX_EPOCH,
        )
        .await
        .unwrap();
        assert!(
            is_bookmarked(&bookmarks, user_id(), topic().id())
                .await
                .unwrap()
        );
        let listed = list_bookmarked_topics(&bookmarks, user_id(), Page::first())
            .await
            .unwrap();
        assert_eq!(listed.items.len(), 1);
        assert_eq!(listed.items[0].id(), topic().id());
    }

    #[tokio::test]
    async fn saving_the_same_topic_twice_keeps_one_bookmark() {
        let topics = FakeTopicRepo::with(topic());
        let bookmarks = FakeBookmarkRepo::new();
        for _ in 0..2 {
            add_bookmark(
                &topics,
                &bookmarks,
                user_id(),
                topic().id(),
                OffsetDateTime::UNIX_EPOCH,
            )
            .await
            .unwrap();
        }
        assert_eq!(
            list_bookmarked_topics(&bookmarks, user_id(), Page::first())
                .await
                .unwrap()
                .items
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn rejects_saving_an_unknown_topic() {
        let topics = FakeTopicRepo::new();
        let bookmarks = FakeBookmarkRepo::new();
        let result = add_bookmark(
            &topics,
            &bookmarks,
            user_id(),
            topic().id(),
            OffsetDateTime::UNIX_EPOCH,
        )
        .await;
        assert_eq!(result, Err(BookmarkError::TopicNotFound));
    }

    #[tokio::test]
    async fn removes_a_saved_topic() {
        let topics = FakeTopicRepo::with(topic());
        let bookmarks = FakeBookmarkRepo::new();
        add_bookmark(
            &topics,
            &bookmarks,
            user_id(),
            topic().id(),
            OffsetDateTime::UNIX_EPOCH,
        )
        .await
        .unwrap();
        remove_bookmark(&bookmarks, user_id(), topic().id())
            .await
            .unwrap();
        assert!(
            !is_bookmarked(&bookmarks, user_id(), topic().id())
                .await
                .unwrap()
        );
        assert!(
            list_bookmarked_topics(&bookmarks, user_id(), Page::first())
                .await
                .unwrap()
                .items
                .is_empty()
        );
    }

    #[tokio::test]
    async fn one_users_bookmarks_are_not_anothers() {
        let topics = FakeTopicRepo::with(topic());
        let bookmarks = FakeBookmarkRepo::new();
        add_bookmark(
            &topics,
            &bookmarks,
            user_id(),
            topic().id(),
            OffsetDateTime::UNIX_EPOCH,
        )
        .await
        .unwrap();
        let other = UserId::new(uuid::Uuid::max());
        assert!(
            !is_bookmarked(&bookmarks, other, topic().id())
                .await
                .unwrap()
        );
        assert!(
            list_bookmarked_topics(&bookmarks, other, Page::first())
                .await
                .unwrap()
                .items
                .is_empty()
        );
    }

    #[tokio::test]
    async fn a_bookmark_that_cannot_be_stored_is_a_storage_fault() {
        let topics = FakeTopicRepo::with(topic());
        let result = add_bookmark(
            &topics,
            &FaultBookmarkRepo,
            user_id(),
            topic().id(),
            OffsetDateTime::UNIX_EPOCH,
        )
        .await;
        assert!(matches!(result, Err(BookmarkError::Storage(_))));
    }

    #[tokio::test]
    async fn a_bookmark_that_cannot_be_dropped_is_a_storage_fault() {
        let result = remove_bookmark(&FaultBookmarkRepo, user_id(), topic().id()).await;
        assert_eq!(result, Err(StorageError::new("away")));
    }

    #[tokio::test]
    async fn a_bookmark_that_cannot_be_checked_is_a_storage_fault() {
        let result = is_bookmarked(&FaultBookmarkRepo, user_id(), topic().id()).await;
        assert_eq!(result, Err(StorageError::new("away")));
    }

    #[tokio::test]
    async fn a_bookmark_list_that_cannot_be_read_is_a_storage_fault() {
        let result = list_bookmarked_topics(&FaultBookmarkRepo, user_id(), Page::first()).await;
        assert!(result.is_err());
    }
}
