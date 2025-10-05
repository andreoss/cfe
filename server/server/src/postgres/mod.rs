mod abuse;
mod activity;
mod attachment;
mod avatar;
mod bookmark;
mod comment;
mod enforcement;
mod group;
mod invitation;
mod mail_token;
mod notification;
mod poll;
mod reaction;
mod remark;
mod report;
mod search;
mod section;
mod session;
mod tag;
mod topic;
mod user;
mod version;
mod watch;

use crate::backend::Backend;
use crate::postgres::abuse::PgAbuseRepository;
use crate::postgres::activity::PgActivityRepository;
use crate::postgres::avatar::PgAvatarRepository;
use crate::postgres::bookmark::PgBookmarkRepository;
use crate::postgres::comment::PgCommentRepository;
use crate::postgres::enforcement::PgEnforcementRepository;
use crate::postgres::group::PgGroupRepository;
use crate::postgres::mail_token::PgMailTokenRepository;
use crate::postgres::notification::PgNotificationRepository;
use crate::postgres::poll::PgPollRepository;
use crate::postgres::reaction::PgReactionRepository;
use crate::postgres::remark::PgRemarkRepository;
use crate::postgres::report::PgReportRepository;
use crate::postgres::search::PgSearchRepository;
use crate::postgres::section::PgSectionRepository;
use crate::postgres::session::PgSessionRepository;
use crate::postgres::topic::PgTopicRepository;
use crate::postgres::user::PgUserRepository;
use crate::postgres::watch::PgWatchRepository;
use app::{
    AbuseRepository, ActivityRepository, AttachmentRepository, AvatarRepository,
    BookmarkRepository, CommentRepository, EnforcementRepository, GroupRepository,
    InvitationRepository, MailTokenRepository, NotificationRepository, PollRepository,
    ReactionRepository, RemarkRepository, ReportRepository, SearchRepository, SectionRepository,
    SessionRepository, TagRepository, TopicRepository, UserRepository, VersionRepository,
    WatchRepository,
};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use std::time::Duration;

pub const POOL_ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);

pub struct PostgresBackend {
    pool: PgPool,
}

impl PostgresBackend {
    pub async fn connect(url: &str) -> Self {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(POOL_ACQUIRE_TIMEOUT)
            .connect(url)
            .await
            .expect("connect to database");
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("run migrations");
        Self { pool }
    }
}

impl Backend for PostgresBackend {
    fn users(&self) -> Arc<dyn UserRepository + Send + Sync> {
        Arc::new(PgUserRepository::new(self.pool.clone()))
    }

    fn sessions(&self) -> Arc<dyn SessionRepository + Send + Sync> {
        Arc::new(PgSessionRepository::new(self.pool.clone()))
    }

    fn sections(&self) -> Arc<dyn SectionRepository + Send + Sync> {
        Arc::new(PgSectionRepository::new(self.pool.clone()))
    }

    fn topics(&self) -> Arc<dyn TopicRepository + Send + Sync> {
        Arc::new(PgTopicRepository::new(self.pool.clone()))
    }

    fn groups(&self) -> Arc<dyn GroupRepository + Send + Sync> {
        Arc::new(PgGroupRepository::new(self.pool.clone()))
    }

    fn comments(&self) -> Arc<dyn CommentRepository + Send + Sync> {
        Arc::new(PgCommentRepository::new(self.pool.clone()))
    }

    fn notifications(&self) -> Arc<dyn NotificationRepository + Send + Sync> {
        Arc::new(PgNotificationRepository::new(self.pool.clone()))
    }

    fn bookmarks(&self) -> Arc<dyn BookmarkRepository + Send + Sync> {
        Arc::new(PgBookmarkRepository::new(self.pool.clone()))
    }

    fn reactions(&self) -> Arc<dyn ReactionRepository + Send + Sync> {
        Arc::new(PgReactionRepository::new(self.pool.clone()))
    }

    fn polls(&self) -> Arc<dyn PollRepository + Send + Sync> {
        Arc::new(PgPollRepository::new(self.pool.clone()))
    }

    fn avatars(&self) -> Arc<dyn AvatarRepository + Send + Sync> {
        Arc::new(PgAvatarRepository::new(self.pool.clone()))
    }

    fn enforcement(&self) -> Arc<dyn EnforcementRepository + Send + Sync> {
        Arc::new(PgEnforcementRepository::new(self.pool.clone()))
    }

    fn abuse(&self) -> Arc<dyn AbuseRepository + Send + Sync> {
        Arc::new(PgAbuseRepository::new(self.pool.clone()))
    }

    fn reports(&self) -> Arc<dyn ReportRepository + Send + Sync> {
        Arc::new(PgReportRepository::new(self.pool.clone()))
    }

    fn watches(&self) -> Arc<dyn WatchRepository + Send + Sync> {
        Arc::new(PgWatchRepository::new(self.pool.clone()))
    }

    fn remarks(&self) -> Arc<dyn RemarkRepository + Send + Sync> {
        Arc::new(PgRemarkRepository::new(self.pool.clone()))
    }

    fn invitations(&self) -> Arc<dyn InvitationRepository + Send + Sync> {
        Arc::new(crate::postgres::invitation::PgInvitationRepository::new(
            self.pool.clone(),
        ))
    }

    fn versions(&self) -> Arc<dyn VersionRepository + Send + Sync> {
        Arc::new(crate::postgres::version::PgVersionRepository::new(
            self.pool.clone(),
        ))
    }

    fn tags(&self) -> Arc<dyn TagRepository + Send + Sync> {
        Arc::new(crate::postgres::tag::PgTagRepository::new(
            self.pool.clone(),
        ))
    }

    fn attachments(&self) -> Arc<dyn AttachmentRepository + Send + Sync> {
        Arc::new(crate::postgres::attachment::PgAttachmentRepository::new(
            self.pool.clone(),
        ))
    }

    fn search(&self) -> Arc<dyn SearchRepository + Send + Sync> {
        Arc::new(PgSearchRepository::new(self.pool.clone()))
    }

    fn activity(&self) -> Arc<dyn ActivityRepository + Send + Sync> {
        Arc::new(PgActivityRepository::new(self.pool.clone()))
    }

    fn mail_tokens(&self) -> Arc<dyn MailTokenRepository + Send + Sync> {
        Arc::new(PgMailTokenRepository::new(self.pool.clone()))
    }
}
