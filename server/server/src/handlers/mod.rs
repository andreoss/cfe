use crate::auth::{Author, ClientAgent, ClientIp, CurrentUser, OptionalUser, SESSION_COOKIE};
use crate::backend::Backend;
use crate::hasher::Argon2Hasher;
use app::{
    AbuseError, AdmissionError, AvatarLookupError, BookmarkError, ChangeEmailError,
    ChangePasswordError, CommitTopicError, CreateGroupError, CreatePollError, CreateTopicError,
    DeleteError, EditError, EnforcementError, GroupEditError, IssueError, ListTopicsError,
    MarkReadError, MoveTopicError, PollResults, PostCommentError, ReactionSummary, RegisterError,
    RemarkError, ReportError, RestoreError, SectionError, SetPostscoreError, SignInError,
    SpendError, UpdateBioError, VoteError, WatchError, acknowledge_warnings, active_ban,
    add_bookmark, admit, attach_image, ban_user, block_address, cast_vote, change_password,
    clear_avatar, clear_reaction, clear_remark, clear_sign_in_failures, close_report,
    comment_history, commit_topic, confirm_activation, confirm_email_change, count_open_for_topic,
    count_unread, create_group, create_poll, create_section, create_session, create_topic,
    delete_comment, delete_topic, deregister, describe_tag, edit_comment, edit_topic,
    end_every_session, enforce_posting, enforce_registration_challenge, enforce_sign_in_attempts,
    follow_tag, followed_tags, get_avatar, get_topic, ignore_user, ignored_by, image, images_on,
    is_bookmarked, is_following, is_watching, issue_invitation, lift_address_block, lift_ban,
    list_address_blocks, list_bookmarked_topics, list_comments, list_groups, list_invitations,
    list_notifications, list_open_reports, list_remarks, list_sections, list_topics,
    list_topics_by_tag, list_warnings, list_watched, make_synonym, mark_read, may_start_topic,
    months_with_topics, move_topic, notice_of_new_network, notify_mentioned, notify_watchers,
    poll_results, post_comment, promote_to_moderator, publish_draft, react, recent_activity,
    record_post, record_sign_in_failure, register, remark_about, remove_bookmark, remove_image,
    remove_posts_from_address, rename_group, rename_section, report_content, reporter_of,
    request_activation, request_email_change, request_password_reset, reset_password,
    restore_comment, restore_topic, search, set_avatar, set_off_front, set_postscore, set_remark,
    set_resolved, set_section_score, set_sticky, sign_in, sign_out as end_session, stop_following,
    stop_ignoring, stop_watching, summarize_reactions, topic_history, topics_for_tag,
    topics_in_month, uncommit_topic, update_bio, warn_user, watch_topic, what_changed,
};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use domain::{
    Address, Avatar, AvatarError, Bio, BlockMode, Body, CommentId, ContentItem, Email, GroupId,
    InvitationCode, Page, Password, PollId, PollOption, PollOptionId, Question, ReactionTarget,
    Reason, RemarkText, ReportId, ReportKind, Revision, Session, SessionId, SessionToken, Slug,
    TagSet, Title, TopicId, UserId, Username,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use time::format_description::well_known::Rfc3339;
use time::{Duration, OffsetDateTime};

#[derive(Clone)]
pub struct AppState {
    pub backend: Arc<dyn Backend>,
    pub mailer: Arc<dyn app::Mailer + Send + Sync>,
    pub challenge: Arc<dyn app::Challenge + Send + Sync>,
    pub challenge_rules: app::ChallengeRules,
    pub invitation_settings: app::InvitationSettings,
    pub limits: app::Limits,
    pub maintenance: app::MaintenanceSettings,
    pub sign_in_limits: app::SignInLimits,
    pub guest: Option<domain::Username>,
}

impl AppState {
    pub fn limits_for(&self, author: &domain::User) -> app::Limits {
        let mut limits = self.limits;
        limits.account_stands_for_many = self.guest.as_ref() == Some(author.username());
        limits
    }
}

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub challenge: Option<String>,
    #[serde(default)]
    pub invitation: Option<String>,
}

#[derive(Deserialize)]
pub struct SignInRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct UserResponse {
    pub id: String,
    pub username: String,
    pub role: String,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

#[derive(Deserialize)]
pub struct UpdateBioRequest {
    pub bio: Option<String>,
}

#[derive(Serialize)]
pub struct ProfileResponse {
    pub id: String,
    pub username: String,
    pub bio: Option<String>,
    pub score: i32,
    pub role: String,
}

#[derive(Serialize)]
pub struct SectionResponse {
    pub slug: String,
    pub title: String,
    pub topics_score: String,
    pub may_post: bool,
}

#[derive(Serialize)]
pub struct GroupResponse {
    pub id: String,
    pub section_slug: String,
    pub name: String,
    pub slug: String,
}

#[derive(Deserialize)]
pub struct CreateTopicRequest {
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub challenge: Option<String>,
    #[serde(default)]
    pub draft: bool,
}

#[derive(Serialize)]
pub struct TopicResponse {
    pub id: String,
    pub section_slug: String,
    pub group_slug: Option<String>,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub author_username: String,
    pub created_at: String,
    pub deleted: bool,
    pub deleted_reason: Option<String>,
    pub edited: bool,
    pub postscore: i32,
    pub pending: bool,
    pub draft: bool,
    pub sticky: bool,
    pub off_front: bool,
    pub resolved: bool,
    pub minor: bool,
    pub open_reports: u64,
}

#[derive(Deserialize)]
pub struct CreateCommentRequest {
    pub body: String,
    pub parent_id: Option<String>,
    #[serde(default)]
    pub challenge: Option<String>,
}

#[derive(Serialize)]
pub struct CommentResponse {
    pub id: String,
    pub topic_id: String,
    pub parent_id: Option<String>,
    pub body: String,
    pub author_username: String,
    pub created_at: String,
    pub deleted: bool,
    pub deleted_reason: Option<String>,
    pub edited: bool,
    pub ignored: bool,
}

fn chosen_penalty(
    value: Option<i32>,
) -> Result<domain::Penalty, (StatusCode, Json<ErrorResponse>)> {
    match value {
        None => Ok(domain::Penalty::default()),
        Some(raw) => domain::Penalty::parse(raw)
            .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "penalty out of range")),
    }
}

#[derive(Deserialize)]
pub struct DeleteRequest {
    pub reason: String,
    #[serde(default)]
    pub penalty: Option<i32>,
}

#[derive(Deserialize)]
pub struct SetPostscoreRequest {
    pub postscore: i32,
}

#[derive(Deserialize)]
pub struct EditTopicRequest {
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub minor: bool,
}

#[derive(Deserialize)]
pub struct SetStickyRequest {
    pub sticky: bool,
}

#[derive(Deserialize)]
pub struct SetOffFrontRequest {
    pub off_front: bool,
}

#[derive(Deserialize)]
pub struct SetResolvedRequest {
    pub resolved: bool,
}

#[derive(Deserialize)]
pub struct EditCommentRequest {
    pub body: String,
}

#[derive(Deserialize)]
pub struct SearchParams {
    pub q: String,
    pub scope: Option<String>,
    pub order: Option<String>,
}

#[derive(Deserialize)]
pub struct PageParams {
    pub page: Option<u32>,
    pub size: Option<u32>,
}

#[derive(Serialize)]
pub struct PageInfo {
    pub number: u32,
    pub size: u32,
    pub total: u64,
    pub total_pages: u64,
    pub has_next: bool,
    pub has_previous: bool,
}

#[derive(Serialize)]
pub struct PagedResponse<T> {
    pub items: Vec<T>,
    pub page: PageInfo,
}

fn to_page(params: &PageParams) -> Result<Page, (StatusCode, Json<ErrorResponse>)> {
    Page::parse(
        params.page.unwrap_or(1),
        params.size.unwrap_or(domain::PAGE_DEFAULT_SIZE),
    )
    .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid page"))
}

fn feed_page() -> Page {
    Page::parse(1, domain::PAGE_MAX_SIZE).expect("feed page is valid")
}

fn paged<T, U>(source: &app::Paged<U>, items: Vec<T>) -> PagedResponse<T> {
    PagedResponse {
        items,
        page: PageInfo {
            number: source.page.number(),
            size: source.page.size(),
            total: source.total,
            total_pages: source.total_pages(),
            has_next: source.has_next(),
            has_previous: source.has_previous(),
        },
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ContentItemResponse {
    Topic(TopicResponse),
    Comment(CommentResponse),
}

pub async fn health_handler(
    State(state): State<AppState>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let sections = state.backend.sections();
    app::list_sections(&*sections)
        .await
        .map_err(|_| storage_unavailable())?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn storage_unavailable() -> (StatusCode, Json<ErrorResponse>) {
    error(StatusCode::SERVICE_UNAVAILABLE, "storage unavailable")
}

fn error(status: StatusCode, message: &str) -> (StatusCode, Json<ErrorResponse>) {
    (
        status,
        Json(ErrorResponse {
            error: message.to_owned(),
        }),
    )
}

fn edit_error(e: EditError) -> (StatusCode, Json<ErrorResponse>) {
    match e {
        EditError::NotFound => error(StatusCode::NOT_FOUND, "not found"),
        EditError::NotAuthorized => error(StatusCode::FORBIDDEN, "not the author"),
        EditError::Deleted => error(StatusCode::CONFLICT, "removed content cannot be edited"),
        EditError::Storage(_) => storage_unavailable(),
    }
}

fn role_str(role: domain::Role) -> &'static str {
    role.as_str()
}

fn to_response(user: &domain::User) -> Json<UserResponse> {
    Json(UserResponse {
        id: user.id().as_uuid().to_string(),
        username: user.username().as_str().to_owned(),
        role: role_str(user.role()).to_owned(),
    })
}

fn to_profile_response(user: &domain::User) -> Json<ProfileResponse> {
    Json(ProfileResponse {
        id: user.id().as_uuid().to_string(),
        username: user.username().as_str().to_owned(),
        bio: user.bio().map(|b| b.as_str().to_owned()),
        score: user.score().value(),
        role: role_str(user.role()).to_owned(),
    })
}

fn generate_token() -> SessionToken {
    let raw = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    SessionToken::parse(&raw).expect("generated token meets length requirement")
}

fn session_cookie(token: &SessionToken) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, token.as_str().to_owned()))
        .http_only(true)
        .same_site(SameSite::Strict)
        .path("/")
        .build()
}

async fn start_session(state: &AppState, user_id: UserId) -> app::StorageResult<SessionToken> {
    let sessions = state.backend.sessions();
    let token = generate_token();
    let session = Session::new(
        SessionId::new(uuid::Uuid::new_v4()),
        user_id,
        token.clone(),
        OffsetDateTime::now_utc() + Duration::days(30),
    );
    create_session(&*sessions, session).await?;
    Ok(token)
}

fn abuse_error(e: AbuseError) -> (StatusCode, Json<ErrorResponse>) {
    match e {
        AbuseError::NotAuthorized => error(StatusCode::FORBIDDEN, "moderator role required"),
        AbuseError::AddressBlocked => error(StatusCode::FORBIDDEN, "address is blocked"),
        AbuseError::RateLimited => error(StatusCode::TOO_MANY_REQUESTS, "slow down"),
        AbuseError::SlowMode => error(StatusCode::TOO_MANY_REQUESTS, "slow down"),
        AbuseError::ChallengeRequired => {
            error(StatusCode::PRECONDITION_REQUIRED, "challenge required")
        }
        AbuseError::Storage(_) => storage_unavailable(),
    }
}

fn admission_error(e: AdmissionError) -> (StatusCode, Json<ErrorResponse>) {
    match e {
        AdmissionError::CodeRequired => {
            error(StatusCode::FORBIDDEN, "an invitation code is required")
        }
        AdmissionError::CodeNotUsable(SpendError::Unknown) => {
            error(StatusCode::FORBIDDEN, "unknown invitation code")
        }
        AdmissionError::CodeNotUsable(SpendError::AlreadySpent) => {
            error(StatusCode::FORBIDDEN, "invitation already used")
        }
        AdmissionError::CodeNotUsable(SpendError::Expired) => {
            error(StatusCode::FORBIDDEN, "invitation expired")
        }
        AdmissionError::CodeNotUsable(SpendError::Storage(_)) => storage_unavailable(),
        AdmissionError::Storage(_) => storage_unavailable(),
    }
}

async fn topic_response(
    state: &AppState,
    topic: &domain::Topic,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let sections = state.backend.sections();
    let users = state.backend.users();
    let reports = state.backend.reports();
    let section = sections
        .find_by_id(topic.section_id())
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::INTERNAL_SERVER_ERROR, "section missing"))?;
    let author = users
        .find_by_id(topic.author_id())
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::INTERNAL_SERVER_ERROR, "author missing"))?;
    let created_at = topic
        .created_at()
        .format(&Rfc3339)
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "bad timestamp"))?;
    let group_slug = match topic.group_id() {
        Some(group_id) => {
            let groups = state.backend.groups();
            groups
                .find_by_id(group_id)
                .await
                .map_err(|_| storage_unavailable())?
                .map(|g| g.slug().as_str().to_owned())
        }
        None => None,
    };
    Ok(Json(TopicResponse {
        id: topic.id().as_uuid().to_string(),
        section_slug: section.slug().as_str().to_owned(),
        group_slug,
        title: topic.title().as_str().to_owned(),
        body: topic.body().as_str().to_owned(),
        tags: topic
            .tags()
            .as_slice()
            .iter()
            .map(|t| t.as_str().to_owned())
            .collect(),
        author_username: author.username().as_str().to_owned(),
        created_at,
        deleted: topic.is_deleted(),
        deleted_reason: topic.deletion().map(|d| d.reason().as_str().to_owned()),
        edited: topic.is_edited(),
        postscore: topic.postscore().to_db(),
        pending: topic.is_pending(),
        draft: topic.is_draft(),
        sticky: topic.is_sticky(),
        off_front: topic.is_off_front(),
        resolved: topic.is_resolved(),
        minor: topic.revision().map(|r| r.is_minor()).unwrap_or(false),
        open_reports: count_open_for_topic(&*reports, topic.id())
            .await
            .map_err(|_| storage_unavailable())?,
    }))
}

async fn comment_response(
    state: &AppState,
    comment: &domain::Comment,
) -> Result<CommentResponse, (StatusCode, Json<ErrorResponse>)> {
    let users = state.backend.users();
    let author = users
        .find_by_id(comment.author_id())
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::INTERNAL_SERVER_ERROR, "author missing"))?;
    let created_at = comment
        .created_at()
        .format(&Rfc3339)
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "bad timestamp"))?;
    Ok(CommentResponse {
        id: comment.id().as_uuid().to_string(),
        topic_id: comment.topic_id().as_uuid().to_string(),
        parent_id: comment.parent_id().map(|p| p.as_uuid().to_string()),
        body: comment.body().as_str().to_owned(),
        author_username: author.username().as_str().to_owned(),
        created_at,
        deleted: comment.is_deleted(),
        deleted_reason: comment.deletion().map(|d| d.reason().as_str().to_owned()),
        edited: comment.is_edited(),
        ignored: false,
    })
}

fn restore_error(e: RestoreError) -> (StatusCode, Json<ErrorResponse>) {
    match e {
        RestoreError::NotFound => error(StatusCode::NOT_FOUND, "not found"),
        RestoreError::NotAuthorized => error(StatusCode::FORBIDDEN, "not authorized"),
        RestoreError::NotDeleted => error(StatusCode::UNPROCESSABLE_ENTITY, "not deleted"),
        RestoreError::Storage(_) => storage_unavailable(),
    }
}

fn ban_state_of(ban: Option<&domain::Ban>) -> BanStateResponse {
    BanStateResponse {
        banned: ban.is_some(),
        reason: ban.map(|ban| ban.reason().as_str().to_owned()),
        until: ban
            .and_then(|ban| ban.until())
            .and_then(|until| until.format(&Rfc3339).ok()),
    }
}

mod accounts;
mod content;
mod credentials;
mod discovery;
mod engagement;
mod media;
mod moderation;
mod personal;
mod reports;
mod writing;

pub use accounts::*;
pub use content::*;
pub use credentials::*;
pub use discovery::*;
pub use engagement::*;
pub use media::*;
pub use moderation::*;
pub use personal::*;
pub use reports::*;
pub use writing::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_tokens_meet_minimum_length_and_are_distinct() {
        let a = generate_token();
        let b = generate_token();
        assert!(a.as_str().len() >= 32);
        assert_ne!(a, b);
    }

    #[test]
    fn an_account_without_a_ban_is_answered_as_not_banned() {
        let state = ban_state_of(None);
        assert!(!state.banned);
        assert_eq!(state.reason, None);
        assert_eq!(state.until, None);
    }

    #[test]
    fn a_ban_is_answered_with_its_reason_and_its_end() {
        let start = OffsetDateTime::UNIX_EPOCH;
        let ban = domain::Ban::new(
            domain::UserId::new(uuid::Uuid::nil()),
            domain::Reason::parse("spam").unwrap(),
            start,
            Some(start + Duration::days(2)),
        );
        let state = ban_state_of(Some(&ban));
        assert!(state.banned);
        assert_eq!(state.reason, Some("spam".to_owned()));
        assert_eq!(state.until, Some("1970-01-03T00:00:00Z".to_owned()));
    }

    #[test]
    fn session_cookie_is_http_only_and_strict() {
        let token = SessionToken::parse("0123456789abcdef").unwrap();
        let cookie = session_cookie(&token);
        assert_eq!(cookie.name(), SESSION_COOKIE);
        assert_eq!(cookie.value(), token.as_str());
        assert_eq!(cookie.http_only(), Some(true));
        assert_eq!(cookie.same_site(), Some(SameSite::Strict));
        assert_eq!(cookie.path(), Some("/"));
    }
}

#[cfg(test)]
mod away_tests {
    use super::*;
    use app::{Mailer, Message, SearchRepository, SectionRepository};
    use axum::Router;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::routing::{get, post};
    use domain::{Section, SectionId};
    use std::sync::Arc;
    use tower::ServiceExt;

    struct AwayMailer;

    #[async_trait::async_trait]
    impl Mailer for AwayMailer {
        async fn send(&self, _message: &Message) {}
    }

    struct AwayChallenge;

    #[async_trait::async_trait]
    impl app::Challenge for AwayChallenge {
        async fn verify(&self, _answer: Option<&str>) -> bool {
            true
        }
    }

    struct AwayBackend {
        inner: crate::sqlite::SqliteBackend,
    }

    struct AwayTopics;

    #[async_trait::async_trait]
    impl app::TopicRepository for AwayTopics {
        async fn all_for_archive(&self) -> app::StorageResult<Vec<domain::Topic>> {
            Err(app::StorageError::new("away"))
        }

        async fn list_between(
            &self,
            _from: time::OffsetDateTime,
            _until: time::OffsetDateTime,
            _page: domain::Page,
        ) -> app::StorageResult<Vec<domain::Topic>> {
            Err(app::StorageError::new("away"))
        }

        async fn count_between(
            &self,
            _from: time::OffsetDateTime,
            _until: time::OffsetDateTime,
        ) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }

        async fn save(&self, _topic: &domain::Topic) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn update(&self, _topic: &domain::Topic) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find_by_id(
            &self,
            _id: domain::TopicId,
        ) -> app::StorageResult<Option<domain::Topic>> {
            Err(app::StorageError::new("away"))
        }

        async fn list_by_section(
            &self,
            _section_id: domain::SectionId,
            _page: domain::Page,
        ) -> app::StorageResult<Vec<domain::Topic>> {
            Err(app::StorageError::new("away"))
        }

        async fn count_by_section(
            &self,
            _section_id: domain::SectionId,
        ) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }

        async fn list_by_tag(
            &self,
            _tag: &domain::Slug,
            _page: domain::Page,
        ) -> app::StorageResult<Vec<domain::Topic>> {
            Err(app::StorageError::new("away"))
        }

        async fn count_by_tag(&self, _tag: &domain::Slug) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }
    }

    struct AwaySections;

    #[async_trait::async_trait]
    impl SectionRepository for AwaySections {
        async fn save(&self, _section: &Section) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn update(&self, _section: &Section) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find_by_slug(&self, _slug: &Slug) -> app::StorageResult<Option<Section>> {
            Err(app::StorageError::new("away"))
        }

        async fn find_by_id(&self, _id: SectionId) -> app::StorageResult<Option<Section>> {
            Err(app::StorageError::new("away"))
        }

        async fn list(&self) -> app::StorageResult<Vec<Section>> {
            Err(app::StorageError::new("away"))
        }
    }

    struct AwayComments;

    #[async_trait::async_trait]
    impl app::CommentRepository for AwayComments {
        async fn save(&self, _comment: &domain::Comment) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn update(&self, _comment: &domain::Comment) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find_by_id(
            &self,
            _id: domain::CommentId,
        ) -> app::StorageResult<Option<domain::Comment>> {
            Err(app::StorageError::new("away"))
        }

        async fn list_by_topic(
            &self,
            _topic_id: domain::TopicId,
            _page: domain::Page,
        ) -> app::StorageResult<Vec<domain::Comment>> {
            Err(app::StorageError::new("away"))
        }

        async fn count_roots(&self, _topic_id: domain::TopicId) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }
    }

    impl crate::backend::Backend for AwayBackend {
        fn sections(&self) -> Arc<dyn SectionRepository + Send + Sync> {
            Arc::new(AwaySections)
        }

        fn users(&self) -> Arc<dyn app::UserRepository + Send + Sync> {
            self.inner.users()
        }

        fn sessions(&self) -> Arc<dyn app::SessionRepository + Send + Sync> {
            self.inner.sessions()
        }

        fn topics(&self) -> Arc<dyn app::TopicRepository + Send + Sync> {
            Arc::new(AwayTopics)
        }

        fn groups(&self) -> Arc<dyn app::GroupRepository + Send + Sync> {
            self.inner.groups()
        }

        fn comments(&self) -> Arc<dyn app::CommentRepository + Send + Sync> {
            Arc::new(AwayComments)
        }

        fn notifications(&self) -> Arc<dyn app::NotificationRepository + Send + Sync> {
            Arc::new(AwayEngagement)
        }

        fn bookmarks(&self) -> Arc<dyn app::BookmarkRepository + Send + Sync> {
            Arc::new(AwayEngagement)
        }

        fn reactions(&self) -> Arc<dyn app::ReactionRepository + Send + Sync> {
            Arc::new(AwayReactions)
        }

        fn polls(&self) -> Arc<dyn app::PollRepository + Send + Sync> {
            Arc::new(AwayPolls)
        }

        fn avatars(&self) -> Arc<dyn app::AvatarRepository + Send + Sync> {
            self.inner.avatars()
        }

        fn enforcement(&self) -> Arc<dyn app::EnforcementRepository + Send + Sync> {
            self.inner.enforcement()
        }

        fn abuse(&self) -> Arc<dyn app::AbuseRepository + Send + Sync> {
            self.inner.abuse()
        }

        fn reports(&self) -> Arc<dyn app::ReportRepository + Send + Sync> {
            Arc::new(AwayReports)
        }

        fn watches(&self) -> Arc<dyn app::WatchRepository + Send + Sync> {
            Arc::new(AwayEngagement)
        }

        fn remarks(&self) -> Arc<dyn app::RemarkRepository + Send + Sync> {
            Arc::new(AwayRemarks)
        }

        fn invitations(&self) -> Arc<dyn app::InvitationRepository + Send + Sync> {
            Arc::new(AwayInvitations)
        }

        fn versions(&self) -> Arc<dyn app::VersionRepository + Send + Sync> {
            self.inner.versions()
        }

        fn tags(&self) -> Arc<dyn app::TagRepository + Send + Sync> {
            self.inner.tags()
        }

        fn attachments(&self) -> Arc<dyn app::AttachmentRepository + Send + Sync> {
            self.inner.attachments()
        }

        fn search(&self) -> Arc<dyn SearchRepository + Send + Sync> {
            Arc::new(AwaySearch)
        }

        fn activity(&self) -> Arc<dyn app::ActivityRepository + Send + Sync> {
            self.inner.activity()
        }

        fn mail_tokens(&self) -> Arc<dyn app::MailTokenRepository + Send + Sync> {
            self.inner.mail_tokens()
        }
    }

    #[tokio::test]
    async fn a_section_query_against_unreachable_storage_answers_503() {
        let backend = crate::sqlite::SqliteBackend::connect("sqlite://:memory:").await;
        let state = AppState {
            backend: Arc::new(AwayBackend { inner: backend }),
            mailer: Arc::new(AwayMailer),
            challenge: Arc::new(AwayChallenge),
            challenge_rules: app::ChallengeRules::default(),
            invitation_settings: app::InvitationSettings::default(),
            limits: app::Limits::default(),
            maintenance: app::MaintenanceSettings::default(),
            sign_in_limits: app::SignInLimits::default(),
            guest: None,
        };
        let app = Router::new().route("/api/sections", get(list_sections_handler));
        let request = Request::builder()
            .uri("/api/sections")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = app.with_state(state).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_topic_query_against_unreachable_storage_answers_503() {
        let backend = crate::sqlite::SqliteBackend::connect("sqlite://:memory:").await;
        let state = AppState {
            backend: Arc::new(AwayBackend { inner: backend }),
            mailer: Arc::new(AwayMailer),
            challenge: Arc::new(AwayChallenge),
            challenge_rules: app::ChallengeRules::default(),
            invitation_settings: app::InvitationSettings::default(),
            limits: app::Limits::default(),
            maintenance: app::MaintenanceSettings::default(),
            sign_in_limits: app::SignInLimits::default(),
            guest: None,
        };
        let app = Router::new().route("/api/topics/{id}", get(get_topic_handler));
        let request = Request::builder()
            .uri("/api/topics/6f1e4a3c-0000-4000-8000-000000000001")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = app.with_state(state).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_comment_query_against_unreachable_storage_answers_503() {
        let backend = crate::sqlite::SqliteBackend::connect("sqlite://:memory:").await;
        let state = AppState {
            backend: Arc::new(AwayBackend { inner: backend }),
            mailer: Arc::new(AwayMailer),
            challenge: Arc::new(AwayChallenge),
            challenge_rules: app::ChallengeRules::default(),
            invitation_settings: app::InvitationSettings::default(),
            limits: app::Limits::default(),
            maintenance: app::MaintenanceSettings::default(),
            sign_in_limits: app::SignInLimits::default(),
            guest: None,
        };
        let app = Router::new().route(
            "/api/topics/{id}/comments",
            get(crate::handlers::writing::list_comments_handler),
        );
        let request = Request::builder()
            .uri("/api/topics/6f1e4a3c-0000-4000-8000-000000000001/comments")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = app.with_state(state).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn an_archive_query_against_unreachable_storage_answers_503() {
        let backend = crate::sqlite::SqliteBackend::connect("sqlite://:memory:").await;
        let state = AppState {
            backend: Arc::new(AwayBackend { inner: backend }),
            mailer: Arc::new(AwayMailer),
            challenge: Arc::new(AwayChallenge),
            challenge_rules: app::ChallengeRules::default(),
            invitation_settings: app::InvitationSettings::default(),
            limits: app::Limits::default(),
            maintenance: app::MaintenanceSettings::default(),
            sign_in_limits: app::SignInLimits::default(),
            guest: None,
        };
        let app = Router::new().route("/api/archive", get(list_archive_handler));
        let request = Request::builder()
            .uri("/api/archive")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = app.with_state(state).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_health_check_against_unreachable_storage_answers_503() {
        let backend = crate::sqlite::SqliteBackend::connect("sqlite://:memory:").await;
        let state = AppState {
            backend: Arc::new(AwayBackend { inner: backend }),
            mailer: Arc::new(AwayMailer),
            challenge: Arc::new(AwayChallenge),
            challenge_rules: app::ChallengeRules::default(),
            invitation_settings: app::InvitationSettings::default(),
            limits: app::Limits::default(),
            maintenance: app::MaintenanceSettings::default(),
            sign_in_limits: app::SignInLimits::default(),
            guest: None,
        };
        let app = Router::new().route("/healthz", get(health_handler));
        let request = Request::builder()
            .uri("/healthz")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = app.with_state(state).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    struct AwaySessions;

    #[async_trait::async_trait]
    impl app::SessionRepository for AwaySessions {
        async fn save(&self, _session: &domain::Session) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find_by_token(
            &self,
            _token: &domain::SessionToken,
        ) -> app::StorageResult<Option<domain::Session>> {
            Err(app::StorageError::new("away"))
        }

        async fn touch(
            &self,
            _id: domain::SessionId,
            _new_expiry: time::OffsetDateTime,
        ) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn delete(&self, _id: domain::SessionId) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn delete_for_user(&self, _user_id: domain::UserId) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }
    }

    struct AwaySessionsBackend {
        inner: crate::sqlite::SqliteBackend,
    }

    impl crate::backend::Backend for AwaySessionsBackend {
        fn sections(&self) -> Arc<dyn SectionRepository + Send + Sync> {
            self.inner.sections()
        }

        fn users(&self) -> Arc<dyn app::UserRepository + Send + Sync> {
            self.inner.users()
        }

        fn sessions(&self) -> Arc<dyn app::SessionRepository + Send + Sync> {
            Arc::new(AwaySessions)
        }

        fn topics(&self) -> Arc<dyn app::TopicRepository + Send + Sync> {
            self.inner.topics()
        }

        fn groups(&self) -> Arc<dyn app::GroupRepository + Send + Sync> {
            self.inner.groups()
        }

        fn comments(&self) -> Arc<dyn app::CommentRepository + Send + Sync> {
            self.inner.comments()
        }

        fn notifications(&self) -> Arc<dyn app::NotificationRepository + Send + Sync> {
            Arc::new(AwayEngagement)
        }

        fn bookmarks(&self) -> Arc<dyn app::BookmarkRepository + Send + Sync> {
            Arc::new(AwayEngagement)
        }

        fn reactions(&self) -> Arc<dyn app::ReactionRepository + Send + Sync> {
            Arc::new(AwayReactions)
        }

        fn polls(&self) -> Arc<dyn app::PollRepository + Send + Sync> {
            Arc::new(AwayPolls)
        }

        fn avatars(&self) -> Arc<dyn app::AvatarRepository + Send + Sync> {
            self.inner.avatars()
        }

        fn enforcement(&self) -> Arc<dyn app::EnforcementRepository + Send + Sync> {
            self.inner.enforcement()
        }

        fn abuse(&self) -> Arc<dyn app::AbuseRepository + Send + Sync> {
            self.inner.abuse()
        }

        fn reports(&self) -> Arc<dyn app::ReportRepository + Send + Sync> {
            Arc::new(AwayReports)
        }

        fn watches(&self) -> Arc<dyn app::WatchRepository + Send + Sync> {
            Arc::new(AwayEngagement)
        }

        fn remarks(&self) -> Arc<dyn app::RemarkRepository + Send + Sync> {
            Arc::new(AwayRemarks)
        }

        fn invitations(&self) -> Arc<dyn app::InvitationRepository + Send + Sync> {
            Arc::new(AwayInvitations)
        }

        fn versions(&self) -> Arc<dyn app::VersionRepository + Send + Sync> {
            self.inner.versions()
        }

        fn tags(&self) -> Arc<dyn app::TagRepository + Send + Sync> {
            self.inner.tags()
        }

        fn attachments(&self) -> Arc<dyn app::AttachmentRepository + Send + Sync> {
            self.inner.attachments()
        }

        fn search(&self) -> Arc<dyn SearchRepository + Send + Sync> {
            Arc::new(AwaySearch)
        }

        fn activity(&self) -> Arc<dyn app::ActivityRepository + Send + Sync> {
            self.inner.activity()
        }

        fn mail_tokens(&self) -> Arc<dyn app::MailTokenRepository + Send + Sync> {
            self.inner.mail_tokens()
        }
    }

    async fn away_session_state() -> AppState {
        let backend = crate::sqlite::SqliteBackend::connect("sqlite://:memory:").await;
        AppState {
            backend: Arc::new(AwaySessionsBackend { inner: backend }),
            mailer: Arc::new(AwayMailer),
            challenge: Arc::new(AwayChallenge),
            challenge_rules: app::ChallengeRules::default(),
            invitation_settings: app::InvitationSettings::default(),
            limits: app::Limits::default(),
            maintenance: app::MaintenanceSettings::default(),
            sign_in_limits: app::SignInLimits::default(),
            guest: None,
        }
    }

    fn session_request(uri: &str, method: axum::http::Method) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .header("cookie", format!("{}={}", SESSION_COOKIE, "t".repeat(32)))
            .body(Body::empty())
            .unwrap()
    }

    #[tokio::test]
    async fn a_session_that_cannot_be_read_answers_503_instead_of_signing_out() {
        let app = Router::new().route("/api/sign-out", post(sign_out_handler));
        let response = app
            .with_state(away_session_state().await)
            .oneshot(session_request("/api/sign-out", axum::http::Method::POST))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_session_that_cannot_be_read_answers_503_for_the_signed_in_user() {
        let app = Router::new().route("/api/me", get(me_handler));
        let response = app
            .with_state(away_session_state().await)
            .oneshot(session_request("/api/me", axum::http::Method::GET))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    struct AwayAvatars;

    #[async_trait::async_trait]
    impl app::AvatarRepository for AwayAvatars {
        async fn save(
            &self,
            _user_id: domain::UserId,
            _avatar: &domain::Avatar,
        ) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find_by_user(
            &self,
            _user_id: domain::UserId,
        ) -> app::StorageResult<Option<domain::Avatar>> {
            Err(app::StorageError::new("away"))
        }

        async fn delete(&self, _user_id: domain::UserId) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }
    }

    struct AwayMediaBackend {
        inner: crate::sqlite::SqliteBackend,
    }

    struct AwayEngagement;

    #[async_trait::async_trait]
    impl app::NotificationRepository for AwayEngagement {
        async fn save(&self, _notification: &domain::Notification) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn update(&self, _notification: &domain::Notification) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find_by_id(
            &self,
            _id: domain::NotificationId,
        ) -> app::StorageResult<Option<domain::Notification>> {
            Err(app::StorageError::new("away"))
        }

        async fn list_by_recipient(
            &self,
            _recipient_id: domain::UserId,
            _page: domain::Page,
        ) -> app::StorageResult<Vec<domain::Notification>> {
            Err(app::StorageError::new("away"))
        }

        async fn count_by_recipient(
            &self,
            _recipient_id: domain::UserId,
        ) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }

        async fn count_unread(&self, _recipient_id: domain::UserId) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }
    }

    #[async_trait::async_trait]
    impl app::BookmarkRepository for AwayEngagement {
        async fn save(&self, _bookmark: &domain::Bookmark) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn delete(
            &self,
            _user_id: domain::UserId,
            _topic_id: domain::TopicId,
        ) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn exists(
            &self,
            _user_id: domain::UserId,
            _topic_id: domain::TopicId,
        ) -> app::StorageResult<bool> {
            Err(app::StorageError::new("away"))
        }

        async fn count_topics(&self, _user_id: domain::UserId) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }

        async fn list_topics(
            &self,
            _user_id: domain::UserId,
            _page: domain::Page,
        ) -> app::StorageResult<Vec<domain::Topic>> {
            Err(app::StorageError::new("away"))
        }
    }

    #[async_trait::async_trait]
    impl app::WatchRepository for AwayEngagement {
        async fn save(&self, _watch: &domain::Watch) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn delete(
            &self,
            _user_id: domain::UserId,
            _topic_id: domain::TopicId,
        ) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find(
            &self,
            _user_id: domain::UserId,
            _topic_id: domain::TopicId,
        ) -> app::StorageResult<Option<domain::Watch>> {
            Err(app::StorageError::new("away"))
        }

        async fn watchers(
            &self,
            _topic_id: domain::TopicId,
        ) -> app::StorageResult<Vec<domain::UserId>> {
            Err(app::StorageError::new("away"))
        }

        async fn list_topics(
            &self,
            _user_id: domain::UserId,
            _page: domain::Page,
        ) -> app::StorageResult<Vec<domain::Topic>> {
            Err(app::StorageError::new("away"))
        }

        async fn count_topics(&self, _user_id: domain::UserId) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }
    }

    impl crate::backend::Backend for AwayMediaBackend {
        fn sections(&self) -> Arc<dyn SectionRepository + Send + Sync> {
            self.inner.sections()
        }

        fn users(&self) -> Arc<dyn app::UserRepository + Send + Sync> {
            self.inner.users()
        }

        fn sessions(&self) -> Arc<dyn app::SessionRepository + Send + Sync> {
            self.inner.sessions()
        }

        fn topics(&self) -> Arc<dyn app::TopicRepository + Send + Sync> {
            self.inner.topics()
        }

        fn groups(&self) -> Arc<dyn app::GroupRepository + Send + Sync> {
            self.inner.groups()
        }

        fn comments(&self) -> Arc<dyn app::CommentRepository + Send + Sync> {
            self.inner.comments()
        }

        fn notifications(&self) -> Arc<dyn app::NotificationRepository + Send + Sync> {
            Arc::new(AwayEngagement)
        }

        fn bookmarks(&self) -> Arc<dyn app::BookmarkRepository + Send + Sync> {
            Arc::new(AwayEngagement)
        }

        fn reactions(&self) -> Arc<dyn app::ReactionRepository + Send + Sync> {
            Arc::new(AwayReactions)
        }

        fn polls(&self) -> Arc<dyn app::PollRepository + Send + Sync> {
            Arc::new(AwayPolls)
        }

        fn avatars(&self) -> Arc<dyn app::AvatarRepository + Send + Sync> {
            Arc::new(AwayAvatars)
        }

        fn enforcement(&self) -> Arc<dyn app::EnforcementRepository + Send + Sync> {
            self.inner.enforcement()
        }

        fn abuse(&self) -> Arc<dyn app::AbuseRepository + Send + Sync> {
            self.inner.abuse()
        }

        fn reports(&self) -> Arc<dyn app::ReportRepository + Send + Sync> {
            Arc::new(AwayReports)
        }

        fn watches(&self) -> Arc<dyn app::WatchRepository + Send + Sync> {
            Arc::new(AwayEngagement)
        }

        fn remarks(&self) -> Arc<dyn app::RemarkRepository + Send + Sync> {
            Arc::new(AwayRemarks)
        }

        fn invitations(&self) -> Arc<dyn app::InvitationRepository + Send + Sync> {
            Arc::new(AwayInvitations)
        }

        fn versions(&self) -> Arc<dyn app::VersionRepository + Send + Sync> {
            self.inner.versions()
        }

        fn tags(&self) -> Arc<dyn app::TagRepository + Send + Sync> {
            self.inner.tags()
        }

        fn attachments(&self) -> Arc<dyn app::AttachmentRepository + Send + Sync> {
            Arc::new(AwayAttachments)
        }

        fn search(&self) -> Arc<dyn SearchRepository + Send + Sync> {
            Arc::new(AwaySearch)
        }

        fn activity(&self) -> Arc<dyn app::ActivityRepository + Send + Sync> {
            self.inner.activity()
        }

        fn mail_tokens(&self) -> Arc<dyn app::MailTokenRepository + Send + Sync> {
            self.inner.mail_tokens()
        }
    }

    struct AwayReactions;

    #[async_trait::async_trait]
    impl app::ReactionRepository for AwayReactions {
        async fn save(&self, _reaction: &domain::Reaction) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn delete(
            &self,
            _user_id: domain::UserId,
            _target: domain::ReactionTarget,
        ) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn counts(
            &self,
            _target: domain::ReactionTarget,
        ) -> app::StorageResult<Vec<(domain::ReactionKind, u64)>> {
            Err(app::StorageError::new("away"))
        }

        async fn find_mine(
            &self,
            _user_id: domain::UserId,
            _target: domain::ReactionTarget,
        ) -> app::StorageResult<Option<domain::ReactionKind>> {
            Err(app::StorageError::new("away"))
        }
    }

    struct AwayPolls;

    #[async_trait::async_trait]
    impl app::PollRepository for AwayPolls {
        async fn save(&self, _poll: &domain::Poll) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find_by_topic(
            &self,
            _topic_id: domain::TopicId,
        ) -> app::StorageResult<Option<domain::Poll>> {
            Err(app::StorageError::new("away"))
        }

        async fn save_vote(&self, _vote: &domain::Vote) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn counts(
            &self,
            _poll_id: domain::PollId,
        ) -> app::StorageResult<Vec<(domain::PollOptionId, u64)>> {
            Err(app::StorageError::new("away"))
        }

        async fn find_vote(
            &self,
            _poll_id: domain::PollId,
            _user_id: domain::UserId,
        ) -> app::StorageResult<Option<domain::PollOptionId>> {
            Err(app::StorageError::new("away"))
        }
    }

    struct AwayReports;

    #[async_trait::async_trait]
    impl app::ReportRepository for AwayReports {
        async fn save(&self, _report: &domain::Report) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn update(&self, _report: &domain::Report) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find_by_id(
            &self,
            _id: domain::ReportId,
        ) -> app::StorageResult<Option<domain::Report>> {
            Err(app::StorageError::new("away"))
        }

        async fn list_open(&self, _page: domain::Page) -> app::StorageResult<Vec<domain::Report>> {
            Err(app::StorageError::new("away"))
        }

        async fn count_open(&self) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }

        async fn count_open_for_topic(
            &self,
            _topic_id: domain::TopicId,
        ) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }

        async fn find_open_by_reporter(
            &self,
            _reporter_id: domain::UserId,
            _target: domain::ReportTarget,
        ) -> app::StorageResult<Option<domain::Report>> {
            Err(app::StorageError::new("away"))
        }

        async fn count_by_reporter_since(
            &self,
            _reporter_id: domain::UserId,
            _since: time::OffsetDateTime,
        ) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }
    }

    struct AwayRemarks;

    #[async_trait::async_trait]
    impl app::RemarkRepository for AwayRemarks {
        async fn save(&self, _remark: &domain::Remark) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn delete(
            &self,
            _author_id: domain::UserId,
            _subject_id: domain::UserId,
        ) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find(
            &self,
            _author_id: domain::UserId,
            _subject_id: domain::UserId,
        ) -> app::StorageResult<Option<domain::Remark>> {
            Err(app::StorageError::new("away"))
        }

        async fn list_by_author(
            &self,
            _author_id: domain::UserId,
            _page: domain::Page,
        ) -> app::StorageResult<Vec<domain::Remark>> {
            Err(app::StorageError::new("away"))
        }

        async fn count_by_author(&self, _author_id: domain::UserId) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }
    }

    struct AwayInvitations;

    #[async_trait::async_trait]
    impl app::InvitationRepository for AwayInvitations {
        async fn save(&self, _invitation: &domain::Invitation) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn claim(
            &self,
            _id: domain::InvitationId,
            _at: time::OffsetDateTime,
        ) -> app::StorageResult<bool> {
            Err(app::StorageError::new("away"))
        }

        async fn attribute(
            &self,
            _id: domain::InvitationId,
            _by: domain::UserId,
        ) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn release(&self, _id: domain::InvitationId) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find_by_code(
            &self,
            _code: &domain::InvitationCode,
        ) -> app::StorageResult<Option<domain::Invitation>> {
            Err(app::StorageError::new("away"))
        }

        async fn list_by_issuer(
            &self,
            _issuer_id: domain::UserId,
            _page: domain::Page,
        ) -> app::StorageResult<Vec<domain::Invitation>> {
            Err(app::StorageError::new("away"))
        }

        async fn count_by_issuer(&self, _issuer_id: domain::UserId) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }

        async fn count_outstanding(
            &self,
            _issuer_id: domain::UserId,
            _now: time::OffsetDateTime,
        ) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }
    }

    struct AwaySearch;

    #[async_trait::async_trait]
    impl app::SearchRepository for AwaySearch {
        async fn search(
            &self,
            _criteria: &domain::Criteria,
        ) -> app::StorageResult<Vec<domain::ContentItem>> {
            Err(app::StorageError::new("away"))
        }
    }

    struct AwayAttachments;

    #[async_trait::async_trait]
    impl app::AttachmentRepository for AwayAttachments {
        async fn save(&self, _attachment: &domain::Attachment) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find(
            &self,
            _id: domain::AttachmentId,
        ) -> app::StorageResult<Option<domain::Attachment>> {
            Err(app::StorageError::new("away"))
        }

        async fn list_for(
            &self,
            _topic_id: domain::TopicId,
        ) -> app::StorageResult<Vec<domain::Attachment>> {
            Err(app::StorageError::new("away"))
        }

        async fn count_for(&self, _topic_id: domain::TopicId) -> app::StorageResult<u64> {
            Err(app::StorageError::new("away"))
        }

        async fn delete(&self, _id: domain::AttachmentId) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }
    }

    async fn away_state_with(backend: Arc<dyn crate::backend::Backend + Send + Sync>) -> AppState {
        AppState {
            backend,
            mailer: Arc::new(AwayMailer),
            challenge: Arc::new(AwayChallenge),
            challenge_rules: app::ChallengeRules::default(),
            invitation_settings: app::InvitationSettings::default(),
            limits: app::Limits::default(),
            maintenance: app::MaintenanceSettings::default(),
            sign_in_limits: app::SignInLimits::default(),
            guest: None,
        }
    }

    async fn away_media_state() -> AppState {
        let backend = crate::sqlite::SqliteBackend::connect("sqlite://:memory:").await;
        away_state_with(Arc::new(AwayMediaBackend { inner: backend })).await
    }

    async fn away_engagement_state() -> AppState {
        let backend = crate::sqlite::SqliteBackend::connect("sqlite://:memory:").await;
        away_state_with(Arc::new(AwayMediaBackend { inner: backend })).await
    }

    #[tokio::test]
    async fn an_image_list_that_cannot_be_read_answers_503() {
        let app = Router::new().route("/api/topics/{topic_id}/images", get(list_images_handler));
        let response = app
            .with_state(away_media_state().await)
            .oneshot(
                Request::builder()
                    .uri("/api/topics/00000000-0000-0000-0000-000000000001/images")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn an_avatar_that_cannot_be_cleared_answers_503() {
        let state = away_media_state().await;
        let Err((status, _)) = delete_avatar_handler(State(state), CurrentUser(away_user())).await
        else {
            panic!("a fault must answer, not a cleared state");
        };
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_notification_list_that_cannot_be_read_answers_503() {
        let state = away_engagement_state().await;
        let Err((status, _)) = list_notifications_handler(
            State(state),
            axum::extract::Query(crate::handlers::PageParams {
                page: None,
                size: None,
            }),
            CurrentUser(away_user()),
        )
        .await
        else {
            panic!("a fault must answer, not a list");
        };
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn an_unread_count_that_cannot_be_read_answers_503() {
        let state = away_engagement_state().await;
        let Err((status, _)) = unread_count_handler(State(state), CurrentUser(away_user())).await
        else {
            panic!("a fault must answer, not a count");
        };
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_bookmark_list_that_cannot_be_read_answers_503() {
        let state = away_engagement_state().await;
        let Err((status, _)) = list_bookmarks_handler(
            State(state),
            axum::extract::Query(crate::handlers::PageParams {
                page: None,
                size: None,
            }),
            CurrentUser(away_user()),
        )
        .await
        else {
            panic!("a fault must answer, not a list");
        };
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_watched_list_that_cannot_be_read_answers_503() {
        let state = away_engagement_state().await;
        let Err((status, _)) = list_watched_handler(
            State(state),
            axum::extract::Query(crate::handlers::PageParams {
                page: None,
                size: None,
            }),
            CurrentUser(away_user()),
        )
        .await
        else {
            panic!("a fault must answer, not a list");
        };
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_watch_state_that_cannot_be_read_answers_503() {
        let state = away_engagement_state().await;
        let Err((status, _)) = watch_state_handler(
            State(state),
            Path(uuid::Uuid::from_u128(1)),
            CurrentUser(away_user()),
        )
        .await
        else {
            panic!("a fault must answer, not a state");
        };
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_reaction_summary_that_cannot_be_read_answers_503() {
        let state = away_engagement_state().await;
        let topic = domain::Topic::new(
            domain::TopicId::new(uuid::Uuid::from_u128(1)),
            domain::SectionId::new(uuid::Uuid::nil()),
            away_user().id(),
            domain::Title::parse("Away").unwrap(),
            domain::Body::parse("Nothing answers here.").unwrap(),
            domain::TagSet::empty(),
            time::OffsetDateTime::UNIX_EPOCH,
        );
        state.backend.topics().save(&topic).await.unwrap();
        let app = Router::new().route("/api/topics/{id}/reactions", get(topic_reactions_handler));
        let response = app
            .with_state(state)
            .oneshot(
                Request::builder()
                    .uri("/api/topics/00000000-0000-0000-0000-000000000001/reactions")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_poll_that_cannot_be_read_answers_503() {
        let state = away_engagement_state().await;
        let app = Router::new().route("/api/topics/{id}/poll", get(get_poll_handler));
        let response = app
            .with_state(state)
            .oneshot(
                Request::builder()
                    .uri("/api/topics/00000000-0000-0000-0000-000000000001/poll")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_remark_list_that_cannot_be_read_answers_503() {
        let state = away_engagement_state().await;
        let Err((status, _)) = list_remarks_handler(
            State(state),
            axum::extract::Query(crate::handlers::PageParams {
                page: None,
                size: None,
            }),
            CurrentUser(away_user()),
        )
        .await
        else {
            panic!("a fault must answer, not a list");
        };
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn an_invitation_list_that_cannot_be_read_answers_503() {
        let state = away_engagement_state().await;
        let Err((status, _)) = list_invitations_handler(
            State(state),
            axum::extract::Query(crate::handlers::PageParams {
                page: None,
                size: None,
            }),
            CurrentUser(away_user()),
        )
        .await
        else {
            panic!("a fault must answer, not a list");
        };
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_topic_with_unreadable_reports_answers_503() {
        let state = away_engagement_state().await;
        let owner = away_user();
        state.backend.users().save(&owner).await.unwrap();
        let section = domain::Section::new(
            domain::SectionId::new(uuid::Uuid::nil()),
            domain::Slug::parse("away").unwrap(),
            domain::Title::parse("Away").unwrap(),
        );
        state.backend.sections().save(&section).await.unwrap();
        let topic = domain::Topic::new(
            domain::TopicId::new(uuid::Uuid::from_u128(1)),
            section.id(),
            owner.id(),
            domain::Title::parse("Away").unwrap(),
            domain::Body::parse("Nothing answers here.").unwrap(),
            domain::TagSet::empty(),
            time::OffsetDateTime::UNIX_EPOCH,
        );
        let Err((status, _)) = topic_response(&state, &topic).await else {
            panic!("a fault must answer, not a topic");
        };
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn a_search_that_cannot_be_run_answers_503() {
        let state = away_engagement_state().await;
        let app = Router::new().route("/api/search", get(search_handler));
        let response = app
            .with_state(state)
            .oneshot(
                Request::builder()
                    .uri("/api/search?q=layering")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    struct AwayEnforcement;

    #[async_trait::async_trait]
    impl app::EnforcementRepository for AwayEnforcement {
        async fn save_ban(
            &self,
            _user_id: domain::UserId,
            _ban: &domain::Ban,
        ) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn find_ban(
            &self,
            _user_id: domain::UserId,
        ) -> app::StorageResult<Option<domain::Ban>> {
            Err(app::StorageError::new("away"))
        }

        async fn delete_ban(&self, _user_id: domain::UserId) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn save_warning(&self, _warning: &domain::Warning) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn list_warnings(
            &self,
            _user_id: domain::UserId,
        ) -> app::StorageResult<Vec<domain::Warning>> {
            Err(app::StorageError::new("away"))
        }

        async fn save_ignore(
            &self,
            _user_id: domain::UserId,
            _ignored_id: domain::UserId,
        ) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn delete_ignore(
            &self,
            _user_id: domain::UserId,
            _ignored_id: domain::UserId,
        ) -> app::StorageResult<()> {
            Err(app::StorageError::new("away"))
        }

        async fn list_ignored(
            &self,
            _user_id: domain::UserId,
        ) -> app::StorageResult<Vec<domain::UserId>> {
            Err(app::StorageError::new("away"))
        }
    }

    struct AwayEnforcementBackend {
        inner: crate::sqlite::SqliteBackend,
    }

    impl crate::backend::Backend for AwayEnforcementBackend {
        fn sections(&self) -> Arc<dyn SectionRepository + Send + Sync> {
            self.inner.sections()
        }

        fn users(&self) -> Arc<dyn app::UserRepository + Send + Sync> {
            self.inner.users()
        }

        fn sessions(&self) -> Arc<dyn app::SessionRepository + Send + Sync> {
            self.inner.sessions()
        }

        fn topics(&self) -> Arc<dyn app::TopicRepository + Send + Sync> {
            self.inner.topics()
        }

        fn groups(&self) -> Arc<dyn app::GroupRepository + Send + Sync> {
            self.inner.groups()
        }

        fn comments(&self) -> Arc<dyn app::CommentRepository + Send + Sync> {
            self.inner.comments()
        }

        fn notifications(&self) -> Arc<dyn app::NotificationRepository + Send + Sync> {
            Arc::new(AwayEngagement)
        }

        fn bookmarks(&self) -> Arc<dyn app::BookmarkRepository + Send + Sync> {
            Arc::new(AwayEngagement)
        }

        fn reactions(&self) -> Arc<dyn app::ReactionRepository + Send + Sync> {
            Arc::new(AwayReactions)
        }

        fn polls(&self) -> Arc<dyn app::PollRepository + Send + Sync> {
            Arc::new(AwayPolls)
        }

        fn avatars(&self) -> Arc<dyn app::AvatarRepository + Send + Sync> {
            self.inner.avatars()
        }

        fn enforcement(&self) -> Arc<dyn app::EnforcementRepository + Send + Sync> {
            Arc::new(AwayEnforcement)
        }

        fn abuse(&self) -> Arc<dyn app::AbuseRepository + Send + Sync> {
            self.inner.abuse()
        }

        fn reports(&self) -> Arc<dyn app::ReportRepository + Send + Sync> {
            Arc::new(AwayReports)
        }

        fn watches(&self) -> Arc<dyn app::WatchRepository + Send + Sync> {
            Arc::new(AwayEngagement)
        }

        fn remarks(&self) -> Arc<dyn app::RemarkRepository + Send + Sync> {
            Arc::new(AwayRemarks)
        }

        fn invitations(&self) -> Arc<dyn app::InvitationRepository + Send + Sync> {
            Arc::new(AwayInvitations)
        }

        fn versions(&self) -> Arc<dyn app::VersionRepository + Send + Sync> {
            self.inner.versions()
        }

        fn tags(&self) -> Arc<dyn app::TagRepository + Send + Sync> {
            self.inner.tags()
        }

        fn attachments(&self) -> Arc<dyn app::AttachmentRepository + Send + Sync> {
            self.inner.attachments()
        }

        fn search(&self) -> Arc<dyn SearchRepository + Send + Sync> {
            Arc::new(AwaySearch)
        }

        fn activity(&self) -> Arc<dyn app::ActivityRepository + Send + Sync> {
            self.inner.activity()
        }

        fn mail_tokens(&self) -> Arc<dyn app::MailTokenRepository + Send + Sync> {
            self.inner.mail_tokens()
        }
    }

    async fn away_enforcement_state() -> AppState {
        let backend = crate::sqlite::SqliteBackend::connect("sqlite://:memory:").await;
        AppState {
            backend: Arc::new(AwayEnforcementBackend { inner: backend }),
            mailer: Arc::new(AwayMailer),
            challenge: Arc::new(AwayChallenge),
            challenge_rules: app::ChallengeRules::default(),
            invitation_settings: app::InvitationSettings::default(),
            limits: app::Limits::default(),
            maintenance: app::MaintenanceSettings::default(),
            sign_in_limits: app::SignInLimits::default(),
            guest: None,
        }
    }

    fn away_user() -> domain::User {
        domain::User::register(
            domain::UserId::new(uuid::Uuid::from_u128(1)),
            domain::Username::parse("owner_01").unwrap(),
            domain::Email::parse("owner@example.com").unwrap(),
            "hash".to_owned(),
        )
    }

    #[tokio::test]
    async fn a_warning_list_that_cannot_be_read_answers_503() {
        let state = away_enforcement_state().await;
        let Err((status, _)) = my_warnings_handler(State(state), CurrentUser(away_user())).await
        else {
            panic!("a fault must answer, not a list");
        };
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn an_ignore_list_that_cannot_be_read_answers_503() {
        let state = away_enforcement_state().await;
        let Err((status, _)) =
            activity_handler(State(state), OptionalUser(Some(away_user()))).await
        else {
            panic!("a fault must answer, not a list");
        };
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }
}

#[cfg(test)]
mod anonymous_tests {
    use super::*;
    use app::PasswordHasher;
    use axum::Router;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::routing::post;
    use std::sync::Arc;
    use tower::ServiceExt;

    async fn state(guest: Option<&str>, kept: bool) -> AppState {
        let backend = crate::sqlite::SqliteBackend::connect("sqlite://:memory:").await;
        let name = guest.map(|raw| domain::Username::parse(raw).unwrap());
        if let Some(name) = name.clone().filter(|_| kept) {
            let guest = domain::User::register(
                domain::UserId::new(uuid::Uuid::from_u128(9)),
                name,
                domain::Email::parse("anonymous@example.com").unwrap(),
                crate::hasher::Argon2Hasher.hash("unguessable"),
            )
            .confirmed(time::OffsetDateTime::now_utc());
            backend.users().save(&guest).await.unwrap();
        }
        AppState {
            backend: Arc::new(backend),
            mailer: crate::mail::build(),
            challenge: crate::challenge::build(),
            challenge_rules: app::ChallengeRules::default(),
            invitation_settings: app::InvitationSettings::default(),
            limits: app::Limits::default(),
            maintenance: app::MaintenanceSettings::default(),
            sign_in_limits: app::SignInLimits::default(),
            guest: name,
        }
    }

    fn written(uri: &str, body: &str) -> Request<Body> {
        Request::builder()
            .method(axum::http::Method::POST)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_owned()))
            .unwrap()
    }

    async fn answered_with(guest: Option<&str>, kept: bool, uri: &str, body: &str) -> StatusCode {
        let app = Router::new()
            .route("/api/sections/{slug}/topics", post(create_topic_handler))
            .route("/api/topics/{id}/comments", post(post_comment_handler));
        app.with_state(state(guest, kept).await)
            .oneshot(written(uri, body))
            .await
            .unwrap()
            .status()
    }

    async fn answered(guest: Option<&str>, uri: &str, body: &str) -> StatusCode {
        answered_with(guest, true, uri, body).await
    }

    const SUBJECT: &str = "{\"title\":\"A title for it\",\"body\":\"the body of it\"}";
    const REMARK: &str = "{\"body\":\"a remark on it\"}";
    const TOPIC: &str = "/api/topics/11111111-1111-1111-1111-111111111111/comments";

    #[tokio::test]
    async fn a_subject_written_by_a_stranger_is_refused_when_nobody_welcomes_them() {
        let status = answered(None, "/api/sections/general/topics", SUBJECT).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn a_remark_written_by_a_stranger_is_refused_when_nobody_welcomes_them() {
        assert_eq!(
            answered(None, TOPIC, REMARK).await,
            StatusCode::UNAUTHORIZED
        );
    }

    #[tokio::test]
    async fn a_subject_written_by_a_stranger_is_let_through_when_they_are_welcome() {
        let status = answered(Some("anonymous"), "/api/sections/general/topics", SUBJECT).await;
        assert_ne!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn a_remark_written_by_a_stranger_is_let_through_when_they_are_welcome() {
        let status = answered(Some("anonymous"), TOPIC, REMARK).await;
        assert_ne!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn a_welcome_the_board_cannot_honour_still_refuses_rather_than_letting_anyone_in() {
        let status = answered_with(
            Some("nobodyhere"),
            false,
            "/api/sections/general/topics",
            SUBJECT,
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
}

#[cfg(test)]
mod pooled_tests {
    use super::*;
    use app::PasswordHasher;
    use std::sync::Arc;

    fn author(name: &str) -> domain::User {
        domain::User::register(
            domain::UserId::new(uuid::Uuid::from_u128(11)),
            domain::Username::parse(name).unwrap(),
            domain::Email::parse("someone@example.com").unwrap(),
            crate::hasher::Argon2Hasher.hash("secret11"),
        )
    }

    async fn state(guest: Option<&str>) -> AppState {
        AppState {
            backend: Arc::new(crate::sqlite::SqliteBackend::connect("sqlite://:memory:").await),
            mailer: crate::mail::build(),
            challenge: crate::challenge::build(),
            challenge_rules: app::ChallengeRules::default(),
            invitation_settings: app::InvitationSettings::default(),
            limits: app::Limits::default(),
            maintenance: app::MaintenanceSettings::default(),
            sign_in_limits: app::SignInLimits::default(),
            guest: guest.map(|raw| domain::Username::parse(raw).unwrap()),
        }
    }

    #[tokio::test]
    async fn the_reserved_account_does_not_pool_what_is_counted_per_account() {
        let state = state(Some("anonymous")).await;
        assert!(
            state
                .limits_for(&author("anonymous"))
                .account_stands_for_many
        );
    }

    #[tokio::test]
    async fn an_ordinary_author_is_counted_per_account_as_before() {
        let state = state(Some("anonymous")).await;
        assert!(
            !state
                .limits_for(&author("alice_01"))
                .account_stands_for_many
        );
    }

    #[tokio::test]
    async fn a_board_that_welcomes_nobody_pools_nothing() {
        let state = state(None).await;
        assert!(
            !state
                .limits_for(&author("anonymous"))
                .account_stands_for_many
        );
    }
}
