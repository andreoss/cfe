use axum::{
    Form, Router,
    extract::{Multipart, Path, Query, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::{Next, from_fn_with_state},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use base64::Engine as _;
use base64::prelude::BASE64_STANDARD as BASE64;
use serde::Deserialize;
use std::collections::BTreeMap;

use client::Comment;

use crate::{
    App,
    html::{self, Chrome},
    theme::Theme,
    token::{Guard, cookie_of},
};

pub(super) struct Fault(Box<Response>);

impl From<Response> for Fault {
    fn from(response: Response) -> Self {
        Self(Box::new(response))
    }
}

impl IntoResponse for Fault {
    fn into_response(self) -> Response {
        *self.0
    }
}

const STYLESHEET: &str = include_str!("../../static/style.css");
const LAST_PAGE: u32 = 10_000;
const SESSION_COOKIE: &str = "session";

mod administration;
mod credentials;
mod editing;
mod finding;
mod lifecycle;
mod moderation;
mod personal;
mod profile;
mod sections;
mod shell;
mod subject;
mod support;
mod writing;

use administration::*;
use credentials::*;
use editing::*;
use finding::*;
use lifecycle::*;
use moderation::*;
use personal::*;
use profile::*;
use sections::*;
use shell::*;
use subject::*;
use support::*;
use writing::*;

pub fn router(app: App) -> Router {
    Router::new()
        .route("/healthz", get(health))
        .route("/", get(index))
        .route("/sections/{slug}", get(section))
        .route("/sections/{slug}/feed", get(section_feed))
        .route("/topics/{id}", get(topic))
        .route("/topics/{id}/reply", get(reply_form))
        .route("/topics/{id}/comments", post(add_comment))
        .route(
            "/topics/{id}/edit",
            get(subject_edit_form).post(edit_subject),
        )
        .route("/topics/{id}/remove", get(subject_removal_form))
        .route("/topics/{id}/delete", post(remove_subject))
        .route(
            "/topics/{id}/restore",
            get(subject_restore_form).post(restore_subject),
        )
        .route("/topics/{id}/publish", post(publish_subject))
        .route("/topics/{id}/sticky", post(pin_subject))
        .route("/topics/{id}/front", post(front_subject))
        .route("/topics/{id}/commit", post(commit_subject))
        .route("/topics/{id}/score", post(score_subject))
        .route("/topics/{id}/group", post(move_subject))
        .route("/topics/{id}/resolved", post(resolve_subject))
        .route(
            "/topics/{id}/images",
            get(subject_pictures).post(attach_picture),
        )
        .route("/topics/{id}/images/{picture}", get(picture))
        .route("/topics/{id}/images/{picture}/remove", post(remove_picture))
        .route("/topics/{id}/poll/new", get(poll_form))
        .route("/topics/{id}/poll", post(add_poll))
        .route("/topics/{id}/poll/vote", post(cast_vote))
        .route("/topics/{id}/report", post(report_subject))
        .route(
            "/topics/{id}/comments/{remark}/report",
            post(report_a_remark),
        )
        .route("/topics/{id}/react", post(react_to_subject))
        .route("/topics/{id}/reactions/clear", post(clear_subject_reaction))
        .route(
            "/topics/{id}/comments/{remark}/react",
            post(react_to_remark),
        )
        .route(
            "/topics/{id}/comments/{remark}/reactions/clear",
            post(clear_remark_reaction),
        )
        .route("/topics/{id}/history", get(history))
        .route("/topics/{id}/history/{version}", get(difference))
        .route(
            "/topics/{id}/comments/{remark}/edit",
            get(remark_edit_form).post(edit_remark),
        )
        .route(
            "/topics/{id}/comments/{remark}/remove",
            get(remark_removal_form),
        )
        .route("/topics/{id}/comments/{remark}/delete", post(remove_remark))
        .route(
            "/topics/{id}/comments/{remark}/restore",
            get(remark_restore_form).post(restore_remark),
        )
        .route("/sections/{slug}/post", get(subject_form).post(add_subject))
        .route("/search", get(search))
        .route("/archive", get(archive))
        .route("/archive/{year}/{month}", get(archive_month))
        .route("/activity", get(activity))
        .route("/bookmarks", get(bookmarks))
        .route("/watched", get(watched))
        .route("/notifications", get(notifications))
        .route("/notifications/{id}/read", post(read_notification))
        .route("/tags/{tag}", get(tag))
        .route("/tags/{tag}/feed", get(tag_feed))
        .route("/tags/{tag}/follow", post(follow_tag))
        .route("/tags/{tag}/unfollow", post(unfollow_tag))
        .route("/tags/{tag}/describe", post(describe_tag))
        .route("/register", get(register_form).post(register))
        .route("/sign-in", get(sign_in_form).post(sign_in))
        .route("/sign-out", post(sign_out))
        .route("/reports", get(reports))
        .route("/reports/{id}/close", post(close_a_report))
        .route("/admin", get(admin))
        .route("/admin/sections", post(make_section))
        .route("/admin/sections/{slug}/rename", post(rename_section))
        .route("/admin/sections/{slug}/score", post(set_section_score))
        .route("/admin/sections/{slug}/groups", post(make_group))
        .route(
            "/admin/sections/{section}/groups/{group}/rename",
            post(rename_group),
        )
        .route("/admin/maintenance", post(run_maintenance))
        .route(
            "/admin/invitations",
            get(admin_invitations).post(issue_invitation),
        )
        .route("/admin/blocks", get(admin_blocks).post(put_up_block))
        .route("/admin/blocks/{addr}/lift", post(lift_block))
        .route("/me/warnings", get(warnings))
        .route("/me/warnings/acknowledge", post(acknowledge_warnings))
        .route("/u/{username}", get(profile))
        .route("/u/{username}/bio", post(change_bio))
        .route("/u/{username}/ban", post(ban_account))
        .route("/u/{username}/ban/lift", post(lift_the_ban))
        .route("/u/{username}/warn", post(warn_account))
        .route("/u/{username}/promote", post(promote_account))
        .route("/u/{username}/role", post(set_standing))
        .route("/u/{username}/ignore", post(ignore_account))
        .route("/u/{username}/ignore/stop", post(stop_ignoring_account))
        .route("/u/{username}/remark", post(keep_remark))
        .route("/u/{username}/remark/remove", post(take_remark_away))
        .route("/u/{username}/avatar", get(avatar))
        .route(
            "/settings/password",
            get(password_form).post(change_password),
        )
        .route("/settings/email", get(email_form).post(request_email))
        .route("/settings/email/confirm", post(confirm_email))
        .route(
            "/settings/deregister",
            get(deregister_form).post(deregister),
        )
        .route("/forgot", get(forgot_form).post(request_reset))
        .route("/forgot/confirm", get(reset_form).post(confirm_reset))
        .route("/activate", get(activate_form).post(activate))
        .route("/static/style.css", get(stylesheet))
        .route("/theme", post(set_theme))
        .fallback(not_found)
        .layer(from_fn_with_state(app.clone(), method_not_allowed))
        .with_state(app)
}

#[cfg(test)]
mod tests;
