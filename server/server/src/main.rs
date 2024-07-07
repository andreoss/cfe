mod auth;
mod backend;
mod challenge;
mod feed;
mod handlers;
mod hasher;
mod mail;
mod mysql;
mod postgres;
mod ranking;
mod sqlite;

use axum::Router;
use axum::http::{Method, header};
use axum::routing::{delete, get, patch, post};
use backend::{Backend, Vendor};
use handlers::{
    AppState, block_address_handler, commit_topic_handler, create_group_handler,
    create_topic_handler, delete_comment_handler, delete_topic_handler, get_profile_handler,
    get_topic_handler, lift_address_block_handler, list_address_blocks_handler,
    list_address_posts_handler, list_comments_handler, list_groups_handler, list_sections_handler,
    list_topics_by_tag_handler, list_topics_handler, move_topic_handler, post_comment_handler,
    register_handler, set_postscore_handler, sign_in_handler, sign_out_handler,
    uncommit_topic_handler, update_bio_handler,
};
use std::sync::Arc;
use tower_http::cors::{AllowOrigin, CorsLayer};

async fn connect(url: &str) -> Arc<dyn Backend> {
    let vendor = Vendor::from_url(url).expect("DATABASE_URL must name a supported vendor");
    println!("storage: {}", vendor.as_str());
    match Vendor::from_url(url) {
        Ok(Vendor::Postgres) => Arc::new(postgres::PostgresBackend::connect(url).await),
        Ok(Vendor::MySql) => Arc::new(mysql::MySqlBackend::connect(url).await),
        Ok(Vendor::Sqlite) => Arc::new(sqlite::SqliteBackend::connect(url).await),
        Err(_) => panic!("DATABASE_URL must name a supported vendor"),
    }
}

fn limits_from_env() -> app::Limits {
    let mut limits = app::Limits::default();
    if let Ok(raw) = std::env::var("RATE_LIMIT_MAX")
        && let Ok(value) = raw.parse()
    {
        limits.rate_limit_max = value;
    }
    if let Ok(raw) = std::env::var("ACCOUNT_RATE_LIMIT_MAX")
        && let Ok(value) = raw.parse()
    {
        limits.account_rate_limit_max = value;
    }
    if let Ok(raw) = std::env::var("RATE_LIMIT_WINDOW_SECONDS")
        && let Ok(value) = raw.parse()
    {
        limits.rate_limit_window = time::Duration::seconds(value);
    }
    if let Ok(raw) = std::env::var("SLOW_MODE_SCORE_FLOOR")
        && let Ok(value) = raw.parse()
    {
        limits.slow_mode_score_floor = value;
    }
    if let Ok(raw) = std::env::var("SLOW_MODE_INTERVAL_SECONDS")
        && let Ok(value) = raw.parse()
    {
        limits.slow_mode_interval = time::Duration::seconds(value);
    }
    limits
}

fn maintenance_from_env() -> app::MaintenanceSettings {
    let mut settings = app::MaintenanceSettings::default();
    if let Ok(raw) = std::env::var("MAINTENANCE_SCORE_FLOOR")
        && let Ok(value) = raw.parse()
    {
        settings.floor = value;
    }
    if let Ok(raw) = std::env::var("CONFIRMATION_WINDOW_SECONDS")
        && let Ok(value) = raw.parse()
    {
        settings.confirmation_window = time::Duration::seconds(value);
    }
    settings
}

fn sign_in_limits_from_env() -> app::SignInLimits {
    let mut limits = app::SignInLimits::default();
    if let Ok(raw) = std::env::var("SIGN_IN_ATTEMPT_MAX")
        && let Ok(value) = raw.parse()
    {
        limits.attempt_max = value;
    }
    if let Ok(raw) = std::env::var("SIGN_IN_ATTEMPT_WINDOW_SECONDS")
        && let Ok(value) = raw.parse()
    {
        limits.attempt_window = time::Duration::seconds(value);
    }
    limits
}

fn invitation_settings_from_env() -> app::InvitationSettings {
    let mut settings = app::InvitationSettings::default();
    if let Ok(raw) = std::env::var("INVITATION_REQUIRED") {
        settings.required = raw == "1" || raw.eq_ignore_ascii_case("true");
    }
    if let Ok(raw) = std::env::var("INVITATION_LIFETIME_SECONDS")
        && let Ok(value) = raw.parse()
    {
        settings.lifetime = time::Duration::seconds(value);
    }
    if let Ok(raw) = std::env::var("INVITATION_MAX_OUTSTANDING")
        && let Ok(value) = raw.parse()
    {
        settings.max_outstanding = value;
    }
    settings
}

fn chosen(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|raw| !raw.is_empty())
}

fn listening(address: &std::net::SocketAddr) -> String {
    format!("api: listening on {address}")
}

pub fn switched_on(raw: &str) -> bool {
    let value = raw.trim();
    !value.is_empty()
        && !value.eq_ignore_ascii_case("0")
        && !value.eq_ignore_ascii_case("false")
        && !value.eq_ignore_ascii_case("no")
        && !value.eq_ignore_ascii_case("off")
}

fn guest_from_env() -> Option<app::GuestSettings> {
    if !std::env::var("ANONYMOUS_ENABLE").is_ok_and(|raw| switched_on(&raw)) {
        return None;
    }
    let mut settings = app::GuestSettings::default();
    if let Some(raw) = chosen("ANONYMOUS_USERNAME") {
        settings.username = raw;
    }
    if let Some(raw) = chosen("ANONYMOUS_EMAIL") {
        settings.email = raw;
    }
    Some(settings)
}

fn operator_from_env() -> app::OperatorSettings {
    let mut settings = app::OperatorSettings::default();
    if let Some(raw) = chosen("OPERATOR_USERNAME") {
        settings.username = raw;
    }
    if let Some(raw) = chosen("OPERATOR_PASSWORD") {
        settings.password = raw;
    }
    if let Some(raw) = chosen("OPERATOR_EMAIL") {
        settings.email = raw;
    }
    settings
}

fn maintenance_interval() -> Option<std::time::Duration> {
    let seconds: u64 = std::env::var("MAINTENANCE_INTERVAL_SECONDS")
        .ok()
        .and_then(|raw| raw.parse().ok())
        .unwrap_or(3600);
    if seconds == 0 {
        None
    } else {
        Some(std::time::Duration::from_secs(seconds))
    }
}

#[tokio::main]
async fn main() {
    let database_url = chosen("DATABASE_URL").unwrap_or_else(|| "sqlite://forum.db".to_owned());
    let welcome = guest_from_env();
    let state = AppState {
        backend: connect(&database_url).await,
        mailer: mail::build(),
        challenge: challenge::build(),
        challenge_rules: challenge::rules_from_env(),
        invitation_settings: invitation_settings_from_env(),
        limits: limits_from_env(),
        maintenance: maintenance_from_env(),
        sign_in_limits: sign_in_limits_from_env(),
        guest: welcome
            .as_ref()
            .and_then(|settings| domain::Username::parse(&settings.username).ok()),
    };
    match app::ensure_operator(
        &*state.backend.users(),
        &hasher::Argon2Hasher,
        &operator_from_env(),
        domain::UserId::new(uuid::Uuid::new_v4()),
        time::OffsetDateTime::now_utc(),
    )
    .await
    {
        Ok(Some(operator)) => println!("operator: {} created", operator.username().as_str()),
        Ok(None) => {}
        Err(_) => panic!("OPERATOR_USERNAME and OPERATOR_EMAIL must be usable"),
    }
    if let Some(settings) = welcome.as_ref() {
        match app::ensure_guest(
            &*state.backend.users(),
            &hasher::Argon2Hasher,
            settings,
            domain::UserId::new(uuid::Uuid::new_v4()),
            &uuid::Uuid::new_v4().to_string(),
            time::OffsetDateTime::now_utc(),
        )
        .await
        {
            Ok(Some(guest)) => println!("anonymous: {} created", guest.username().as_str()),
            Ok(None) => {}
            Err(_) => panic!("ANONYMOUS_USERNAME and ANONYMOUS_EMAIL must be usable"),
        }
    }
    if let Some(interval) = maintenance_interval() {
        let scheduled = state.clone();
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(interval);
            ticker.tick().await;
            loop {
                ticker.tick().await;
                if handlers::run_maintenance_now(&scheduled).await.is_err() {
                    eprintln!("maintenance round skipped: storage unavailable");
                }
            }
        });
    }
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(|_origin, _parts| true))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([header::CONTENT_TYPE])
        .allow_credentials(true);
    let app = Router::new()
        .route("/healthz", get(handlers::health_handler))
        .route("/api/register", post(register_handler))
        .route("/api/sign-in", post(sign_in_handler))
        .route("/api/sign-out", post(sign_out_handler))
        .route("/api/me", get(handlers::me_handler))
        .route(
            "/api/me/sessions/end-all",
            post(handlers::end_all_sessions_handler),
        )
        .route("/api/me/bio", patch(update_bio_handler))
        .route("/api/users/{username}", get(get_profile_handler))
        .route(
            "/api/sections",
            get(list_sections_handler).post(handlers::create_section_handler),
        )
        .route(
            "/api/sections/{slug}/topics",
            get(list_topics_handler).post(create_topic_handler),
        )
        .route(
            "/api/sections/{slug}/settings",
            patch(handlers::rename_section_handler),
        )
        .route(
            "/api/sections/{slug}/topics-score",
            post(handlers::set_section_score_handler),
        )
        .route(
            "/api/sections/{slug}/groups/{group_slug}",
            patch(handlers::rename_group_handler),
        )
        .route(
            "/api/sections/{slug}/groups",
            get(list_groups_handler).post(create_group_handler),
        )
        .route(
            "/api/topics/{id}",
            get(get_topic_handler).patch(handlers::edit_topic_handler),
        )
        .route("/api/topics/{id}/delete", post(delete_topic_handler))
        .route(
            "/api/topics/{id}/restore",
            post(handlers::restore_topic_handler),
        )
        .route(
            "/api/topics/{id}/history",
            get(handlers::topic_history_handler),
        )
        .route(
            "/api/topics/{id}/history/{version_id}",
            get(handlers::topic_difference_handler),
        )
        .route(
            "/api/topics/{topic_id}/comments/{id}/history",
            get(handlers::comment_history_handler),
        )
        .route(
            "/api/topics/{id}/images",
            get(handlers::list_images_handler).post(handlers::attach_image_handler),
        )
        .route(
            "/api/topics/{topic_id}/images/{id}",
            get(handlers::get_image_handler).delete(handlers::remove_image_handler),
        )
        .route("/api/topics/{id}/postscore", post(set_postscore_handler))
        .route("/api/topics/{id}/commit", post(commit_topic_handler))
        .route("/api/topics/{id}/uncommit", post(uncommit_topic_handler))
        .route("/api/topics/{id}/move", post(move_topic_handler))
        .route(
            "/api/topics/{id}/publish",
            post(handlers::publish_topic_handler),
        )
        .route(
            "/api/topics/{id}/sticky",
            post(handlers::set_sticky_handler),
        )
        .route(
            "/api/topics/{id}/off-front",
            post(handlers::set_off_front_handler),
        )
        .route(
            "/api/topics/{id}/resolved",
            post(handlers::set_resolved_handler),
        )
        .route(
            "/api/topics/{id}/report",
            post(handlers::report_topic_handler),
        )
        .route(
            "/api/topics/{topic_id}/comments/{id}/report",
            post(handlers::report_comment_handler),
        )
        .route("/api/reports", get(handlers::list_reports_handler))
        .route(
            "/api/reports/{id}/close",
            post(handlers::close_report_handler),
        )
        .route(
            "/api/topics/{id}/comments",
            get(list_comments_handler).post(post_comment_handler),
        )
        .route(
            "/api/topics/{topic_id}/comments/{id}",
            patch(handlers::edit_comment_handler),
        )
        .route(
            "/api/topics/{topic_id}/comments/{id}/delete",
            post(delete_comment_handler),
        )
        .route(
            "/api/topics/{topic_id}/comments/{id}/restore",
            post(handlers::restore_comment_handler),
        )
        .route(
            "/api/tags/{tag}",
            get(handlers::get_tag_handler).patch(handlers::describe_tag_handler),
        )
        .route("/api/tags/{tag}/means", post(handlers::synonym_handler))
        .route(
            "/api/tags/{tag}/follow",
            post(handlers::follow_tag_handler).delete(handlers::unfollow_tag_handler),
        )
        .route("/api/followed-tags", get(handlers::followed_tags_handler))
        .route("/api/tags/{tag}/topics", get(list_topics_by_tag_handler))
        .route("/api/search", get(handlers::search_handler))
        .route("/api/archive", get(handlers::list_archive_handler))
        .route(
            "/api/archive/{year}/{month}",
            get(handlers::list_archive_month_handler),
        )
        .route("/api/activity", get(handlers::activity_handler))
        .route(
            "/api/sections/{slug}/feed",
            get(handlers::section_feed_handler),
        )
        .route("/api/tags/{tag}/feed", get(handlers::tag_feed_handler))
        .route("/api/me/password", post(handlers::change_password_handler))
        .route("/api/password-reset", post(handlers::request_reset_handler))
        .route(
            "/api/password-reset/confirm",
            post(handlers::reset_password_handler),
        )
        .route(
            "/api/me/email",
            post(handlers::request_email_change_handler),
        )
        .route(
            "/api/me/email/confirm",
            post(handlers::confirm_email_handler),
        )
        .route("/api/activate", post(handlers::confirm_activation_handler))
        .route("/api/me/warnings", get(handlers::my_warnings_handler))
        .route(
            "/api/me/warnings/acknowledge",
            post(handlers::acknowledge_warnings_handler),
        )
        .route(
            "/api/users/{username}/ban",
            get(handlers::ban_state_handler)
                .post(handlers::ban_user_handler)
                .delete(handlers::lift_ban_handler),
        )
        .route(
            "/api/users/{username}/warn",
            post(handlers::warn_user_handler),
        )
        .route(
            "/api/users/{username}/promote",
            post(handlers::promote_handler),
        )
        .route(
            "/api/users/{username}/role",
            post(handlers::set_role_handler),
        )
        .route(
            "/api/users/{username}/ignore",
            get(handlers::ignore_state_handler)
                .post(handlers::ignore_user_handler)
                .delete(handlers::stop_ignoring_handler),
        )
        .route(
            "/api/users/{username}/remark",
            get(handlers::remark_handler)
                .put(handlers::set_remark_handler)
                .delete(handlers::delete_remark_handler),
        )
        .route("/api/remarks", get(handlers::list_remarks_handler))
        .route(
            "/api/invitations",
            get(handlers::list_invitations_handler).post(handlers::issue_invitation_handler),
        )
        .route(
            "/api/invitations/policy",
            get(handlers::invitation_policy_handler),
        )
        .route(
            "/api/address-blocks",
            get(list_address_blocks_handler).post(block_address_handler),
        )
        .route(
            "/api/address-blocks/{addr}",
            delete(lift_address_block_handler),
        )
        .route(
            "/api/addresses/{addr}/posts",
            get(list_address_posts_handler),
        )
        .route(
            "/api/addresses/{addr}/remove-posts",
            post(handlers::remove_address_posts_handler),
        )
        .route(
            "/api/maintenance/run",
            post(handlers::run_maintenance_handler),
        )
        .route("/api/me/deregister", post(handlers::deregister_handler))
        .route(
            "/api/me/avatar",
            post(handlers::upload_avatar_handler).delete(handlers::delete_avatar_handler),
        )
        .route(
            "/api/users/{username}/avatar",
            get(handlers::get_avatar_handler),
        )
        .route("/api/bookmarks", get(handlers::list_bookmarks_handler))
        .route("/api/watched", get(handlers::list_watched_handler))
        .route(
            "/api/topics/{id}/watch",
            get(handlers::watch_state_handler)
                .post(handlers::watch_topic_handler)
                .delete(handlers::stop_watching_handler),
        )
        .route(
            "/api/topics/{id}/poll",
            get(handlers::get_poll_handler).post(handlers::create_poll_handler),
        )
        .route("/api/topics/{id}/poll/vote", post(handlers::vote_handler))
        .route(
            "/api/topics/{id}/reactions",
            get(handlers::topic_reactions_handler)
                .post(handlers::react_to_topic_handler)
                .delete(handlers::clear_topic_reaction_handler),
        )
        .route(
            "/api/topics/{topic_id}/comments/{id}/reactions",
            get(handlers::comment_reactions_handler)
                .post(handlers::react_to_comment_handler)
                .delete(handlers::clear_comment_reaction_handler),
        )
        .route(
            "/api/topics/{id}/bookmark",
            get(handlers::bookmark_state_handler)
                .post(handlers::add_bookmark_handler)
                .delete(handlers::remove_bookmark_handler),
        )
        .route(
            "/api/notifications",
            get(handlers::list_notifications_handler),
        )
        .route(
            "/api/notifications/unread-count",
            get(handlers::unread_count_handler),
        )
        .route(
            "/api/notifications/{id}/read",
            post(handlers::mark_notification_read_handler),
        )
        .with_state(state)
        .layer(cors);
    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_owned());
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("bind listener");
    println!(
        "{}",
        listening(&listener.local_addr().expect("the bound address"))
    );
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .expect("serve");
}

#[cfg(test)]
mod boot_tests {
    use super::*;

    #[tokio::test]
    async fn the_announcement_names_the_port_it_was_given_not_the_one_asked_for() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let bound = listener.local_addr().unwrap();
        let said = listening(&bound);
        assert!(said.contains(&bound.port().to_string()), "{said}");
        assert!(!said.ends_with(":0"), "{said}");
    }

    #[tokio::test]
    async fn the_announcement_carries_the_whole_address() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let bound = listener.local_addr().unwrap();
        assert!(listening(&bound).contains("127.0.0.1"), "{bound}");
    }

    #[test]
    fn a_knob_is_set_when_it_names_anything_but_a_refusal() {
        for raw in ["1", "true", "YES", "on", "anything"] {
            assert!(switched_on(raw), "{raw}");
        }
        for raw in ["", "  ", "0", "false", "no", "OFF"] {
            assert!(!switched_on(raw), "{raw}");
        }
    }
}
