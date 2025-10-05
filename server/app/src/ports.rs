use domain::{
    Address, AddressBlock, AddressPost, Attachment, AttachmentId, Avatar, Ban, Bookmark,
    ClientString, Comment, CommentId, ContentItem, Criteria, Email, Group, GroupId, Invitation,
    InvitationCode, InvitationId, MailToken, Notification, NotificationId, Page, Poll, PollId,
    PollOptionId, PostRef, Reaction, ReactionKind, ReactionTarget, Remark, Report, ReportId,
    ReportTarget, Section, SectionId, Session, SessionId, SessionToken, Slug, Tag, Topic, TopicId,
    User, UserId, Username, Version, VersionId, VersionOf, Vote, Warning, Watch,
};
use time::OffsetDateTime;

#[async_trait::async_trait]
pub trait UserRepository {
    async fn find_by_username(&self, username: &Username) -> StorageResult<Option<User>>;
    async fn find_by_email(&self, email: &Email) -> StorageResult<Option<User>>;
    async fn find_by_id(&self, id: UserId) -> StorageResult<Option<User>>;
    async fn save(&self, user: &User) -> StorageResult<()>;
    async fn update(&self, user: &User) -> StorageResult<()>;
    async fn count(&self) -> StorageResult<u64>;
    async fn find_at_or_below_score(&self, score: i32) -> StorageResult<Vec<User>>;
    async fn find_unconfirmed_before(&self, cutoff: OffsetDateTime) -> StorageResult<Vec<User>>;
}

pub trait PasswordHasher {
    fn hash(&self, plain: &str) -> String;
    fn verify(&self, plain: &str, hash: &str) -> bool;
}

#[async_trait::async_trait]
pub trait SessionRepository {
    async fn save(&self, session: &Session) -> StorageResult<()>;
    async fn find_by_token(&self, token: &SessionToken) -> StorageResult<Option<Session>>;
    async fn touch(&self, id: SessionId, new_expiry: OffsetDateTime) -> StorageResult<()>;
    async fn delete(&self, id: SessionId) -> StorageResult<()>;
    async fn delete_for_user(&self, user_id: UserId) -> StorageResult<()>;
}

#[async_trait::async_trait]
pub trait SectionRepository {
    async fn save(&self, section: &Section) -> StorageResult<()>;
    async fn update(&self, section: &Section) -> StorageResult<()>;
    async fn find_by_slug(&self, slug: &Slug) -> StorageResult<Option<Section>>;
    async fn find_by_id(&self, id: SectionId) -> StorageResult<Option<Section>>;
    async fn list(&self) -> StorageResult<Vec<Section>>;
}

#[async_trait::async_trait]
pub trait TagRepository {
    async fn save(&self, tag: &Tag) -> StorageResult<()>;
    async fn find(&self, slug: &Slug) -> StorageResult<Option<Tag>>;
    async fn list(&self) -> StorageResult<Vec<Tag>>;
    async fn follow(&self, user_id: UserId, slug: &Slug) -> StorageResult<()>;
    async fn unfollow(&self, user_id: UserId, slug: &Slug) -> StorageResult<()>;
    async fn is_following(&self, user_id: UserId, slug: &Slug) -> StorageResult<bool>;
    async fn followed_by(&self, user_id: UserId) -> StorageResult<Vec<Slug>>;
    async fn followers(&self, slug: &Slug) -> StorageResult<Vec<UserId>>;
}

#[async_trait::async_trait]
pub trait TopicRepository {
    async fn all_for_archive(&self) -> StorageResult<Vec<Topic>>;
    async fn list_between(
        &self,
        from: OffsetDateTime,
        until: OffsetDateTime,
        page: Page,
    ) -> StorageResult<Vec<Topic>>;
    async fn count_between(
        &self,
        from: OffsetDateTime,
        until: OffsetDateTime,
    ) -> StorageResult<u64>;
    async fn save(&self, topic: &Topic) -> StorageResult<()>;
    async fn update(&self, topic: &Topic) -> StorageResult<()>;
    async fn find_by_id(&self, id: TopicId) -> StorageResult<Option<Topic>>;
    async fn list_by_section(&self, section_id: SectionId, page: Page)
    -> StorageResult<Vec<Topic>>;
    async fn count_by_section(&self, section_id: SectionId) -> StorageResult<u64>;
    async fn list_by_tag(&self, tag: &Slug, page: Page) -> StorageResult<Vec<Topic>>;
    async fn count_by_tag(&self, tag: &Slug) -> StorageResult<u64>;
}

#[async_trait::async_trait]
pub trait GroupRepository {
    async fn save(&self, group: &Group) -> StorageResult<()>;
    async fn update(&self, group: &Group) -> StorageResult<()>;
    async fn find_by_id(&self, id: GroupId) -> StorageResult<Option<Group>>;
    async fn find_by_slug(
        &self,
        section_id: SectionId,
        slug: &Slug,
    ) -> StorageResult<Option<Group>>;
    async fn list_by_section(&self, section_id: SectionId) -> StorageResult<Vec<Group>>;
}

#[async_trait::async_trait]
pub trait ActivityRepository {
    async fn recent(&self, limit: u32) -> StorageResult<Vec<ContentItem>>;
}

#[async_trait::async_trait]
pub trait EnforcementRepository {
    async fn save_ban(&self, user_id: UserId, ban: &Ban) -> StorageResult<()>;
    async fn find_ban(&self, user_id: UserId) -> StorageResult<Option<Ban>>;
    async fn delete_ban(&self, user_id: UserId) -> StorageResult<()>;
    async fn save_warning(&self, warning: &Warning) -> StorageResult<()>;
    async fn list_warnings(&self, user_id: UserId) -> StorageResult<Vec<Warning>>;
    async fn save_ignore(&self, user_id: UserId, ignored_id: UserId) -> StorageResult<()>;
    async fn delete_ignore(&self, user_id: UserId, ignored_id: UserId) -> StorageResult<()>;
    async fn list_ignored(&self, user_id: UserId) -> StorageResult<Vec<UserId>>;
}

#[async_trait::async_trait]
pub trait AbuseRepository {
    async fn find_address_block(&self, addr: &Address) -> StorageResult<Option<AddressBlock>>;
    async fn save_address_block(&self, addr: &Address, block: &AddressBlock) -> StorageResult<()>;
    async fn delete_address_block(&self, addr: &Address) -> StorageResult<()>;
    async fn list_address_blocks(&self) -> StorageResult<Vec<AddressBlock>>;
    async fn count_posts_by_address(
        &self,
        addr: &Address,
        since: OffsetDateTime,
    ) -> StorageResult<u64>;
    async fn count_posts_by_user(
        &self,
        user_id: UserId,
        since: OffsetDateTime,
    ) -> StorageResult<u64>;
    async fn last_post_by_user(&self, user_id: UserId) -> StorageResult<Option<OffsetDateTime>>;
    async fn record_post(
        &self,
        user_id: UserId,
        addr: &Address,
        client: Option<&ClientString>,
        target: Option<PostRef>,
        at: OffsetDateTime,
    ) -> StorageResult<()>;
    async fn refs_from_address_since(
        &self,
        addr: &Address,
        since: OffsetDateTime,
    ) -> StorageResult<Vec<PostRef>>;
    async fn record_sign_in_failure(
        &self,
        username: &str,
        addr: &Address,
        at: OffsetDateTime,
    ) -> StorageResult<()>;
    async fn count_sign_in_failures(
        &self,
        username: &str,
        addr: &Address,
        since: OffsetDateTime,
    ) -> StorageResult<u64>;
    async fn clear_sign_in_failures(&self, username: &str) -> StorageResult<()>;
    async fn has_seen_address(&self, user_id: UserId, addr: &Address) -> StorageResult<bool>;
    async fn remember_address(
        &self,
        user_id: UserId,
        addr: &Address,
        at: OffsetDateTime,
    ) -> StorageResult<()>;
    async fn posts_from_address(
        &self,
        addr: &Address,
        page: Page,
    ) -> StorageResult<Vec<AddressPost>>;
    async fn count_posts_from_address(&self, addr: &Address) -> StorageResult<u64>;
}

#[async_trait::async_trait]
pub trait AttachmentRepository {
    async fn save(&self, attachment: &Attachment) -> StorageResult<()>;
    async fn find(&self, id: AttachmentId) -> StorageResult<Option<Attachment>>;
    async fn list_for(&self, topic_id: TopicId) -> StorageResult<Vec<Attachment>>;
    async fn count_for(&self, topic_id: TopicId) -> StorageResult<u64>;
    async fn delete(&self, id: AttachmentId) -> StorageResult<()>;
}

#[async_trait::async_trait]
pub trait AvatarRepository {
    async fn save(&self, user_id: UserId, avatar: &Avatar) -> StorageResult<()>;
    async fn find_by_user(&self, user_id: UserId) -> StorageResult<Option<Avatar>>;
    async fn delete(&self, user_id: UserId) -> StorageResult<()>;
}

#[async_trait::async_trait]
pub trait BookmarkRepository {
    async fn save(&self, bookmark: &Bookmark) -> StorageResult<()>;
    async fn delete(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<()>;
    async fn exists(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<bool>;
    async fn list_topics(&self, user_id: UserId, page: Page) -> StorageResult<Vec<Topic>>;
    async fn count_topics(&self, user_id: UserId) -> StorageResult<u64>;
}

#[async_trait::async_trait]
pub trait PollRepository {
    async fn save(&self, poll: &Poll) -> StorageResult<()>;
    async fn find_by_topic(&self, topic_id: TopicId) -> StorageResult<Option<Poll>>;
    async fn save_vote(&self, vote: &Vote) -> StorageResult<()>;
    async fn counts(&self, poll_id: PollId) -> StorageResult<Vec<(PollOptionId, u64)>>;
    async fn find_vote(
        &self,
        poll_id: PollId,
        user_id: UserId,
    ) -> StorageResult<Option<PollOptionId>>;
}

#[async_trait::async_trait]
pub trait ReactionRepository {
    async fn save(&self, reaction: &Reaction) -> StorageResult<()>;
    async fn delete(&self, user_id: UserId, target: ReactionTarget) -> StorageResult<()>;
    async fn counts(&self, target: ReactionTarget) -> StorageResult<Vec<(ReactionKind, u64)>>;
    async fn find_mine(
        &self,
        user_id: UserId,
        target: ReactionTarget,
    ) -> StorageResult<Option<ReactionKind>>;
}

#[async_trait::async_trait]
pub trait NotificationRepository {
    async fn save(&self, notification: &Notification) -> StorageResult<()>;
    async fn update(&self, notification: &Notification) -> StorageResult<()>;
    async fn find_by_id(&self, id: NotificationId) -> StorageResult<Option<Notification>>;
    async fn list_by_recipient(
        &self,
        recipient_id: UserId,
        page: Page,
    ) -> StorageResult<Vec<Notification>>;
    async fn count_by_recipient(&self, recipient_id: UserId) -> StorageResult<u64>;
    async fn count_unread(&self, recipient_id: UserId) -> StorageResult<u64>;
}

#[async_trait::async_trait]
pub trait SearchRepository {
    async fn search(&self, criteria: &Criteria) -> StorageResult<Vec<ContentItem>>;
}

#[async_trait::async_trait]
pub trait VersionRepository {
    async fn save(&self, version: &Version) -> StorageResult<()>;
    async fn list_for(&self, of: VersionOf, subject_id: uuid::Uuid) -> StorageResult<Vec<Version>>;
    async fn find(&self, id: VersionId) -> StorageResult<Option<Version>>;
}

#[async_trait::async_trait]
pub trait CommentRepository {
    async fn save(&self, comment: &Comment) -> StorageResult<()>;
    async fn update(&self, comment: &Comment) -> StorageResult<()>;
    async fn find_by_id(&self, id: CommentId) -> StorageResult<Option<Comment>>;
    async fn list_by_topic(&self, topic_id: TopicId, page: Page) -> StorageResult<Vec<Comment>>;
    async fn count_roots(&self, topic_id: TopicId) -> StorageResult<u64>;
}

pub struct Message {
    pub to: String,
    pub subject: String,
    pub body: String,
}

#[async_trait::async_trait]
pub trait Mailer {
    async fn send(&self, message: &Message);
}

pub trait TokenDigest {
    fn digest(&self, secret: &str) -> String;
}

#[async_trait::async_trait]
pub trait MailTokenRepository {
    async fn save(&self, token: &MailToken) -> StorageResult<()>;
    async fn find_by_digest(&self, digest: &str) -> StorageResult<Option<MailToken>>;
}

#[async_trait::async_trait]
pub trait ReportRepository {
    async fn save(&self, report: &Report) -> StorageResult<()>;
    async fn update(&self, report: &Report) -> StorageResult<()>;
    async fn find_by_id(&self, id: ReportId) -> StorageResult<Option<Report>>;
    async fn list_open(&self, page: Page) -> StorageResult<Vec<Report>>;
    async fn count_open(&self) -> StorageResult<u64>;
    async fn count_open_for_topic(&self, topic_id: TopicId) -> StorageResult<u64>;
    async fn find_open_by_reporter(
        &self,
        reporter_id: UserId,
        target: ReportTarget,
    ) -> StorageResult<Option<Report>>;
    async fn count_by_reporter_since(
        &self,
        reporter_id: UserId,
        since: OffsetDateTime,
    ) -> StorageResult<u64>;
}

#[async_trait::async_trait]
pub trait Challenge {
    async fn verify(&self, answer: Option<&str>) -> bool;
}

#[async_trait::async_trait]
pub trait WatchRepository {
    async fn save(&self, watch: &Watch) -> StorageResult<()>;
    async fn delete(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<()>;
    async fn find(&self, user_id: UserId, topic_id: TopicId) -> StorageResult<Option<Watch>>;
    async fn watchers(&self, topic_id: TopicId) -> StorageResult<Vec<UserId>>;
    async fn list_topics(&self, user_id: UserId, page: Page) -> StorageResult<Vec<Topic>>;
    async fn count_topics(&self, user_id: UserId) -> StorageResult<u64>;
}

#[async_trait::async_trait]
pub trait InvitationRepository {
    async fn save(&self, invitation: &Invitation) -> StorageResult<()>;
    async fn claim(&self, id: InvitationId, at: OffsetDateTime) -> StorageResult<bool>;
    async fn attribute(&self, id: InvitationId, by: UserId) -> StorageResult<()>;
    async fn release(&self, id: InvitationId) -> StorageResult<()>;
    async fn find_by_code(&self, code: &InvitationCode) -> StorageResult<Option<Invitation>>;
    async fn list_by_issuer(&self, issuer_id: UserId, page: Page)
    -> StorageResult<Vec<Invitation>>;
    async fn count_by_issuer(&self, issuer_id: UserId) -> StorageResult<u64>;
    async fn count_outstanding(&self, issuer_id: UserId, now: OffsetDateTime)
    -> StorageResult<u64>;
}

#[async_trait::async_trait]
pub trait RemarkRepository {
    async fn save(&self, remark: &Remark) -> StorageResult<()>;
    async fn delete(&self, author_id: UserId, subject_id: UserId) -> StorageResult<()>;
    async fn find(&self, author_id: UserId, subject_id: UserId) -> StorageResult<Option<Remark>>;
    async fn list_by_author(&self, author_id: UserId, page: Page) -> StorageResult<Vec<Remark>>;
    async fn count_by_author(&self, author_id: UserId) -> StorageResult<u64>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageError {
    message: String,
}

impl StorageError {
    pub fn new(source: impl std::fmt::Display) -> Self {
        Self {
            message: source.to_string(),
        }
    }
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for StorageError {}

pub type StorageResult<T> = Result<T, StorageError>;
