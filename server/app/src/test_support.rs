#![cfg(test)]

use crate::ports::{
    AbuseRepository, ActivityRepository, AttachmentRepository, AvatarRepository,
    BookmarkRepository, Challenge, CommentRepository, EnforcementRepository, GroupRepository,
    InvitationRepository, MailTokenRepository, Mailer, Message, NotificationRepository,
    PasswordHasher, PollRepository, ReactionRepository, RemarkRepository, ReportRepository,
    SearchRepository, SectionRepository, SessionRepository, StorageError, StorageResult,
    TagRepository, TokenDigest, TopicRepository, UserRepository, VersionRepository,
    WatchRepository,
};
use domain::{
    Address, AddressBlock, AddressPost, Attachment, AttachmentId, Avatar, Ban, Body, Bookmark,
    ClientString, Comment, CommentId, ContentItem, Criteria, Email, Group, GroupId, Invitation,
    InvitationCode, InvitationId, MailToken, Notification, NotificationId, Page, Poll, PollId,
    PollOptionId, PostRef, Reaction, ReactionKind, ReactionTarget, Remark, Report, ReportId,
    ReportTarget, Section, SectionId, Session, SessionId, SessionToken, Slug, Tag, TagSet, Title,
    Topic, TopicId, User, UserId, Username, Version, VersionId, VersionOf, Vote, Warning, Watch,
};
use std::sync::Mutex;
use time::OffsetDateTime;

pub struct FakeUserRepo {
    users: Mutex<Vec<User>>,
}

impl FakeUserRepo {
    pub fn new() -> Self {
        Self {
            users: Mutex::new(Vec::new()),
        }
    }

    pub fn with(user: User) -> Self {
        Self {
            users: Mutex::new(vec![user]),
        }
    }
}

#[async_trait::async_trait]
impl UserRepository for FakeUserRepo {
    async fn find_by_username(&self, username: &Username) -> StorageResult<Option<User>> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .find(|u| u.username() == username)
            .cloned())
    }

    async fn find_by_email(&self, email: &Email) -> StorageResult<Option<User>> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .find(|u| u.email() == email)
            .cloned())
    }

    async fn find_by_id(&self, id: UserId) -> StorageResult<Option<User>> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .find(|u| u.id() == id)
            .cloned())
    }

    async fn save(&self, user: &User) -> StorageResult<()> {
        self.users.lock().unwrap().push(user.clone());
        Ok(())
    }

    async fn update(&self, user: &User) -> StorageResult<()> {
        let mut users = self.users.lock().unwrap();
        if let Some(existing) = users.iter_mut().find(|u| u.id() == user.id()) {
            *existing = user.clone();
        }
        Ok(())
    }

    async fn count(&self) -> StorageResult<u64> {
        Ok(self.users.lock().unwrap().len() as u64)
    }

    async fn find_at_or_below_score(&self, score: i32) -> StorageResult<Vec<User>> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .filter(|u| u.score().value() <= score)
            .cloned()
            .collect())
    }

    async fn find_unconfirmed_before(&self, cutoff: OffsetDateTime) -> StorageResult<Vec<User>> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .filter(|u| !u.is_confirmed() && u.registered_at() < cutoff)
            .cloned()
            .collect())
    }
}

pub struct FakeHasher;

impl PasswordHasher for FakeHasher {
    fn hash(&self, plain: &str) -> String {
        format!("hashed:{plain}")
    }

    fn verify(&self, plain: &str, hash: &str) -> bool {
        hash == format!("hashed:{plain}")
    }
}

pub struct FakeSessionRepo {
    sessions: Mutex<Vec<Session>>,
}

impl FakeSessionRepo {
    pub fn new() -> Self {
        Self {
            sessions: Mutex::new(Vec::new()),
        }
    }

    pub fn with(session: Session) -> Self {
        Self {
            sessions: Mutex::new(vec![session]),
        }
    }
}

#[async_trait::async_trait]
impl SessionRepository for FakeSessionRepo {
    async fn save(&self, session: &Session) -> StorageResult<()> {
        self.sessions.lock().unwrap().push(session.clone());
        Ok(())
    }

    async fn find_by_token(&self, token: &SessionToken) -> StorageResult<Option<Session>> {
        Ok(self
            .sessions
            .lock()
            .unwrap()
            .iter()
            .find(|s| s.token() == token)
            .cloned())
    }

    async fn touch(&self, id: SessionId, new_expiry: OffsetDateTime) -> StorageResult<()> {
        let mut sessions = self.sessions.lock().unwrap();
        if let Some(session) = sessions.iter_mut().find(|s| s.id() == id) {
            *session = session.extended(new_expiry);
        }
        Ok(())
    }

    async fn delete(&self, id: SessionId) -> StorageResult<()> {
        self.sessions.lock().unwrap().retain(|s| s.id() != id);
        Ok(())
    }

    async fn delete_for_user(&self, user_id: UserId) -> StorageResult<()> {
        self.sessions
            .lock()
            .unwrap()
            .retain(|s| s.user_id() != user_id);
        Ok(())
    }
}

pub struct FaultSessionRepo;

#[async_trait::async_trait]
impl SessionRepository for FaultSessionRepo {
    async fn save(&self, _session: &Session) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn find_by_token(&self, _token: &SessionToken) -> StorageResult<Option<Session>> {
        Err(StorageError::new("away"))
    }

    async fn touch(&self, _id: SessionId, _new_expiry: OffsetDateTime) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn delete(&self, _id: SessionId) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn delete_for_user(&self, _user_id: UserId) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }
}

pub struct FakeSectionRepo {
    sections: Mutex<Vec<Section>>,
}

impl FakeSectionRepo {
    pub fn new() -> Self {
        Self {
            sections: Mutex::new(Vec::new()),
        }
    }

    pub fn with(section: Section) -> Self {
        Self {
            sections: Mutex::new(vec![section]),
        }
    }
}

#[async_trait::async_trait]
impl SectionRepository for FakeSectionRepo {
    async fn save(&self, section: &Section) -> StorageResult<()> {
        self.sections.lock().unwrap().push(section.clone());
        Ok(())
    }

    async fn update(&self, section: &Section) -> StorageResult<()> {
        let mut stored = self.sections.lock().unwrap();
        if let Some(existing) = stored.iter_mut().find(|s| s.id() == section.id()) {
            *existing = section.clone();
        }
        Ok(())
    }

    async fn find_by_slug(&self, slug: &Slug) -> StorageResult<Option<Section>> {
        Ok(self
            .sections
            .lock()
            .unwrap()
            .iter()
            .find(|s| s.slug() == slug)
            .cloned())
    }

    async fn find_by_id(&self, id: SectionId) -> StorageResult<Option<Section>> {
        Ok(self
            .sections
            .lock()
            .unwrap()
            .iter()
            .find(|s| s.id() == id)
            .cloned())
    }

    async fn list(&self) -> StorageResult<Vec<Section>> {
        Ok(self.sections.lock().unwrap().clone())
    }
}

fn is_archived(topic: &Topic) -> bool {
    !topic.is_deleted() && !topic.is_draft() && !topic.is_pending()
}

pub struct FakeTopicRepo {
    topics: Mutex<Vec<Topic>>,
}

impl FakeTopicRepo {
    pub fn new() -> Self {
        Self {
            topics: Mutex::new(Vec::new()),
        }
    }

    pub fn with(topic: Topic) -> Self {
        Self {
            topics: Mutex::new(vec![topic]),
        }
    }
}

#[async_trait::async_trait]
impl TopicRepository for FakeTopicRepo {
    async fn all_for_archive(&self) -> StorageResult<Vec<Topic>> {
        Ok(self
            .topics
            .lock()
            .unwrap()
            .iter()
            .filter(|t| is_archived(t))
            .cloned()
            .collect())
    }

    async fn list_between(
        &self,
        from: OffsetDateTime,
        until: OffsetDateTime,
        page: Page,
    ) -> StorageResult<Vec<Topic>> {
        let mut found: Vec<Topic> = self
            .topics
            .lock()
            .unwrap()
            .iter()
            .filter(|t| is_archived(t) && t.created_at() >= from && t.created_at() < until)
            .cloned()
            .collect();
        found.sort_by_key(|t| std::cmp::Reverse(t.created_at()));
        Ok(found
            .into_iter()
            .skip(page.offset() as usize)
            .take(page.limit() as usize)
            .collect())
    }

    async fn count_between(
        &self,
        from: OffsetDateTime,
        until: OffsetDateTime,
    ) -> StorageResult<u64> {
        Ok(self
            .topics
            .lock()
            .unwrap()
            .iter()
            .filter(|t| is_archived(t) && t.created_at() >= from && t.created_at() < until)
            .count() as u64)
    }

    async fn save(&self, topic: &Topic) -> StorageResult<()> {
        self.topics.lock().unwrap().push(topic.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: TopicId) -> StorageResult<Option<Topic>> {
        Ok(self
            .topics
            .lock()
            .unwrap()
            .iter()
            .find(|t| t.id() == id)
            .cloned())
    }

    async fn list_by_section(
        &self,
        section_id: SectionId,
        page: Page,
    ) -> StorageResult<Vec<Topic>> {
        Ok(self
            .topics
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.section_id() == section_id)
            .skip(page.offset() as usize)
            .take(page.limit() as usize)
            .cloned()
            .collect())
    }

    async fn count_by_section(&self, section_id: SectionId) -> StorageResult<u64> {
        Ok(self
            .topics
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.section_id() == section_id)
            .count() as u64)
    }

    async fn list_by_tag(&self, tag: &Slug, page: Page) -> StorageResult<Vec<Topic>> {
        Ok(self
            .topics
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.tags().contains(tag))
            .skip(page.offset() as usize)
            .take(page.limit() as usize)
            .cloned()
            .collect())
    }

    async fn count_by_tag(&self, tag: &Slug) -> StorageResult<u64> {
        Ok(self
            .topics
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.tags().contains(tag))
            .count() as u64)
    }

    async fn update(&self, topic: &Topic) -> StorageResult<()> {
        let mut topics = self.topics.lock().unwrap();
        if let Some(existing) = topics.iter_mut().find(|t| t.id() == topic.id()) {
            *existing = topic.clone();
        }
        Ok(())
    }
}

pub struct FakeGroupRepo {
    groups: Mutex<Vec<Group>>,
}

impl FakeGroupRepo {
    pub fn new() -> Self {
        Self {
            groups: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl GroupRepository for FakeGroupRepo {
    async fn save(&self, group: &Group) -> StorageResult<()> {
        self.groups.lock().unwrap().push(group.clone());
        Ok(())
    }

    async fn update(&self, group: &Group) -> StorageResult<()> {
        let mut stored = self.groups.lock().unwrap();
        if let Some(existing) = stored.iter_mut().find(|g| g.id() == group.id()) {
            *existing = group.clone();
        }
        Ok(())
    }

    async fn find_by_id(&self, id: GroupId) -> StorageResult<Option<Group>> {
        Ok(self
            .groups
            .lock()
            .unwrap()
            .iter()
            .find(|g| g.id() == id)
            .cloned())
    }

    async fn find_by_slug(
        &self,
        section_id: SectionId,
        slug: &Slug,
    ) -> StorageResult<Option<Group>> {
        Ok(self
            .groups
            .lock()
            .unwrap()
            .iter()
            .find(|g| g.section_id() == section_id && g.slug() == slug)
            .cloned())
    }

    async fn list_by_section(&self, section_id: SectionId) -> StorageResult<Vec<Group>> {
        Ok(self
            .groups
            .lock()
            .unwrap()
            .iter()
            .filter(|g| g.section_id() == section_id)
            .cloned()
            .collect())
    }
}

pub struct FakeCommentRepo {
    comments: Mutex<Vec<Comment>>,
}

impl FakeCommentRepo {
    pub fn new() -> Self {
        Self {
            comments: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl CommentRepository for FakeCommentRepo {
    async fn save(&self, comment: &Comment) -> StorageResult<()> {
        self.comments.lock().unwrap().push(comment.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: CommentId) -> StorageResult<Option<Comment>> {
        Ok(self
            .comments
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id() == id)
            .cloned())
    }

    async fn list_by_topic(&self, topic_id: TopicId, page: Page) -> StorageResult<Vec<Comment>> {
        let all = self.comments.lock().unwrap();
        let roots: Vec<CommentId> = all
            .iter()
            .filter(|c| c.topic_id() == topic_id && c.parent_id().is_none())
            .skip(page.offset() as usize)
            .take(page.limit() as usize)
            .map(|c| c.id())
            .collect();
        Ok(all
            .iter()
            .filter(|c| {
                c.topic_id() == topic_id
                    && match c.parent_id() {
                        None => roots.contains(&c.id()),
                        Some(parent) => roots.contains(&parent),
                    }
            })
            .cloned()
            .collect())
    }

    async fn count_roots(&self, topic_id: TopicId) -> StorageResult<u64> {
        Ok(self
            .comments
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.topic_id() == topic_id && c.parent_id().is_none())
            .count() as u64)
    }

    async fn update(&self, comment: &Comment) -> StorageResult<()> {
        let mut comments = self.comments.lock().unwrap();
        if let Some(existing) = comments.iter_mut().find(|c| c.id() == comment.id()) {
            *existing = comment.clone();
        }
        Ok(())
    }
}

pub struct FaultCommentRepo;

#[async_trait::async_trait]
impl CommentRepository for FaultCommentRepo {
    async fn save(&self, _comment: &Comment) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn find_by_id(&self, _id: CommentId) -> StorageResult<Option<Comment>> {
        Err(StorageError::new("away"))
    }

    async fn list_by_topic(&self, _topic_id: TopicId, _page: Page) -> StorageResult<Vec<Comment>> {
        Err(StorageError::new("away"))
    }

    async fn count_roots(&self, _topic_id: TopicId) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }

    async fn update(&self, _comment: &Comment) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }
}

pub struct FaultVersionRepo;

#[async_trait::async_trait]
impl VersionRepository for FaultVersionRepo {
    async fn save(&self, _version: &Version) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn list_for(
        &self,
        _of: VersionOf,
        _subject_id: uuid::Uuid,
    ) -> StorageResult<Vec<Version>> {
        Err(StorageError::new("away"))
    }

    async fn find(&self, _id: VersionId) -> StorageResult<Option<Version>> {
        Err(StorageError::new("away"))
    }
}

pub struct FakeSearchRepo {
    hits: Vec<ContentItem>,
    last_query: Mutex<Option<String>>,
}

impl FakeSearchRepo {
    pub fn with(hits: Vec<ContentItem>) -> Self {
        Self {
            hits,
            last_query: Mutex::new(None),
        }
    }

    pub fn last_query(&self) -> Option<String> {
        self.last_query.lock().unwrap().clone()
    }
}

#[async_trait::async_trait]
impl SearchRepository for FakeSearchRepo {
    async fn search(&self, criteria: &Criteria) -> StorageResult<Vec<ContentItem>> {
        *self.last_query.lock().unwrap() = Some(criteria.query().as_str().to_owned());
        Ok(self
            .hits
            .iter()
            .filter(|hit| match hit {
                ContentItem::Topic(_) => criteria.scope().covers_topics(),
                ContentItem::Comment(_) => criteria.scope().covers_comments(),
            })
            .cloned()
            .collect())
    }
}

pub struct FaultSearchRepo;

#[async_trait::async_trait]
impl SearchRepository for FaultSearchRepo {
    async fn search(&self, _criteria: &Criteria) -> StorageResult<Vec<ContentItem>> {
        Err(StorageError::new("away"))
    }
}

pub struct FakeNotificationRepo {
    notifications: Mutex<Vec<Notification>>,
}

impl FakeNotificationRepo {
    pub fn new() -> Self {
        Self {
            notifications: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl NotificationRepository for FakeNotificationRepo {
    async fn save(&self, notification: &Notification) -> StorageResult<()> {
        self.notifications
            .lock()
            .unwrap()
            .push(notification.clone());
        Ok(())
    }

    async fn update(&self, notification: &Notification) -> StorageResult<()> {
        let mut all = self.notifications.lock().unwrap();
        if let Some(slot) = all.iter_mut().find(|n| n.id() == notification.id()) {
            *slot = notification.clone();
        }
        Ok(())
    }

    async fn find_by_id(&self, id: NotificationId) -> StorageResult<Option<Notification>> {
        Ok(self
            .notifications
            .lock()
            .unwrap()
            .iter()
            .find(|n| n.id() == id)
            .cloned())
    }

    async fn list_by_recipient(
        &self,
        recipient_id: UserId,
        page: Page,
    ) -> StorageResult<Vec<Notification>> {
        Ok(self
            .notifications
            .lock()
            .unwrap()
            .iter()
            .filter(|n| n.recipient_id() == recipient_id)
            .skip(page.offset() as usize)
            .take(page.limit() as usize)
            .cloned()
            .collect())
    }

    async fn count_by_recipient(&self, recipient_id: UserId) -> StorageResult<u64> {
        Ok(self
            .notifications
            .lock()
            .unwrap()
            .iter()
            .filter(|n| n.recipient_id() == recipient_id)
            .count() as u64)
    }

    async fn count_unread(&self, recipient_id: UserId) -> StorageResult<u64> {
        Ok(self
            .notifications
            .lock()
            .unwrap()
            .iter()
            .filter(|n| n.recipient_id() == recipient_id && !n.is_read())
            .count() as u64)
    }
}

pub struct FakeBookmarkRepo {
    bookmarks: Mutex<Vec<Bookmark>>,
    topics: Mutex<Vec<Topic>>,
}

impl FakeBookmarkRepo {
    pub fn new() -> Self {
        Self {
            bookmarks: Mutex::new(Vec::new()),
            topics: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl BookmarkRepository for FakeBookmarkRepo {
    async fn save(&self, bookmark: &Bookmark) -> StorageResult<()> {
        let mut all = self.bookmarks.lock().unwrap();
        if all
            .iter()
            .any(|b| b.user_id() == bookmark.user_id() && b.topic_id() == bookmark.topic_id())
        {
            return Ok(());
        }
        all.push(bookmark.clone());
        Ok(())
    }

    async fn delete(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<()> {
        self.bookmarks
            .lock()
            .unwrap()
            .retain(|b| !(b.user_id() == user_id && b.topic_id() == topic_id));
        Ok(())
    }

    async fn exists(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<bool> {
        Ok(self
            .bookmarks
            .lock()
            .unwrap()
            .iter()
            .any(|b| b.user_id() == user_id && b.topic_id() == topic_id))
    }

    async fn count_topics(&self, user_id: UserId) -> StorageResult<u64> {
        Ok(self
            .bookmarks
            .lock()
            .unwrap()
            .iter()
            .filter(|b| b.user_id() == user_id)
            .count() as u64)
    }

    async fn list_topics(&self, user_id: UserId, page: Page) -> StorageResult<Vec<Topic>> {
        let known = self.topics.lock().unwrap();
        Ok(self
            .bookmarks
            .lock()
            .unwrap()
            .iter()
            .filter(|b| b.user_id() == user_id)
            .skip(page.offset() as usize)
            .take(page.limit() as usize)
            .map(|b| {
                known
                    .iter()
                    .find(|t| t.id() == b.topic_id())
                    .cloned()
                    .unwrap_or_else(|| placeholder_topic(b.topic_id()))
            })
            .collect())
    }
}

pub struct FaultBookmarkRepo;

#[async_trait::async_trait]
impl BookmarkRepository for FaultBookmarkRepo {
    async fn save(&self, _bookmark: &Bookmark) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn delete(&self, _user_id: UserId, _topic_id: TopicId) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn exists(&self, _user_id: UserId, _topic_id: TopicId) -> StorageResult<bool> {
        Err(StorageError::new("away"))
    }

    async fn count_topics(&self, _user_id: UserId) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }

    async fn list_topics(&self, _user_id: UserId, _page: Page) -> StorageResult<Vec<Topic>> {
        Err(StorageError::new("away"))
    }
}

pub struct FaultNotificationRepo;

#[async_trait::async_trait]
impl NotificationRepository for FaultNotificationRepo {
    async fn save(&self, _notification: &Notification) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn update(&self, _notification: &Notification) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn find_by_id(&self, _id: NotificationId) -> StorageResult<Option<Notification>> {
        Err(StorageError::new("away"))
    }

    async fn list_by_recipient(
        &self,
        _recipient_id: UserId,
        _page: Page,
    ) -> StorageResult<Vec<Notification>> {
        Err(StorageError::new("away"))
    }

    async fn count_by_recipient(&self, _recipient_id: UserId) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }

    async fn count_unread(&self, _recipient_id: UserId) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }
}

fn placeholder_topic(id: TopicId) -> Topic {
    Topic::new(
        id,
        SectionId::new(uuid::Uuid::nil()),
        UserId::new(uuid::Uuid::max()),
        Title::parse("Saved").unwrap(),
        Body::parse("Saved").unwrap(),
        TagSet::empty(),
        OffsetDateTime::UNIX_EPOCH,
    )
}

pub struct FakeReactionRepo {
    reactions: Mutex<Vec<Reaction>>,
}

impl FakeReactionRepo {
    pub fn new() -> Self {
        Self {
            reactions: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl ReactionRepository for FakeReactionRepo {
    async fn save(&self, reaction: &Reaction) -> StorageResult<()> {
        let mut all = self.reactions.lock().unwrap();
        all.retain(|r| !(r.user_id() == reaction.user_id() && r.target() == reaction.target()));
        all.push(reaction.clone());
        Ok(())
    }

    async fn delete(&self, user_id: UserId, target: ReactionTarget) -> StorageResult<()> {
        self.reactions
            .lock()
            .unwrap()
            .retain(|r| !(r.user_id() == user_id && r.target() == target));
        Ok(())
    }

    async fn counts(&self, target: ReactionTarget) -> StorageResult<Vec<(ReactionKind, u64)>> {
        let all = self.reactions.lock().unwrap();
        Ok(ReactionKind::all()
            .into_iter()
            .filter_map(|kind| {
                let count = all
                    .iter()
                    .filter(|r| r.target() == target && r.kind() == kind)
                    .count() as u64;
                (count > 0).then_some((kind, count))
            })
            .collect())
    }

    async fn find_mine(
        &self,
        user_id: UserId,
        target: ReactionTarget,
    ) -> StorageResult<Option<ReactionKind>> {
        Ok(self
            .reactions
            .lock()
            .unwrap()
            .iter()
            .find(|r| r.user_id() == user_id && r.target() == target)
            .map(|r| r.kind()))
    }
}

pub struct FaultReactionRepo;

#[async_trait::async_trait]
impl ReactionRepository for FaultReactionRepo {
    async fn save(&self, _reaction: &Reaction) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn delete(&self, _user_id: UserId, _target: ReactionTarget) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn counts(&self, _target: ReactionTarget) -> StorageResult<Vec<(ReactionKind, u64)>> {
        Err(StorageError::new("away"))
    }

    async fn find_mine(
        &self,
        _user_id: UserId,
        _target: ReactionTarget,
    ) -> StorageResult<Option<ReactionKind>> {
        Err(StorageError::new("away"))
    }
}

pub struct FakePollRepo {
    polls: Mutex<Vec<Poll>>,
    votes: Mutex<Vec<Vote>>,
}

impl FakePollRepo {
    pub fn new() -> Self {
        Self {
            polls: Mutex::new(Vec::new()),
            votes: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl PollRepository for FakePollRepo {
    async fn save(&self, poll: &Poll) -> StorageResult<()> {
        self.polls
            .lock()
            .unwrap()
            .retain(|p| p.topic_id() != poll.topic_id());
        self.polls.lock().unwrap().push(poll.clone());
        Ok(())
    }

    async fn find_by_topic(&self, topic_id: TopicId) -> StorageResult<Option<Poll>> {
        Ok(self
            .polls
            .lock()
            .unwrap()
            .iter()
            .find(|p| p.topic_id() == topic_id)
            .cloned())
    }

    async fn save_vote(&self, vote: &Vote) -> StorageResult<()> {
        let mut all = self.votes.lock().unwrap();
        all.retain(|v| !(v.poll_id() == vote.poll_id() && v.user_id() == vote.user_id()));
        all.push(vote.clone());
        Ok(())
    }

    async fn counts(&self, poll_id: PollId) -> StorageResult<Vec<(PollOptionId, u64)>> {
        let all = self.votes.lock().unwrap();
        let mut out: Vec<(PollOptionId, u64)> = Vec::new();
        for vote in all.iter().filter(|v| v.poll_id() == poll_id) {
            match out.iter_mut().find(|(id, _)| *id == vote.option_id()) {
                Some(slot) => slot.1 += 1,
                None => out.push((vote.option_id(), 1)),
            }
        }
        Ok(out)
    }

    async fn find_vote(
        &self,
        poll_id: PollId,
        user_id: UserId,
    ) -> StorageResult<Option<PollOptionId>> {
        Ok(self
            .votes
            .lock()
            .unwrap()
            .iter()
            .find(|v| v.poll_id() == poll_id && v.user_id() == user_id)
            .map(|v| v.option_id()))
    }
}

pub struct FaultPollRepo;

#[async_trait::async_trait]
impl PollRepository for FaultPollRepo {
    async fn save(&self, _poll: &Poll) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn find_by_topic(&self, _topic_id: TopicId) -> StorageResult<Option<Poll>> {
        Err(StorageError::new("away"))
    }

    async fn save_vote(&self, _vote: &Vote) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn counts(&self, _poll_id: PollId) -> StorageResult<Vec<(PollOptionId, u64)>> {
        Err(StorageError::new("away"))
    }

    async fn find_vote(
        &self,
        _poll_id: PollId,
        _user_id: UserId,
    ) -> StorageResult<Option<PollOptionId>> {
        Err(StorageError::new("away"))
    }
}

pub struct FakeAvatarRepo {
    avatars: Mutex<Vec<(UserId, Avatar)>>,
}

impl FakeAvatarRepo {
    pub fn new() -> Self {
        Self {
            avatars: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl AvatarRepository for FakeAvatarRepo {
    async fn save(&self, user_id: UserId, avatar: &Avatar) -> StorageResult<()> {
        let mut all = self.avatars.lock().unwrap();
        all.retain(|(id, _)| *id != user_id);
        all.push((user_id, avatar.clone()));
        Ok(())
    }

    async fn find_by_user(&self, user_id: UserId) -> StorageResult<Option<Avatar>> {
        Ok(self
            .avatars
            .lock()
            .unwrap()
            .iter()
            .find(|(id, _)| *id == user_id)
            .map(|(_, a)| a.clone()))
    }

    async fn delete(&self, user_id: UserId) -> StorageResult<()> {
        self.avatars
            .lock()
            .unwrap()
            .retain(|(id, _)| *id != user_id);
        Ok(())
    }
}

pub struct FaultAvatarRepo;

#[async_trait::async_trait]
impl AvatarRepository for FaultAvatarRepo {
    async fn save(&self, _user_id: UserId, _avatar: &Avatar) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn find_by_user(&self, _user_id: UserId) -> StorageResult<Option<Avatar>> {
        Err(StorageError::new("away"))
    }

    async fn delete(&self, _user_id: UserId) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }
}

pub struct FakeEnforcementRepo {
    bans: Mutex<Vec<(UserId, Ban)>>,
    warnings: Mutex<Vec<Warning>>,
    ignores: Mutex<Vec<(UserId, UserId)>>,
}

impl FakeEnforcementRepo {
    pub fn new() -> Self {
        Self {
            bans: Mutex::new(Vec::new()),
            warnings: Mutex::new(Vec::new()),
            ignores: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl EnforcementRepository for FakeEnforcementRepo {
    async fn save_ban(&self, user_id: UserId, ban: &Ban) -> StorageResult<()> {
        let mut bans = self.bans.lock().unwrap();
        bans.retain(|(id, _)| *id != user_id);
        bans.push((user_id, ban.clone()));
        Ok(())
    }

    async fn find_ban(&self, user_id: UserId) -> StorageResult<Option<Ban>> {
        Ok(self
            .bans
            .lock()
            .unwrap()
            .iter()
            .find(|(id, _)| *id == user_id)
            .map(|(_, b)| b.clone()))
    }

    async fn delete_ban(&self, user_id: UserId) -> StorageResult<()> {
        self.bans.lock().unwrap().retain(|(id, _)| *id != user_id);
        Ok(())
    }

    async fn save_warning(&self, warning: &Warning) -> StorageResult<()> {
        let mut warnings = self.warnings.lock().unwrap();
        warnings.retain(|w| w.id() != warning.id());
        warnings.push(warning.clone());
        Ok(())
    }

    async fn list_warnings(&self, user_id: UserId) -> StorageResult<Vec<Warning>> {
        Ok(self
            .warnings
            .lock()
            .unwrap()
            .iter()
            .filter(|w| w.user_id() == user_id)
            .cloned()
            .collect())
    }

    async fn save_ignore(&self, user_id: UserId, ignored_id: UserId) -> StorageResult<()> {
        let mut ignores = self.ignores.lock().unwrap();
        if !ignores
            .iter()
            .any(|(a, b)| *a == user_id && *b == ignored_id)
        {
            ignores.push((user_id, ignored_id));
        }
        Ok(())
    }

    async fn delete_ignore(&self, user_id: UserId, ignored_id: UserId) -> StorageResult<()> {
        self.ignores
            .lock()
            .unwrap()
            .retain(|(a, b)| !(*a == user_id && *b == ignored_id));
        Ok(())
    }

    async fn list_ignored(&self, user_id: UserId) -> StorageResult<Vec<UserId>> {
        Ok(self
            .ignores
            .lock()
            .unwrap()
            .iter()
            .filter(|(a, _)| *a == user_id)
            .map(|(_, b)| *b)
            .collect())
    }
}

pub struct FaultEnforcementRepo;

#[async_trait::async_trait]
impl EnforcementRepository for FaultEnforcementRepo {
    async fn save_ban(&self, _user_id: UserId, _ban: &Ban) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn find_ban(&self, _user_id: UserId) -> StorageResult<Option<Ban>> {
        Err(StorageError::new("away"))
    }

    async fn delete_ban(&self, _user_id: UserId) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn save_warning(&self, _warning: &Warning) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn list_warnings(&self, _user_id: UserId) -> StorageResult<Vec<Warning>> {
        Err(StorageError::new("away"))
    }

    async fn save_ignore(&self, _user_id: UserId, _ignored_id: UserId) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn delete_ignore(&self, _user_id: UserId, _ignored_id: UserId) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn list_ignored(&self, _user_id: UserId) -> StorageResult<Vec<UserId>> {
        Err(StorageError::new("away"))
    }
}

pub struct FakeActivityRepo {
    items: Vec<ContentItem>,
    last_limit: Mutex<Option<u32>>,
}

impl FakeActivityRepo {
    pub fn with(items: Vec<ContentItem>) -> Self {
        Self {
            items,
            last_limit: Mutex::new(None),
        }
    }

    pub fn last_limit(&self) -> Option<u32> {
        *self.last_limit.lock().unwrap()
    }
}

#[async_trait::async_trait]
impl ActivityRepository for FakeActivityRepo {
    async fn recent(&self, limit: u32) -> StorageResult<Vec<ContentItem>> {
        *self.last_limit.lock().unwrap() = Some(limit);
        Ok(self.items.clone())
    }
}

pub struct FaultActivityRepo;

#[async_trait::async_trait]
impl ActivityRepository for FaultActivityRepo {
    async fn recent(&self, _limit: u32) -> StorageResult<Vec<ContentItem>> {
        Err(StorageError::new("away"))
    }
}

pub struct PlainDigest;

impl TokenDigest for PlainDigest {
    fn digest(&self, secret: &str) -> String {
        format!("digest:{secret}")
    }
}

pub struct FakeMailer {
    sent: Mutex<Vec<(String, String, String)>>,
}

pub struct SentMessage {
    pub to: String,
    pub subject: String,
    pub body: String,
}

impl FakeMailer {
    pub fn new() -> Self {
        Self {
            sent: Mutex::new(Vec::new()),
        }
    }

    pub fn sent(&self) -> Vec<SentMessage> {
        self.sent
            .lock()
            .unwrap()
            .iter()
            .map(|(to, subject, body)| SentMessage {
                to: to.clone(),
                subject: subject.clone(),
                body: body.clone(),
            })
            .collect()
    }
}

#[async_trait::async_trait]
impl Mailer for FakeMailer {
    async fn send(&self, message: &Message) {
        self.sent.lock().unwrap().push((
            message.to.clone(),
            message.subject.clone(),
            message.body.clone(),
        ));
    }
}

pub struct FakeMailTokenRepo {
    tokens: Mutex<Vec<MailToken>>,
}

impl FakeMailTokenRepo {
    pub fn new() -> Self {
        Self {
            tokens: Mutex::new(Vec::new()),
        }
    }

    pub fn all(&self) -> Vec<MailToken> {
        self.tokens.lock().unwrap().clone()
    }
}

#[async_trait::async_trait]
impl MailTokenRepository for FakeMailTokenRepo {
    async fn save(&self, token: &MailToken) -> StorageResult<()> {
        let mut all = self.tokens.lock().unwrap();
        all.retain(|t| t.id() != token.id());
        all.push(token.clone());
        Ok(())
    }

    async fn find_by_digest(&self, digest: &str) -> StorageResult<Option<MailToken>> {
        Ok(self
            .tokens
            .lock()
            .unwrap()
            .iter()
            .find(|t| t.digest() == digest)
            .cloned())
    }
}

type PostRecord = (UserId, Address, Option<ClientString>, OffsetDateTime);

pub struct FakeAbuseRepo {
    blocks: Mutex<Vec<AddressBlock>>,
    posts: Mutex<Vec<PostRecord>>,
    refs: Mutex<Vec<(Address, PostRef, OffsetDateTime)>>,
    failures: Mutex<Vec<(String, Address, OffsetDateTime)>>,
    seen: Mutex<Vec<(UserId, Address)>>,
}

impl FakeAbuseRepo {
    pub fn new() -> Self {
        Self {
            blocks: Mutex::new(Vec::new()),
            posts: Mutex::new(Vec::new()),
            refs: Mutex::new(Vec::new()),
            failures: Mutex::new(Vec::new()),
            seen: Mutex::new(Vec::new()),
        }
    }

    pub fn insert_block(&self, block: AddressBlock) {
        let mut blocks = self.blocks.lock().unwrap();
        blocks.retain(|b| b.addr() != block.addr());
        blocks.push(block);
    }

    pub fn set_last_post(&self, user_id: UserId, at: OffsetDateTime) {
        self.posts
            .lock()
            .unwrap()
            .push((user_id, Address::parse("0.0.0.0").unwrap(), None, at));
    }

    pub fn set_address_posts(&self, addr: &Address, at: OffsetDateTime, count: u64) {
        let mut posts = self.posts.lock().unwrap();
        for _ in 0..count {
            posts.push((UserId::new(uuid::Uuid::nil()), addr.clone(), None, at));
        }
    }
}

#[async_trait::async_trait]
impl AbuseRepository for FakeAbuseRepo {
    async fn find_address_block(&self, addr: &Address) -> StorageResult<Option<AddressBlock>> {
        Ok(self
            .blocks
            .lock()
            .unwrap()
            .iter()
            .find(|b| b.addr() == addr)
            .cloned())
    }

    async fn save_address_block(&self, _addr: &Address, block: &AddressBlock) -> StorageResult<()> {
        self.insert_block(block.clone());
        Ok(())
    }

    async fn delete_address_block(&self, addr: &Address) -> StorageResult<()> {
        let mut blocks = self.blocks.lock().unwrap();
        blocks.retain(|b| b.addr() != addr);
        Ok(())
    }

    async fn list_address_blocks(&self) -> StorageResult<Vec<AddressBlock>> {
        Ok(self.blocks.lock().unwrap().clone())
    }

    async fn count_posts_by_address(
        &self,
        addr: &Address,
        since: OffsetDateTime,
    ) -> StorageResult<u64> {
        Ok(self
            .posts
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, a, _, at)| a == addr && *at >= since)
            .count() as u64)
    }

    async fn last_post_by_user(&self, user_id: UserId) -> StorageResult<Option<OffsetDateTime>> {
        Ok(self
            .posts
            .lock()
            .unwrap()
            .iter()
            .filter(|(u, _, _, _)| *u == user_id)
            .map(|(_, _, _, at)| *at)
            .max())
    }

    async fn count_posts_by_user(
        &self,
        user_id: UserId,
        since: OffsetDateTime,
    ) -> StorageResult<u64> {
        Ok(self
            .posts
            .lock()
            .unwrap()
            .iter()
            .filter(|(u, _, _, at)| *u == user_id && *at >= since)
            .count() as u64)
    }

    async fn record_post(
        &self,
        user_id: UserId,
        addr: &Address,
        client: Option<&ClientString>,
        target: Option<PostRef>,
        at: OffsetDateTime,
    ) -> StorageResult<()> {
        self.posts
            .lock()
            .unwrap()
            .push((user_id, addr.clone(), client.cloned(), at));
        if let Some(target) = target {
            self.refs.lock().unwrap().push((addr.clone(), target, at));
        }
        Ok(())
    }

    async fn refs_from_address_since(
        &self,
        addr: &Address,
        since: OffsetDateTime,
    ) -> StorageResult<Vec<PostRef>> {
        Ok(self
            .refs
            .lock()
            .unwrap()
            .iter()
            .filter(|(a, _, at)| a == addr && *at >= since)
            .map(|(_, r, _)| *r)
            .collect())
    }

    async fn record_sign_in_failure(
        &self,
        username: &str,
        addr: &Address,
        at: OffsetDateTime,
    ) -> StorageResult<()> {
        self.failures
            .lock()
            .unwrap()
            .push((username.to_owned(), addr.clone(), at));
        Ok(())
    }

    async fn count_sign_in_failures(
        &self,
        username: &str,
        addr: &Address,
        since: OffsetDateTime,
    ) -> StorageResult<u64> {
        Ok(self
            .failures
            .lock()
            .unwrap()
            .iter()
            .filter(|(u, a, at)| u == username && a == addr && *at >= since)
            .count() as u64)
    }

    async fn clear_sign_in_failures(&self, username: &str) -> StorageResult<()> {
        self.failures
            .lock()
            .unwrap()
            .retain(|(u, _, _)| u != username);
        Ok(())
    }

    async fn has_seen_address(&self, user_id: UserId, addr: &Address) -> StorageResult<bool> {
        Ok(self
            .seen
            .lock()
            .unwrap()
            .iter()
            .any(|(u, a)| *u == user_id && a == addr))
    }

    async fn remember_address(
        &self,
        user_id: UserId,
        addr: &Address,
        _at: OffsetDateTime,
    ) -> StorageResult<()> {
        self.seen.lock().unwrap().push((user_id, addr.clone()));
        Ok(())
    }

    async fn posts_from_address(
        &self,
        addr: &Address,
        page: Page,
    ) -> StorageResult<Vec<AddressPost>> {
        Ok(self
            .posts
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, a, _, _)| a == addr)
            .skip(page.offset() as usize)
            .take(page.limit() as usize)
            .map(|(u, a, c, at)| AddressPost::new(*u, a.clone(), c.clone(), *at))
            .collect())
    }

    async fn count_posts_from_address(&self, addr: &Address) -> StorageResult<u64> {
        Ok(self
            .posts
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, a, _, _)| a == addr)
            .count() as u64)
    }
}

pub struct FaultAbuseRepo;

#[async_trait::async_trait]
impl AbuseRepository for FaultAbuseRepo {
    async fn find_address_block(&self, _addr: &Address) -> StorageResult<Option<AddressBlock>> {
        Err(StorageError::new("away"))
    }

    async fn save_address_block(
        &self,
        _addr: &Address,
        _block: &AddressBlock,
    ) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn delete_address_block(&self, _addr: &Address) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn list_address_blocks(&self) -> StorageResult<Vec<AddressBlock>> {
        Err(StorageError::new("away"))
    }

    async fn count_posts_by_address(
        &self,
        _addr: &Address,
        _since: OffsetDateTime,
    ) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }

    async fn count_posts_by_user(
        &self,
        _user_id: UserId,
        _since: OffsetDateTime,
    ) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }

    async fn last_post_by_user(&self, _user_id: UserId) -> StorageResult<Option<OffsetDateTime>> {
        Err(StorageError::new("away"))
    }

    async fn record_post(
        &self,
        _user_id: UserId,
        _addr: &Address,
        _client: Option<&ClientString>,
        _target: Option<PostRef>,
        _at: OffsetDateTime,
    ) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn refs_from_address_since(
        &self,
        _addr: &Address,
        _since: OffsetDateTime,
    ) -> StorageResult<Vec<PostRef>> {
        Err(StorageError::new("away"))
    }

    async fn record_sign_in_failure(
        &self,
        _username: &str,
        _addr: &Address,
        _at: OffsetDateTime,
    ) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn count_sign_in_failures(
        &self,
        _username: &str,
        _addr: &Address,
        _since: OffsetDateTime,
    ) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }

    async fn clear_sign_in_failures(&self, _username: &str) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn has_seen_address(&self, _user_id: UserId, _addr: &Address) -> StorageResult<bool> {
        Err(StorageError::new("away"))
    }

    async fn remember_address(
        &self,
        _user_id: UserId,
        _addr: &Address,
        _at: OffsetDateTime,
    ) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn posts_from_address(
        &self,
        _addr: &Address,
        _page: Page,
    ) -> StorageResult<Vec<AddressPost>> {
        Err(StorageError::new("away"))
    }

    async fn count_posts_from_address(&self, _addr: &Address) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }
}

pub struct FakeReportRepo {
    reports: Mutex<Vec<Report>>,
    recent: Mutex<Vec<(UserId, u64)>>,
}

impl FakeReportRepo {
    pub fn new() -> Self {
        Self {
            reports: Mutex::new(Vec::new()),
            recent: Mutex::new(Vec::new()),
        }
    }

    pub fn set_recent_count(&self, reporter_id: UserId, count: u64) {
        self.recent.lock().unwrap().push((reporter_id, count));
    }
}

#[async_trait::async_trait]
impl ReportRepository for FakeReportRepo {
    async fn save(&self, report: &Report) -> StorageResult<()> {
        self.reports.lock().unwrap().push(report.clone());
        Ok(())
    }

    async fn update(&self, report: &Report) -> StorageResult<()> {
        let mut stored = self.reports.lock().unwrap();
        if let Some(slot) = stored.iter_mut().find(|r| r.id() == report.id()) {
            *slot = report.clone();
        }
        Ok(())
    }

    async fn find_by_id(&self, id: ReportId) -> StorageResult<Option<Report>> {
        Ok(self
            .reports
            .lock()
            .unwrap()
            .iter()
            .find(|r| r.id() == id)
            .cloned())
    }

    async fn list_open(&self, page: Page) -> StorageResult<Vec<Report>> {
        Ok(self
            .reports
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.is_open())
            .skip(page.offset() as usize)
            .take(page.size() as usize)
            .cloned()
            .collect())
    }

    async fn count_open(&self) -> StorageResult<u64> {
        Ok(self
            .reports
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.is_open())
            .count() as u64)
    }

    async fn count_open_for_topic(&self, topic_id: TopicId) -> StorageResult<u64> {
        Ok(self
            .reports
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.is_open() && r.target().topic_id() == topic_id)
            .count() as u64)
    }

    async fn find_open_by_reporter(
        &self,
        reporter_id: UserId,
        target: ReportTarget,
    ) -> StorageResult<Option<Report>> {
        Ok(self
            .reports
            .lock()
            .unwrap()
            .iter()
            .find(|r| r.is_open() && r.reporter_id() == reporter_id && r.target() == target)
            .cloned())
    }

    async fn count_by_reporter_since(
        &self,
        reporter_id: UserId,
        _since: OffsetDateTime,
    ) -> StorageResult<u64> {
        let forced = self
            .recent
            .lock()
            .unwrap()
            .iter()
            .find(|(id, _)| *id == reporter_id)
            .map(|(_, count)| *count);
        Ok(match forced {
            Some(count) => count,
            None => self
                .reports
                .lock()
                .unwrap()
                .iter()
                .filter(|r| r.reporter_id() == reporter_id)
                .count() as u64,
        })
    }
}

pub struct FaultReportRepo;

#[async_trait::async_trait]
impl ReportRepository for FaultReportRepo {
    async fn save(&self, _report: &Report) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn update(&self, _report: &Report) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn find_by_id(&self, _id: ReportId) -> StorageResult<Option<Report>> {
        Err(StorageError::new("away"))
    }

    async fn list_open(&self, _page: Page) -> StorageResult<Vec<Report>> {
        Err(StorageError::new("away"))
    }

    async fn count_open(&self) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }

    async fn count_open_for_topic(&self, _topic_id: TopicId) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }

    async fn find_open_by_reporter(
        &self,
        _reporter_id: UserId,
        _target: ReportTarget,
    ) -> StorageResult<Option<Report>> {
        Err(StorageError::new("away"))
    }

    async fn count_by_reporter_since(
        &self,
        _reporter_id: UserId,
        _since: OffsetDateTime,
    ) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }
}

pub struct FakeChallenge {
    expected: Option<String>,
}

impl FakeChallenge {
    pub fn accepting() -> Self {
        Self { expected: None }
    }

    pub fn expecting(answer: &str) -> Self {
        Self {
            expected: Some(answer.to_owned()),
        }
    }
}

#[async_trait::async_trait]
impl Challenge for FakeChallenge {
    async fn verify(&self, answer: Option<&str>) -> bool {
        match &self.expected {
            None => true,
            Some(expected) => answer == Some(expected.as_str()),
        }
    }
}

pub struct FakeWatchRepo {
    watches: Mutex<Vec<Watch>>,
    topics: Mutex<Vec<Topic>>,
}

impl FakeWatchRepo {
    pub fn new() -> Self {
        Self {
            watches: Mutex::new(Vec::new()),
            topics: Mutex::new(Vec::new()),
        }
    }

    pub fn hold(&self, topic: Topic) {
        self.topics.lock().unwrap().push(topic);
    }
}

#[async_trait::async_trait]
impl WatchRepository for FakeWatchRepo {
    async fn save(&self, watch: &Watch) -> StorageResult<()> {
        let mut stored = self.watches.lock().unwrap();
        if stored
            .iter()
            .any(|w| w.user_id() == watch.user_id() && w.topic_id() == watch.topic_id())
        {
            return Ok(());
        }
        stored.push(watch.clone());
        Ok(())
    }

    async fn delete(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<()> {
        self.watches
            .lock()
            .unwrap()
            .retain(|w| !(w.user_id() == user_id && w.topic_id() == topic_id));
        Ok(())
    }

    async fn find(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<Option<Watch>> {
        Ok(self
            .watches
            .lock()
            .unwrap()
            .iter()
            .find(|w| w.user_id() == user_id && w.topic_id() == topic_id)
            .cloned())
    }

    async fn watchers(&self, topic_id: TopicId) -> StorageResult<Vec<UserId>> {
        Ok(self
            .watches
            .lock()
            .unwrap()
            .iter()
            .filter(|w| w.topic_id() == topic_id)
            .map(|w| w.user_id())
            .collect())
    }

    async fn list_topics(&self, user_id: UserId, page: Page) -> StorageResult<Vec<Topic>> {
        let watched: Vec<TopicId> = self
            .watches
            .lock()
            .unwrap()
            .iter()
            .filter(|w| w.user_id() == user_id)
            .map(|w| w.topic_id())
            .collect();
        Ok(self
            .topics
            .lock()
            .unwrap()
            .iter()
            .filter(|t| watched.contains(&t.id()))
            .skip(page.offset() as usize)
            .take(page.limit() as usize)
            .cloned()
            .collect())
    }

    async fn count_topics(&self, user_id: UserId) -> StorageResult<u64> {
        Ok(self
            .watches
            .lock()
            .unwrap()
            .iter()
            .filter(|w| w.user_id() == user_id)
            .count() as u64)
    }
}

pub struct FaultWatchRepo;

#[async_trait::async_trait]
impl WatchRepository for FaultWatchRepo {
    async fn save(&self, _watch: &Watch) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn delete(&self, _user_id: UserId, _topic_id: TopicId) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn find(&self, _user_id: UserId, _topic_id: TopicId) -> StorageResult<Option<Watch>> {
        Err(StorageError::new("away"))
    }

    async fn watchers(&self, _topic_id: TopicId) -> StorageResult<Vec<UserId>> {
        Err(StorageError::new("away"))
    }

    async fn list_topics(&self, _user_id: UserId, _page: Page) -> StorageResult<Vec<Topic>> {
        Err(StorageError::new("away"))
    }

    async fn count_topics(&self, _user_id: UserId) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }
}

pub struct FakeInvitationRepo {
    invitations: Mutex<Vec<Invitation>>,
}

impl FakeInvitationRepo {
    pub fn new() -> Self {
        Self {
            invitations: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl InvitationRepository for FakeInvitationRepo {
    async fn save(&self, invitation: &Invitation) -> StorageResult<()> {
        let mut stored = self.invitations.lock().unwrap();
        stored.retain(|i| i.id() != invitation.id());
        stored.push(invitation.clone());
        Ok(())
    }

    async fn claim(&self, id: InvitationId, at: OffsetDateTime) -> StorageResult<bool> {
        let mut stored = self.invitations.lock().unwrap();
        let Some(found) = stored.iter_mut().find(|i| i.id() == id) else {
            return Ok(false);
        };
        if found.is_spent() {
            return Ok(false);
        }
        *found = found.claimed(at);
        Ok(true)
    }

    async fn attribute(&self, id: InvitationId, by: UserId) -> StorageResult<()> {
        let mut stored = self.invitations.lock().unwrap();
        if let Some(found) = stored.iter_mut().find(|i| i.id() == id) {
            *found = found.attributed(by);
        }
        Ok(())
    }

    async fn release(&self, id: InvitationId) -> StorageResult<()> {
        let mut stored = self.invitations.lock().unwrap();
        if let Some(found) = stored.iter_mut().find(|i| i.id() == id) {
            *found = found.released();
        }
        Ok(())
    }

    async fn find_by_code(&self, code: &InvitationCode) -> StorageResult<Option<Invitation>> {
        Ok(self
            .invitations
            .lock()
            .unwrap()
            .iter()
            .find(|i| i.code() == code)
            .cloned())
    }

    async fn list_by_issuer(
        &self,
        issuer_id: UserId,
        page: Page,
    ) -> StorageResult<Vec<Invitation>> {
        let mut mine: Vec<Invitation> = self
            .invitations
            .lock()
            .unwrap()
            .iter()
            .filter(|i| i.issuer_id() == issuer_id)
            .cloned()
            .collect();
        mine.sort_by_key(|i| std::cmp::Reverse(i.created_at()));
        Ok(mine
            .into_iter()
            .skip(page.offset() as usize)
            .take(page.limit() as usize)
            .collect())
    }

    async fn count_by_issuer(&self, issuer_id: UserId) -> StorageResult<u64> {
        Ok(self
            .invitations
            .lock()
            .unwrap()
            .iter()
            .filter(|i| i.issuer_id() == issuer_id)
            .count() as u64)
    }

    async fn count_outstanding(
        &self,
        issuer_id: UserId,
        now: OffsetDateTime,
    ) -> StorageResult<u64> {
        Ok(self
            .invitations
            .lock()
            .unwrap()
            .iter()
            .filter(|i| i.issuer_id() == issuer_id && i.is_spendable_at(now))
            .count() as u64)
    }
}

pub struct FaultInvitationRepo;

#[async_trait::async_trait]
impl InvitationRepository for FaultInvitationRepo {
    async fn save(&self, _invitation: &Invitation) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn claim(&self, _id: InvitationId, _at: OffsetDateTime) -> StorageResult<bool> {
        Err(StorageError::new("away"))
    }

    async fn attribute(&self, _id: InvitationId, _by: UserId) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn release(&self, _id: InvitationId) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn find_by_code(&self, _code: &InvitationCode) -> StorageResult<Option<Invitation>> {
        Err(StorageError::new("away"))
    }

    async fn list_by_issuer(
        &self,
        _issuer_id: UserId,
        _page: Page,
    ) -> StorageResult<Vec<Invitation>> {
        Err(StorageError::new("away"))
    }

    async fn count_by_issuer(&self, _issuer_id: UserId) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }

    async fn count_outstanding(
        &self,
        _issuer_id: UserId,
        _now: OffsetDateTime,
    ) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }
}

pub struct FakeAttachmentRepo {
    attachments: Mutex<Vec<Attachment>>,
}

impl FakeAttachmentRepo {
    pub fn new() -> Self {
        Self {
            attachments: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl AttachmentRepository for FakeAttachmentRepo {
    async fn save(&self, attachment: &Attachment) -> StorageResult<()> {
        let mut stored = self.attachments.lock().unwrap();
        stored.retain(|a| a.id() != attachment.id());
        stored.push(attachment.clone());
        Ok(())
    }

    async fn find(&self, id: AttachmentId) -> StorageResult<Option<Attachment>> {
        Ok(self
            .attachments
            .lock()
            .unwrap()
            .iter()
            .find(|a| a.id() == id)
            .cloned())
    }

    async fn list_for(&self, topic_id: TopicId) -> StorageResult<Vec<Attachment>> {
        Ok(self
            .attachments
            .lock()
            .unwrap()
            .iter()
            .filter(|a| a.topic_id() == topic_id)
            .cloned()
            .collect())
    }

    async fn count_for(&self, topic_id: TopicId) -> StorageResult<u64> {
        Ok(self
            .attachments
            .lock()
            .unwrap()
            .iter()
            .filter(|a| a.topic_id() == topic_id)
            .count() as u64)
    }

    async fn delete(&self, id: AttachmentId) -> StorageResult<()> {
        self.attachments.lock().unwrap().retain(|a| a.id() != id);
        Ok(())
    }
}

pub struct FaultAttachmentRepo;

#[async_trait::async_trait]
impl AttachmentRepository for FaultAttachmentRepo {
    async fn save(&self, _attachment: &Attachment) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn find(&self, _id: AttachmentId) -> StorageResult<Option<Attachment>> {
        Err(StorageError::new("away"))
    }

    async fn list_for(&self, _topic_id: TopicId) -> StorageResult<Vec<Attachment>> {
        Err(StorageError::new("away"))
    }

    async fn count_for(&self, _topic_id: TopicId) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }

    async fn delete(&self, _id: AttachmentId) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }
}

pub struct FakeTagRepo {
    tags: Mutex<Vec<Tag>>,
    follows: Mutex<Vec<(UserId, Slug)>>,
}

impl FakeTagRepo {
    pub fn new() -> Self {
        Self {
            tags: Mutex::new(Vec::new()),
            follows: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl TagRepository for FakeTagRepo {
    async fn save(&self, tag: &Tag) -> StorageResult<()> {
        let mut stored = self.tags.lock().unwrap();
        stored.retain(|t| t.slug() != tag.slug());
        stored.push(tag.clone());
        Ok(())
    }

    async fn find(&self, slug: &Slug) -> StorageResult<Option<Tag>> {
        Ok(self
            .tags
            .lock()
            .unwrap()
            .iter()
            .find(|t| t.slug() == slug)
            .cloned())
    }

    async fn list(&self) -> StorageResult<Vec<Tag>> {
        Ok(self.tags.lock().unwrap().clone())
    }

    async fn follow(&self, user_id: UserId, slug: &Slug) -> StorageResult<()> {
        let mut stored = self.follows.lock().unwrap();
        if !stored.iter().any(|(u, s)| *u == user_id && s == slug) {
            stored.push((user_id, slug.clone()));
        }
        Ok(())
    }

    async fn unfollow(&self, user_id: UserId, slug: &Slug) -> StorageResult<()> {
        self.follows
            .lock()
            .unwrap()
            .retain(|(u, s)| !(*u == user_id && s == slug));
        Ok(())
    }

    async fn is_following(&self, user_id: UserId, slug: &Slug) -> StorageResult<bool> {
        Ok(self
            .follows
            .lock()
            .unwrap()
            .iter()
            .any(|(u, s)| *u == user_id && s == slug))
    }

    async fn followed_by(&self, user_id: UserId) -> StorageResult<Vec<Slug>> {
        Ok(self
            .follows
            .lock()
            .unwrap()
            .iter()
            .filter(|(u, _)| *u == user_id)
            .map(|(_, s)| s.clone())
            .collect())
    }

    async fn followers(&self, slug: &Slug) -> StorageResult<Vec<UserId>> {
        Ok(self
            .follows
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, s)| s == slug)
            .map(|(u, _)| *u)
            .collect())
    }
}

pub struct FakeVersionRepo {
    versions: Mutex<Vec<Version>>,
}

impl FakeVersionRepo {
    pub fn new() -> Self {
        Self {
            versions: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl VersionRepository for FakeVersionRepo {
    async fn save(&self, version: &Version) -> StorageResult<()> {
        self.versions.lock().unwrap().push(version.clone());
        Ok(())
    }

    async fn list_for(&self, of: VersionOf, subject_id: uuid::Uuid) -> StorageResult<Vec<Version>> {
        Ok(self
            .versions
            .lock()
            .unwrap()
            .iter()
            .filter(|v| v.of() == of && v.subject_id() == subject_id)
            .cloned()
            .collect())
    }

    async fn find(&self, id: VersionId) -> StorageResult<Option<Version>> {
        Ok(self
            .versions
            .lock()
            .unwrap()
            .iter()
            .find(|v| v.id() == id)
            .cloned())
    }
}

pub struct FakeRemarkRepo {
    remarks: Mutex<Vec<Remark>>,
}

impl FakeRemarkRepo {
    pub fn new() -> Self {
        Self {
            remarks: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl RemarkRepository for FakeRemarkRepo {
    async fn save(&self, remark: &Remark) -> StorageResult<()> {
        let mut stored = self.remarks.lock().unwrap();
        stored.retain(|r| {
            !(r.author_id() == remark.author_id() && r.subject_id() == remark.subject_id())
        });
        stored.push(remark.clone());
        Ok(())
    }

    async fn delete(&self, author_id: UserId, subject_id: UserId) -> StorageResult<()> {
        self.remarks
            .lock()
            .unwrap()
            .retain(|r| !(r.author_id() == author_id && r.subject_id() == subject_id));
        Ok(())
    }

    async fn find(&self, author_id: UserId, subject_id: UserId) -> StorageResult<Option<Remark>> {
        Ok(self
            .remarks
            .lock()
            .unwrap()
            .iter()
            .find(|r| r.author_id() == author_id && r.subject_id() == subject_id)
            .cloned())
    }

    async fn list_by_author(&self, author_id: UserId, page: Page) -> StorageResult<Vec<Remark>> {
        Ok(self
            .remarks
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.author_id() == author_id)
            .skip(page.offset() as usize)
            .take(page.limit() as usize)
            .cloned()
            .collect())
    }

    async fn count_by_author(&self, author_id: UserId) -> StorageResult<u64> {
        Ok(self
            .remarks
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.author_id() == author_id)
            .count() as u64)
    }
}

pub struct FaultRemarkRepo;

#[async_trait::async_trait]
impl RemarkRepository for FaultRemarkRepo {
    async fn save(&self, _remark: &Remark) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn delete(&self, _author_id: UserId, _subject_id: UserId) -> StorageResult<()> {
        Err(StorageError::new("away"))
    }

    async fn find(&self, _author_id: UserId, _subject_id: UserId) -> StorageResult<Option<Remark>> {
        Err(StorageError::new("away"))
    }

    async fn list_by_author(&self, _author_id: UserId, _page: Page) -> StorageResult<Vec<Remark>> {
        Err(StorageError::new("away"))
    }

    async fn count_by_author(&self, _author_id: UserId) -> StorageResult<u64> {
        Err(StorageError::new("away"))
    }
}
